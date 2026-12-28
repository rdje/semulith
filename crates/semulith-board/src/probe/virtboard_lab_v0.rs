//! `virtboard-lab-v0` as the judge sees it: its probes, the board, and each device alone.
use super::*;
use crate::clint::Clint;
use crate::finisher::Finisher;
use crate::tl16c550c::{Frame, Tl16c550c, CTS, DCD, DLAB, DSR, LCR};
use crate::virtboard::{map, Virtboard};
use std::collections::VecDeque;

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../generated/profiles/virtboard-lab-v0/probes.rs"
));

/// The board, its probes and its parts.
pub const SUBJECT: Subject = Subject {
    board: BOARD,
    processor: PROCESSOR,
    contract: CONTRACT,
    ram: map::RAM0,
    devices: DEVICES,
    probes: PROBES,
    shared: &[],
    new: |probe| {
        let mut board = Virtboard::new(probe.serial_input);
        // An image that does not fit leaves RAM empty, and the first fetch reports it.
        let _ = board.load_image(map::RAM0.base, probe.image);
        Box::new(board)
    },
    device: |probe, place| match place {
        Place::Uart0 => Some(Box::new(Wired::new(probe.serial_input))),
        Place::Clint0 => Some(Box::new(Clint::new(1))),
        Place::Test0 => Some(Box::new(Finisher::new())),
        _ => None,
    },
};

impl Board for Virtboard {
    fn inputs(&self) -> Inputs {
        Virtboard::inputs(self)
    }

    fn tick(&mut self, _: &mut ArchitecturalState) {
        Virtboard::tick(self);
    }

    fn asked(&self) -> Option<Ask> {
        self.test0().asked()
    }

    fn ram(&self, addr: u64, out: &mut [u8]) -> bool {
        self.read_ram(addr, out).is_ok()
    }

    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        match place {
            Place::Uart0 => vec![self.console().to_vec()],
            _ => Vec::new(),
        }
    }
}

/// The serial port on a line of the judge's own (`D-VIRT-UART-WIRE`). The board's line belongs to
/// the board, so a fault in it must not mislead both.
pub(super) struct Wired {
    part: Tl16c550c,
    arrives: VecDeque<u8>,
    /// The guest has set a format.
    ready: bool,
    /// The character on its way to the part, and the periods since it began.
    sending: Option<(Frame, u16)>,
    /// The character on its way from the part: the levels in the middle of its bits so far, the
    /// periods since it began, and how many bits it has.
    hearing: Option<(u16, u16, u16)>,
    sent: Vec<u8>,
    /// The part of an input clock cycle that has passed, in units of 1 / (10 MHz * 3,686,400 Hz).
    passed: u64,
}

impl Wired {
    pub(super) fn new(arrives: &[u8]) -> Self {
        let mut part = Tl16c550c::new();
        // The lines are active when the reset ends, so none of them has changed.
        part.drive(CTS | DSR | DCD);
        part.master_reset();
        Self {
            part,
            arrives: arrives.iter().copied().collect(),
            ready: false,
            sending: None,
            hearing: None,
            sent: Vec::new(),
            passed: 0,
        }
    }

    /// One period of the baud generator's output has ended: a sixteenth of a bit time.
    fn period(&mut self) {
        self.sending = self
            .sending
            .map(|(frame, since)| (frame, since + 1))
            .filter(|(frame, since)| *since < 8 * u16::from(frame.half_bits()));
        let Some((levels, since, bits)) = &mut self.hearing else {
            return;
        };
        *since += 1;
        if *since % 16 != 8 {
            return;
        }
        *levels |= u16::from(self.part.line_out()) << (*since / 16);
        if *since / 16 == *bits {
            // The start bit is the lowest. A terminal shows a character that has its stop bit.
            if *levels >> *bits == 1 {
                self.sent.push((*levels >> 1) as u8 & (0xFF >> (9 - *bits)));
            }
            self.hearing = None;
        }
    }

    /// What begins now: a character to the part, if it has room, and one from it.
    fn look(&mut self) {
        if self.ready && self.sending.is_none() && self.part.has_a_place() {
            let format = self.part.format();
            let next = self.arrives.pop_front();
            self.sending = next.map(|character| (Frame::new(character, format), 0));
        }
        let marks = |(frame, since): (Frame, u16)| frame.marks((since / 8) as u8);
        self.part.line_in(self.sending.is_none_or(marks));
        if self.hearing.is_none() && !self.part.line_out() {
            // The judge's programs use no parity.
            self.hearing = Some((0, 0, 6 + u16::from(self.part.format() & 3)));
        }
    }

    /// One cycle of the input clock.
    fn cycle(&mut self) {
        if self.part.clock(1) == 1 {
            self.period();
        }
        self.look();
    }
}

impl Device for Wired {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        let address = offset as u8;
        let answer = match (width, data) {
            (AccessWidth::B, None) => Response::Load(self.part.load(address).into()),
            (AccessWidth::B, Some(data)) => {
                self.part.store(address, data as u8);
                self.ready |= address % 8 == LCR && data as u8 & DLAB == 0;
                Response::StoreDone
            }
            _ => return Err(Failure::AccessFault),
        };
        self.look();
        Ok(answer)
    }

    fn tick(&mut self, _: &Kept) -> Vec<(u64, Vec<u8>)> {
        self.passed += 3_686_400;
        if self.passed >= 10_000_000 {
            self.passed -= 10_000_000;
            self.cycle();
        }
        Vec::new()
    }

    fn line(&self) -> Option<bool> {
        Some(self.part.interrupt())
    }

    /// The run is over, and what the part still holds comes out.
    fn output(&mut self) -> Vec<Vec<u8>> {
        while self.part.sends() || self.hearing.is_some() {
            self.cycle();
        }
        vec![self.sent.clone()]
    }
}

impl Device for Clint {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.load(offset, width).map(Response::Load),
            Some(data) => {
                self.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn tick(&mut self, _: &Kept) -> Vec<(u64, Vec<u8>)> {
        Clint::tick(self, 1);
        Vec::new()
    }

    fn drives(&self) -> &'static [Line] {
        &[Line::MachineSoftware, Line::MachineTimer]
    }

    fn inputs(&self) -> Option<Inputs> {
        Some(Inputs {
            machine_software: self.software_pending(0),
            machine_timer: self.timer_pending(0),
            time: Some(self.mtime()),
            ..Inputs::default()
        })
    }
}

impl Device for Finisher {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.load(offset, width).map(Response::Load),
            Some(data) => {
                self.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn asked(&self) -> Option<Ask> {
        Finisher::asked(self)
    }
}
