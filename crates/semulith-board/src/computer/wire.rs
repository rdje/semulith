//! The wire between the board's network card and whoever is at its other end (`D-COMP-NET-WIRE`).
//!
//! The board holds what still arrives and what has left, each packet with its tick, and does nothing else
//! with them. Who answers, and what, is decided outside. A run is therefore the same whenever the same
//! packets arrive at the same ticks.
use std::collections::VecDeque;

/// The least time that a packet needs from one end of the wire to the other.
///
/// Whoever runs the board may let it run that long without looking at what it has sent: no answer to it
/// can be due before then.
pub const WIRE_TICKS: u64 = 1_000;

/// A packet at the board's end of the wire: it leaves the board, or reaches it, as the board's time comes
/// to `tick`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passage {
    /// Ticks since the board's reset ([`super::Computer::now`]).
    pub tick: u64,
    /// An Ethernet frame, from its destination address to the end of its data.
    pub packet: Vec<u8>,
}

carried!(Passage { tick, packet });

/// Why a packet cannot arrive as asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotOnTheWire {
    /// Its tick has passed, or another packet is on its way that arrives later.
    TooLate,
    /// It is not between 14 and 1514 bytes long.
    NoFrame,
}

/// Both directions of the wire, as the board has them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wire {
    arriving: VecDeque<Passage>,
    pub(crate) sent: Vec<Passage>,
}

carried!(Wire { arriving, sent });

impl Wire {
    /// The tick of the next arrival.
    pub(crate) fn due(&self) -> Option<u64> {
        self.arriving.front().map(|passage| passage.tick)
    }

    /// The packet that arrives as the time comes to `now`.
    pub(crate) fn arrival(&mut self, now: u64) -> Option<Vec<u8>> {
        self.due().filter(|tick| *tick == now)?;
        self.arriving.pop_front().map(|passage| passage.packet)
    }

    /// `passage` is on its way to the board, whose time is `now`.
    pub(crate) fn bring(&mut self, passage: Passage, now: u64) -> Result<(), NotOnTheWire> {
        if !crate::virtio_net::PACKET.contains(&(passage.packet.len() as u64)) {
            return Err(NotOnTheWire::NoFrame);
        }
        let last = self.arriving.back().map_or(now + 1, |last| last.tick);
        if passage.tick < last {
            return Err(NotOnTheWire::TooLate);
        }
        self.arriving.push_back(passage);
        Ok(())
    }
}
