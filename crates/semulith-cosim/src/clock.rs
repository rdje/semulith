//! The clock, the edges at which both sides look at each other, and a bus access.
use crate::{Change, Error, Link, Request, Simulator, Value, Way};

/// A second in femtoseconds.
const SECOND: u128 = 1_000_000_000_000_000;

/// A clock with a frequency. It rises for the first time after one period, and the edges have the numbers 1, 2, 3 …
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    hertz: u64,
}

impl Clock {
    /// The fastest clock: a quarter of its period is one femtosecond.
    pub const FASTEST: u64 = 250_000_000_000_000;

    /// None if there is no such clock.
    #[must_use]
    pub const fn new(hertz: u64) -> Option<Self> {
        if hertz == 0 || hertz > Self::FASTEST {
            return None;
        }
        Some(Self { hertz })
    }

    /// When the edge comes. Each is computed from its number, so that nothing adds up.
    ///
    /// # Errors
    /// If the time does not fit into 64 bits, after more than five hours.
    pub fn edge(self, number: u64) -> Result<u64, Error> {
        let time = u128::from(number) * SECOND / u128::from(self.hertz);
        u64::try_from(time).map_err(|_| Error::Asked(format!("edge {number}")))
    }
}

/// A design whose ports belong to one clock.
#[derive(Debug)]
pub struct Clocked<L> {
    simulator: Simulator<L>,
    clock: Clock,
    pin: usize,
    outputs: Vec<usize>,
    /// The inputs that change behind the last edge.
    changes: Vec<(usize, Value)>,
    /// The outputs as they were just before the last edge.
    sampled: Vec<Value>,
    /// What the simulator told of the time between the last two edges.
    between: Vec<Change>,
    edges: u64,
}

impl<L: Link> Clocked<L> {
    /// The clock goes to the input `pin`. All other inputs get their first values here.
    ///
    /// # Errors
    /// If an input is missing or named twice, or if the simulator does not take them.
    pub fn new(
        mut simulator: Simulator<L>,
        clock: Clock,
        pin: &str,
        inputs: &[(&str, Value)],
    ) -> Result<Self, Error> {
        let pin = simulator.port(pin)?;
        let mut first = vec![(pin, Value::bit(false))];
        for (name, value) in inputs {
            first.push((simulator.port(name)?, *value));
        }
        let of = |way: Way| -> Vec<usize> {
            let ports = simulator.ports().iter().enumerate();
            let ports = ports.filter(|(_, port)| port.way == way);
            ports.map(|(number, _)| number).collect()
        };
        let mut given: Vec<usize> = first.iter().map(|(port, _)| *port).collect();
        given.sort_unstable();
        if given != of(Way::In) {
            return Err(Error::Asked("one first value for each input".to_owned()));
        }
        let outputs = of(Way::Out);
        if outputs.is_empty() {
            return Err(Error::Asked("a design without an output".to_owned()));
        }
        simulator.set(0, &first)?;
        Ok(Self {
            simulator,
            clock,
            pin,
            outputs,
            changes: Vec::new(),
            sampled: Vec::new(),
            between: Vec::new(),
            edges: 0,
        })
    }

    /// How many edges have been.
    #[must_use]
    pub const fn edges(&self) -> u64 {
        self.edges
    }

    /// The simulator, to look at.
    #[must_use]
    pub const fn simulator(&self) -> &Simulator<L> {
        &self.simulator
    }

    /// An input gets another value behind the last edge. The last word before the next edge counts.
    ///
    /// # Errors
    /// If there is no such input, or if it has another width.
    pub fn drive(&mut self, name: &str, value: Value) -> Result<(), Error> {
        let number = self.simulator.port(name)?;
        let port = &self.simulator.ports()[number];
        if port.way != Way::In || port.width != value.width() || number == self.pin {
            return Err(Error::Asked(format!("{value} for {name}")));
        }
        self.changes.retain(|(of, _)| *of != number);
        self.changes.push((number, value));
        Ok(())
    }

    /// The next edge: the outputs are sampled just before it, then the clock rises. All requests for it are sent together, for none of them
    /// depends on the answer to another one.
    ///
    /// # Errors
    /// If the design ends itself, or if the simulator fails.
    pub fn edge(&mut self) -> Result<(), Error> {
        let (last, at) = (
            self.clock.edge(self.edges)?,
            self.clock.edge(self.edges + 1)?,
        );
        let changes = std::mem::take(&mut self.changes);
        let [low, high] = [false, true].map(|level| [(self.pin, Value::bit(level))]);
        let mut requests = Vec::new();
        if !changes.is_empty() {
            requests.push(Request::Set(last + (at - last) / 4, &changes));
        }
        if self.edges > 0 {
            requests.push(Request::Set(last + (at - last) / 2, &low));
        }
        requests.push(Request::Run(at - 1));
        requests.push(Request::Get(&self.outputs));
        requests.push(Request::Set(at, &high));
        requests.push(Request::Run(at));
        let mut answers = self.simulator.ask_all(&requests)?;
        if let Some(time) = answers.ran.iter().find_map(|ran| ran.finished) {
            return Err(Error::Finished(time));
        }
        self.between = answers.ran.swap_remove(0).changes;
        self.sampled = answers.values;
        self.edges += 1;
        Ok(())
    }

