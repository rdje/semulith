//! Firmware probes: small programs that find a board's devices and use them, and a judge that
//! says whose fault a failure is.
//!
//! A probe is a program with, for each access it makes outside RAM, the answer the datasheets
//! and the board's decisions require (`profiles/<board>/probes/`). [`run`] executes it and stops
//! at the first difference. Which [`Class`] that difference has follows from where it appears,
//! and never from a guess:
//!
//! 1. The board gives an answer the contract does not allow: [`Class::Contract`].
//! 2. RAM does not return what was stored: [`Class::Composition`], since RAM is the board's.
//! 3. The processor makes another access than the probe lists, though every answer so far was
//!    the listed one, or a misaligned one, which it must never make: [`Class::Cpu`]. On a board
//!    with a clock an access made in another step than its own is one too: a processor that is
//!    late sees other answers, and the devices are not to blame for them.
//! 4. An access gets another answer than the listed one. Every device also runs alone, with the
//!    listed accesses and the same clock and no board around it. If it gives the same wrong
//!    answer, or another wrong one, the fault is its own: [`Class::Device`]. If it gives the listed
//!    answer, the fault is in how the board joins the two: [`Class::Composition`].
//! 5. Between two steps the board hands the processor its interrupt levels and its time, and may
//!    have been asked to end the run. If a level or the request is not the listed one, the device
//!    alone decides again, as in 4. The time must be what the device alone shows.
//!    A device's own interrupt line is judged alone, as the probe lists it, and the listed lines are
//!    what the interrupt controller hears alone. So a fault in one is never the other's.
//! 6. A device that writes RAM by itself does so alone too, on the RAM that the judge keeps. Other
//!    writes than the listed ones are its fault. If RAM does not hold the listed ones, or the
//!    processor did not hear of them, the fault is in how the board joins them.
//! 7. All of that was right, and the registers or the end are wrong: [`Class::Cpu`]. If what left
//!    on the wires or stayed on the disk is wrong, the device alone decides again, as in 4.
//!
//! These cover every way a run can differ, so no failure is without an owner. The judge relies on
//! the probe's own list: a mistake there is reported as one of the classes too, and the source
//! printed with the finding is where to check it. A clock that is wrong in the device itself is
//! seen where a program loads it, and not where it only reads its own `time`.
use crate::bus::Region;
use crate::finisher::Ask;
use crate::virtio_blk::SECTOR;
use semulith_core::env::{
    request_checked, AccessWidth, BoundaryError, Environment, Failure, Request, Response,
};
use semulith_core::exec_rv64gc::{self, StepRv64gc};
use semulith_core::inputs::Inputs;
use semulith_core::privilege;
use semulith_core::state_rv64gc::ArchitecturalState;
use std::collections::BTreeMap;
use std::fmt;

mod assembled;
pub mod computer_lab_v0;
pub mod netboard_lab_v0;
pub mod virtboard_lab_v0;

/// Every board that has probes.
pub const SUBJECTS: &[&Subject] = &[
    &netboard_lab_v0::SUBJECT,
    &virtboard_lab_v0::SUBJECT,
    &computer_lab_v0::SUBJECT,
];

/// An answer as the processor may see it.
pub type Answer = Result<Response, Failure>;

/// Where an access outside RAM goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// The serial port.
    Uart0,
    /// The network chip.
    Eth0,
    /// The timer block.
    Clint0,
    /// The device by which a program ends its run.
    Test0,
    /// The interrupt controller.
    Plic0,
    /// The disk.
    Disk0,
    /// The network card.
    Net0,
    /// An address that belongs to no region.
    Nowhere,
}

/// One access a probe makes outside RAM, and the answer it must get.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Access {
    /// Where it goes.
    pub place: Place,
    /// The access itself.
    pub request: Request,
    /// The answer the source requires.
    pub answer: Answer,
    /// How many steps have passed when it is made, on a board with a clock.
    pub step: Option<u64>,
    /// The datasheet's section, or the board's decision.
    pub source: &'static str,
}

/// An interrupt level that a board drives into its processor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Line {
    /// The machine software interrupt.
    MachineSoftware,
    /// The machine timer interrupt.
    MachineTimer,
    /// The machine external interrupt.
    MachineExternal,
    /// The signal for the supervisor external interrupt.
    SupervisorExternal,
}

