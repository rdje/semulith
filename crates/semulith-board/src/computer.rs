//! `computer-lab-v0`: a board that keeps something and talks to others, for one `rv64gc-lab-v0` hart.
//!
//! [`Computer`] is the environment that board's definition describes
//! (`profiles/computer-lab-v0/board.sexp`, under contract `rv64gc-lab-env-v7`). It is a
//! [`Virtboard`] with an interrupt controller, a disk and a network card (`D-COMP-LIKE-VIRTBOARD`).
//! The serial port, the disk and the card interrupt the hart through the controller, and the disk and
//! the card read and write RAM by themselves. [`map`] is generated from that definition.
//!
//! Between two steps of the hart, in this order: the clock ticks, the disk works if it is time, the
//! card sends a packet if it is time, what arrives now is received, the devices' lines reach the
//! controller, and the hart is handed its inputs.
//!
//! The other end of the network is outside. [`Computer::bring`] says which packet arrives and when, and
//! [`Computer::take_sent`] tells what has left.
use crate::bus;
pub use crate::bus::{OutsideRam, Region};
use crate::plic::Plic;
use crate::virtboard::Virtboard;
pub use crate::virtboard::{Line, Stop, CLOCK_HZ};
use crate::virtio_blk::{self, Memory, VirtioBlk};
use crate::virtio_net::VirtioNet;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Request, Response};
use semulith_core::exec_rv64gc::{HartObserver, NoHartObserver};
use semulith_core::inputs::Inputs;
use semulith_core::state_rv64gc::ArchitecturalState;
use wire::Wire;
pub use wire::{NotOnTheWire, Passage, WIRE_TICKS};

mod wire;

/// The board's address map and the wiring of its interrupts, generated from its definition.
pub mod map {
    use super::Region;
    use crate::plic::Shape;
    use crate::registers::*;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/profiles/computer-lab-v0/map.rs"
    ));
}

/// The ticks from one look of the disk at its queue to the next (`D-COMP-DISK-TIME`).
pub const DISK_TICKS: u64 = 1_000;

/// The ticks from one look of the network card at its queue to the next (`D-COMP-NET-TIME`).
pub const NET_TICKS: u64 = 1_000;

/// The network card's Ethernet address (`D-COMP-NET-OFFER`). Its second bit says that no manufacturer
/// has given it out.
pub const NET0_ADDRESS: [u8; 6] = [0x02, b'S', b'E', b'M', b'L', 0x01];

/// The controller's contexts, as the board numbers them (`D-COMP-PLIC-SHAPE`).
const MACHINE: usize = 0;
const SUPERVISOR: usize = 1;

/// When a device next looks at its queue: a fixed time after it was notified, and again and again.
struct Turn {
    whole: u64,
    left: u64,
}

carried!(Turn { whole, left });

impl Turn {
    fn every(whole: u64) -> Self {
        Self { whole, left: whole }
    }

    /// One tick has passed. Returns whether the device looks at its queue now.
    fn comes(&mut self, notified: bool) -> bool {
        self.left = if notified { self.left - 1 } else { self.whole };
        let comes = self.left == 0;
        if comes {
            self.left = self.whole;
        }
        comes
    }
}

/// The board after its cold reset, and as a run leaves it.
pub struct Computer {
    base: Virtboard,
    plic0: Plic,
    disk0: VirtioBlk,
    disk_turn: Turn,
    net0: VirtioNet,
    net_turn: Turn,
    wire: Wire,
    /// Ticks since the reset. `mtime` is the same as long as no program writes to it.
    now: u64,
    /// The levels of the lines of the serial port, the disk and the network card, as the controller has
    /// them.
    lines: [bool; 3],
    /// The controller's notifications, for machine and for supervisor mode.
    external: [bool; 2],
}

carried!(Computer {
    base,
    plic0,
    disk0,
    disk_turn,
    net0,
    net_turn,
    wire,
    now,
    lines,
    external
});

