//! `netboard-lab-v0` as the judge sees it: its probes, the board, and each device alone.
use super::*;
use crate::lan9118::Lan9118;
use crate::netboard::{map, Netboard};
use crate::uart::Uart;

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../generated/profiles/netboard-lab-v0/probes.rs"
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
        let mut board = Netboard::new(probe.serial_input, &frames(probe));
        // An image that does not fit leaves RAM empty, and the first fetch reports it.
        let _ = board.load_image(map::RAM0.base, probe.image);
        Box::new(board)
    },
    device: |probe, place| match place {
        Place::Uart0 => Some(Box::new(Uart::new(probe.serial_input))),
        Place::Eth0 => Some(Box::new(Lan9118::new(&frames(probe)))),
        _ => None,
    },
};

fn frames(probe: &Probe) -> Vec<Vec<u8>> {
    probe.arrives.iter().map(|frame| frame.to_vec()).collect()
}

/// Time does nothing to this board, and it drives no level.
impl Board for Netboard {
    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        match place {
            Place::Uart0 => vec![self.console().to_vec()],
            Place::Eth0 => self.network().to_vec(),
            _ => Vec::new(),
        }
    }
}

impl Device for Uart {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.load(offset, width).map(Response::Load),
            Some(data) => {
                self.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        vec![self.finish().to_vec()]
    }
}

impl Device for Lan9118 {
    fn answer(&mut self, offset: u64, width: AccessWidth, data: Option<u64>) -> Answer {
        match data {
            None => self.load(offset, width).map(Response::Load),
            Some(data) => {
                self.store(offset, width, data)?;
                Ok(Response::StoreDone)
            }
        }
    }

    fn output(&mut self) -> Vec<Vec<u8>> {
        self.finish().to_vec()
    }
}
