//! `--design`: a block beside the board, whose inside is a design in another simulator or a model of this project (`COSIM.5`).
//!
//! `--design timer@0x60000000:12` puts the design `timer` at that address, with its interrupt line at source 12 of the interrupt controller;
//! without `:12` the line leads nowhere. `--simulator COMMAND` starts the simulator that has it, and the two exchange the messages of the book's
//! chapter "A design beside a model". Without that option the block is the project's own model of that name.
//!
//! `semulith board simulator` is such a simulator, a small one with the designs of this project that are written in Rust. It is there to try the
//! other way without another program.
use semulith_board::assembled::{Assembled, Plan};
use semulith_board::beside::{self, Beside, Design};
use semulith_board::netboard::Region;
use semulith_board::virtio_blk::VirtioBlk;
use semulith_cosim::standin::{designs, Server};
use semulith_cosim::timer::{Register, Timer};
use semulith_cosim::{Bus, Clock, Clocked, Error, Link, Process, Signals, Simulator, Value, Way};
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::process::{Command, ExitCode};
use std::time::Duration;

/// An answer that takes longer is none.
const LIMIT: Duration = Duration::from_secs(60);
/// A design that keeps the processor waiting for more edges is taken for one that never answers.
const MOST_EDGES: u32 = 10_000;
/// The edges of a reset.
const RESET_EDGES: u32 = 2;
/// The names that the signals of a design have to have.
const SIGNALS: Signals<'static> = Signals {
    request: "req",
    write: "we",
    address: "addr",
    data: "wdata",
    ready: "ready",
    answer: "rdata",
};
const CLOCK: &str = "clk";
const RESET: &str = "rst_n";
const LINE: &str = "irq";
/// The bits of a word on the bus.
const WORD: u32 = 32;
/// A design with a wider address takes too much of the address space.
const WIDEST_ADDRESS: u32 = 28;

/// What `--design` and `--simulator` ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    name: String,
    base: u64,
    source: Option<usize>,
    simulator: Option<String>,
}

impl Asked {
    /// Reads `NAME@ADDRESS` or `NAME@ADDRESS:SOURCE`.
    pub fn read(text: &str, simulator: Option<String>) -> Result<Self, String> {
        let form = || format!("--design {text}: it wants NAME@0x… or NAME@0x…:SOURCE");
        let (name, place) = text.split_once('@').ok_or_else(form)?;
        let (address, source) = match place.split_once(':') {
            None => (place, None),
            Some((address, source)) => (address, Some(source.parse().map_err(|_| form())?)),
        };
        let digits = address.strip_prefix("0x").ok_or_else(form)?;
        let base = u64::from_str_radix(digits, 16).map_err(|_| form())?;
        if name.is_empty() || digits.starts_with('+') {
            return Err(form()); // from_str_radix alone would take a sign
        }
        Ok(Self {
            name: name.to_owned(),
            base,
            source,
            simulator,
        })
    }

    /// The block behind its reset, if it can stand beside the board of `plan`.
    pub fn open(&self, plan: &Plan) -> Result<Box<dyn Design>, String> {
        let design: Box<dyn Design> = match &self.simulator {
            None if self.name == "timer" => Box::new(Modelled::default()),
            None => {
                return Err(format!(
                    "no model has the name {}: with --simulator another program has the design",
                    self.name
                ))
            }
            Some(command) => {
                let mut words = command.split_whitespace();
                let mut program = Command::new(words.next().unwrap_or_default());
                let link = Process::start(program.args(words), LIMIT);
                let link = link.map_err(|why| format!("{command}: {why}"))?;
                let design = Simulated::new(link, &self.name, plan.steps_hz);
                Box::new(design.map_err(|why| format!("{command}: {why}"))?)
            }
        };
        let size = design.size();
        beside::fits(
            plan,
            Region {
                base: self.base,
                size,
            },
            self.source,
        )?;
        Ok(design)
    }

    /// The board of `plan` with `design` beside it.
    pub fn beside(
        &self,
        plan: &'static Plan,
        design: Box<dyn Design>,
        serial_input: &[u8],
        disk: VirtioBlk,
    ) -> Beside {
        let board = Assembled::new(plan, serial_input, disk);
        Beside::new(board, design, self.base, self.source).expect("that it fits was looked at")
    }
}

