//! `computer-lab-v0` as the judge sees it: its probes and the second board's, the board, and each
//! device alone.
use super::virtboard_lab_v0::{self, Wired};
use super::*;
use crate::bus::OutsideRam;
use crate::clint::Clint;
use crate::computer::{map, Computer, Passage};
use crate::finisher::Finisher;
use crate::plic::Plic;
use crate::virtio_blk::{Memory, VirtioBlk};
use crate::virtio_net::VirtioNet;
use std::collections::VecDeque;

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../generated/profiles/computer-lab-v0/probes.rs"
));

/// The board, its probes and its parts.
pub const SUBJECT: Subject = Subject {
    board: BOARD,
    processor: PROCESSOR,
    contract: CONTRACT,
    ram: map::RAM0,
    devices: DEVICES,
    probes: PROBES,
    // Whatever the second board has is here too, at the same addresses (`D-COMP-LIKE-VIRTBOARD`).
    shared: virtboard_lab_v0::SUBJECT.probes,
    new: |probe| {
        let disk = VirtioBlk::new(probe.disk[0].image());
        let mut board = Computer::new(probe.serial_input, disk);
        // An image that does not fit leaves RAM empty, and the first fetch reports it.
        let _ = board.load_image(map::RAM0.base, probe.image);
        for (tick, packet) in probe.network[0].iter().copied() {
            let packet = packet.to_vec();
            // The generator has looked at the order and the lengths.
            board
                .bring(Passage { tick, packet })
                .expect("the list is in order");
        }
        Box::new(board)
    },
    device: |probe, place| match place {
        Place::Uart0 => Some(Box::new(Wired::new(probe.serial_input))),
        Place::Clint0 => Some(Box::new(Clint::new(1))),
        Place::Test0 => Some(Box::new(Finisher::new())),
        Place::Plic0 => Some(Box::new(Plic::new(map::PLIC0_SHAPE))),
        Place::Disk0 => Some(Box::new(Timed {
            disk: VirtioBlk::new(probe.disk[0].image()),
            looks: Looks(LOOK),
        })),
        Place::Net0 => Some(Box::new(Wireless {
            card: VirtioNet::new(ADDRESS),
            looks: Looks(LOOK),
            now: 0,
            arrives: probe.network[0].iter().copied().collect(),
            sent: Vec::new(),
        })),
        _ => None,
    },
};

/// The ticks from one look of the disk at its queue to the next (`D-COMP-DISK-TIME`), and of the network
/// card at the one that sends (`D-COMP-NET-TIME`), written here and not read from the board, which must
/// keep to it.
const LOOK: u64 = 1_000;

/// The network card's own address (`D-COMP-NET-OFFER`), written here for the same reason.
const ADDRESS: [u8; 6] = [0x02, 0x53, 0x45, 0x4D, 0x4C, 0x01];

/// The ticks until a device looks at its queue, while it has been notified.
struct Looks(u64);

impl Looks {
    /// One more tick: whether it looks now.
    fn now(&mut self, is_notified: bool) -> bool {
        self.0 = if is_notified { self.0 - 1 } else { LOOK };
        if self.0 > 0 {
            return false;
        }
        self.0 = LOOK;
        true
    }
}

impl Board for Computer {
    fn inputs(&self) -> Inputs {
        Computer::inputs(self)
    }

    fn tick(&mut self, hart: &mut ArchitecturalState) {
        self.between(hart);
    }

    fn asked(&self) -> Option<Ask> {
        self.base().test0().asked()
    }

    fn ram(&self, addr: u64, out: &mut [u8]) -> bool {
        self.read_ram(addr, out).is_ok()
    }

    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        match place {
            Place::Uart0 => vec![self.console().to_vec()],
            Place::Disk0 => vec![self.disk0().clone().power_off()],
            Place::Net0 => {
                let sent = self.take_sent().into_iter();
                sent.map(|it| passage(it.tick, &it.packet)).collect()
            }
            _ => Vec::new(),
        }
    }
}

