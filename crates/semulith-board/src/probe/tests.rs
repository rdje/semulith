//! Every probe passes on the board, and a fault planted in each part is given to its owner.
use super::computer_lab_v0::SUBJECT as COMPUTER;
use super::netboard_lab_v0::SUBJECT as NETBOARD;
use super::virtboard_lab_v0::SUBJECT as VIRTBOARD;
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

fn made_outside(ram: Region, request: Request) -> bool {
    let (Request::Fetch { addr }
    | Request::FetchParcel { addr }
    | Request::WalkAccess { addr }
    | Request::Load { addr, .. }
    | Request::AtomicLoad { addr, .. }
    | Request::LoadReserved { addr, .. }
    | Request::Store { addr, .. }
    | Request::StorePermission { addr, .. }) = request;
    ram.offset(addr, 1).is_none()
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
    ram: Region,
    board: Box<dyn Board>,
    at: Option<usize>,
    how: fn(Request, Raw) -> Raw,
    made: usize,
}

impl Environment for Changed {
    fn request(&mut self, request: Request) -> Raw {
        let answer = self.board.request(request);
        if !made_outside(self.ram, request) {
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
    fn inputs(&self) -> Inputs {
        self.board.inputs()
    }

    fn tick(&mut self, hart: &mut ArchitecturalState) {
        self.board.tick(hart);
    }

    fn ram(&self, addr: u64, out: &mut [u8]) -> bool {
        self.board.ram(addr, out)
    }

    fn asked(&self) -> Option<Ask> {
        self.board.asked()
    }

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
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        let answer = self.device.answer(offset, width, data);
        self.made += 1;
        if self.at != Some(self.made - 1) {
            return answer;
        }
        match answer {
            Ok(Response::Load(value)) => Ok(Response::Load(value ^ 1)),
            _ => Err(Failure::AccessFault),
        }
    }

    fn tick(&mut self, ram: &Kept) -> Vec<(u64, Vec<u8>)> {
        self.device.tick(ram)
    }

    fn drives(&self) -> &'static [Line] {
        self.device.drives()
    }

    fn line(&self) -> Option<bool> {
        self.device.line()
    }

    fn hear(&mut self, place: Place, high: bool) {
        self.device.hear(place, high);
    }

    fn inputs(&self) -> Option<Inputs> {
        self.device.inputs()
    }

    fn asked(&self) -> Option<Ask> {
        self.device.asked()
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
            _ if self.memory.made != self.at => request,
            _ if !made_outside(self.memory.subject.ram, request) => request,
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

/// `probe` with `fault` at access `at`.
fn planted(subject: &Subject, probe: &Probe, fault: Fault, at: usize) -> Result<(), Finding> {
    let mut changed = Changed {
        ram: subject.ram,
        board: (subject.new)(probe),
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
            device: (subject.device)(probe, asked)?,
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
        subject,
        probe,
        Parts {
            step: &mut step,
            board: &mut changed,
            device: &alone,
        },
    )
}

/// `probe` with other parts than the board's own.
fn on(
    subject: &Subject,
    probe: &Probe,
    step: &mut Step<'_>,
    board: &mut dyn Board,
) -> Result<(), Finding> {
    judge(
        subject,
        probe,
        Parts {
            step: &mut |hart, memory| step(hart, memory),
            board,
            device: &|place| (subject.device)(probe, place),
        },
    )
}

#[test]
fn every_probe_passes_on_the_board() {
    let names =
        |subject: &Subject| -> Vec<&str> { subject.all().map(|probe| probe.name).collect() };
    assert_eq!(
        names(&NETBOARD),
        ["loopback", "network", "refusals", "serial"]
    );
    assert_eq!(
        names(&VIRTBOARD),
        ["loopback", "power-off", "refusals", "serial", "timer"]
    );
    // Its own, then those of the second board, which it is one more of. No name stands twice.
    assert_eq!(
        names(&COMPUTER),
        [
            "bounds",
            "disk",
            "interrupts",
            "network",
            "loopback",
            "power-off",
            "refusals",
            "serial",
            "timer"
        ]
    );
    for subject in SUBJECTS {
        for probe in subject.all() {
            let found = run(subject, probe);
            assert_eq!(found, Ok(()), "{} {}", subject.board, probe.name);
        }
    }
}

/// One fault in each part, at every access of every probe: the class and the owner are the
/// part's, and the judge stops at that access.
#[test]
fn a_fault_at_any_access_is_given_to_its_owner() {
    let mut planted_faults = Vec::new();
    for subject in SUBJECTS {
        let mut count = 0;
        for probe in subject.all() {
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
                        (Fault::Device, place) => (Class::Device, unit(subject, place)),
                        (Fault::Board, _) => (Class::Composition, subject.board),
                    };
                    let found = planted(subject, probe, fault, at);
                    let seen = found
                        .as_ref()
                        .map_err(|found| (found.class, found.owner, found.after));
                    let expected = (expected.0, expected.1, at);
                    let name = probe.name;
                    assert_eq!(
                        seen,
                        Err(expected),
                        "{} {name} {fault:?} {at}",
                        subject.board
                    );
                    count += 1;
                }
            }
        }
        planted_faults.push(count);
    }
    // Three at each access, and one more where a device answers: 75 accesses and 63 answers on the second,
    // and on the third 146 accesses and 131 answers more.
    assert_eq!(planted_faults, [632, 288, 288 + 569]);
}

