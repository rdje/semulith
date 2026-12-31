//! The memory watch unit of the nRF52833, MWU (product specification, §6.12), unit `nrf52833-mwu-lab-v0`: it makes an event when the
//! processor reads or writes at an address that a program watches.
//!
//! A program names four regions by their first and their last byte. Two more are fixed: together they have the devices, and a program
//! chooses among their parts of 4 KiB. The chip tells the unit of each access with [`Watch::sees`].
//!
//! An event can request the unit's own interrupt, as in every device, or the interrupt that no program can mask, the NMI.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its `board.sexp`; until one does,
//! the model does this:
//!
//! - `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says. `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FETCH`: an instruction that is fetched is a read.
//! - `DEBUGGER`: the accesses of a debugger make no event.
//! - `PARTLY`: an access is in a region if one of its bytes is.
//! - `BACKWARD`: a region whose last byte is before its first one has no byte at all.
//! - `LATE`: an access that was watched makes its event, although the watch ends in the two cycles until then.
//! - `NMI-BOTH`: an event that is enabled for both interrupts requests both.
use crate::nrf52_bus::{Block, Kind, Signals};

/// Offset of the events that request the NMI.
pub const NMIEN: u64 = 0x320;
/// Of those that a write enables for it.
pub const NMIENSET: u64 = 0x324;
/// Of those that a write disables for it.
pub const NMIENCLR: u64 = 0x328;
/// Of the parts of the first fixed region in which a write was seen. The next word has the reads, and the second region follows.
pub const SUBSTAT: u64 = 0x400;
/// Of what is watched. Its bits are those of the events.
pub const REGIONEN: u64 = 0x510;
/// Of what a write begins to watch.
pub const REGIONENSET: u64 = 0x514;
/// Of what a write watches no more.
pub const REGIONENCLR: u64 = 0x518;
/// Of the first byte of the first region. The next region is [`APART`] bytes further on.
pub const START: u64 = 0x600;
/// Of its last byte.
pub const END: u64 = 0x604;
/// Of the parts of the first fixed region that count. The two registers before it have no meaning yet.
pub const SUBS: u64 = 0x6C8;
/// From one region to the next.
pub const APART: u64 = 0x10;
/// The number of regions that a program names.
pub const REGIONS: usize = 4;
/// The number of the others.
pub const FIXED: usize = 2;

/// The number of the first event of the fixed regions.
const FIRST_FIXED: usize = 24;
/// Each region has two events.
const EVENTS: u32 = 0xFF | 0xF << FIRST_FIXED;
/// Where the memory for data begins in the address map, and where the devices do and end (Figure 3).
const MEMORY: u32 = 0x2000_0000;
const DEVICES: u32 = 0x4000_0000;
const BEHIND: u32 = 0x6000_0000;
/// The bytes of a fixed region, and of each of its 32 parts.
const FIXED_SIZE: u32 = 0x2_0000;
const PART: u32 = FIXED_SIZE / 32;

/// What is done at an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// A store.
    Write,
    /// A load.
    Read,
    /// An instruction is fetched.
    Fetch,
}

/// Who does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The processor, for its program.
    Processor,
    /// A device that moves a buffer by itself.
    EasyDma,
    /// Somebody at the debug port.
    Debugger,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Region {
    first: u32,
    last: u32,
}

impl Region {
    /// Whether it has one of the bytes from `first` to `last`.
    fn meets(self, first: u32, last: u32) -> bool {
        self.first <= self.last && first <= self.last && last >= self.first
    }
}

/// The parts of the fixed regions where something was seen: those written to, and those read.
type Parts = [[u32; 2]; FIXED];

/// What accesses of one cycle have met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Seen {
    events: u32,
    parts: Parts,
}

/// The unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Watch {
    signals: Signals,
    /// The events that request the NMI.
    urgent: u32,
    watched: u32,
    regions: [Region; REGIONS],
    subs: [u32; FIXED],
    parts: Parts,
    /// What becomes an event with the next cycle, and with the one after it.
    coming: [Seen; 2],
}

