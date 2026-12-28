//! `virtboard-lab-v0`: a board with a clock, for one `rv64gc-lab-v0` hart.
//!
//! [`Virtboard`] is the environment that board's definition describes
//! (`profiles/virtboard-lab-v0/board.sexp`, under contract `rv64gc-lab-env-v7`): 128 MiB of RAM, a
//! 16550 serial port, a core-local interruptor and the device by which a program ends its run.
//! [`map`] is generated from that definition. Each step of the hart is one tick of the machine's one
//! clock, `mtime` (`D-VIRT-TIME`), and the serial line runs on it too ([`Line`]).
use crate::bus;
pub use crate::bus::{OutsideRam, Region};
use crate::clint::Clint;
use crate::finisher::{Ask, Finisher};
use crate::ram::Ram;
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::{HartObserver, NoHartObserver};
use semulith_core::inputs::Inputs;
use semulith_core::outcome::ModelError;
use semulith_core::state_rv64gc::ArchitecturalState;

mod line;
pub use line::Line;

/// The board's address map, generated from its definition.
pub mod map {
    use super::Region;
    use crate::assembled::*;
    use crate::registers::*;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/profiles/virtboard-lab-v0/map.rs"
    ));
}

/// The clock of `mtime`, in ticks a second (`board.sexp`, `timers`).
pub const CLOCK_HZ: u64 = 10_000_000;

/// Why [`Virtboard::run`] returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The step budget is spent.
    Steps,
    /// The program asked the test device to end the run, or to reset the machine. It has executed
    /// nothing since (`D-VIRT-END`).
    Asked(Ask),
    /// The processor's model or its contract failed. Never the guest's doing.
    Failed(ModelError),
}

/// The board after its cold reset, and as a run leaves it.
pub struct Virtboard {
    ram: Ram,
    uart0: Line,
    clint0: Clint,
    test0: Finisher,
}

carried!(Virtboard {
    ram,
    uart0,
    clint0,
    test0
});

impl Virtboard {
    /// The board after a cold reset: RAM reads zero, `mtime` is 0, and `serial_input` is recorded as
    /// what the console will receive.
    #[must_use]
    pub fn new(serial_input: &[u8]) -> Self {
        Self {
            ram: Ram::new(map::RAM0.size),
            uart0: Line::new(serial_input),
            clint0: Clint::new(1),
            test0: Finisher::new(),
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

    /// Copy what RAM holds at the physical address `addr` into `out`.
    ///
    /// # Errors
    /// [`OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        let offset = map::RAM0.offset(addr, out.len() as u64);
        self.ram.read(offset.ok_or(OutsideRam)? as usize, out);
        Ok(())
    }

    /// Run `hart` on this board for at most `steps` steps.
    pub fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        self.run_observed(hart, steps, &mut NoHartObserver)
    }

    /// [`Virtboard::run`], reporting the hart's own events, such as the traps it takes, to `seen`.
    pub fn run_observed(
        &mut self,
        hart: &mut ArchitecturalState,
        steps: u64,
        seen: &mut dyn HartObserver,
    ) -> Stop {
        hart.drive(self.inputs());
        for _ in 0..steps {
            // A run that has ended stays ended.
            if let Some(ask) = self.test0.asked() {
                return Stop::Asked(ask);
            }
            if let Err(error) = bus::step(self, hart, seen) {
                return Stop::Failed(error);
            }
            self.tick();
            hart.drive(self.inputs());
        }
        self.test0.asked().map_or(Stop::Steps, Stop::Asked)
    }

    /// One step of the hart has passed, which is one tick of the machine's clock.
    pub(crate) fn tick(&mut self) {
        self.clint0.tick(1);
        self.uart0.tick();
    }

    /// What the hart is handed before its next step: the timer block's two levels, and the time.
    pub(crate) fn inputs(&self) -> Inputs {
        Inputs {
            machine_software: self.clint0.software_pending(0),
            machine_timer: self.clint0.timer_pending(0),
            time: Some(self.clint0.mtime()),
            ..Inputs::default()
        }
    }

    /// The serial line, for what it noted and what it has sent so far.
    #[must_use]
    pub fn uart0(&self) -> &Line {
        &self.uart0
    }

    /// The serial line brings `characters` too, after what it still has to bring. Called between
    /// two steps, as everything that reaches the machine from outside.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.uart0.will_arrive(characters);
    }

    /// What has not arrived on the serial line, taken from it: the other end is outside the
    /// machine, so it can bring the rest to the machine's next start.
    pub fn take_input(&mut self) -> Vec<u8> {
        self.uart0.take_input()
    }

    /// The timer block, for the time and for what it noted.
    #[must_use]
    pub fn clint0(&self) -> &Clint {
        &self.clint0
    }

    /// The test device, for what it noted.
    #[must_use]
    pub fn test0(&self) -> &Finisher {
        &self.test0
    }

    /// The run is over: what the guest wrote on the serial console, whole.
    pub fn console(&mut self) -> &[u8] {
        self.uart0.finish()
    }
}

impl Environment for Virtboard {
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
        // D-VIRT-ACCESS-POLICY: a device answers loads and stores alone.
        let data = match request {
            Request::Load { .. } => None,
            Request::Store { data, .. } => Some(data),
            _ => return Err(Failure::AccessFault.into()),
        };
        let answer = if let Some(offset) = map::UART0.offset(addr, len) {
            self.uart0.access(offset, width, data)
        } else if let Some(offset) = map::CLINT0.offset(addr, len) {
            match data {
                // The block itself takes any width at a reserved offset.
                _ if len < 4 => Err(Failure::AccessFault),
                None => self.clint0.load(offset, width),
                Some(data) => self.clint0.store(offset, width, data).map(|()| 0),
            }
        } else if let Some(offset) = map::TEST0.offset(addr, len) {
            match data {
                None => self.test0.load(offset, width),
                Some(data) => self.test0.store(offset, width, data).map(|()| 0),
            }
        } else {
            Err(Failure::AccessFault)
        }?;
        Ok(data.map_or(Response::Load(answer), |_| Response::StoreDone))
    }
}

#[cfg(test)]
mod tests;
