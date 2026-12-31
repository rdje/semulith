//! The watchdog of the RP2350 (data sheet, §12.9), unit `rp2350-watchdog-lab-v0`: a counter that asks for a reset
//! at 0, and eight words that survive most resets.
//!
//! The model is told of ticks, with [`Watchdog::advance`]; another block makes them. [`Watchdog::takes_reset`]
//! says whether a reset is asked for. How far it reaches, other blocks say: if it is the whole chip,
//! [`Watchdog::reset`] follows.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Watchdog::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `WRITE-ONLY`, `WRITE-PLACE`: `LOAD` reads 0, and takes what is written at any place as it is.
//! - `FIRE-ZERO`: if the counter is 0 when the watchdog is enabled, the next tick asks for a reset.
//! - `REASON-CHIP`: a reset of the whole chip clears the reason, whoever asked for it.
//! - `AFTER`: a smaller reset by the watchdog leaves in `CTRL` what a power-up does.
use crate::rp2040_bus::{Block, Change};

/// Offset of the counter, and of what starts, pauses and triggers.
pub const CTRL: u64 = 0x00;
/// Of a new value of the counter.
pub const LOAD: u64 = 0x04;
/// Of the reason for the last reset.
pub const REASON: u64 = 0x08;
/// Of the first word that survives a reset. Seven more follow.
pub const SCRATCH0: u64 = 0x0C;
const SCRATCH7: u64 = 0x28;

const TRIGGER: u32 = 1 << 31;
const ENABLE: u32 = 1 << 30;
/// The first processor. The second one is behind it.
const PAUSE_DBG0: u32 = 1 << 25;
const PAUSE_JTAG: u32 = 1 << 24;
const PAUSES: u32 = PAUSE_DBG0 << 1 | PAUSE_DBG0 | PAUSE_JTAG;
const TIME: u32 = 0xFF_FFFF;

const BY_TIMER: u32 = 1;
const BY_FORCE: u32 = 2;

/// The watchdog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watchdog {
    counter: u32,
    controls: u32,
    reason: u32,
    scratch: [u32; 8],
    holds: u32,
    fires: bool,
    off_map: u64,
}

impl Default for Watchdog {
    fn default() -> Self {
        Self::new()
    }
}

impl Watchdog {
    /// The watchdog after a power-up.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            counter: 0,
            controls: PAUSES,
            reason: 0,
            scratch: [0; 8],
            holds: 0,
            fires: false,
            off_map: 0,
        }
    }

    /// The whole chip is reset. What is at the debug ports stays as it is.
    pub fn reset(&mut self) {
        *self = Self {
            holds: self.holds,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// A debugger resets one of the processors.
    pub fn reset_by_debugger(&mut self) {
        self.reason = 0;
    }

    /// `ticks` have come.
    pub fn advance(&mut self, ticks: u64) {
        if ticks == 0 || self.controls & ENABLE == 0 || self.controls & self.holds != 0 {
            return;
        }
        self.counter = u64::from(self.counter).saturating_sub(ticks) as u32;
        if self.counter == 0 {
            self.fire(BY_TIMER);
        }
    }

    /// Whether it counts, and will bite if nobody feeds it.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.controls & ENABLE != 0
    }

    /// Whether the watchdog has asked for a reset since the last call.
    pub fn takes_reset(&mut self) -> bool {
        std::mem::take(&mut self.fires)
    }

    /// Processor `processor` is in debug mode from now on, or not any more.
    pub fn set_debugged(&mut self, processor: usize, is_debugged: bool) {
        self.hold(PAUSE_DBG0 << processor, is_debugged);
    }

    /// JTAG accesses the bus from now on, or not any more.
    pub fn set_jtag(&mut self, is_on_the_bus: bool) {
        self.hold(PAUSE_JTAG, is_on_the_bus);
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    fn hold(&mut self, by: u32, is_on: bool) {
        self.holds = self.holds & !by | if is_on { by } else { 0 };
    }

    fn fire(&mut self, reason: u32) {
        let scratch = self.scratch;
        self.reset();
        (self.reason, self.scratch, self.fires) = (reason, scratch, true);
    }
}

impl Block for Watchdog {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            CTRL => self.controls | self.counter,
            REASON => self.reason,
            SCRATCH0..=SCRATCH7 => self.scratch[(offset - SCRATCH0) as usize / 4],
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            CTRL => {
                let new = change.of(self.controls, data);
                self.controls = new & (ENABLE | PAUSES);
                if new & TRIGGER != 0 {
                    self.fire(BY_FORCE);
                }
            }
            LOAD => self.counter = data & TIME,
            SCRATCH0..=SCRATCH7 => {
                let word = &mut self.scratch[(offset - SCRATCH0) as usize / 4];
                *word = change.of(*word, data);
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
