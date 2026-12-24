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
//!    the listed one, or a misaligned one, which it must never make: [`Class::Cpu`].
//! 4. An access gets another answer than the listed one. The accesses that region has seen are
//!    repeated on the device alone. If it gives the same wrong answer, or another wrong one, the
//!    fault is its own: [`Class::Device`]. If it gives the listed answer, the fault is in how the
//!    board joins the two: [`Class::Composition`].
//! 5. Every access was right, and the registers or the end are wrong: [`Class::Cpu`]. If what
//!    left on the wires is wrong, the device alone decides again, as in 4.
//!
//! These cover every way a run can differ, so no failure is without an owner. The judge relies on
//! the probe's own list: a mistake there is reported as one of the classes too, and the source
//! printed with the finding is where to check it.
use crate::lan9118::{Lan9118, Refusal};
use crate::netboard::{map, Netboard, Region};
use crate::uart::Uart;
use semulith_core::env::{
    request_checked, AccessWidth, BoundaryError, Environment, Failure, Request, Response,
};
use semulith_core::exec_rv64gc::{self, StepRv64gc};
use semulith_core::privilege;
use semulith_core::state_rv64gc::ArchitecturalState;
use std::collections::BTreeMap;
use std::fmt;

/// An answer as the processor may see it.
type Answer = Result<Response, Failure>;

/// Where an access outside RAM goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// The serial port.
    Uart0,
    /// The network chip.
    Eth0,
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
    pub answer: Result<Response, Failure>,
    /// The datasheet's section, or the board's decision.
    pub source: &'static str,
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
    /// Registers at the end.
    pub registers: &'static [(u8, u64)],
    /// What the program wrote on the console.
    pub console: &'static [u8],
    /// The frames it sent.
    pub sent: &'static [&'static [u8]],
}

/// `netboard-lab-v0`'s probes, and the unit that owns each part of the board.
pub mod netboard_lab_v0 {
    use super::{map, Access, Place, Probe, Region};
    use semulith_core::env::{AccessWidth, Failure, Request, Response};
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/profiles/netboard-lab-v0/probes.rs"
    ));
}
use netboard_lab_v0::{BOARD, CONTRACT, DEVICES, PROCESSOR};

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
    /// The run is over: what each place has sent on its wire, one entry a frame.
    fn output(&mut self, place: Place) -> Vec<Vec<u8>>;
}

impl Board for Netboard {
    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        match place {
            Place::Uart0 => vec![self.console().to_vec()],
            Place::Eth0 => self.network().to_vec(),
            Place::Nowhere => Vec::new(),
        }
    }
}

/// A device on its own, with no board around it.
pub trait Device {
    /// Its answer to a 32-bit load, or to a 32-bit store of `data`, at `offset`.
    ///
    /// # Errors
    /// The refusal, where the device refuses.
    fn answer(&mut self, offset: u64, data: Option<u64>) -> Result<Response, Failure>;
    /// The run is over: what it has sent on its wire, one entry a frame.
    fn output(&mut self) -> Vec<Vec<u8>>;
}

