//! `netboard-lab-v0`: the memory and the devices one `rv64gc-lab-v0` hart runs on.
//!
//! [`Netboard`] is the environment that board's definition describes
//! (`profiles/netboard-lab-v0/board.sexp`, under contract `rv64gc-lab-env-v7`). [`map`] is
//! generated from that definition, so no address is written twice. The rule for answering is
//! its `D-BOARD-ACCESS-POLICY`: RAM answers every request; a device answers a load or a store
//! of the width its datasheet defines; anything else is an access fault with no side effect.
use crate::bus;
pub use crate::bus::{OutsideRam, Region};
use crate::lan9118::Lan9118;
use crate::ram::Ram;
use crate::uart::Uart;
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::{HartObserver, NoHartObserver};
use semulith_core::outcome::ModelError;
use semulith_core::state_rv64gc::ArchitecturalState;

/// The board's address map, generated from its definition.
pub mod map {
    use super::Region;
    use crate::registers::*;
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
    /// The processor's model or its contract failed. Never the guest's doing.
    Failed(ModelError),
}

/// The board after its cold reset, and as a run leaves it.
pub struct Netboard {
    ram: Ram,
    uart0: Uart,
    eth0: Lan9118,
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
            if let Err(error) = bus::step(self, hart, seen) {
                return Stop::Failed(error);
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

    /// The serial wire brings `characters` too, after what it still has to bring.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.uart0.will_arrive(characters);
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
            Request::Store { width, data, .. } => {
                self.eth0.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
            _ => Err(Failure::AccessFault.into()),
        }
    }
}

impl Environment for Netboard {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width) = bus::target(request)?;
        let len = width.bytes();
        if let Some(offset) = map::RAM0.offset(addr, len) {
            return Ok(bus::memory(
                &mut self.ram,
                request,
                offset as usize,
                len as usize,
            ));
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