/// The unit at each place, written here and not read from the table the judge uses.
fn unit(subject: &Subject, place: Place) -> &'static str {
    match (subject.board, place) {
        ("netboard-lab-v0", Place::Uart0) => "sifive-uart-lab-v0",
        ("netboard-lab-v0", Place::Eth0) => "lan9118-lab-v0",
        ("virtboard-lab-v0" | "computer-lab-v0", Place::Uart0) => "tl16c550c-lab-v0",
        ("virtboard-lab-v0" | "computer-lab-v0", Place::Clint0) => "sifive-clint-lab-v0",
        ("virtboard-lab-v0" | "computer-lab-v0", Place::Test0) => "sifive-test-lab-v0",
        ("computer-lab-v0", Place::Plic0) => "riscv-plic-lab-v0",
        ("computer-lab-v0", Place::Disk0) => "virtio-blk-lab-v0",
        ("computer-lab-v0", Place::Net0) => "virtio-net-lab-v0",
        (board, place) => panic!("{board} has nothing at {place:?}"),
    }
}

/// A probe of the first board.
fn probe(name: &str) -> &'static Probe {
    named(&NETBOARD, name)
}

fn named(subject: &Subject, name: &str) -> &'static Probe {
    let mut probes = subject.probes.iter();
    probes.find(|probe| probe.name == name).unwrap()
}

