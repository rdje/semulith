//! `computer-lab-v0`: a board that keeps something, for one `rv64gc-lab-v0` hart.
//!
//! [`Computer`] is the environment that board's definition describes
//! (`profiles/computer-lab-v0/board.sexp`, under contract `rv64gc-lab-env-v7`). It is a
//! [`Virtboard`] with an interrupt controller and a disk (`D-COMP-LIKE-VIRTBOARD`). The serial port
//! and the disk interrupt the hart through the controller, and the disk reads and writes RAM by
//! itself. [`map`] is generated from that definition.
//!
//! Between two steps of the hart, in this order: the clock ticks, the disk works if it is time, the
//! devices' lines reach the controller, and the hart is handed its inputs.
use crate::bus;
pub use crate::bus::{OutsideRam, Region};
use crate::plic::Plic;
use crate::virtboard::Virtboard;
pub use crate::virtboard::{Line, Stop, CLOCK_HZ};
use crate::virtio_blk::{self, Memory, VirtioBlk};
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Request, Response};
use semulith_core::exec_rv64gc::{HartObserver, NoHartObserver};
use semulith_core::inputs::Inputs;
use semulith_core::state_rv64gc::ArchitecturalState;

/// The board's address map and the wiring of its interrupts, generated from its definition.
pub mod map {
    use super::Region;
    use crate::plic::Shape;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/profiles/computer-lab-v0/map.rs"
    ));
}

/// The ticks from one look of the disk at its queue to the next (`D-COMP-DISK-TIME`).
pub const DISK_TICKS: u64 = 1_000;

/// The controller's contexts, as the board numbers them (`D-COMP-PLIC-SHAPE`).
const MACHINE: usize = 0;
const SUPERVISOR: usize = 1;

/// The board after its cold reset, and as a run leaves it.
pub struct Computer {
    base: Virtboard,
    plic0: Plic,
    disk0: VirtioBlk,
    /// Ticks until the disk looks at its queue, while it has been notified.
    left: u64,
    /// The levels of the serial port's and the disk's lines, as the controller has them.
    lines: [bool; 2],
    /// The controller's notifications, for machine and for supervisor mode.
    external: [bool; 2],
}

impl Computer {
    /// The board after a cold reset, with `serial_input` recorded as what the console will receive.
    /// What is on `disk0` stays, stable or not, and the rest of it is reset too (`D-COMP-RESET`).
    ///
    /// # Panics
    /// Never: the disk answers its status register.
    #[must_use]
    pub fn new(serial_input: &[u8], mut disk0: VirtioBlk) -> Self {
        disk0
            .store(virtio_blk::STATUS, AccessWidth::W, 0)
            .expect("the disk answers its status register");
        Self {
            base: Virtboard::new(serial_input),
            plic0: Plic::new(map::PLIC0_SHAPE),
            disk0,
            left: DISK_TICKS,
            lines: [false; 2],
            external: [false; 2],
        }
    }