impl Line {
    const ALL: [Self; 4] = [
        Self::MachineSoftware,
        Self::MachineTimer,
        Self::MachineExternal,
        Self::SupervisorExternal,
    ];

    /// This line's place in what the processor is handed.
    fn of(self, inputs: &mut Inputs) -> &mut bool {
        match self {
            Self::MachineSoftware => &mut inputs.machine_software,
            Self::MachineTimer => &mut inputs.machine_timer,
            Self::MachineExternal => &mut inputs.machine_external,
            Self::SupervisorExternal => &mut inputs.supervisor_external,
        }
    }
}

/// A level the processor must be handed from one moment of the run on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signal {
    /// How many steps have passed at that moment.
    pub after: u64,
    /// The line. Until its first signal it is low.
    pub line: Line,
    /// Whether it is high.
    pub high: bool,
    /// The datasheet's section, or the board's decision.
    pub source: &'static str,
}

/// What a device must tell the interrupt controller from one moment of the run on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    /// How many steps have passed at that moment.
    pub after: u64,
    /// The device. Until its first level its line is low.
    pub place: Place,
    /// Whether it is high.
    pub high: bool,
    /// The specification's section, or the board's decision.
    pub source: &'static str,
}

/// Bytes that a device must write to RAM by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    /// How many steps have passed when they are there.
    pub after: u64,
    /// The device.
    pub place: Place,
    /// The first byte's address.
    pub addr: u64,
    /// The bytes.
    pub bytes: &'static [u8],
    /// The specification's section, or the board's decision.
    pub source: &'static str,
}

/// A disk: how many sectors it has, and the ones that begin with something else than zeros.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sectors {
    /// How many there are.
    pub count: usize,
    /// The number of each that is not empty, and its first bytes.
    pub hold: &'static [(usize, &'static [u8])],
}

impl Sectors {
    /// The bytes of the whole disk.
    #[must_use]
    pub fn image(&self) -> Vec<u8> {
        let mut image = vec![0; self.count * SECTOR];
        for (number, bytes) in self.hold {
            image[number * SECTOR..][..bytes.len()].copy_from_slice(bytes);
        }
        image
    }
}

/// A probe: its program, what the wires bring, and what must come of it.
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    /// The name of its two files.
    pub name: &'static str,
    /// The assembled program, placed where RAM starts.
    pub image: &'static [u8],
    /// The address of its last instruction, a jump to itself.
    pub end: u64,
    /// The program ends within this many steps.
    pub steps: u64,
    /// The characters the console receives.
    pub serial_input: &'static [u8],
    /// The frames the network brings, each with its check sequence.
    pub arrives: &'static [&'static [u8]],
    /// Every access outside RAM, in order.
    pub accesses: &'static [Access],
    /// The levels the processor is handed, in order.
    pub signals: &'static [Signal],
    /// What the devices tell the interrupt controller, in order.
    pub levels: &'static [Level],
    /// What the devices write to RAM by themselves, in order.
    pub written: &'static [Written],
    /// The disk before the run, and after it when the power has gone.
    pub disk: [Sectors; 2],
    /// What passes on the wire of a network card that acts by itself: the packets that arrive, and those that
    /// must leave. Each stands behind the number of steps that have passed then.
    pub network: [&'static [(u64, &'static [u8])]; 2],
    /// What the last access asks of the machine.
    pub asks: Option<Ask>,
    /// Registers at the end.
    pub registers: &'static [(u8, u64)],
    /// What the program wrote on the console.
    pub console: &'static [u8],
    /// The frames it sent.
    pub sent: &'static [&'static [u8]],
}

/// A board to probe: what its definition says of it, its probes, and how to make its parts.
pub struct Subject {
    /// The board, which owns its composition.
    pub board: &'static str,
    /// The unit that owns the processor.
    pub processor: &'static str,
    /// The contract between the two.
    pub contract: &'static str,
    /// Its RAM, where a probe's image is placed and starts.
    pub ram: Region,
    /// Each device region's place, and the unit that owns the device.
    pub devices: &'static [(Place, Region, &'static str)],
    /// Its probes, by name.
    pub probes: &'static [Probe],
    /// The probes of a board whose parts this one has too, at the same addresses.
    pub shared: &'static [Probe],
    /// The board after its cold reset, with a probe's image in RAM and its inputs recorded.
    pub new: fn(&Probe) -> Box<dyn Board>,
    /// A new device of the kind at a place, with a probe's inputs recorded.
    pub device: fn(&Probe, Place) -> Option<Box<dyn Device>>,
}

