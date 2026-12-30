//! The watchdog of the RP2040 (data sheet, §4.7), unit `rp2040-watchdog-lab-v0`: a counter that resets the chip
//! at 0, and the tick from which the chip has its microsecond.
//!
//! The model is given each cycle of the reference clock, with [`Watchdog::cycle`], and says whether a tick came
//! with it. The timer counts these ticks. [`Watchdog::takes_reset`] says whether the chip is to be reset; which
//! parts of it, two other blocks say.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Watchdog::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `TICK-ZERO`: with 0 cycles for a tick none comes.
//! - `TICK-CHANGE`: a write to `TICK` begins a new interval.
//! - `TICK-STOPPED`: `COUNT` reads 0 while no ticks are made.
//! - `WRITE-ONLY`, `WRITE-PLACE`: `LOAD` reads 0, and takes what is written at any place as it is.
//! - `FIRE-ZERO`: if the counter is 0 when the watchdog is enabled, the next tick resets the chip.
//! - `AFTER`: a reset by the watchdog leaves in `CTRL` and `TICK` what a power-up does.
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
/// Of the tick generator.
pub const TICK: u64 = 0x2C;

const TRIGGER: u32 = 1 << 31;
const ENABLE: u32 = 1 << 30;
/// The first processor. The second one is behind it.
const PAUSE_DBG0: u32 = 1 << 25;
const PAUSE_JTAG: u32 = 1 << 24;
const PAUSES: u32 = PAUSE_DBG0 << 1 | PAUSE_DBG0 | PAUSE_JTAG;
const TIME: u32 = 0xFF_FFFF;

const BY_TIMER: u32 = 1;
const BY_FORCE: u32 = 2;

const COUNT: u32 = 11;
const RUNNING: u32 = 1 << 10;
const TICKS: u32 = 1 << 9;
const CYCLES: u32 = 0x1FF;

/// What a tick takes from the counter: one too much, by the erratum RP2040-E1.
const PER_TICK: u32 = 2;

/// The watchdog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watchdog {
    counter: u32,
    controls: u32,
    reason: u32,
    scratch: [u32; 8],
    tick: u32,
    left: u32,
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
            tick: TICKS,
            left: 0,
            holds: 0,
            fires: false,
            off_map: 0,
        }
    }

    /// The pin RUN has been low. What is at the debug ports stays as it is.
    pub fn reset(&mut self) {
        *self = Self {
            holds: self.holds,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// One cycle of the reference clock. Whether a tick came with it.
    pub fn cycle(&mut self) -> bool {
        if !self.is_running() {
            return false;
        }
        self.left -= 1;
        if self.left > 0 {
            return false;
        }
        self.left = self.tick & CYCLES;
        if self.controls & ENABLE != 0 && self.controls & self.holds == 0 {
            self.counter = self.counter.saturating_sub(PER_TICK);
            if self.counter == 0 {
                self.fire(BY_TIMER);
            }
        }
        true
    }

    /// Whether it counts, and will bite if nobody feeds it.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.controls & ENABLE != 0
    }

    /// Whether the watchdog has asked for a reset of the chip since the last call.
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

    const fn is_running(&self) -> bool {
        self.tick & TICKS != 0 && self.tick & CYCLES != 0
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
            TICK if self.is_running() => self.left << COUNT | RUNNING | self.tick,
            TICK => self.tick,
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
            TICK => {
                self.tick = change.of(self.tick, data) & (TICKS | CYCLES);
                self.left = self.tick & CYCLES;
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
