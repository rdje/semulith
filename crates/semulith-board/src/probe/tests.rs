//! Every probe passes on the board, and a fault planted in each part is given to its owner.
use super::netboard_lab_v0::PROBES;
use super::*;

type Raw = Result<Response, BoundaryError>;

/// A fault in one part, at the access of this number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// The processor makes another access.
    Processor,
    /// The board gives an answer no contract allows.
    Contract,
    /// The device gives another answer, on the board and alone.
    Device,
    /// The device is right, and the board changes its answer.
    Board,
}

fn made_outside_ram(request: Request) -> bool {
    let (Request::Fetch { addr }
    | Request::FetchParcel { addr }
    | Request::WalkAccess { addr }
    | Request::Load { addr, .. }
    | Request::AtomicLoad { addr, .. }
    | Request::Store { addr, .. }
    | Request::StorePermission { addr, .. }) = request;
    map::RAM0.offset(addr, 1).is_none()
}

/// An answer the contract allows, and another than `answer`.
fn another(request: Request, answer: Raw) -> Raw {
    match (request, answer) {
        (_, Ok(Response::Load(value))) => Ok(Response::Load(value ^ 1)),
        (Request::Store { .. }, Err(_)) => Ok(Response::StoreDone),
        (_, Err(_)) => Ok(Response::Load(0)),
        (_, Ok(_)) => Err(Failure::AccessFault.into()),
    }
}

/// A board that changes its answer to one access outside RAM.
struct Changed {
    board: Netboard,
    at: Option<usize>,
    how: fn(Request, Raw) -> Raw,
    made: usize,
}

impl Environment for Changed {
    fn request(&mut self, request: Request) -> Raw {
        let answer = self.board.request(request);
        if !made_outside_ram(request) {
            return answer;
        }
        self.made += 1;
        if self.at == Some(self.made - 1) {
            (self.how)(request, answer)
        } else {
            answer
        }
    }
}

impl Board for Changed {
    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        self.board.output(place)
    }
}

/// A device that changes its answer to one access.
struct Broken {
    device: Box<dyn Device>,
    at: Option<usize>,
    made: usize,
}

impl Device for Broken {
    fn answer(&mut self, offset: u64, data: Option<u64>) -> Result<Response, Failure> {
        let answer = self.device.answer(offset, data);
        self.made += 1;
        if self.at != Some(self.made - 1) {
            return answer;
        }
        match answer {
            Ok(Response::Load(value)) => Ok(Response::Load(value ^ 1)),
            _ => Err(Failure::AccessFault),
        }
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        self.device.output()
    }
}

/// The processor's memory, with one access of the processor changed on its way out.
struct Misled<'a, 'b> {
    memory: &'a mut Witness<'b>,
    at: usize,
}

impl Environment for Misled<'_, '_> {
    fn request(&mut self, request: Request) -> Raw {
        let changed = match request {
            _ if !made_outside_ram(request) || self.memory.made != self.at => request,
            Request::Store { width, addr, data } => Request::Store {
                width,
                addr,
                data: data ^ 1,
            },
            Request::Load { width, addr } => Request::Load {
                width,
                addr: addr ^ 8,
            },
            Request::AtomicLoad { width, addr } => Request::Load { width, addr },
            other => other,
        };
        self.memory.request(changed)
    }
}

fn frames(probe: &Probe) -> Vec<Vec<u8>> {
    probe.arrives.iter().map(|frame| frame.to_vec()).collect()
}

fn board(probe: &Probe) -> Netboard {
    let mut board = Netboard::new(probe.serial_input, &frames(probe));
    board.load_image(map::RAM0.base, probe.image).unwrap();
    board
}

fn device(probe: &Probe, place: Place) -> Option<Box<dyn Device>> {
    match place {
        Place::Uart0 => Some(Box::new(Uart::new(probe.serial_input))),
        Place::Eth0 => Some(Box::new(Lan9118::new(&frames(probe)))),
        Place::Nowhere => None,
    }
}

/// `probe` with `fault` at access `at`.
fn planted(probe: &Probe, fault: Fault, at: usize) -> Result<(), Finding> {
    let mut changed = Changed {
        board: board(probe),
        at: (fault != Fault::Processor).then_some(at),
        how: match fault {
            Fault::Contract => |request, _| match request {
                Request::Store { .. } => Ok(Response::Load(0)),
                Request::Load {
                    width: AccessWidth::D,
                    ..
                } => Ok(Response::StoreDone),
                _ => Ok(Response::Load(1 << 32)),
            },
            _ => another,
        },
        made: 0,
    };
    let place = probe.accesses[at].place;
    let reached = |access: &&Access| access.place == place && access.answer.is_ok();
    let nth = probe.accesses[..at].iter().filter(reached).count();
    let alone = |asked: Place| -> Option<Box<dyn Device>> {
        Some(Box::new(Broken {
            device: device(probe, asked)?,
            at: (fault == Fault::Device && asked == place).then_some(nth),
            made: 0,
        }))
    };
    let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
        let at = if fault == Fault::Processor {
            at
        } else {
            usize::MAX
        };
        exec_rv64gc::step(hart, &mut Misled { memory, at })
    };
    judge(
        probe,
        Parts {
            step: &mut step,
            board: &mut changed,
            device: &alone,
        },
    )
}