/// `semulith board simulator`: requests on stdin, answers on stdout, until the farewell.
pub fn serve() -> ExitCode {
    let mut server = Server::new(designs());
    let mut output = std::io::stdout().lock();
    for request in std::io::stdin().lock().lines() {
        let Ok(request) = request else { break };
        let answer: String = server
            .answer(&request)
            .iter()
            .map(|line| format!("{line}\n"))
            .collect();
        let written = output
            .write_all(answer.as_bytes())
            .and_then(|()| output.flush());
        if written.is_err() {
            break;
        }
        if server.is_done {
            return ExitCode::SUCCESS;
        }
    }
    ExitCode::FAILURE
}

/// The project's model of the timer, with as many edges for an access as its text has.
#[derive(Default)]
struct Modelled(Timer);

impl Design for Modelled {
    fn size(&self) -> u64 {
        4 * Register::ALL.len() as u64
    }

    fn edge(&mut self, line: &mut VecDeque<bool>) -> Result<(), String> {
        line.push_back(self.0.line());
        self.0.pass(1);
        Ok(())
    }

    fn access(
        &mut self,
        number: u64,
        data: Option<u32>,
        line: &mut VecDeque<bool>,
    ) -> Result<u32, String> {
        let register = Register::ALL[number as usize];
        line.push_back(self.0.line());
        let answer = match data {
            None => self.0.read(register),
            Some(data) => {
                self.0.write(register, data);
                0
            }
        };
        // The answer is seen at the next edge.
        self.edge(line)?;
        Ok(answer)
    }

    fn reset(&mut self) -> Result<(), String> {
        self.0 = Timer::default();
        Ok(())
    }
}

/// A design in another simulator.
struct Simulated<L: Link> {
    /// None after a failure: nobody can say what the design is then, and the simulator is ended without a farewell.
    bus: Option<Bus<'static, L>>,
    size: u64,
}

impl<L: Link> Drop for Simulated<L> {
    /// The run is over, and the simulator hears so. How it ends does not matter to the run any more.
    fn drop(&mut self) {
        if let Some(bus) = self.bus.take() {
            let _ = bus.pins.bye();
        }
    }
}

fn level(pins: &Clocked<impl Link>) -> Result<bool, Error> {
    Ok(pins.number(LINE)? != 0)
}

impl<L: Link> Simulated<L> {
    fn new(link: L, name: &str, hertz: u64) -> Result<Self, String> {
        let simulator = Simulator::open(link, name).map_err(|why| why.to_string())?;
        let width = |port: &str| {
            let number = simulator
                .port(port)
                .map_err(|_| format!("{name} has no port {port}"))?;
            Ok::<u32, String>(simulator.ports()[number].width)
        };
        for (port, wanted) in [
            (CLOCK, 1),
            (RESET, 1),
            (SIGNALS.request, 1),
            (SIGNALS.write, 1),
            (SIGNALS.data, WORD),
            (SIGNALS.ready, 1),
            (SIGNALS.answer, WORD),
            (LINE, 1),
        ] {
            let there = width(port)?;
            if there != wanted {
                return Err(format!("{name}: {port} has {there} bits, and not {wanted}"));
            }
        }
        let address = width(SIGNALS.address)?;
        if address > WIDEST_ADDRESS {
            return Err(format!(
                "{name}: {} has {address} bits, and {WIDEST_ADDRESS} at most fit",
                SIGNALS.address
            ));
        }
        let driven = [
            CLOCK,
            RESET,
            SIGNALS.request,
            SIGNALS.write,
            SIGNALS.address,
            SIGNALS.data,
        ];
        let inputs = simulator.ports().iter().filter(|port| port.way == Way::In);
        if let Some(port) = inputs
            .into_iter()
            .find(|port| !driven.contains(&&*port.name))
        {
            return Err(format!(
                "{name}: nothing on the board drives its input {}",
                port.name
            ));
        }
        let zero = |width| Value::of(width, 0).expect("0 fits everywhere");
        let first = [
            (RESET, zero(1)),
            (SIGNALS.request, zero(1)),
            (SIGNALS.write, zero(1)),
            (SIGNALS.address, zero(address)),
            (SIGNALS.data, zero(WORD)),
        ];
        let clock = Clock::new(hertz).ok_or("no design has a clock as fast as the board's")?;
        let pins = Clocked::new(simulator, clock, CLOCK, &first)
            .map_err(|why| format!("{name}: {why}"))?;
        let mut design = Self {
            bus: Some(Bus::new(pins, SIGNALS, MOST_EDGES)),
            size: 4 << address,
        };
        design.reset()?;
        Ok(design)
    }

