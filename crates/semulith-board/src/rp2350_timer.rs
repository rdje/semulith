//! A timer of the RP2350 (data sheet, §12.8), unit `rp2350-timer-lab-v0`: 64 bits that count microseconds or the
//! cycles of the system clock, four alarms, and a lock. The chip has two of them.
//!
//! The RP2040's timer is inside. [`Timer::advance`] tells the block how much time has passed, and
//! [`Timer::is_requested`] is the interrupt line of an alarm.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Timer::off_map`] counts.
//! - `RESERVED-BITS`, `OVERFLOW`, `LATCH-AGAIN`, `SET-ALONE`, `WRITE-ONLY`, `WRITE-PLACE`, `FIRE-NOW`,
//!   `FLAG-PLACE`: as [`crate::rp2040_timer`] says.
//! - `LOCKED-SCOPE`: the lock holds for every register.
//! - `LOCKED-ANSWER`: a write to a locked timer is ignored, without an error.
use crate::rp2040_bus::{Block, Change};
use crate::rp2040_timer as first;
pub use crate::rp2040_timer::{
    ALARM0, ARMED, DBGPAUSE, PAUSE, TIMEHR, TIMEHW, TIMELR, TIMELW, TIMERAWH, TIMERAWL,
};

/// Offset of the lock.
pub const LOCKED: u64 = 0x34;
/// Of what the time counts.
pub const SOURCE: u64 = 0x38;
/// Of the alarms that have fired.
pub const INTR: u64 = 0x3C;
/// Of those that interrupt.
pub const INTE: u64 = 0x40;
/// Of interrupts without an alarm.
pub const INTF: u64 = 0x44;
/// Of the interrupts.
pub const INTS: u64 = 0x48;

/// A timer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Timer {
    /// What the RP2040 has too.
    shared: first::Timer,
    is_locked: bool,
    counts_cycles: bool,
}

/// Where the RP2040 has the register at `offset`, which is none of the two new ones.
const fn in_the_first(offset: u64) -> u64 {
    if offset < LOCKED {
        offset
    } else {
        offset - (INTR - first::INTR)
    }
}

impl Timer {
    /// The timer after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            shared: first::Timer::new(),
            is_locked: false,
            counts_cycles: false,
        }
    }

    /// A reset of the block. Which processor is debugged stays as it is.
    pub fn reset(&mut self) {
        self.shared.reset();
        (self.is_locked, self.counts_cycles) = (false, false);
    }

    /// `cycles` of the system clock have passed, and `ticks` have come in them.
    pub fn advance(&mut self, cycles: u64, ticks: u64) {
        self.shared
            .pass(if self.counts_cycles { cycles } else { ticks });
    }

    /// Processor `processor` is in debug mode from now on, or not any more.
    pub fn set_debugged(&mut self, processor: usize, is_debugged: bool) {
        self.shared.set_debugged(processor, is_debugged);
    }

    /// Whether the alarm `alarm` requests its interrupt.
    #[must_use]
    pub fn is_requested(&self, alarm: usize) -> bool {
        self.shared.is_requested(alarm)
    }

    /// The alarms that will come and interrupt, a bit each.
    #[must_use]
    pub const fn awaited(&self) -> u32 {
        self.shared.awaited()
    }

    /// The time, in ticks or in cycles.
    #[must_use]
    pub const fn time(&self) -> u64 {
        self.shared.time()
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.shared.off_map()
    }
}

impl Block for Timer {
    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            LOCKED => Some(self.is_locked.into()),
            SOURCE => Some(self.counts_cycles.into()),
            _ => self.shared.read(in_the_first(offset)),
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let bit = |now: bool| change.of(now.into(), data) & 1 != 0;
        // What is not there is counted, locked or not.
        let mut after = self.clone();
        match offset {
            LOCKED => after.is_locked = bit(self.is_locked),
            SOURCE => after.counts_cycles = bit(self.counts_cycles),
            _ => after.shared.write(in_the_first(offset), change, data)?,
        }
        if !self.is_locked {
            *self = after;
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.shared.strays()
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