/// `probe` with other parts than the board's own.
fn on(probe: &Probe, step: &mut Step<'_>, board: &mut dyn Board) -> Result<(), Finding> {
    judge(
        probe,
        Parts {
            step: &mut |hart, memory| step(hart, memory),
            board,
            device: &|place| device(probe, place),
        },
    )
}

#[test]
fn every_probe_passes_on_the_board() {
    let names: Vec<&str> = PROBES.iter().map(|probe| probe.name).collect();
    assert_eq!(names, ["loopback", "network", "refusals", "serial"]);
    for probe in PROBES {
        assert_eq!(run(probe), Ok(()), "{}", probe.name);
    }
}

/// One fault in each part, at every access of every probe: the class and the owner are the
/// part's, and the judge stops at that access.
#[test]
fn a_fault_at_any_access_is_given_to_its_owner() {
    let mut planted_faults = 0;
    for probe in PROBES {
        for (at, access) in probe.accesses.iter().enumerate() {
            for fault in [
                Fault::Processor,
                Fault::Contract,
                Fault::Device,
                Fault::Board,
            ] {
                // What the board must refuse never reaches a device.
                if fault == Fault::Device && access.answer.is_err() {
                    continue;
                }
                let expected = match (fault, access.place) {
                    (Fault::Processor, _) => (Class::Cpu, "rv64gc-lab-v0"),
                    (Fault::Contract, _) => (Class::Contract, "rv64gc-lab-env-v7"),
                    (Fault::Device, Place::Uart0) => (Class::Device, "sifive-uart-lab-v0"),
                    (Fault::Device, _) => (Class::Device, "lan9118-lab-v0"),
                    (Fault::Board, _) => (Class::Composition, "netboard-lab-v0"),
                };
                let found = planted(probe, fault, at);
                let seen = found
                    .as_ref()
                    .map_err(|found| (found.class, found.owner, found.after));
                let expected = (expected.0, expected.1, at);
                assert_eq!(seen, Err(expected), "{} {fault:?} {at}", probe.name);
                planted_faults += 1;
            }
        }
    }
    assert!(planted_faults > 300, "{planted_faults}");
}

fn probe(name: &str) -> &'static Probe {
    PROBES.iter().find(|probe| probe.name == name).unwrap()
}

/// `Ok` for no finding, or the class and what the finding says.
fn said(result: Result<(), Finding>) -> Result<(), (Class, String)> {
    result.map_err(|found| (found.class, found.to_string()))
}

#[test]
fn a_processor_that_errs_without_an_access_is_still_found() {
    let serial = probe("serial");
    // A register changed by the last step, one that never moves on, and a program that ends
    // before its last access.
    let mut late = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
        let step = exec_rv64gc::step(hart, memory);
        if hart.pc() == serial.end {
            hart.write_x(10, 5);
        }
        step
    };
    let (class, what) = said(on(serial, &mut late, &mut board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("x10 is 0x5, not 0x0"), "{what}");

    let mut stuck = |_: &mut ArchitecturalState, _: &mut Witness<'_>| StepRv64gc::Executed;
    let (class, what) = said(on(serial, &mut stuck, &mut board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("not at its end after 120 steps"), "{what}");

    let mut short = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
        let step = exec_rv64gc::step(hart, memory);
        if memory.made == 3 {
            hart.set_pc(serial.end);
        }
        step
    };
    let (class, what) = said(on(serial, &mut short, &mut board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("ended without Store"), "{what}");
}

/// A processor whose loads from RAM start one byte late.
struct Late<'a, 'b>(&'a mut Witness<'b>);

impl Environment for Late<'_, '_> {
    fn request(&mut self, request: Request) -> Raw {
        self.0.request(match request {
            Request::Load { width, addr } if !made_outside_ram(request) => Request::Load {
                width,
                addr: addr + 1,
            },
            other => other,
        })
    }
}

#[test]
fn a_misaligned_request_is_the_processor_s() {
    let probe = probe("refusals");
    let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
        exec_rv64gc::step(hart, &mut Late(memory))
    };
    let (class, what) = said(on(probe, &mut step, &mut board(probe))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("which is misaligned"), "{what}");
}

