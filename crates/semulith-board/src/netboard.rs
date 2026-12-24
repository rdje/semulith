//! `netboard-lab-v0`: the memory and the devices one `rv64gc-lab-v0` hart runs on.
//!
//! [`Netboard`] is the environment that board's definition describes
//! (`profiles/netboard-lab-v0/board.sexp`, under contract `rv64gc-lab-env-v5`). [`map`] is
//! generated from that definition, so no address is written twice. The rule for answering is
//! its `D-BOARD-ACCESS-POLICY`: RAM answers every request; a device answers a load or a store
//! of the width its datasheet defines; anything else is an access fault with no side effect.
//!
//! The network chip's model lacks a few of its functions ([`crate::lan9118`] lists them). A
//! store that asks for one stops the run with [`Stop::NoModel`], because going on without it
//! would look like the chip's behaviour.
use crate::lan9118::{Lan9118, Refusal};
use crate::ram::Ram;
use crate::uart::Uart;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::{self, HartEvent, HartObserver, NoHartObserver, StepRv64gc};
use semulith_core::outcome::ModelError;
use semulith_core::privilege;
use semulith_core::state_rv64gc::ArchitecturalState;

/// One region of the physical address map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// The region's first byte.
    pub base: u64,
    /// Its length in bytes.
    pub size: u64,
}

impl Region {
    /// The offset of `addr` in the region, when all `len` bytes from it lie inside.
    #[must_use]
    pub fn offset(self, addr: u64, len: u64) -> Option<u64> {
        let offset = addr.checked_sub(self.base)?;
        (len <= self.size && offset <= self.size - len).then_some(offset)
    }
}

/// The board's address map, generated from its definition.
pub mod map {
    use super::Region;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/profiles/netboard-lab-v0/map.rs"
    ));
}

/// Why [`Netboard::run`] returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The step budget is spent. A guest on this board has no other way to end.
    Steps,
    /// The guest asked a device for a function its model lacks.
    NoModel(Request),
    /// The processor's model or its contract failed. Never the guest's doing.
    Failed(ModelError),
}

/// An address range that does not lie wholly inside the board's RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsideRam;

/// The board after its cold reset, and as a run leaves it.
pub struct Netboard {
    ram: Ram,
    uart0: Uart,
    eth0: Lan9118,
    unmodelled: Option<Request>,
}

impl Netboard {
    /// The board after a cold reset: RAM reads zero and both wires are idle, with
    /// `serial_input` recorded as what the console will receive, and `frames` as what the
    /// network will bring. Each frame is whole, check sequence included.
    #[must_use]
    pub fn new(serial_input: &[u8], frames: &[Vec<u8>]) -> Self {
        Self {
            ram: Ram::new(map::RAM0.size),
            uart0: Uart::new(serial_input),
            eth0: Lan9118::new(frames),
            unmodelled: None,
        }
    }