    /// Asks something of the design. After a failure there is none any more.
    fn asks<T>(
        &mut self,
        what: impl FnOnce(&mut Bus<'static, L>) -> Result<T, Error>,
    ) -> Result<T, String> {
        let bus = self.bus.as_mut().ok_or("the design has failed before")?;
        what(bus).map_err(|why| {
            self.bus = None;
            why.to_string()
        })
    }
}

impl<L: Link> Design for Simulated<L> {
    fn size(&self) -> u64 {
        self.size
    }

    fn edge(&mut self, line: &mut VecDeque<bool>) -> Result<(), String> {
        line.push_back(self.asks(|bus| {
            bus.pins.edge()?;
            level(&bus.pins)
        })?);
        Ok(())
    }

    fn access(
        &mut self,
        number: u64,
        data: Option<u32>,
        line: &mut VecDeque<bool>,
    ) -> Result<u32, String> {
        let done = self.asks(|bus| {
            bus.access_watched(number.into(), data.map(u128::from), |pins| {
                line.push_back(level(pins)?);
                Ok(())
            })
        })?;
        Ok(done.data as u32)
    }

    /// The reset for its edges. The next edge is one without it.
    fn reset(&mut self) -> Result<(), String> {
        self.asks(|bus| {
            bus.pins.drive(RESET, Value::bit(false))?;
            for _ in 0..RESET_EDGES {
                bus.pins.edge()?;
            }
            bus.pins.drive(RESET, Value::bit(true))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semulith_cosim::standin::{self, Reaction};
    use semulith_cosim::Port;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// The messages without a process between.
    struct Direct {
        server: Server,
        answers: VecDeque<String>,
        /// What the simulator hears last.
        last: Rc<RefCell<String>>,
    }

    impl Link for Direct {
        fn send(&mut self, line: &str) -> Result<(), Error> {
            line.clone_into(&mut self.last.borrow_mut());
            self.answers.extend(self.server.answer(line));
            Ok(())
        }

        fn receive(&mut self) -> Result<String, Error> {
            self.answers.pop_front().ok_or(Error::Ended)
        }

        fn end(&mut self) -> Result<(), Error> {
            Ok(())
        }
    }

    fn opened(
        make: fn() -> Box<dyn standin::Design>,
        hertz: u64,
    ) -> Result<Simulated<Direct>, String> {
        heard(make, hertz, &Rc::default())
    }

    fn heard(
        make: fn() -> Box<dyn standin::Design>,
        hertz: u64,
        last: &Rc<RefCell<String>>,
    ) -> Result<Simulated<Direct>, String> {
        let link = Direct {
            server: Server::new(vec![("block", make)]),
            answers: VecDeque::new(),
            last: Rc::clone(last),
        };
        Simulated::new(link, "block", hertz)
    }

    const PORTS: [(&str, Way, u32); 9] = [
        ("clk", Way::In, 1),
        ("rst_n", Way::In, 1),
        ("req", Way::In, 1),
        ("we", Way::In, 1),
        ("addr", Way::In, 3),
        ("wdata", Way::In, 32),
        ("ready", Way::Out, 1),
        ("rdata", Way::Out, 32),
        ("irq", Way::Out, 1),
    ];

    /// Eight words. It is ready at the `edges`th edge that sees the request, and its line is high as long as word 7 is not 0. Its outputs have no
    /// level before a reset. `N` says what is wrong with it.
    #[derive(Default)]
    struct Words<const N: usize> {
        clk: bool,
        words: Option<[u32; 8]>,
        waited: u32,
        ready: bool,
        answer: u32,
    }

    const SOUND: usize = 0;
    const NO_LINE: usize = 1;
    const NARROW: usize = 2;
    const WIDE_ADDRESS: usize = 3;
    const ONE_MORE_INPUT: usize = 4;
    const NEVER_READY: usize = 5;
    const NO_LEVEL: usize = 6;
    const ONE_MORE_OUTPUT: usize = 7;
    /// The edges that see the request and give no answer yet.
    const WAITS: u32 = 3;

    impl<const N: usize> standin::Design for Words<N> {
        fn ports(&self) -> Vec<Port> {
            let mut ports = PORTS.to_vec();
            match N {
                NO_LINE => ports.truncate(8),
                NARROW => ports[7].2 = 16,
                WIDE_ADDRESS => ports[4].2 = 29,
                ONE_MORE_INPUT => ports.push(("mode", Way::In, 2)),
                ONE_MORE_OUTPUT => ports.push(("state", Way::Out, 7)),
                _ => {}
            }
            let port = |(name, way, width): (&str, Way, u32)| Port {
                name: name.to_owned(),
                way,
                width,
            };
            ports.into_iter().map(port).collect()
        }

        fn react(&mut self, _time: u64, inputs: &[Value]) -> Reaction {
            let [clk, rst_n, req, we, addr, wdata] =
                [0, 1, 2, 3, 4, 5].map(|n| inputs[n].number().unwrap_or(0) as u32);
            if clk == 1 && !self.clk {
                let asks = req == 1 && !self.ready;
                self.ready = false;
                self.answer = 0;
                if rst_n == 0 {
                    self.words = Some([0; 8]);
                    self.waited = 0;
                } else if let (true, Some(words)) = (asks, &mut self.words) {
                    self.waited += 1;
                    if self.waited > WAITS && N != NEVER_READY {
                        (self.waited, self.ready) = (0, true);
                        let word = &mut words[addr as usize];
                        if we == 1 {
                            *word = wdata;
                        } else {
                            self.answer = *word;
                        }
                    }
                }
            }
            self.clk = clk == 1;
            let known = |width, number: u32| match self.words {
                Some(_) => Value::of(width, number.into()).expect("it fits"),
                None => Value::unknown(width),
            };
            let line = self.words.is_some_and(|words| words[7] != 0);
            let mut outputs = vec![
                known(1, self.ready.into()),
                known(32, self.answer),
                known(1, line.into()),
            ];
            if N == NO_LEVEL && line {
                outputs[2] = Value::unknown(1);
            }
            if N == ONE_MORE_OUTPUT {
                outputs.push(Value::unknown(7));
            }
            Reaction {
                outputs,
                wakes: None,
                ends: None,
            }
        }
    }

    fn words<const N: usize>() -> Box<dyn standin::Design> {
        Box::new(Words::<N>::default())
    }

    /// The board's side of an access: what comes back, and what the line was at each edge.
    #[test]
    fn a_design_answers_when_it_is_ready() {
        let mut design = opened(words::<SOUND>, 10_000_000).unwrap();
        assert_eq!(design.size(), 32);
        assert_eq!(
            design.bus.as_ref().unwrap().pins.edges(),
            2,
            "the reset has two"
        );
        let mut line = VecDeque::new();
        let mut edges = |design: &mut Simulated<Direct>, number, data| {
            line.clear();
            let answer = design.access(number, data, &mut line).unwrap();
            (answer, Vec::from(line.clone()))
        };
        let low = vec![false; 5];
        assert_eq!(edges(&mut design, 3, Some(0xFEDC_BA98)), (0, low.clone()));
        assert_eq!(edges(&mut design, 3, None), (0xFEDC_BA98, low.clone()));
        assert_eq!(edges(&mut design, 2, None), (0, low.clone()));
        // The write is done at the fourth edge, and the fifth is the first that sees the line.
        assert_eq!(
            edges(&mut design, 7, Some(1)),
            (0, vec![false, false, false, false, true])
        );
        let mut one = VecDeque::new();
        design.edge(&mut one).unwrap();
        assert_eq!(one, [true]);
        assert_eq!(design.bus.as_ref().unwrap().pins.edges(), 2 + 4 * 5 + 1);
        design.reset().unwrap();
        one.clear();
        design.edge(&mut one).unwrap();
        assert_eq!(one, [false]);
        assert_eq!(edges(&mut design, 3, None), (0, low));
    }

    #[test]
    fn a_design_that_no_board_can_use_is_refused() {
        let why = |make| opened(make, 10_000_000).err().expect("it is refused");
        assert_eq!(why(words::<NO_LINE>), "block has no port irq");
        assert_eq!(why(words::<NARROW>), "block: rdata has 16 bits, and not 32");
        assert_eq!(
            why(words::<WIDE_ADDRESS>),
            "block: addr has 29 bits, and 28 at most fit"
        );
        assert_eq!(
            why(words::<ONE_MORE_INPUT>),
            "block: nothing on the board drives its input mode"
        );
        assert!(opened(words::<SOUND>, 0).is_err());
        // An output that nobody knows may be there. It does not even need a level.
        let mut line = VecDeque::new();
        let mut design = opened(words::<ONE_MORE_OUTPUT>, 10_000_000).unwrap();
        design.access(3, Some(5), &mut line).unwrap();
        assert_eq!(design.access(3, None, &mut line), Ok(5));
        let server = Server::new(vec![("block", words::<SOUND>)]);
        let link = Direct {
            server,
            answers: VecDeque::new(),
            last: Rc::default(),
        };
        assert!(Simulated::new(link, "other", 1).is_err());
    }

    #[test]
    fn a_design_that_fails_says_how() {
        let mut line = VecDeque::new();
        let mut design = opened(words::<NEVER_READY>, 10_000_000).unwrap();
        let why = design.access(0, None, &mut line).unwrap_err();
        assert!(why.contains(&MOST_EDGES.to_string()), "{why}");
        let mut design = opened(words::<NO_LEVEL>, 10_000_000).unwrap();
        let why = design.access(7, Some(1), &mut line).unwrap_err();
        assert!(why.contains(LINE), "{why}");
        // Nothing is asked of it any more.
        assert_eq!(
            design.edge(&mut line).unwrap_err(),
            "the design has failed before"
        );
    }

    /// The simulator hears that the run is over. After a failure it is ended without a word.
    #[test]
    fn the_simulator_hears_the_end() {
        let last = Rc::default();
        drop(heard(words::<SOUND>, 10_000_000, &last).unwrap());
        assert_eq!(*last.borrow(), "bye");
        let mut design = heard(words::<NEVER_READY>, 10_000_000, &last).unwrap();
        design.access(0, None, &mut VecDeque::new()).unwrap_err();
        drop(design);
        assert_ne!(*last.borrow(), "bye");
    }

    /// The model and the stand-in's design, both behind a board's side of an access: the same answers, in as many edges, with the same line.
    #[test]
    fn the_model_is_the_design_for_a_board() {
        let mut design = opened(|| Box::new(standin::Timer::default()), 10_000_000).unwrap();
        let mut model = Modelled::default();
        assert_eq!(model.size(), design.size());
        let mut seed = 0x2545_F491_4F6C_DD1D_u64;
        let mut below = |limit: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % limit
        };
        let mut rises = 0;
        for step in 0..20_000 {
            let mut lines = [VecDeque::new(), VecDeque::new()];
            let [here, there] = &mut lines;
            let number = below(4);
            let data = match below(100) {
                0 => {
                    model.reset().unwrap();
                    design.reset().unwrap();
                    continue;
                }
                1..=39 => {
                    model.edge(here).unwrap();
                    design.edge(there).unwrap();
                    assert_eq!(lines[0], lines[1], "step {step}");
                    continue;
                }
                40..=54 => None,
                _ => Some(below(8) as u32),
            };
            let answers = [
                model.access(number, data, here),
                design.access(number, data, there),
            ];
            assert_eq!(answers[0], answers[1], "step {step}");
            assert_eq!(lines[0], lines[1], "step {step}");
            assert_eq!(lines[0].len(), 2);
            rises += u32::from(lines[0] == [false, true]);
        }
        assert!(
            rises > 50,
            "the line rose only {rises} times within an access"
        );
    }

    #[test]
    fn what_the_option_says() {
        let asked = |text: &str| Asked::read(text, None);
        let timer = |source| Asked {
            name: "timer".to_owned(),
            base: 0x6000_0000,
            source,
            simulator: None,
        };
        assert_eq!(asked("timer@0x60000000"), Ok(timer(None)));
        assert_eq!(asked("timer@0x60000000:12"), Ok(timer(Some(12))));
        for wrong in [
            "timer",
            "@0x10",
            "timer@16",
            "timer@0x",
            "timer@0x+1",
            "timer@0x6000_0000",
            "timer@0x10:",
            "timer@0x10:x",
            "timer@0x10:-1",
        ] {
            assert!(asked(wrong).unwrap_err().contains("NAME@0x"), "{wrong}");
        }
    }
}