fn board(probe: &Probe) -> Box<dyn Board> {
    (NETBOARD.new)(probe)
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
    let (class, what) = said(on(&NETBOARD, serial, &mut late, &mut *board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("x10 is 0x5, not 0x0"), "{what}");

    let mut stuck = |_: &mut ArchitecturalState, _: &mut Witness<'_>| StepRv64gc::Executed;
    let (class, what) = said(on(&NETBOARD, serial, &mut stuck, &mut *board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("not at its end after 120 steps"), "{what}");

    let mut short = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
        let step = exec_rv64gc::step(hart, memory);
        if memory.made == 3 {
            hart.set_pc(serial.end);
        }
        step
    };
    let (class, what) = said(on(&NETBOARD, serial, &mut short, &mut *board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("ended without Store"), "{what}");
}

/// A processor whose loads from RAM start one byte late.
struct Late<'a, 'b>(&'a mut Witness<'b>);

impl Environment for Late<'_, '_> {
    fn request(&mut self, request: Request) -> Raw {
        self.0.request(match request {
            Request::Load { width, addr } if !made_outside(self.0.subject.ram, request) => {
                Request::Load {
                    width,
                    addr: addr + 1,
                }
            }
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
    let (class, what) = said(on(&NETBOARD, probe, &mut step, &mut *board(probe))).unwrap_err();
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
    let (class, what) = said(on(&NETBOARD, &shorter, &mut step, &mut *board(serial))).unwrap_err();
    assert_eq!(class, Class::Cpu);
    assert!(what.contains("past the end of the probe's list"), "{what}");
}

/// The faults a board can have that no single answer shows.
struct Miswired {
    board: Box<dyn Board>,
    wrong: fn(&mut dyn Board, Request) -> Raw,
    output: fn(Vec<Vec<u8>>) -> Vec<Vec<u8>>,
}

impl Environment for Miswired {
    fn request(&mut self, request: Request) -> Raw {
        (self.wrong)(&mut *self.board, request)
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
        if made_outside(NETBOARD.ram, request) && (0x1001_0000..0x1003_0000).contains(&addr) {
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
    type Wiring = fn(&mut dyn Board, Request) -> Raw;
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
            if !made_outside(NETBOARD.ram, request) && width == AccessWidth::W =>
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
        let found = on(&NETBOARD, probe, &mut step, &mut board).unwrap_err();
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
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        self.0.answer(offset, width, data)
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
        let alone = |place| -> Option<Box<dyn Device>> {
            Some(Box::new(Garbled((NETBOARD.device)(probe, place)?)))
        };
        let parts = Parts {
            step: &mut step,
            board: &mut board,
            device: &alone,
        };
        let found = judge(&NETBOARD, probe, parts).unwrap_err();
        assert_eq!((found.class, found.owner), (Class::Device, unit), "{found}");
    }
}

/// What a board does between two steps, with a fault in it.
#[derive(Clone, Copy)]
struct Between {
    inputs: fn(Inputs, u64) -> Inputs,
    asked: fn(Option<Ask>) -> Option<Ask>,
    /// How many ticks pass at a step.
    ticks: fn(u64) -> u64,
}

const RIGHT: Between = Between {
    inputs: |inputs, _| inputs,
    asked: |asked| asked,
    ticks: |_| 1,
};

/// The second board, or one of its devices alone, with a fault between two steps.
struct Mistimed<T: ?Sized> {
    fault: Between,
    steps: u64,
    part: Box<T>,
}

fn mistimed<T: ?Sized>(fault: Between, part: Box<T>) -> Mistimed<T> {
    Mistimed {
        fault,
        steps: 0,
        part,
    }
}

impl Environment for Mistimed<dyn Board> {
    fn request(&mut self, request: Request) -> Raw {
        self.part.request(request)
    }
}

impl Board for Mistimed<dyn Board> {
    fn inputs(&self) -> Inputs {
        (self.fault.inputs)(self.part.inputs(), self.steps)
    }

    fn tick(&mut self, hart: &mut ArchitecturalState) {
        for _ in 0..(self.fault.ticks)(self.steps) {
            self.part.tick(hart);
        }
        self.steps += 1;
    }

    fn asked(&self) -> Option<Ask> {
        (self.fault.asked)(self.part.asked())
    }

    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        self.part.output(place)
    }
}

impl Device for Mistimed<dyn Device> {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        self.part.answer(offset, width, data)
    }

    fn tick(&mut self, ram: &Kept) -> Vec<(u64, Vec<u8>)> {
        let mut written = Vec::new();
        for _ in 0..(self.fault.ticks)(self.steps) {
            written.extend(self.part.tick(ram));
        }
        self.steps += 1;
        written
    }

    fn inputs(&self) -> Option<Inputs> {
        let inputs = self.part.inputs()?;
        Some((self.fault.inputs)(inputs, self.steps))
    }

    fn drives(&self) -> &'static [Line] {
        self.part.drives()
    }

    fn line(&self) -> Option<bool> {
        self.part.line()
    }

    fn hear(&mut self, place: Place, high: bool) {
        self.part.hear(place, high);
    }

    fn asked(&self) -> Option<Ask> {
        (self.fault.asked)(self.part.asked())
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        self.part.output()
    }
}

/// A processor that loses one step sees every later answer of a clock too late, and all of them are
/// its own fault.
#[test]
fn a_processor_that_loses_a_step_is_found() {
    let mut found = 0;
    for probe in VIRTBOARD.probes {
        let last = probe.accesses.last().unwrap().step.unwrap();
        for lost in (0..=last).step_by(if last > 200 { 41 } else { 1 }) {
            let mut steps = 0;
            let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
                steps += 1;
                if steps == lost + 1 {
                    return StepRv64gc::Executed;
                }
                exec_rv64gc::step(hart, memory)
            };
            let mut board = (VIRTBOARD.new)(probe);
            let finding = on(&VIRTBOARD, probe, &mut step, &mut *board).err();
            let name = probe.name;
            // A program that waits for the timer loses nothing by it.
            let waits = name == "timer" && (26..100).contains(&lost);
            let class = finding.as_ref().map(|finding| finding.class);
            assert_eq!(
                class,
                (!waits).then_some(Class::Cpu),
                "{name} {lost}: {finding:?}"
            );
            found += usize::from(!waits);
        }
    }
    assert!(found > 200, "{found}");
}

/// A fault in time, in a level or in the request to end belongs to the board when the device alone
/// is right, and to the device when it has the fault too.
#[test]
fn a_fault_between_two_steps_is_given_to_its_owner() {
    let timer = "sifive-clint-lab-v0";
    let late: Between = Between {
        // The level comes one step late: mtime has passed mtimecmp by then.
        inputs: |inputs, steps| Inputs {
            machine_timer: inputs.machine_timer && steps != 100,
            ..inputs
        },
        ..RIGHT
    };
    let swapped = Between {
        inputs: |inputs, _| Inputs {
            machine_timer: inputs.machine_software,
            machine_software: inputs.machine_timer,
            ..inputs
        },
        ..RIGHT
    };
    let stuck = Between {
        inputs: |inputs, _| Inputs {
            machine_software: false,
            ..inputs
        },
        ..RIGHT
    };
    let external = Between {
        inputs: |inputs, _| Inputs {
            machine_external: true,
            ..inputs
        },
        ..RIGHT
    };
    let slow = Between {
        ticks: |steps| u64::from(steps != 50),
        ..RIGHT
    };
    let fast = Between {
        ticks: |steps| 1 + u64::from(steps == 50),
        ..RIGHT
    };
    let lost = Between {
        asked: |_| None,
        ..RIGHT
    };
    let failed = Between {
        asked: |asked| asked.map(|_| Ask::Fail(0)),
        ..RIGHT
    };
    let early = Between {
        asked: |asked| asked.or(Some(Ask::Reset)),
        ..RIGHT
    };
    // The fault, the probe that meets it, the device that can have it, and after how many accesses.
    let cases = [
        ("the timer level is late", late, "timer", Some(timer), 6),
        ("the levels are exchanged", swapped, "timer", Some(timer), 0),
        ("msip reaches nobody", stuck, "timer", Some(timer), 9),
        ("a level nobody drives", external, "timer", Some(timer), 0),
        ("the clock misses a tick", slow, "timer", Some(timer), 6),
        ("the clock ticks twice", fast, "timer", Some(timer), 6),
        (
            "a request is lost",
            lost,
            "power-off",
            Some("sifive-test-lab-v0"),
            4,
        ),
        (
            "a pass is a failure",
            failed,
            "power-off",
            Some("sifive-test-lab-v0"),
            4,
        ),
        ("a request nobody made", early, "power-off", None, 0),
    ];
    for (what, fault, name, device_unit, after) in cases {
        let probe = named(&VIRTBOARD, name);
        for in_device in [false, true] {
            let Some(owner) = (if in_device {
                device_unit
            } else {
                Some(VIRTBOARD.board)
            }) else {
                continue;
            };
            let mut board = mistimed(fault, (VIRTBOARD.new)(probe));
            let alone = |place| -> Option<Box<dyn Device>> {
                let device = (VIRTBOARD.device)(probe, place)?;
                let faulty = in_device && place != Place::Uart0;
                Some(Box::new(mistimed(
                    if faulty { fault } else { RIGHT },
                    device,
                )))
            };
            let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
                exec_rv64gc::step(hart, memory)
            };
            let parts = Parts {
                step: &mut step,
                board: &mut board,
                device: &alone,
            };
            let found = judge(&VIRTBOARD, probe, parts).unwrap_err();
            let class = if in_device {
                Class::Device
            } else {
                Class::Composition
            };
            assert_eq!(
                (found.class, found.owner, found.after),
                (class, owner, after),
                "{what}: {found}"
            );
        }
    }
}

/// The time the board hands over is the timer block's, at every step and not only where a level
/// follows from it.
#[test]
fn a_time_of_its_own_is_the_board_s_fault() {
    let fault = Between {
        inputs: |inputs, steps| Inputs {
            time: inputs.time.map(|time| time + u64::from(steps == 60)),
            ..inputs
        },
        ..RIGHT
    };
    let probe = named(&VIRTBOARD, "serial");
    let mut board = mistimed(fault, (VIRTBOARD.new)(probe));
    let mut step =
        |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| exec_rv64gc::step(hart, memory);
    let found = on(&VIRTBOARD, probe, &mut step, &mut board).unwrap_err();
    let seen = (found.class, found.owner);
    assert_eq!(seen, (Class::Composition, "virtboard-lab-v0"), "{found}");
    assert!(
        found.what.starts_with("after 60 steps the processor gets"),
        "{found}"
    );
}

/// The serial line belongs to the board: with a line that is slower than the format says, the part
/// alone is right.
#[test]
fn a_slow_line_is_the_board_s_fault() {
    struct Slow(Box<dyn Board>, u64);
    impl Environment for Slow {
        fn request(&mut self, request: Request) -> Raw {
            // Characters are late, so the line status shows them later than it must.
            match (request, self.0.request(request)?) {
                (
                    Request::Load {
                        addr: 0x1000_0005, ..
                    },
                    Response::Load(0x61),
                ) if self.1 < 1500 => Ok(Response::Load(0x01)),
                (_, answer) => Ok(answer),
            }
        }
    }
    impl Board for Slow {
        fn inputs(&self) -> Inputs {
            self.0.inputs()
        }
        fn tick(&mut self, hart: &mut ArchitecturalState) {
            self.0.tick(hart);
            self.1 += 1;
        }
        fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
            self.0.output(place)
        }
    }
    let probe = named(&VIRTBOARD, "serial");
    let mut board = Slow((VIRTBOARD.new)(probe), 0);
    let mut step =
        |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| exec_rv64gc::step(hart, memory);
    let found = on(&VIRTBOARD, probe, &mut step, &mut board).unwrap_err();
    let seen = (found.class, found.owner, found.after);
    assert_eq!(
        seen,
        (Class::Composition, "virtboard-lab-v0", 16),
        "{found}"
    );
}