impl Device for Uart {
    fn answer(&mut self, offset: u64, data: Option<u64>) -> Result<Response, Failure> {
        match data {
            None => self.load(offset, AccessWidth::W).map(Response::Load),
            Some(data) => {
                self.store(offset, AccessWidth::W, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        vec![self.finish().to_vec()]
    }
}

impl Device for Lan9118 {
    fn answer(&mut self, offset: u64, data: Option<u64>) -> Result<Response, Failure> {
        match data {
            None => self.load(offset, AccessWidth::W).map(Response::Load),
            Some(data) => match self.store(offset, AccessWidth::W, data) {
                Ok(()) => Ok(Response::StoreDone),
                Err(Refusal::Fault(failure)) => Err(failure),
                // The board answers a function the model lacks in the same way.
                Err(Refusal::NoModel) => Err(Failure::AccessFault),
            },
        }
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        self.finish().to_vec()
    }
}

/// The processor: one step of it on the given memory.
pub type Step<'a> = dyn FnMut(&mut ArchitecturalState, &mut Witness<'_>) -> StepRv64gc + 'a;

/// The parts a probe runs on. Each can be replaced, so that a fault can be planted in it.
pub struct Parts<'a> {
    /// The processor.
    pub step: &'a mut Step<'a>,
    /// The board after its cold reset, with the probe's image in RAM and its inputs recorded.
    pub board: &'a mut dyn Board,
    /// A new device of the kind at a place, with the probe's inputs recorded.
    pub device: &'a dyn Fn(Place) -> Option<Box<dyn Device>>,
}

/// The memory a probe's processor sees: the board, and a judge that watches every access.
pub struct Witness<'a> {
    probe: &'a Probe,
    board: &'a mut dyn Board,
    device: &'a dyn Fn(Place) -> Option<Box<dyn Device>>,
    /// What each byte of RAM must hold; a byte that is absent holds zero.
    memory: BTreeMap<u64, u8>,
    /// How many of the probe's accesses have been made.
    made: usize,
    finding: Option<Finding>,
}

/// Run `probe` on `netboard-lab-v0`.
///
/// # Errors
/// The first difference from what the probe requires, with its class and owner.
pub fn run(probe: &Probe) -> Result<(), Finding> {
    let frames: Vec<Vec<u8>> = probe.arrives.iter().map(|frame| frame.to_vec()).collect();
    let mut board = Netboard::new(probe.serial_input, &frames);
    let mut step =
        |hart: &mut ArchitecturalState, memory: &mut Witness<'_>| exec_rv64gc::step(hart, memory);
    let device = |place| -> Option<Box<dyn Device>> {
        match place {
            Place::Uart0 => Some(Box::new(Uart::new(probe.serial_input))),
            Place::Eth0 => Some(Box::new(Lan9118::new(&frames))),
            Place::Nowhere => None,
        }
    };
    // An image that does not fit leaves RAM empty, and the first fetch reports it.
    let _ = board.load_image(map::RAM0.base, probe.image);
    judge(
        probe,
        Parts {
            step: &mut step,
            board: &mut board,
            device: &device,
        },
    )
}

/// Run `probe` on `parts`.
///
/// # Errors
/// The first difference from what the probe requires, with its class and owner.
pub fn judge(probe: &Probe, parts: Parts<'_>) -> Result<(), Finding> {
    let mut hart = ArchitecturalState::zeroed_at(map::RAM0.base);
    let mut witness = Witness {
        probe,
        board: parts.board,
        device: parts.device,
        memory: (map::RAM0.base..)
            .zip(probe.image.iter().copied())
            .collect(),
        made: 0,
        finding: None,
    };
    for _ in 0..probe.steps {
        if hart.pc() == probe.end {
            break;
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
            StepRv64gc::Failed(error) => {
                return Err(witness.found(Class::Cpu, PROCESSOR, format!("no step: {error:?}")));
            }
        }
    }
    witness.end(&hart)
}

/// Whether RAM holds all `len` bytes from `addr`. The judge computes this from the map itself: with
/// the board's own decoder, a fault in that decoder would mislead both.
fn in_ram(addr: u64, len: u64) -> bool {
    let end = u128::from(map::RAM0.base) + u128::from(map::RAM0.size);
    addr >= map::RAM0.base && u128::from(addr) + u128::from(len) <= end
}

/// The value `data` as an access of `width` stores it.
fn stored(width: AccessWidth, data: u64) -> u64 {
    data & (u64::MAX >> (64 - 8 * width.bytes()))
}