    /// Place `image` at the physical address `addr`, before the run.
    ///
    /// # Errors
    /// [`OutsideRam`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), OutsideRam> {
        self.base.load_image(addr, image)
    }

    /// Copy what RAM holds at the physical address `addr` into `out`.
    ///
    /// # Errors
    /// [`OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        self.base.read_ram(addr, out)
    }

    /// Run `hart` on this board for at most `steps` steps.
    pub fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        self.run_observed(hart, steps, &mut NoHartObserver)
    }

    /// [`Computer::run`], reporting the hart's own events, such as the traps it takes, to `seen`.
    pub fn run_observed(
        &mut self,
        hart: &mut ArchitecturalState,
        steps: u64,
        seen: &mut dyn HartObserver,
    ) -> Stop {
        hart.drive(self.inputs());
        for _ in 0..steps {
            // A run that has ended stays ended.
            if let Some(ask) = self.base.test0().asked() {
                return Stop::Asked(ask);
            }
            if let Err(error) = bus::step(self, hart, seen) {
                return Stop::Failed(error);
            }
            self.between(hart);
            hart.drive(self.inputs());
        }
        self.base.test0().asked().map_or(Stop::Steps, Stop::Asked)
    }

    /// What happens between two steps, but for the hart's inputs.
    pub(crate) fn between(&mut self, hart: &mut ArchitecturalState) {
        self.base.tick();
        if self.disk0.is_notified() {
            self.left -= 1;
            if self.left == 0 {
                self.disk0.serve(&mut Port {
                    board: &mut self.base,
                    hart,
                });
                self.left = DISK_TICKS;
            }
        } else {
            self.left = DISK_TICKS;
        }
        let lines = [self.base.uart0().interrupt(), self.disk0.interrupts()];
        if lines != self.lines {
            self.lines = lines;
            self.plic0.drive(map::UART0_SOURCE, lines[0]);
            self.plic0.drive(map::DISK0_SOURCE, lines[1]);
            self.notify();
        }
    }

    /// The controller may notify the hart otherwise than before.
    fn notify(&mut self) {
        self.external = [MACHINE, SUPERVISOR].map(|context| self.plic0.notifies(context));
    }

    /// What the hart is handed before its next step.
    #[must_use]
    pub fn inputs(&self) -> Inputs {
        let [machine_external, supervisor_external] = self.external;
        Inputs {
            machine_external,
            supervisor_external,
            ..self.base.inputs()
        }
    }

    /// The board that this one is, but for its interrupt controller and its disk: the serial line,
    /// the timer block and the test device.
    #[must_use]
    pub fn base(&self) -> &Virtboard {
        &self.base
    }

    /// The interrupt controller, for what it noted.
    #[must_use]
    pub fn plic0(&self) -> &Plic {
        &self.plic0
    }

    /// The disk, for what it noted.
    #[must_use]
    pub fn disk0(&self) -> &VirtioBlk {
        &self.disk0
    }

    /// The serial line brings `characters` too, after what it still has to bring.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.base.type_in(characters);
    }

    /// Nothing is under way outside the hart but time: the disk has no request to look at, and nothing
    /// is due on the serial line. Until the guest or somebody at the terminal begins something, neither
    /// of the two interrupts.
    #[must_use]
    pub fn rests(&self) -> bool {
        !self.disk0.is_notified() && self.base.uart0().rests()
    }

    /// What has not arrived on the serial line, taken from it, as [`Virtboard::take_input`] does.
    pub fn take_input(&mut self) -> Vec<u8> {
        self.base.take_input()
    }

    /// The run is over: what the guest wrote on the serial console, whole.
    pub fn console(&mut self) -> &[u8] {
        self.base.console()
    }

    /// The run is over: what has not arrived on the serial line, and the disk, for the machine's next
    /// start. The disk has its power: [`VirtioBlk::power_off`] takes it (`D-COMP-DISK-POWER`).
    #[must_use]
    pub fn into_parts(mut self) -> (Vec<u8>, VirtioBlk) {
        (self.base.take_input(), self.disk0)
    }
}

/// RAM as the disk reaches it. The hart hears of every write (`D-COMP-DISK-MEMORY`).
struct Port<'a> {
    board: &'a mut Virtboard,
    hart: &'a mut ArchitecturalState,
}

impl Memory for Port<'_> {
    fn read(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        self.board.read_ram(addr, out)
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam> {
        self.board.load_image(addr, bytes)?;
        self.hart.memory_written(addr, bytes.len() as u64);
        Ok(())
    }
}

impl Environment for Computer {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width, data) = match request {
            Request::Load { width, addr } if addr < map::RAM0.base => (addr, width, None),
            Request::Store { width, addr, data } if addr < map::RAM0.base => {
                (addr, width, Some(data))
            }
            // RAM is the base's, and no device answers anything else.
            _ => return self.base.request(request),
        };
        let len = width.bytes();
        let answer = if let Some(offset) = map::PLIC0.offset(addr, len) {
            let answer = match data {
                None => self.plic0.load(offset, width),
                Some(data) => self.plic0.store(offset, width, data).map(|()| 0),
            };
            self.notify();
            answer
        } else if let Some(offset) = map::DISK0.offset(addr, len) {
            match data {
                None => self.disk0.load(offset, width),
                Some(data) => self.disk0.store(offset, width, data).map(|()| 0),
            }
        } else {
            return self.base.request(request);
        }?;
        Ok(data.map_or(Response::Load(answer), |_| Response::StoreDone))
    }
}

#[cfg(test)]
mod tests;