/// What can go wrong with a device that writes RAM, with a line, with what stays on the disk, or with a packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slip {
    /// One byte that the disk writes is another.
    Byte,
    /// What the disk writes is there a step too late.
    Late,
    /// The hart does not hear what the disk wrote.
    Untold,
    /// The hart hears of a write that nobody made.
    Rumour,
    /// The line of the device at this place stays low.
    Silent(Place),
    /// The controller's two notifications are exchanged.
    Exchanged,
    /// The disk keeps what no flush made stable.
    Kept,
    /// The disk forgets what a flush made stable.
    Lost,
    /// One byte of the packet that leaves is another.
    Garbled,
    /// It leaves a step too late.
    Delayed,
    /// It does not leave.
    Dropped,
}

/// The third board, or one of its devices alone, with a slip in it.
struct Slipped<T: ?Sized> {
    slip: Slip,
    place: Place,
    late: Vec<(u64, Vec<u8>)>,
    part: Box<T>,
}

fn slipped<T: ?Sized>(slip: Slip, place: Place, part: Box<T>) -> Slipped<T> {
    Slipped {
        slip,
        place,
        late: Vec::new(),
        part,
    }
}

impl<T: ?Sized> Slipped<T> {
    fn lines(&self, inputs: Inputs) -> Inputs {
        match self.slip {
            Slip::Exchanged => Inputs {
                machine_external: inputs.supervisor_external,
                supervisor_external: inputs.machine_external,
                ..inputs
            },
            _ => inputs,
        }
    }