impl Watch {
    /// The unit after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The chip is reset.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Whether the unit requests the interrupt that no program can mask.
    #[must_use]
    pub fn is_urgent(&self) -> bool {
        self.signals.kept() & self.urgent != 0
    }

    /// Whether an event is on its way.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.coming.iter().any(|seen| seen.events != 0)
    }

    /// Somebody reads or writes so many bytes from an address on.
    pub fn sees(&mut self, asker: Asker, access: Access, address: u32, bytes: u32) {
        let is_seen = asker == Asker::Processor && (MEMORY..BEHIND).contains(&address);
        if self.watched == 0 || !is_seen {
            return;
        }
        let way = usize::from(access != Access::Write);
        let watched = |event: usize| self.watched & 1 << event;
        let seen = &mut self.coming[1];
        for (number, region) in self.regions.iter().enumerate() {
            if region.meets(address, address + (bytes - 1)) {
                seen.events |= watched(2 * number + way);
            }
        }
        let place = address.wrapping_sub(DEVICES);
        let (region, part) = ((place / FIXED_SIZE) as usize, place % FIXED_SIZE / PART);
        if let Some(subs) = self.subs.get(region) {
            let event = watched(FIRST_FIXED + 2 * region + way);
            if event != 0 && subs >> part & 1 != 0 {
                seen.events |= event;
                seen.parts[region][way] |= 1 << part;
            }
        }
    }

    /// So many cycles of the processor's clock pass, 64 MHz.
    pub fn advance(&mut self, cycles: u64) {
        for _ in 0..cycles.min(self.coming.len() as u64) {
            let [seen, next] = self.coming;
            self.coming = [next, Seen::default()];
            for (parts, new) in self.parts.iter_mut().zip(seen.parts) {
                parts[0] |= new[0];
                parts[1] |= new[1];
            }
            for event in (0..32).filter(|event| seen.events >> event & 1 != 0) {
                self.happen(event);
            }
        }
    }

    /// The register of the parts at an offset.
    fn parts(&mut self, offset: u64) -> Option<&mut u32> {
        let place = offset.checked_sub(SUBSTAT)? as usize;
        self.parts.as_flattened_mut().get_mut(place / 4)
    }

    /// A register of a region at an offset. The fixed regions have one that can be written.
    fn bounds(&mut self, offset: u64) -> Option<&mut u32> {
        if let Some(place) = offset.checked_sub(SUBS) {
            let subs = self.subs.get_mut((place / APART) as usize)?;
            return place.is_multiple_of(APART).then_some(subs);
        }
        let place = offset.checked_sub(START)?;
        let region = self.regions.get_mut((place / APART) as usize)?;
        match place % APART {
            0 => Some(&mut region.first),
            4 => Some(&mut region.last),
            _ => None,
        }
    }
}

static KIND: Kind = Kind {
    tasks: 0,
    events: EVENTS,
    shortcuts: &[],
    has_inten: true,
};

impl Block for Watch {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            NMIEN | NMIENSET | NMIENCLR => Some(self.urgent),
            REGIONEN | REGIONENSET | REGIONENCLR => Some(self.watched),
            // Their registers are there, but have no meaning yet.
            0x6C0 | 0x6C4 | 0x6D0 | 0x6D4 => Some(0),
            _ => self
                .parts(offset)
                .copied()
                .or_else(|| self.bounds(offset).copied()),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            NMIEN => self.urgent = data & EVENTS,
            NMIENSET => self.urgent |= data & EVENTS,
            NMIENCLR => self.urgent &= !data,
            REGIONEN => self.watched = data & EVENTS,
            REGIONENSET => self.watched |= data & EVENTS,
            REGIONENCLR => self.watched &= !data,
            _ => {
                if let Some(parts) = self.parts(offset) {
                    *parts &= !data;
                } else {
                    *self.bounds(offset)? = data;
                }
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
