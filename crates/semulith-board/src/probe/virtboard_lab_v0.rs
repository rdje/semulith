//! `virtboard-lab-v0` as the judge sees it: its probes, the board, and each device alone.
use super::*;
use crate::clint::Clint;
use crate::finisher::Finisher;
use crate::tl16c550c::{half_bits, Frame, Tl16c550c, BI, CTS, DCD, DSR, FIFO_DEPTH};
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

    fn tick(&mut self) {
        Virtboard::tick(self);
    }

    fn asked(&self) -> Option<Ask> {
        self.test0().asked()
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
struct Wired {
    part: Tl16c550c,
    arrives: VecDeque<u8>,
    sent: Vec<u8>,
    /// The part of an input clock cycle that has passed, in units of 1 / (10 MHz * 3,686,400 Hz).
    passed: u64,
    /// The periods of the baud generator's output until the present character time has passed.
    periods: u64,
}

impl Wired {
    fn new(arrives: &[u8]) -> Self {
        let mut part = Tl16c550c::new();
        // The lines are active when the reset ends, so none of them has changed.
        part.drive(CTS | DSR | DCD);
        part.master_reset();
        Self {
            periods: lasts(&part),
            part,
            arrives: arrives.iter().copied().collect(),
            sent: Vec::new(),
            passed: 0,
        }
    }
}

/// How long a character takes: sixteen periods of the baud generator's output for each of its bits.
fn lasts(part: &Tl16c550c) -> u64 {
    u64::from(half_bits(part.format())) * 8
}

impl Wired {
    /// The terminal reads what is sent in the part's own format. A break shows nothing.
    fn transmit(&mut self) {
        let format = self.part.format();
        if let Some(frame) = self.part.character_time() {
            let (character, errors) = frame.received(format);
            if errors & BI == 0 {
                self.sent.push(character);
            }
        }
    }
}

impl Device for Wired {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match (width, data) {
            (AccessWidth::B, None) => Ok(Response::Load(self.part.load(offset as u8).into())),
            (AccessWidth::B, Some(data)) => {
                self.part.store(offset as u8, data as u8);
                Ok(Response::StoreDone)
            }
            _ => Err(Failure::AccessFault),
        }
    }

    fn tick(&mut self) {
        self.passed += 3_686_400;
        if self.passed < 10_000_000 {
            return;
        }
        self.passed -= 10_000_000;
        self.periods -= self.part.clock(1);
        if self.periods > 0 {
            return;
        }
        self.transmit();
        if self.part.has_a_place() {
            if let Some(character) = self.arrives.pop_front() {
                self.part.arrive(Frame::new(character, self.part.format()));
            }
        }
        (self.passed, self.periods) = (0, lasts(&self.part));
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        for _ in 0..=FIFO_DEPTH {
            self.transmit();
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

    fn tick(&mut self) {
        Clint::tick(self, 1);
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