impl Subject {
    /// Whether `probe` says what the devices' interrupt lines do. It does if it was written for this
    /// board and an interrupt controller hears them.
    fn hears(&self, probe: &Probe) -> bool {
        let mut places = self.devices.iter().map(|(place, ..)| *place);
        places.any(|it| it == Place::Plic0) && self.shared.iter().all(|it| it.name != probe.name)
    }

    /// Every probe that runs on this board: its own, then the shared ones.
    pub fn all(&self) -> impl Iterator<Item = &'static Probe> {
        self.probes.iter().chain(self.shared)
    }
}

/// What kind of fault a failed probe shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// The processor computed something wrong from right answers.
    Cpu,
    /// An answer broke the contract between the processor and the board.
    Contract,
    /// A device answers wrongly even alone.
    Device,
    /// Each part is right alone, and the board joins them wrongly.
    Composition,
}

/// The first difference a probe met, and who owns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The kind of fault.
    pub class: Class,
    /// The unit or contract that owns it.
    pub owner: &'static str,
    /// How many of the listed accesses had been answered before it.
    pub after: usize,
    /// What was seen, and what should have been.
    pub what: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let class = match self.class {
            Class::Cpu => "CPU",
            Class::Contract => "contract",
            Class::Device => "device",
            Class::Composition => "composition",
        };
        write!(
            f,
            "{class} issue, owner {}, after {} device accesses: {}",
            self.owner, self.after, self.what
        )
    }
}

/// A board a probe can run on.
pub trait Board: Environment {
    /// What it hands the processor before the next step.
    fn inputs(&self) -> Inputs {
        Inputs::default()
    }
    /// A step of `hart` has passed.
    fn tick(&mut self, _hart: &mut ArchitecturalState) {}
    /// What the program has asked of the machine.
    fn asked(&self) -> Option<Ask> {
        None
    }
    /// What RAM holds from `addr` on, on a board where a device writes it.
    fn ram(&self, _addr: u64, _out: &mut [u8]) -> bool {
        false
    }
    /// The run is over: what each place has sent on its wire, one entry a frame, or the disk without
    /// its power.
    fn output(&mut self, place: Place) -> Vec<Vec<u8>>;
}

/// The RAM that the judge keeps: a byte that is absent holds zero.
pub type Kept = BTreeMap<u64, u8>;

/// A device on its own, with no board around it.
pub trait Device {
    /// Its answer to a load of `width`, or to a store of `data`, at `offset`.
    ///
    /// # Errors
    /// The refusal, where the device refuses.
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer;
    /// A step has passed. Returns what it has written to `ram` by itself, each piece with its address.
    fn tick(&mut self, _ram: &Kept) -> Vec<(u64, Vec<u8>)> {
        Vec::new()
    }
    /// What the processor must be handed, if this device drives it.
    fn inputs(&self) -> Option<Inputs> {
        None
    }
    /// The lines of the processor that this device drives.
    fn drives(&self) -> &'static [Line] {
        &[]
    }
    /// Whether its own interrupt line is high, if a controller listens to it.
    fn line(&self) -> Option<bool> {
        None
    }
    /// The interrupt line of the device at `place` is `high`.
    fn hear(&mut self, _place: Place, _high: bool) {}
    /// What the program has asked of the machine through it.
    fn asked(&self) -> Option<Ask> {
        None
    }
    /// The run is over: what it has sent on its wire, one entry a frame.
    fn output(&mut self) -> Vec<Vec<u8>> {
        Vec::new()
    }
}

/// The processor: one step of it on the given memory.
pub type Step<'a> = dyn FnMut(&mut ArchitecturalState, &mut Witness<'_>) -> StepRv64gc + 'a;

/// The parts a probe runs on. Each can be replaced, so that a fault can be planted in it.
pub struct Parts<'a> {
    /// The processor.
    pub step: &'a mut Step<'a>,
    /// The board, as [`Subject::new`] makes it.
    pub board: &'a mut dyn Board,
    /// A device alone, as [`Subject::device`] makes it.
    pub device: &'a dyn Fn(Place) -> Option<Box<dyn Device>>,
}