#[test]
fn an_access_past_the_list_is_the_processor_s() {
    let serial = probe("serial");
    let shorter = Probe {
        accesses: &serial.accesses[..serial.accesses.len() - 1],
        ..*serial
    };
    let mut step =
        |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| exec_rv64gc::step(hart, memory);
    let (class, what) = said(on(&shorter, &mut step, &mut board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("past the end of the probe's list"), "{what}");
}

/// The faults a board can have that no single answer shows.
struct Miswired {
    board: Netboard,
    wrong: fn(&mut Netboard, Request) -> Raw,
    output: fn(Vec<Vec<u8>>) -> Vec<Vec<u8>>,
}

impl Environment for Miswired {
    fn request(&mut self, request: Request) -> Raw {
        (self.wrong)(&mut self.board, request)
    }
}

impl Board for Miswired {
    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        (self.output)(self.board.output(place))
    }
}

/// `request` with the two device regions exchanged.
fn exchanged(request: Request) -> Request {
    let other = |addr: u64| {
        if made_outside_ram(request) && (0x1001_0000..0x1003_0000).contains(&addr) {
            addr ^ 0x3_0000
        } else {
            addr
        }
    };
    match request {
        Request::Load { width, addr } => Request::Load {
            width,
            addr: other(addr),
        },
        Request::Store { width, addr, data } => Request::Store {
            width,
            addr: other(addr),
            data,
        },
        request => request,
    }
}

#[test]
fn a_board_that_joins_its_parts_wrongly_is_found() {
    type Wiring = fn(&mut Netboard, Request) -> Raw;
    let right: Wiring = |board, request| board.request(request);
    let lost: Wiring = |board, request| match request {
        // The store that turns the transmitter on is answered and never arrives.
        Request::Store {
            addr: 0x1001_0008, ..
        } => Ok(Response::StoreDone),
        request => board.request(request),
    };
    let swapped: Wiring = |board, request| board.request(exchanged(request));
    let leaky: Wiring = |board, request| match (request, board.request(request)?) {
        (Request::Load { width, .. }, Response::Load(value))
            if !made_outside_ram(request) && width == AccessWidth::W =>
        {
            Ok(Response::Load(value ^ 0x100))
        }
        (_, answer) => Ok(answer),
    };
    let same = |sent| sent;
    let silent = |sent: Vec<Vec<u8>>| sent.into_iter().map(|_| Vec::new()).collect();
    let cases = [
        ("serial", "a store is lost", lost, same as fn(_) -> _),
        ("serial", "the regions are exchanged", swapped, same),
        ("network", "the regions are exchanged", swapped, same),
        ("network", "RAM changes a bit", leaky, same),
        ("serial", "the console is cut off", right, silent),
        ("network", "the network is cut off", right, silent),
    ];
    for (name, what, wrong, output) in cases {
        let probe = probe(name);
        let mut board = Miswired {
            board: board(probe),
            wrong,
            output,
        };
        let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
            exec_rv64gc::step(hart, memory)
        };
        let found = on(probe, &mut step, &mut board).unwrap_err();
        assert_eq!(
            (found.class, found.owner),
            (Class::Composition, "netboard-lab-v0"),
            "{name}, {what}: {found}"
        );
    }
}

/// A device that answers rightly and sends something else.
struct Garbled(Box<dyn Device>);

impl Device for Garbled {
    fn answer(&mut self, offset: u64, data: Option<u64>) -> Result<Response, Failure> {
        self.0.answer(offset, data)
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        garbled(self.0.output())
    }
}

fn garbled(mut sent: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    if let Some(byte) = sent.first_mut().and_then(|frame| frame.last_mut()) {
        *byte ^= 1;
    }
    sent
}

#[test]
fn a_device_that_sends_something_else_is_found() {
    for (name, unit) in [
        ("serial", "sifive-uart-lab-v0"),
        ("network", "lan9118-lab-v0"),
    ] {
        let probe = probe(name);
        let mut board = Miswired {
            board: board(probe),
            wrong: |board, request| board.request(request),
            output: garbled,
        };
        let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
            exec_rv64gc::step(hart, memory)
        };
        let alone =
            |place| -> Option<Box<dyn Device>> { Some(Box::new(Garbled(device(probe, place)?))) };
        let parts = Parts {
            step: &mut step,
            board: &mut board,
            device: &alone,
        };
        let found = judge(probe, parts).unwrap_err();
        assert_eq!((found.class, found.owner), (Class::Device, unit), "{found}");
    }
}