    /// The outputs that changed between the last two edges, and not at the first of them. A design whose outputs are registers has none. If there
    /// was only one edge, these are the first values of all outputs.
    #[must_use]
    pub fn between(&self) -> &[Change] {
        &self.between
    }

    /// What an output was just before the last edge, with its unknown bits.
    ///
    /// # Errors
    /// If there is no such output, or if there was no edge.
    pub fn seen(&self, name: &str) -> Result<Value, Error> {
        let number = self.simulator.port(name)?;
        let at = self.outputs.iter().position(|output| *output == number);
        at.and_then(|at| self.sampled.get(at).copied())
            .ok_or_else(|| Error::Asked(format!("a sample of {name}")))
    }

    /// The number that an output was just before the last edge.
    ///
    /// # Errors
    /// If one of its bits had no level. Before the first edge no register has one.
    pub fn number(&self, name: &str) -> Result<u128, Error> {
        let value = self.seen(name)?;
        let number = value.number();
        number.ok_or_else(|| Error::Unknown(name.to_owned(), value, self.edges))
    }

    /// Says farewell to the simulator.
    ///
    /// # Errors
    /// If it does not end as it should.
    pub fn bye(self) -> Result<L, Error> {
        self.simulator.bye()
    }
}

/// The names of the signals of a bus with a request and a ready signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signals<'a> {
    /// 1 while an access is wanted.
    pub request: &'a str,
    /// 1 for a write.
    pub write: &'a str,
    /// The address.
    pub address: &'a str,
    /// The data of a write.
    pub data: &'a str,
    /// 1 when the access is done.
    pub ready: &'a str,
    /// The data of a read, valid with the ready signal.
    pub answer: &'a str,
}

/// An access that is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Done {
    /// The data of a read, and 0 for a write.
    pub data: u128,
    /// The edges from the one at which the design saw the request to the one before which it was ready.
    pub edges: u32,
}

/// A design with a bus.
#[derive(Debug)]
pub struct Bus<'a, L> {
    /// The design with its other signals.
    pub pins: Clocked<L>,
    signals: Signals<'a>,
    /// An access that takes more edges is an error.
    most: u32,
}

impl<'a, L: Link> Bus<'a, L> {
    /// A bus whose accesses may take `most` edges.
    #[must_use]
    pub const fn new(pins: Clocked<L>, signals: Signals<'a>, most: u32) -> Self {
        Self {
            pins,
            signals,
            most,
        }
    }

    fn drives(&mut self, name: &str, number: u128) -> Result<(), Error> {
        let port = self.pins.simulator.port(name)?;
        let width = self.pins.simulator.ports()[port].width;
        let value = Value::of(width, number);
        let value = value.ok_or_else(|| Error::Asked(format!("{number:#x} for {name}")))?;
        self.pins.drive(name, value)
    }

    /// Reads, or writes `data`. The request begins behind the last edge and ends behind the one at which the answer was seen,
    /// so that the next access can follow at once.
    ///
    /// # Errors
    /// If nothing is ready in time, or if what is sampled has no level.
    pub fn access(&mut self, address: u128, data: Option<u128>) -> Result<Done, Error> {
        self.access_watched(address, data, |_| Ok(()))
    }

    /// [`Bus::access`], with a look at the design's other outputs at each edge.
    ///
    /// # Errors
    /// Those of an access, and those of `each`.
    pub fn access_watched(
        &mut self,
        address: u128,
        data: Option<u128>,
        mut each: impl FnMut(&Clocked<L>) -> Result<(), Error>,
    ) -> Result<Done, Error> {
        let signals = self.signals;
        self.drives(signals.request, 1)?;
        self.drives(signals.write, data.is_some().into())?;
        self.drives(signals.address, address)?;
        if let Some(data) = data {
            self.drives(signals.data, data)?;
        }
        for edges in 1..=self.most {
            self.pins.edge()?;
            each(&self.pins)?;
            if self.pins.number(signals.ready)? != 0 {
                self.drives(signals.request, 0)?;
                let data = if data.is_some() {
                    0
                } else {
                    self.pins.number(signals.answer)?
                };
                return Ok(Done { data, edges });
            }
        }
        Err(Error::NoReady(self.most))
    }
}