    fn left(&self, mut left: Vec<Vec<u8>>, place: Place) -> Vec<Vec<u8>> {
        let sector = match self.slip {
            Slip::Kept => 3,
            Slip::Lost => 2,
            Slip::Garbled if place == Place::Net0 => {
                *left[0].last_mut().unwrap() ^= 1;
                return left;
            }
            Slip::Delayed if place == Place::Net0 => {
                left[0][0] += 1; // the lowest byte of the moment
                return left;
            }
            Slip::Dropped if place == Place::Net0 => return Vec::new(),
            _ => return left,
        };
        if place == Place::Disk0 {
            left[0][sector * SECTOR] ^= 1;
        }
        left
    }
}

impl Environment for Slipped<dyn Board> {
    fn request(&mut self, request: Request) -> Raw {
        self.part.request(request)
    }
}

/// The status byte of the disk probe's requests.
const STATUS: u64 = 0x8000_10D0;

impl Board for Slipped<dyn Board> {
    fn inputs(&self) -> Inputs {
        let inputs = self.lines(self.part.inputs());
        match self.slip {
            Slip::Silent(_) => Inputs {
                machine_external: false,
                ..inputs
            },
            _ => inputs,
        }
    }

    fn tick(&mut self, hart: &mut ArchitecturalState) {
        let before = (hart.clone(), byte(&*self.part, STATUS));
        self.part.tick(hart);
        let status = byte(&*self.part, STATUS);
        match self.slip {
            Slip::Untold => *hart = before.0,
            Slip::Rumour => hart.memory_written(0x8000_1080, 4),
            Slip::Byte | Slip::Late if status != before.1 => {
                let late = self.slip == Slip::Late;
                let data = u64::from(if late { before.1 } else { status ^ 1 });
                let store = Request::Store {
                    width: AccessWidth::B,
                    addr: STATUS,
                    data,
                };
                assert_eq!(self.part.request(store), Ok(Response::StoreDone));
            }
            _ => {}
        }
    }

