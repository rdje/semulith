//! The arbiters of the RP2040's bus, their priorities and their counters (data sheet, §2.1.1 and §2.1.5), unit
//! `rp2040-busctrl-lab-v0`.
//!
//! Four masters reach ten ports, and each port lets one of them through at a time. Whoever drives the bus asks
//! [`Fabric::grant`] once for each access that a port can complete, and says which masters want it. The others wait,
//! and want it again the next time.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Fabric::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `TURN-FIRST`: after a reset processor 0 has the first turn at every port, then processor 1, and then the DMA
//!   controller, reading before writing.
//! - `ACK-TIME`: new priorities count at once, and `BUS_PRIORITY_ACK` reads 1 after the next cycle.
//! - `CLEAR-ALIAS`: a write at any of the four places of a counter clears it.
//! - `NO-EVENT`: a counter whose selection names no event stands still.
//! - `SELECT-KEEPS`: a new selection leaves the counter as it is.
use crate::rp2040_bus::{Block, Change};

/// Offset of the priorities.
pub const BUS_PRIORITY: u64 = 0x0;
/// Of whether all arbiters know them.
pub const BUS_PRIORITY_ACK: u64 = 0x4;
/// Of the first counter. Its selection follows it, and then the other three pairs.
pub const PERFCTR0: u64 = 0x8;
/// Of the first selection.
pub const PERFSEL0: u64 = 0xC;
const PERFSEL3: u64 = 0x24;

/// Processor 0, among the masters that want a port.
pub const PROC0: u32 = 1;
/// Processor 1.
pub const PROC1: u32 = 1 << 1;
/// The DMA controller, which reads.
pub const DMA_R: u32 = 1 << 2;
/// And which writes.
pub const DMA_W: u32 = 1 << 3;
const MASTERS: usize = 4;

/// The bits of the four masters in the register of priorities.
const PRIORITIES: u32 = 0x1111;
/// What a counter can count to.
const MOST: u32 = 0xFF_FFFF;
const EVENTS: u32 = 0x1F;

/// The ports of the crossbar, in the order of their events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// The bridge to the slower peripherals.
    Apb,
    /// The PIO blocks, the controls of the DMA and USB controllers, and the queue of the cache's stream.
    Fastperi,
    /// The second of the two small memories.
    Sram5,
    /// The first of them.
    Sram4,
    /// The last of the four large memories.
    Sram3,
    /// The third of them.
    Sram2,
    /// The second of them.
    Sram1,
    /// The first of them.
    Sram0,
    /// The cache of the flash memory.
    XipMain,
    /// The boot ROM.
    Rom,
}

/// The arbiters and the counters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fabric {
    priority: u32,
    /// A cycle has passed since the last change of the priorities.
    is_known: bool,
    counters: [u32; 4],
    selections: [u32; 4],
    /// For each port the master that had it last, and those that wait there.
    last: [u8; 10],
    waiting: [u32; 10],
    off_map: u64,
}

impl Default for Fabric {
    fn default() -> Self {
        Self::new()
    }
}

impl Fabric {
    /// The block after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            priority: 0,
            is_known: false,
            counters: [0; 4],
            selections: [EVENTS; 4],
            last: [MASTERS as u8 - 1; 10],
            waiting: [0; 10],
            off_map: 0,
        }
    }

    /// A reset of the block.
    pub fn reset(&mut self) {
        *self = Self {
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let time pass, a cycle or more.
    pub fn advance(&mut self) {
        self.is_known = true;
    }

    /// `port` can complete an access, and the masters in `wants` have one for it. The answer is the bit of the one
    /// that is let through, or 0 if there is none.
    pub fn grant(&mut self, port: Target, wants: u32) -> u32 {
        let at = port as usize;
        let first = (0..MASTERS).fold(0, |first, master| {
            first | (self.priority >> (4 * master) & 1) << master
        });
        let level = if wants & first != 0 {
            wants & first
        } else {
            wants
        };
        let turns = (1..=MASTERS).map(|turn| (usize::from(self.last[at]) + turn) % MASTERS);
        let Some(master) = turns.into_iter().find(|master| level >> master & 1 != 0) else {
            self.waiting[at] = 0;
            return 0;
        };
        let granted = 1 << master;
        self.last[at] = master as u8;
        let was_delayed = self.waiting[at] & granted != 0;
        self.waiting[at] = wants & !granted;
        self.count(2 * at as u32 + 1);
        if was_delayed {
            self.count(2 * at as u32);
        }
        granted
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    fn count(&mut self, event: u32) {
        for (counter, selection) in self.counters.iter_mut().zip(self.selections) {
            if selection == event && *counter < MOST {
                *counter += 1;
            }
        }
    }
}

impl Block for Fabric {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            BUS_PRIORITY => self.priority,
            BUS_PRIORITY_ACK => self.is_known.into(),
            PERFCTR0..=PERFSEL3 if offset.is_multiple_of(8) => {
                self.counters[(offset / 8 - 1) as usize]
            }
            PERFCTR0..=PERFSEL3 => self.selections[(offset / 8 - 1) as usize],
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            BUS_PRIORITY => {
                self.priority = change.of(self.priority, data) & PRIORITIES;
                self.is_known = false;
            }
            PERFCTR0..=PERFSEL3 if offset.is_multiple_of(8) => {
                self.counters[(offset / 8 - 1) as usize] = 0
            }
            PERFCTR0..=PERFSEL3 => {
                let selection = &mut self.selections[(offset / 8 - 1) as usize];
                *selection = change.of(*selection, data) & EVENTS;
            }
            _ => return None,
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