impl Computer {
    /// The board after a cold reset, with `serial_input` recorded as what the console will receive.
    /// What is on `disk0` stays, stable or not, and the rest of it is reset too (`D-COMP-RESET`).
    /// Nothing is on the wire.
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
            disk_turn: Turn::every(DISK_TICKS),
            net0: VirtioNet::new(NET0_ADDRESS),
            net_turn: Turn::every(NET_TICKS),
            wire: Wire::default(),
            now: 0,
            lines: [false; 3],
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
        self.now += 1;
        let mut port = Port {
            board: &mut self.base,
            hart,
        };
        if self.disk_turn.comes(self.disk0.is_notified()) {
            self.disk0.serve(&mut port);
        }
        if self.net_turn.comes(self.net0.is_notified()) {
            let sent = self.net0.send(&mut port);
            let tick = self.now;
            self.wire
                .sent
                .extend(sent.map(|packet| Passage { tick, packet }));
        }
        while let Some(packet) = self.wire.arrival(self.now) {
            self.net0.receive(&mut port, &packet);
        }
        let lines = [
            self.base.uart0().interrupt(),
            self.disk0.interrupts(),
            self.net0.interrupts(),
        ];
        if lines != self.lines {
            self.lines = lines;
            self.plic0.drive(map::UART0_SOURCE, lines[0]);
            self.plic0.drive(map::DISK0_SOURCE, lines[1]);
            self.plic0.drive(map::NET0_SOURCE, lines[2]);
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

    /// The board that this one is, but for its interrupt controller, its disk and its network card: the
    /// serial line, the timer block and the test device.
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

    /// The network card, for what it noted.
    #[must_use]
    pub fn net0(&self) -> &VirtioNet {
        &self.net0
    }

    /// The board's time: ticks since its reset. No program can change it.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.now
    }

    /// The ticks until the next packet arrives, if one is on its way.
    #[must_use]
    pub fn packet_in(&self) -> Option<u64> {
        self.wire.due().map(|tick| tick - self.now)
    }

    /// `passage` is on its way to the board. Packets that arrive in the same tick do so in the order in
    /// which they were brought.
    ///
    /// # Errors
    /// [`NotOnTheWire`], and nothing arrives.
    pub fn bring(&mut self, passage: Passage) -> Result<(), NotOnTheWire> {
        self.wire.bring(passage, self.now)
    }

    /// What the network card has sent and nobody has taken.
    #[must_use]
    pub fn sent(&self) -> &[Passage] {
        &self.wire.sent
    }

    /// What the network card has sent since this was last asked.
    pub fn take_sent(&mut self) -> Vec<Passage> {
        std::mem::take(&mut self.wire.sent)
    }

    /// The serial line brings `characters` too, after what it still has to bring.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.base.type_in(characters);
    }

    /// Nothing is under way outside the hart but time: neither the disk nor the network card has anything
    /// to look at, no packet is on its way, and nothing is due on the serial line. Until the guest or
    /// somebody outside begins something, none of the three interrupts.
    #[must_use]
    pub fn rests(&self) -> bool {
        !self.disk0.is_notified()
            && !self.net0.is_notified()
            && self.wire.due().is_none()
            && self.base.uart0().rests()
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
    /// start. The disk has its power: [`VirtioBlk::power_off`] takes it (`D-COMP-DISK-POWER`). A packet
    /// that is on its way is lost (`D-COMP-NET-WIRE`).
    #[must_use]
    pub fn into_parts(mut self) -> (Vec<u8>, VirtioBlk) {
        (self.base.take_input(), self.disk0)
    }
}

/// RAM as the disk and the network card reach it. The hart hears of every write
/// (`D-COMP-DEVICE-MEMORY`).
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
        } else if let Some(offset) = map::NET0.offset(addr, len) {
            match data {
                None => self.net0.load(offset, width),
                Some(data) => self.net0.store(offset, width, data).map(|()| 0),
            }
        } else {
            return self.base.request(request);
        }?;
        Ok(data.map_or(Response::Load(answer), |_| Response::StoreDone))
    }
}

#[cfg(test)]
mod tests;