    fn asked(&self) -> Option<Ask> {
        self.part.asked()
    }

    fn ram(&self, addr: u64, out: &mut [u8]) -> bool {
        self.part.ram(addr, out)
    }

    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        let left = self.part.output(place);
        self.left(left, place)
    }
}

fn byte(board: &dyn Board, addr: u64) -> u8 {
    let mut held = [0];
    assert!(board.ram(addr, &mut held));
    held[0]
}

impl Device for Slipped<dyn Device> {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        self.part.answer(offset, width, data)
    }

    fn tick(&mut self, ram: &Kept) -> Vec<(u64, Vec<u8>)> {
        let mut written = self.part.tick(ram);
        match self.slip {
            Slip::Late => std::mem::replace(&mut self.late, written),
            Slip::Byte => {
                for (addr, bytes) in &mut written {
                    bytes[0] ^= u8::from(*addr == STATUS);
                }
                written
            }
            _ => written,
        }
    }

    fn inputs(&self) -> Option<Inputs> {
        Some(self.lines(self.part.inputs()?))
    }

    fn drives(&self) -> &'static [Line] {
        self.part.drives()
    }

    fn line(&self) -> Option<bool> {
        let high = self.part.line()?;
        Some(high && self.slip != Slip::Silent(self.place))
    }

    fn hear(&mut self, place: Place, high: bool) {
        self.part.hear(place, high);
    }

    fn asked(&self) -> Option<Ask> {
        self.part.asked()
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        let left = self.part.output();
        self.left(left, self.place)
    }
}