/// The unit that owns the device at `place`.
fn owner(place: Place) -> &'static str {
    DEVICES
        .iter()
        .find(|(at, ..)| *at == place)
        .map_or(BOARD, |(.., unit)| *unit)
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

    /// The program is over: what it left behind.
    fn end(self, hart: &ArchitecturalState) -> Result<(), Finding> {
        let probe = self.probe;
        let cpu = |witness: &Self, what| Err(witness.found(Class::Cpu, PROCESSOR, what));
        if hart.pc() != probe.end {
            let (at, steps) = (hart.pc(), probe.steps);
            return cpu(
                &self,
                format!("not at its end after {steps} steps, but at {at:#x}"),
            );
        }
        if let Some(next) = probe.accesses.get(self.made) {
            return cpu(&self, format!("ended without {:x?}", next.request));
        }
        for &(register, value) in probe.registers {
            let held = hart.read_x(register);
            if held != value {
                return cpu(&self, format!("x{register} is {held:#x}, not {value:#x}"));
            }
        }
        let serial = vec![probe.console.to_vec()];
        let frames = probe.sent.iter().map(|frame| frame.to_vec()).collect();
        for (place, expected) in [(Place::Uart0, serial), (Place::Eth0, frames)] {
            let sent = self.board.output(place);
            if sent != expected {
                let alone = self.alone(place).map(|(_, mut device)| device.output());
                let what = format!("{place:?} sent {sent:x?}, not {expected:x?}");
                return Err(self.blame(place, alone == Some(expected), what));
            }
        }
        Ok(())
    }

    /// `place` gave something else than it must, and alone it `is_right` or not.
    fn blame(&self, place: Place, is_right: bool, what: String) -> Finding {
        if is_right || place == Place::Nowhere {
            self.found(Class::Composition, BOARD, what)
        } else {
            self.found(Class::Device, owner(place), what)
        }
    }

    /// Repeat on a new device alone every access made so far at `place`: its last answer, and
    /// the device as that leaves it.
    fn alone(&self, place: Place) -> Option<(Option<Answer>, Box<dyn Device>)> {
        let mut device = (self.device)(place)?;
        let (_, region, _) = DEVICES.iter().find(|(at, ..)| *at == place)?;
        let mut last = None;
        for access in &self.probe.accesses[..self.made] {
            if access.place != place {
                continue;
            }
            // What the board must refuse never reaches the device (D-BOARD-ACCESS-POLICY).
            last = Some(match (access.request, access.answer) {
                (_, Err(refusal)) => Err(refusal),
                (Request::Store { addr, data, .. }, _) => {
                    device.answer(addr - region.base, Some(data))
                }
                (Request::Load { addr, .. }, _) => device.answer(addr - region.base, None),
                (_, answer) => answer,
            });
        }
        Some((last, device))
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
            Request::Load { .. } | Request::AtomicLoad { .. } => Response::Load(value),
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
            return Err(self.found(Class::Cpu, PROCESSOR, what));
        }
        let in_ram = in_ram(addr, width.bytes());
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
                return Err(self.found(Class::Cpu, PROCESSOR, what));
            };
            if listed.request != request {
                let what = format!("made {request:x?}, not {:x?}", listed.request);
                return Err(self.found(Class::Cpu, PROCESSOR, what));
            }
            Some(listed)
        };
        let answer = match request_checked(self.board, request) {
            Ok(answer) => Ok(answer),
            Err(BoundaryError::Target(failure)) => Err(failure),
            Err(BoundaryError::Violation(broken)) => {
                let what = format!("the answer to {request:x?} breaks it: {broken:?}");
                return Err(self.found(Class::Contract, CONTRACT, what));
            }
        };
        let (expected, place, source) = match listed {
            None => (
                Ok(self.ram(request, addr, width.bytes())),
                None,
                "what was stored",
            ),
            Some(listed) => (listed.answer, Some(listed.place), listed.source),
        };
        if answer != expected {
            let what = format!("{request:x?} got {answer:x?}, not {expected:x?} ({source})");
            let Some(place) = place else {
                return Err(self.found(Class::Composition, BOARD, what));
            };
            self.made += 1;
            let alone = self.alone(place).and_then(|(last, _)| last);
            self.made -= 1;
            return Err(self.blame(place, alone == Some(expected), what));
        }
        self.made += usize::from(listed.is_some());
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
