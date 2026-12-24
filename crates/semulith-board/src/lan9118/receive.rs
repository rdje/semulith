//! The receive side: which frames the MAC accepts, and the two FIFOs they wait in (§3.13).
use super::frame;
use std::collections::VecDeque;

/// `MAC_CR` bit 31, `RXALL`: pass frames that fail the filter, marked as failed.
const EVERYTHING: u32 = 1 << 31;
/// `MAC_CR` bit 19, `MCPAS`: accept every multicast frame.
const EVERY_MULTICAST: u32 = 1 << 19;
/// `MAC_CR` bit 18, `PRMS`: accept every frame.
const PROMISCUOUS: u32 = 1 << 18;
/// `MAC_CR` bit 17, `INVFILT`: accept what the perfect filter would refuse.
const INVERSE: u32 = 1 << 17;
/// `MAC_CR` bit 16, `PASSBAD`: accept runt frames.
const RUNTS: u32 = 1 << 16;
/// `MAC_CR` bit 15, `HO`: the hash table filters physical addresses as well.
const HASH_ONLY: u32 = 1 << 15;
/// `MAC_CR` bit 13, `HPFILT`: the hash table filters multicast addresses.
const HASH_MULTICAST: u32 = 1 << 13;
/// `MAC_CR` bit 11, `BCAST`: refuse broadcast frames.
const NO_BROADCAST: u32 = 1 << 11;
/// `MAC_CR` bit 8, `PADSTR`: strip the fill and the check sequence of a short 802.3 frame.
const STRIP: u32 = 1 << 8;

/// Status bit 30: the frame failed the address filter.
const FILTER_FAILED: u32 = 1 << 30;
/// Status bit 15: one of bits 11, 7, 6 and 1 is set.
const ERROR: u32 = 1 << 15;
/// Status bit 13: a broadcast frame.
const BROADCAST: u32 = 1 << 13;
/// Status bit 12: an 802.3 frame whose length field does not match its data.
const WRONG_LENGTH: u32 = 1 << 12;
/// Status bit 11: a frame shorter than 64 bytes.
const RUNT: u32 = 1 << 11;
/// Status bit 10: a multicast frame.
const MULTICAST: u32 = 1 << 10;
/// Status bit 7: a frame longer than Ethernet allows.
const TOO_LONG: u32 = 1 << 7;
/// Status bit 5: bytes 12 and 13 are a type, not a length.
const TYPED: u32 = 1 << 5;
/// Status bit 4: a frame longer than 2048 bytes, which expired the receive watchdog.
pub(super) const WATCHDOG: u32 = 1 << 4;
/// Status bit 1: the check sequence is wrong.
const WRONG_CHECK: u32 = 1 << 1;

/// Bytes before the data: two addresses, and the length or type.
const HEADER: usize = 14;
/// The least data a frame carries; a shorter payload is filled up to it.
const LEAST_DATA: usize = 46;
/// The largest length bytes 12 and 13 can state; above it they are a type.
const LARGEST_LENGTH: usize = 1500;

/// The MAC registers that decide what is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Filter {
    /// `MAC_CR`.
    pub control: u32,
    /// `ADDRL` and `ADDRH`, in the order the bytes are received (Table 5-7).
    pub address: [u8; 6],
    /// `HASHH` above `HASHL`.
    pub hash: u64,
    /// The frame is one of flow control's, and `FCPASS` has its status say that it passed. That
    /// decides nothing about which frames the host gets (§5.4.8).
    pub control_frame: bool,
    /// `VLAN1` and `VLAN2`.
    pub tags: [u16; 2],
}

impl Filter {
    /// Whether the frame for `destination` passes (Table 3-1, §3.4).
    pub fn accepts(&self, destination: [u8; 6]) -> bool {
        let is = |mode: u32| self.control & mode != 0;
        let group = destination[0] & 1 != 0;
        if is(PROMISCUOUS) {
            return true;
        }
        if destination == [0xFF; 6] {
            return !is(NO_BROADCAST);
        }
        if group && is(EVERY_MULTICAST) {
            return true;
        }
        if is(HASH_ONLY) || (group && is(HASH_MULTICAST)) {
            return (self.hash >> frame::hash_index(&destination)) & 1 != 0;
        }
        // Inverse filtering exists only where every address is filtered perfectly.
        let inverse = is(INVERSE) && !is(HASH_MULTICAST);
        (destination == self.address) != inverse
    }