/// What the disk writes, whom it calls and what it keeps: a fault there is the board's when the device
/// alone is right, and the device's when it has the fault too.
#[test]
fn a_fault_of_a_device_that_acts_by_itself_is_given_to_its_owner() {
    let (disk, plic, uart) = ("virtio-blk-lab-v0", "riscv-plic-lab-v0", "tl16c550c-lab-v0");
    let net = "virtio-net-lab-v0";
    // The slip, the probe that meets it, the device that can have it, after how many accesses, and what
    // the finding says when it is the board's.
    let cases = [
        (
            Slip::Byte,
            "disk",
            Some(disk),
            26,
            "RAM holds [1] at 0x800010d0, not 0x0",
        ),
        (
            Slip::Late,
            "disk",
            Some(disk),
            26,
            "RAM holds [ff] at 0x800010d0, not 0x0",
        ),
        (
            Slip::Untold,
            "disk",
            None,
            26,
            "the processor has not heard",
        ),
        (Slip::Rumour, "disk", None, 25, "or something else"),
        (
            Slip::Silent(Place::Disk0),
            "disk",
            Some(disk),
            26,
            "the processor gets",
        ),
        (
            Slip::Silent(Place::Uart0),
            "interrupts",
            Some(uart),
            3,
            "the processor gets",
        ),
        (
            Slip::Exchanged,
            "disk",
            Some(plic),
            26,
            "the processor gets",
        ),
        (
            Slip::Exchanged,
            "interrupts",
            Some(plic),
            3,
            "the processor gets",
        ),
        (
            Slip::Kept,
            "disk",
            Some(disk),
            45,
            "from byte 0 of sector 3 on, not [6f, 6c, 64, 0,",
        ),
        (
            Slip::Lost,
            "disk",
            Some(disk),
            45,
            "from byte 0 of sector 2 on, not [73, 65, 6d,",
        ),
        (
            Slip::Silent(Place::Net0),
            "network",
            Some(net),
            41,
            "the processor gets",
        ),
        (
            Slip::Garbled,
            "network",
            Some(net),
            54,
            "88, b5, 68, 68] after 1192 steps, not ",
        ),
        (
            Slip::Delayed,
            "network",
            Some(net),
            54,
            "after 1193 steps, not ",
        ),
        (
            Slip::Dropped,
            "network",
            Some(net),
            54,
            "packet 1 that left is none, not [ff, ff,",
        ),
    ];
    for (slip, name, device_unit, after, words) in cases {
        let probe = named(&COMPUTER, name);
        for owner in [Some(COMPUTER.board), device_unit].into_iter().flatten() {
            let in_device = owner != COMPUTER.board;
            let mut board = slipped(slip, Place::Nowhere, (COMPUTER.new)(probe));
            let alone = |place| -> Option<Box<dyn Device>> {
                let device = (COMPUTER.device)(probe, place)?;
                if !in_device {
                    return Some(device);
                }
                Some(Box::new(slipped(slip, place, device)))
            };
            let mut step = |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| {
                exec_rv64gc::step(hart, memory)
            };
            let parts = Parts {
                step: &mut step,
                board: &mut board,
                device: &alone,
            };
            let found = judge(&COMPUTER, probe, parts).unwrap_err();
            let class = if in_device {
                Class::Device
            } else {
                Class::Composition
            };
            assert_eq!(
                (found.class, found.owner, found.after),
                (class, owner, after),
                "{slip:?}: {}",
                found.what.get(..200).unwrap_or(&found.what)
            );
            assert!(
                in_device || found.what.contains(words),
                "{slip:?}: {}",
                found.what
            );
        }
    }
}

/// A request never reads what it has written, so no probe can see this. The memory promises it all the same.
#[test]
fn the_lone_disk_reads_what_it_has_written() {
    use super::computer_lab_v0::Reached;
    use crate::virtio_blk::Memory;
    let at = COMPUTER.ram.base;
    let ram: Kept = (at..).zip([1, 2, 3, 4]).collect();
    let mut memory = Reached {
        ram: &ram,
        written: Vec::new(),
    };
    memory.write(at + 1, &[7, 8]).unwrap();
    memory.write(at + 2, &[9]).unwrap();
    let mut out = [0xFF; 5];
    memory.read(at, &mut out).unwrap();
    assert_eq!(
        out,
        [1, 7, 9, 4, 0],
        "the newest write, else what RAM held, else 0"
    );
    assert_eq!(ram[&(at + 1)], 2, "RAM itself is as it was");
    let end = at + COMPUTER.ram.size;
    assert!(memory.write(end - 1, &[1, 2]).is_err() && memory.read(end, &mut out).is_err());
    assert_eq!(
        memory.written.len(),
        2,
        "a write past the end leaves nothing"
    );
}