/// The memory a probe's processor sees: the board, and a judge that watches every access.
pub struct Witness<'a> {
    subject: &'a Subject,
    probe: &'a Probe,
    board: &'a mut dyn Board,
    /// Every device alone, which sees the listed accesses and the same clock.
    alone: BTreeMap<Place, Box<dyn Device>>,
    /// What each byte of RAM must hold; a byte that is absent holds zero.
    memory: Kept,
    /// How many of the probe's accesses have been made.
    made: usize,
    /// How many steps have passed.
    steps: u64,
    finding: Option<Finding>,
}

/// Run `probe` on `subject`, whose probe it is.
///
/// # Errors
/// The first difference from what the probe requires, with its class and owner.
pub fn run(subject: &Subject, probe: &Probe) -> Result<(), Finding> {
    let mut step =
        |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| exec_rv64gc::step(hart, memory);
    let parts = Parts {
        step: &mut step,
        board: &mut *(subject.new)(probe),
        device: &|place| (subject.device)(probe, place),
    };
    judge(subject, probe, parts)
}

/// Run `probe` on `parts`.
///
/// # Errors
/// The first difference from what the probe requires, with its class and owner.
pub fn judge(subject: &Subject, probe: &Probe, parts: Parts<'_>) -> Result<(), Finding> {
    let mut hart = ArchitecturalState::zeroed_at(subject.ram.base);
    let places = subject.devices.iter().map(|(place, ..)| *place);
    let mut witness = Witness {
        subject,
        probe,
        board: parts.board,
        alone: places
            .filter_map(|place| Some((place, (parts.device)(place)?)))
            .collect(),
        memory: (subject.ram.base..)
            .zip(probe.image.iter().copied())
            .collect(),
        made: 0,
        steps: 0,
        finding: None,
    };
    loop {
        hart.drive(witness.between()?);
        if hart.pc() == probe.end || witness.steps == probe.steps {
            return witness.end(&hart);
        }
        let step = (parts.step)(&mut hart, &mut witness);
        if let Some(finding) = witness.finding.take() {
            return Err(finding);
        }
        match step {
            StepRv64gc::Executed => {}
            StepRv64gc::ReservedDecode { at, word } => {
                let handler = privilege::trap_deliver(&mut hart, 2, u64::from(word), at);
                hart.set_pc(handler);
            }
            StepRv64gc::Failed(error) => return Err(witness.cpu(format!("no step: {error:?}"))),
        }
        witness.tick(&mut hart)?;
    }
}

/// Whether RAM holds all `len` bytes from `addr`. The judge computes this from the map itself: with
/// the board's own decoder, a fault in that decoder would mislead both.
fn in_ram(ram: Region, addr: u64, len: u64) -> bool {
    let end = u128::from(ram.base) + u128::from(ram.size);
    addr >= ram.base && u128::from(addr) + u128::from(len) <= end
}

/// Where the disk is not what it must be: the first such sector, from its first wrong byte on.
fn other_sector(disk: &[u8], must: &[u8]) -> String {
    let differ = |at: &usize| disk.get(*at) != must.get(*at);
    let at = (0..disk.len().max(must.len()))
        .find(differ)
        .unwrap_or_default();
    let from = |bytes: &[u8]| {
        bytes[at.min(bytes.len())..]
            .iter()
            .take(8)
            .copied()
            .collect()
    };
    let (held, listed): (Vec<u8>, Vec<u8>) = (from(disk), from(must));
    let (sector, byte) = (at / SECTOR, at % SECTOR);
    format!("without its power the disk holds {held:x?} from byte {byte} of sector {sector} on, not {listed:x?}")
}

/// The value `data` as an access of `width` stores it.
/// `packet` and its moment as a [`Board`] and a [`Device`] give them: eight bytes, then the packet.
fn passage(after: u64, packet: &[u8]) -> Vec<u8> {
    [&after.to_le_bytes()[..], packet].concat()
}