    /// Place `image` at the physical address `addr`, before the run.
    ///
    /// # Errors
    /// [`OutsideRam`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), OutsideRam> {
        let offset = map::RAM0.offset(addr, image.len() as u64);
        self.ram.write(offset.ok_or(OutsideRam)? as usize, image);
        Ok(())
    }

    /// Run `hart` on this board for at most `steps` steps.
    pub fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        self.run_observed(hart, steps, &mut NoHartObserver)
    }

    /// [`Netboard::run`], reporting the hart's own events, such as the traps it takes, to `seen`.
    pub fn run_observed(
        &mut self,
        hart: &mut ArchitecturalState,
        steps: u64,
        seen: &mut dyn HartObserver,
    ) -> Stop {
        for _ in 0..steps {
            match exec_rv64gc::step_observed(hart, self, seen) {
                StepRv64gc::Executed => {}
                // D-RESERVED-DECODE: the profile delivers a word with no meaning as an illegal
                // instruction, and leaves that act to the layer that runs the hart.
                StepRv64gc::ReservedDecode { at, word } => {
                    let from = hart.mode();
                    let handler = privilege::trap_deliver(hart, 2, u64::from(word), at);
                    seen.event(HartEvent::Trap {
                        cause: 2,
                        tval: u64::from(word),
                        epc: at,
                        from,
                        to: hart.mode(),
                        handler,
                    });
                    hart.set_pc(handler);
                }
                StepRv64gc::Failed(error) => return Stop::Failed(error),
            }
            if let Some(request) = self.unmodelled.take() {
                return Stop::NoModel(request);
            }
        }
        Stop::Steps
    }

    /// Copy what RAM holds at the physical address `addr` into `out`.
    ///
    /// # Errors
    /// [`OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        let offset = map::RAM0.offset(addr, out.len() as u64);
        self.ram.read(offset.ok_or(OutsideRam)? as usize, out);
        Ok(())
    }

    /// The serial port, for what it noted and what it has sent so far.
    #[must_use]
    pub fn uart0(&self) -> &Uart {
        &self.uart0
    }

    /// The run is over: what the guest wrote on the serial console, whole.
    pub fn console(&mut self) -> &[u8] {
        self.uart0.finish()
    }

    /// The network chip, for what it noted and what it has sent so far.
    #[must_use]
    pub fn eth0(&self) -> &Lan9118 {
        &self.eth0
    }

    /// The run is over: every frame the guest sent, in order.
    pub fn network(&mut self) -> &[Vec<u8>] {
        self.eth0.finish()
    }

    /// The network chip's answer to `request`, at `offset` of its region.
    fn ethernet(&mut self, request: Request, offset: u64) -> Result<Response, BoundaryError> {
        match request {
            Request::Load { width, .. } => Ok(Response::Load(self.eth0.load(offset, width)?)),
            Request::Store { width, data, .. } => match self.eth0.store(offset, width, data) {
                Ok(()) => Ok(Response::StoreDone),
                Err(Refusal::Fault(failure)) => Err(failure.into()),
                Err(Refusal::NoModel) => {
                    self.unmodelled = Some(request);
                    Err(Failure::AccessFault.into())
                }
            },
            _ => Err(Failure::AccessFault.into()),
        }
    }

    /// RAM's answer to `request`, which touches the `len` bytes from offset `at`.
    fn memory(&mut self, request: Request, at: usize, len: usize) -> Response {
        let mut word = [0; 8];
        self.ram.read(at, &mut word[..len]);
        let value = u64::from_le_bytes(word);
        match request {
            Request::Fetch { .. } => Response::Fetch(value as u32),
            Request::FetchParcel { .. } => Response::FetchParcel(value as u16),
            Request::Load { .. } | Request::AtomicLoad { .. } => Response::Load(value),
            Request::WalkAccess { .. } => Response::WalkAccess(value),
            Request::StorePermission { .. } => Response::StorePermitted,
            Request::Store { data, .. } => {
                self.ram.write(at, &data.to_le_bytes()[..len]);
                Response::StoreDone
            }
        }
    }
}

impl Environment for Netboard {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width) = match request {
            Request::Fetch { addr } => (addr, AccessWidth::W),
            Request::FetchParcel { addr } => (addr, AccessWidth::H),
            Request::WalkAccess { addr } => (addr, AccessWidth::D),
            Request::Load { width, addr }
            | Request::AtomicLoad { width, addr }
            | Request::Store { width, addr, .. }
            | Request::StorePermission { width, addr } => (addr, width),
        };
        let len = width.bytes();
        // An instruction starts at any even address: the processor has the C extension.
        let align = match request {
            Request::Fetch { .. } => 2,
            _ => len,
        };
        if !addr.is_multiple_of(align) {
            return Err(Failure::Misaligned.into());
        }
        if let Some(offset) = map::RAM0.offset(addr, len) {
            return Ok(self.memory(request, offset as usize, len as usize));
        }
        if let Some(offset) = map::UART0.offset(addr, len) {
            return match request {
                Request::Load { .. } => Ok(Response::Load(self.uart0.load(offset, width)?)),
                Request::Store { data, .. } => {
                    self.uart0.store(offset, width, data)?;
                    Ok(Response::StoreDone)
                }
                _ => Err(Failure::AccessFault.into()),
            };
        }
        if let Some(offset) = map::ETH0.offset(addr, len) {
            return self.ethernet(request, offset);
        }
        Err(Failure::AccessFault.into())
    }
}

#[cfg(test)]
mod tests;