impl Device for Plic {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.load(offset, width).map(Response::Load),
            Some(data) => {
                self.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn inputs(&self) -> Option<Inputs> {
        Some(Inputs {
            machine_external: self.notifies(0),
            supervisor_external: self.notifies(1),
            ..Inputs::default()
        })
    }

    fn drives(&self) -> &'static [Line] {
        &[Line::MachineExternal, Line::SupervisorExternal]
    }

    fn hear(&mut self, place: Place, high: bool) {
        // The numbers of `D-COMP-PLIC-SHAPE`, written here for the same reason.
        match place {
            Place::Disk0 => self.drive(1, high),
            Place::Net0 => self.drive(2, high),
            Place::Uart0 => self.drive(10, high),
            _ => {}
        }
    }
}

/// The disk on a clock of the judge's own.
struct Timed {
    disk: VirtioBlk,
    looks: Looks,
}

/// The judge's RAM as the disk reaches it: what it writes is kept apart, and read back before what was there.
pub(super) struct Reached<'a> {
    pub(super) ram: &'a Kept,
    pub(super) written: Vec<(u64, Vec<u8>)>,
}

impl Memory for Reached<'_> {
    fn holds(&self, addr: u64, len: u64) -> bool {
        in_ram(map::RAM0, addr, len)
    }

    fn read(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        if !in_ram(map::RAM0, addr, out.len() as u64) {
            return Err(OutsideRam);
        }
        for (byte, at) in out.iter_mut().zip(addr..) {
            let own = self.written.iter().rev();
            let own = own.filter(|(from, _)| *from <= at);
            let own = own.filter_map(|(from, bytes)| bytes.get((at - from) as usize));
            let kept = || self.ram.get(&at).copied();
            *byte = own.copied().next().or_else(kept).unwrap_or(0);
        }
        Ok(())
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam> {
        if !in_ram(map::RAM0, addr, bytes.len() as u64) {
            return Err(OutsideRam);
        }
        self.written.push((addr, bytes.to_vec()));
        Ok(())
    }
}

impl Device for Timed {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.disk.load(offset, width).map(Response::Load),
            Some(data) => {
                self.disk.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn tick(&mut self, ram: &Kept) -> Vec<(u64, Vec<u8>)> {
        if !self.looks.now(self.disk.is_notified()) {
            return Vec::new();
        }
        let mut memory = Reached {
            ram,
            written: Vec::new(),
        };
        self.disk.serve(&mut memory);
        memory.written
    }

    fn line(&self) -> Option<bool> {
        Some(self.disk.interrupts())
    }

    /// The power goes, and what is left is what was stable.
    fn output(&mut self) -> Vec<Vec<u8>> {
        vec![self.disk.clone().power_off()]
    }
}

/// The network card on a clock of the judge's own, with a wire that brings what the list names.
struct Wireless {
    card: VirtioNet,
    looks: Looks,
    now: u64,
    arrives: VecDeque<(u64, &'static [u8])>,
    sent: Vec<Vec<u8>>,
}

impl Device for Wireless {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.card.load(offset, width).map(Response::Load),
            Some(data) => {
                self.card.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn tick(&mut self, ram: &Kept) -> Vec<(u64, Vec<u8>)> {
        self.now += 1;
        let mut memory = Reached {
            ram,
            written: Vec::new(),
        };
        if self.looks.now(self.card.is_notified()) {
            let sent = self.card.send(&mut memory);
            self.sent
                .extend(sent.map(|packet| passage(self.now, &packet)));
        }
        while self
            .arrives
            .front()
            .is_some_and(|(after, _)| *after == self.now)
        {
            let (_, packet) = self.arrives.pop_front().expect("it is there");
            self.card.receive(&mut memory, packet);
        }
        memory.written
    }

    fn line(&self) -> Option<bool> {
        Some(self.card.interrupts())
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        self.sent.clone()
    }
}