/// The first difference between the packets that have left and those that must.
fn other_packet(sent: &[Vec<u8>], must: &[Vec<u8>]) -> String {
    let differ = |at: &usize| sent.get(*at) != must.get(*at);
    let at = (0..sent.len().max(must.len())).find(differ);
    let at = at.unwrap_or_default();
    let said = |packets: &[Vec<u8>]| match packets.get(at).and_then(|all| all.split_first_chunk()) {
        None => "none".to_owned(),
        Some((after, packet)) => {
            format!("{packet:02x?} after {} steps", u64::from_le_bytes(*after))
        }
    };
    format!(
        "packet {} that left is {}, not {}",
        at + 1,
        said(sent),
        said(must)
    )
}

fn stored(width: AccessWidth, data: u64) -> u64 {
    data & (u64::MAX >> (64 - 8 * width.bytes()))
}

impl Witness<'_> {
    fn found(&self, class: Class, owner: &'static str, what: String) -> Finding {
        Finding {
            class,
            owner,
            after: self.made,
            what,
        }
    }

    /// The processor's fault.
    fn cpu(&self, what: String) -> Finding {
        self.found(Class::Cpu, self.subject.processor, what)
    }

    /// `place` gave something else than it must, and alone it `is_right` or not.
    fn blame(&self, place: Place, is_right: bool, what: String) -> Finding {
        let owner = self.subject.devices.iter().find(|(at, ..)| *at == place);
        match owner {
            Some((.., unit)) if !is_right => self.found(Class::Device, unit, what),
            _ => self.found(Class::Composition, self.subject.board, what),
        }
    }

    /// A step has passed, on the board and for each device alone: what the devices have written, and
    /// what they tell the interrupt controller.
    fn tick(&mut self, hart: &mut ArchitecturalState) -> Result<(), Finding> {
        let mut told = hart.clone();
        self.steps += 1;
        let steps = self.steps;
        self.board.tick(hart);
        let mut wrong = None;
        for (place, device) in &mut self.alone {
            let now = self.probe.written.iter();
            let now = now.filter(|it| it.after == steps && it.place == *place);
            let must: Kept = now
                .flat_map(|it| (it.addr..).zip(it.bytes.iter().copied()))
                .collect();
            let pieces = device.tick(&self.memory).into_iter();
            let own: Kept = pieces
                .flat_map(|(addr, bytes)| (addr..).zip(bytes))
                .collect();
            let differs = |at: &&u64| own.get(at) != must.get(at);
            if let Some(at) = own.keys().chain(must.keys()).filter(differs).min() {
                let (byte, listed) = (own.get(at), must.get(at));
                let what = format!(
                    "after {steps} steps it has written {byte:x?} at {at:#x}, not {listed:x?}"
                );
                wrong.get_or_insert((*place, what));
            }
        }
        if let Some((place, what)) = wrong {
            return Err(self.blame(place, false, what));
        }
        let mut writes = false;
        for it in self.probe.written.iter().filter(|it| it.after == steps) {
            told.memory_written(it.addr, it.bytes.len() as u64);
            self.memory
                .extend((it.addr..).zip(it.bytes.iter().copied()));
            writes = true;
        }
        if writes {
            for (at, must) in &self.memory {
                let mut held = [0];
                if !self.board.ram(*at, &mut held) || held != [*must] {
                    let what = format!(
                        "after {steps} steps RAM holds {held:x?} at {at:#x}, not {must:#x}"
                    );
                    return Err(self.blame(Place::Nowhere, true, what));
                }
            }
        }
        if *hart != told {
            let what = format!("after {steps} steps the processor has not heard what was written, or something else");
            return Err(self.blame(Place::Nowhere, true, what));
        }
        if !self.subject.hears(self.probe) {
            return Ok(());
        }
        for level in self.probe.levels.iter().filter(|it| it.after == steps) {
            for device in self.alone.values_mut() {
                device.hear(level.place, level.high);
            }
        }
        for (place, device) in &self.alone {
            let so_far = |it: &&Level| it.place == *place && it.after <= steps;
            let high = self
                .probe
                .levels
                .iter()
                .rfind(so_far)
                .is_some_and(|it| it.high);
            if device.line().is_some_and(|line| line != high) {
                let what = format!("after {steps} steps its interrupt line is not {high}");
                return Err(self.blame(*place, false, what));
            }
        }
        Ok(())
    }

    /// Between two steps: what the processor is handed, and what the program has asked for.
    fn between(&self) -> Result<Inputs, Finding> {
        let steps = self.steps;
        let next = self.probe.accesses.get(self.made);
        if let Some(late) = next.filter(|next| next.step.is_some_and(|step| step < steps)) {
            return Err(self.cpu(format!("did not make {:x?} in its step", late.request)));
        }
        let mut expected = Inputs {
            time: self.alone.values().find_map(|device| device.inputs()?.time),
            ..Inputs::default()
        };
        for signal in self.probe.signals.iter().filter(|it| it.after <= steps) {
            *signal.line.of(&mut expected) = signal.high;
        }
        let handed = self.board.inputs();
        if handed != expected {
            let what =
                format!("after {steps} steps the processor gets {handed:?}, not {expected:?}");
            // A device is wrong alone if a line it drives is, or if it drives another.
            let errs = |device: &dyn Device| {
                let Some(mut own) = device.inputs() else {
                    return false;
                };
                let mut listed = expected;
                Line::ALL.iter().any(|line| {
                    let high = device.drives().contains(line) && *line.of(&mut listed);
                    *line.of(&mut own) != high
                })
            };
            let wrong = self.alone.iter().find(|(_, device)| errs(&***device));
            let place = wrong.map_or(Place::Nowhere, |(place, _)| *place);
            return Err(self.blame(place, wrong.is_none(), what));
        }
        // Only an access can ask, and only the last one may.
        let last = self.made.checked_sub(1).map(|at| &self.probe.accesses[at]);
        let place = last.map_or(Place::Nowhere, |access| access.place);
        let all_made = self.made == self.probe.accesses.len();
        let expected = self.probe.asks.filter(|_| all_made);
        let asked = self.board.asked();
        if asked != expected {
            let alone = self.alone.get(&place).and_then(|device| device.asked());
            let what =
                format!("after {steps} steps the program has asked {asked:x?}, not {expected:x?}");
            return Err(self.blame(place, alone == expected, what));
        }
        Ok(handed)
    }

    /// The program is over: what it left behind.
    fn end(mut self, hart: &ArchitecturalState) -> Result<(), Finding> {
        let probe = self.probe;
        if hart.pc() != probe.end {
            let (at, steps) = (hart.pc(), probe.steps);
            return Err(self.cpu(format!(
                "not at its end after {steps} steps, but at {at:#x}"
            )));
        }
        if let Some(next) = probe.accesses.get(self.made) {
            return Err(self.cpu(format!("ended without {:x?}", next.request)));
        }
        for &(register, value) in probe.registers {
            let held = hart.read_x(register);
            if held != value {
                return Err(self.cpu(format!("x{register} is {held:#x}, not {value:#x}")));
            }
        }
        for (place, ..) in self.subject.devices {
            let expected: Vec<Vec<u8>> = match place {
                Place::Uart0 => vec![probe.console.to_vec()],
                Place::Eth0 => probe.sent.iter().map(|frame| frame.to_vec()).collect(),
                Place::Disk0 => vec![probe.disk[1].image()],
                Place::Net0 => probe.network[1]
                    .iter()
                    .map(|(after, packet)| passage(*after, packet))
                    .collect(),
                _ => Vec::new(),
            };
            let sent = self.board.output(*place);
            if sent != expected {
                let alone = self.alone.get_mut(place).map(|device| device.output());
                let what = match place {
                    Place::Disk0 => other_sector(&sent.concat(), &expected.concat()),
                    Place::Net0 => other_packet(&sent, &expected),
                    _ => format!("{place:?} sent {sent:x?}, not {expected:x?}"),
                };
                return Err(self.blame(*place, alone == Some(expected), what));
            }
        }
        Ok(())
    }

    /// The device's answer to a listed access when it is alone.
    fn answer_alone(&mut self, listed: &Access) -> Option<Answer> {
        let region =
            |(at, region, _): &(Place, Region, _)| (*at == listed.place).then_some(*region);
        let base = self.subject.devices.iter().find_map(region)?.base;
        let device = self.alone.get_mut(&listed.place)?;
        Some(match (listed.request, listed.answer) {
            // What the board must refuse never reaches the device.
            (_, Err(refusal)) => Err(refusal),
            (Request::Store { width, addr, data }, _) => {
                device.answer(addr - base, width, Some(data))
            }
            (Request::Load { width, addr }, _) => device.answer(addr - base, width, None),
            (_, answer) => answer,
        })
    }

    /// What RAM must answer to `request`, which touches `len` bytes from `addr`.
    fn ram(&mut self, request: Request, addr: u64, len: u64) -> Response {
        let mut value = [0; 8];
        for (byte, at) in value.iter_mut().zip(addr..addr + len) {
            *byte = self.memory.get(&at).copied().unwrap_or(0);
        }
        let value = u64::from_le_bytes(value);
        match request {
            Request::Fetch { .. } => Response::Fetch(value as u32),
            Request::FetchParcel { .. } => Response::FetchParcel(value as u16),
            Request::Load { .. } | Request::AtomicLoad { .. } | Request::LoadReserved { .. } => {
                Response::Load(value)
            }
            Request::WalkAccess { .. } => Response::WalkAccess(value),
            Request::StorePermission { .. } => Response::StorePermitted,
            Request::Store { data, .. } => {
                let bytes = data.to_le_bytes();
                self.memory.extend((addr..addr + len).zip(bytes));
                Response::StoreDone
            }
        }
    }

    /// Judge `request`; the board's answer, or the finding.
    fn judged(&mut self, request: Request) -> Result<Answer, Finding> {
        let (addr, width) = match request {
            Request::Fetch { addr } => (addr, AccessWidth::W),
            Request::FetchParcel { addr } => (addr, AccessWidth::H),
            Request::WalkAccess { addr } => (addr, AccessWidth::D),
            Request::Load { width, addr }
            | Request::AtomicLoad { width, addr }
            | Request::LoadReserved { width, addr }
            | Request::Store { width, addr, .. }
            | Request::StorePermission { width, addr } => (addr, width),
        };
        // An instruction starts at any even address: the processor has the C extension.
        let align = match request {
            Request::Fetch { .. } => 2,
            _ => width.bytes(),
        };
        if !addr.is_multiple_of(align) {
            let what = format!("made {request:x?}, which is misaligned");
            return Err(self.cpu(what));
        }
        let in_ram = in_ram(self.subject.ram, addr, width.bytes());
        let listed = if in_ram {
            None
        } else {
            let request = match request {
                Request::Store { width, addr, data } => Request::Store {
                    width,
                    addr,
                    data: stored(width, data),
                },
                other => other,
            };
            let Some(listed) = self.probe.accesses.get(self.made) else {
                let what = format!("made {request:x?}, past the end of the probe's list");
                return Err(self.cpu(what));
            };
            if listed.request != request {
                let what = format!("made {request:x?}, not {:x?}", listed.request);
                return Err(self.cpu(what));
            }
            if listed.step.is_some_and(|step| step != self.steps) {
                let (steps, step) = (self.steps, listed.step);
                return Err(self.cpu(format!(
                    "made {request:x?} after {steps} steps, not {step:?}"
                )));
            }
            Some(listed)
        };
        let answer = match request_checked(self.board, request) {
            Ok(answer) => Ok(answer),
            Err(BoundaryError::Target(failure)) => Err(failure),
            Err(BoundaryError::Violation(broken)) => {
                let what = format!("the answer to {request:x?} breaks it: {broken:?}");
                return Err(self.found(Class::Contract, self.subject.contract, what));
            }
        };
        let Some(listed) = listed else {
            let expected = Ok(self.ram(request, addr, width.bytes()));
            if answer != expected {
                let what =
                    format!("{request:x?} got {answer:x?}, not {expected:x?} (what was stored)");
                return Err(self.blame(Place::Nowhere, true, what));
            }
            return Ok(answer);
        };
        let (expected, source) = (listed.answer, listed.source);
        let alone = self.answer_alone(listed);
        if answer != expected {
            let what = format!("{request:x?} got {answer:x?}, not {expected:x?} ({source})");
            return Err(self.blame(listed.place, alone == Some(expected), what));
        }
        self.made += 1;
        Ok(answer)
    }
}

impl Environment for Witness<'_> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        match self.judged(request) {
            Ok(answer) => answer.map_err(BoundaryError::from),
            Err(finding) => {
                // The run ends with this step, so how it ends does not matter.
                self.finding.get_or_insert(finding);
                Err(Failure::AccessFault.into())
            }
        }
    }
}

#[cfg(test)]
mod tests;