    /// What the MAC hands to the FIFOs for `frame`: its bytes and its status word. `None` when
    /// it takes no notice of the frame.
    pub fn receive(&self, mut frame: Vec<u8>) -> Option<(Vec<u8>, u32)> {
        let is = |mode: u32| self.control & mode != 0;
        let runt = frame.len() < frame::SHORTEST;
        if runt && !is(RUNTS) {
            return None;
        }
        let destination = frame.first_chunk::<6>().copied();
        let accepted = destination.is_some_and(|address| self.accepts(address));
        if !accepted && !is(EVERYTHING) {
            return None;
        }
        let passed = accepted || self.control_frame;
        let mut status = if passed { 0 } else { FILTER_FAILED };
        status |= match destination {
            Some([0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]) => BROADCAST,
            Some([first, ..]) if first & 1 != 0 => MULTICAST,
            _ => 0,
        };
        let watchdog = frame.len() > 2048;
        if watchdog {
            status |= WATCHDOG;
        }
        // The CRC bit is not valid in a runt or after a watchdog time-out: it stays clear.
        if runt {
            status |= RUNT;
        } else if !watchdog && !frame::is_intact(&frame) {
            status |= WRONG_CHECK;
        }
        if let Some(&[high, low]) = frame.get(HEADER - 2..HEADER) {
            let kind = u16::from_be_bytes([high, low]);
            let stated = usize::from(kind);
            // A tag is a type. A register at zero, its reset value, names none.
            let longest = if stated > LARGEST_LENGTH && self.tags.contains(&kind) {
                1522
            } else {
                1518
            };
            if frame.len() > longest {
                status |= TOO_LONG;
            }
            if stated > LARGEST_LENGTH {
                status |= TYPED;
            } else {
                let data = frame.len().saturating_sub(HEADER + frame::CHECK);
                // A sender fills short data up; a runt can still have the length it states.
                if data != stated && data != stated.max(LEAST_DATA) {
                    status |= WRONG_LENGTH;
                }
                if is(STRIP) && stated < LEAST_DATA {
                    frame.truncate(HEADER + stated);
                }
            }
        }
        if status & (RUNT | TOO_LONG | WRONG_CHECK) != 0 {
            status |= ERROR;
        }
        status |= (frame.len() as u32) << 16;
        Some((frame, status))
    }
}

/// How the host has asked for frames to be laid out in the words it reads (`RX_CFG`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    /// Bytes before the first byte of the frame.
    offset: usize,
    /// Words the whole transfer is a multiple of.
    boundary: usize,
}

impl Layout {
    /// The layout `RX_CFG` selects. The reserved alignment is taken as four bytes.
    fn of(configuration: u32) -> Self {
        Self {
            offset: ((configuration >> 8) & 31) as usize,
            boundary: match configuration >> 30 {
                1 => 4,
                2 => 8,
                _ => 1,
            },
        }
    }

    /// The words a frame of `length` bytes takes.
    fn words(self, length: usize) -> usize {
        (self.offset + length)
            .div_ceil(4)
            .next_multiple_of(self.boundary)
    }
}

/// The frame at the head of the data FIFO, partly read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reading {
    layout: Layout,
    /// Words read so far.
    words: usize,
}

/// The data FIFO and the status FIFO.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Fifos {
    frames: VecDeque<Vec<u8>>,
    head: Option<Reading>,
    status: VecDeque<u32>,
}

impl Fifos {
    /// Queue a received frame and its status word.
    pub fn push(&mut self, frame: Vec<u8>, status: u32) {
        self.frames.push_back(frame);
        self.status.push_back(status);
    }

    /// Bytes of the data FIFO in use: each frame's length rounded up to a word, less what the
    /// host has read of the first (§5.3.11). Offset and end padding take none.
    pub fn used(&self) -> u32 {
        let whole: usize = self
            .frames
            .iter()
            .map(|f| f.len().next_multiple_of(4))
            .sum();
        (whole - self.read_of_head()) as u32
    }

    /// Bytes of the first frame's space that the host has read.
    fn read_of_head(&self) -> usize {
        match (self.head, self.frames.front()) {
            (Some(reading), Some(frame)) => (reading.words * 4)
                .saturating_sub(reading.layout.offset / 4 * 4)
                .min(frame.len().next_multiple_of(4)),
            _ => 0,
        }
    }

    /// Words in the status FIFO.
    pub fn statuses(&self) -> u32 {
        self.status.len() as u32
    }

    /// The oldest status word, left in place.
    pub fn peek_status(&self) -> Option<u32> {
        self.status.front().copied()
    }

    /// The oldest status word, taken.
    pub fn pop_status(&mut self) -> Option<u32> {
        self.status.pop_front()
    }

    /// How far the first frame is read. `configuration` lays it out when its first word is read.
    fn reading(&self, configuration: u32) -> Reading {
        self.head.unwrap_or_else(|| Reading {
            layout: Layout::of(configuration),
            words: 0,
        })
    }

    /// The next word of the data FIFO, left in place. Bytes that are not the frame's read zero.
    pub fn peek_word(&self, configuration: u32) -> Option<u32> {
        let frame = self.frames.front()?;
        let reading = self.reading(configuration);
        let first = reading.words * 4;
        let byte = |at: usize| {
            let at = at.checked_sub(reading.layout.offset)?;
            frame.get(at).copied()
        };
        let word = [0, 1, 2, 3].map(|lane| byte(first + lane).unwrap_or(0));
        Some(u32::from_le_bytes(word))
    }

    /// Take that word. Returns whether there was one.
    pub fn take_word(&mut self, configuration: u32) -> bool {
        let Some(frame) = self.frames.front() else {
            return false;
        };
        let mut reading = self.reading(configuration);
        reading.words += 1;
        if reading.words >= reading.layout.words(frame.len()) {
            self.skip_frame();
        } else {
            self.head = Some(reading);
        }
        true
    }

    /// Drop what is left of the first frame in the data FIFO. Its status word stays.
    pub fn skip_frame(&mut self) {
        self.frames.pop_front();
        self.head = None;
    }

    /// Whether a fast-forward is allowed: four words or more of the first frame are left.
    pub fn may_skip(&self) -> bool {
        self.frames
            .front()
            .is_some_and(|f| f.len().next_multiple_of(4) - self.read_of_head() >= 16)
    }
}
