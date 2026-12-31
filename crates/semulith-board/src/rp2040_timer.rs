//! The timer of the RP2040 (data sheet, §4.6), unit `rp2040-timer-lab-v0`: 64 bits that count microseconds, and
//! four alarms.
//!
//! The model is told of each tick, with [`Timer::tick`]; the watchdog block makes them. [`Timer::is_requested`]
//! is the interrupt line of an alarm.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Timer::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `OVERFLOW`: after the last number comes 0.
//! - `LATCH-AGAIN`: a second read of `TIMELR` keeps the upper half anew.
//! - `SET-ALONE`: a write to `TIMEHW` alone takes the lower half that was written last, or 0.
//! - `WRITE-ONLY`, `WRITE-PLACE`: `TIMEHW` and `TIMELW` read 0, and take what is written at any place as it is.
//! - `FIRE-NOW`: an alarm for the present time fires at once.
//! - `FLAG-PLACE`: a 1 in the data clears a flag at every place.
use crate::rp2040_bus::{Block, Change};

/// Offset of the upper half of a new time.
pub const TIMEHW: u64 = 0x00;
/// Of its lower half.
pub const TIMELW: u64 = 0x04;
/// Of the upper half of the time, which a read of [`TIMELR`] keeps.
pub const TIMEHR: u64 = 0x08;
/// Of the lower half.
pub const TIMELR: u64 = 0x0C;
/// Of the time of the first alarm. The other three follow.
pub const ALARM0: u64 = 0x10;
const ALARM3: u64 = 0x1C;
/// Of the alarms that are armed.
pub const ARMED: u64 = 0x20;
/// Of the upper half of the time as it is.
pub const TIMERAWH: u64 = 0x24;
/// Of the lower half as it is.
pub const TIMERAWL: u64 = 0x28;
/// Of the pauses while a processor is debugged.
pub const DBGPAUSE: u64 = 0x2C;
/// Of the pause.
pub const PAUSE: u64 = 0x30;
/// Of the alarms that have fired.
pub const INTR: u64 = 0x34;
/// Of those that interrupt.
pub const INTE: u64 = 0x38;
/// Of interrupts without an alarm.
pub const INTF: u64 = 0x3C;
/// Of the interrupts.
pub const INTS: u64 = 0x40;

/// A bit for each alarm.
const EACH: u32 = 0xF;
/// The first processor in `DBGPAUSE`. The second one is behind it.
const DBG0: u32 = 1 << 1;
const DBG: u32 = DBG0 | DBG0 << 1;

/// The timer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    pub(crate) time: u64,
    pub(crate) kept: Option<u32>,
    pub(crate) low: u32,
    pub(crate) alarms: [u32; 4],
    pub(crate) armed: u32,
    pub(crate) fired: u32,
    pub(crate) enabled: u32,
    pub(crate) forced: u32,
    pub(crate) is_paused: bool,
    pub(crate) pauses: u32,
    pub(crate) debugged: u32,
    pub(crate) off_map: u64,
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer {
    /// The timer after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            time: 0,
            kept: None,
            low: 0,
            alarms: [0; 4],
            armed: 0,
            fired: 0,
            enabled: 0,
            forced: 0,
            is_paused: false,
            pauses: DBG,
            debugged: 0,
            off_map: 0,
        }
    }

    /// A reset of the block. Which processor is debugged stays as it is.
    pub fn reset(&mut self) {
        *self = Self {
            debugged: self.debugged,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// One tick, which is a microsecond if a program has set the watchdog block so.
    pub fn tick(&mut self) {
        self.pass(1);
    }

    /// `count` ticks at once. The alarms whose time comes meanwhile fire.
    pub fn pass(&mut self, count: u64) {
        if self.is_paused || self.pauses & self.debugged != 0 {
            return;
        }
        let now = self.halves().1;
        for (at, alarm) in self.alarms.iter().enumerate() {
            // The present time comes again after a whole turn.
            let left = u64::from(alarm.wrapping_sub(now).wrapping_sub(1)) + 1;
            let bit = 1 << at;
            if self.armed & bit != 0 && left <= count {
                self.armed &= !bit;
                self.fired |= bit;
            }
        }
        self.time = self.time.wrapping_add(count);
    }

    /// Processor `processor` is in debug mode from now on, or not any more.
    pub fn set_debugged(&mut self, processor: usize, is_debugged: bool) {
        let bit = DBG0 << processor;
        self.debugged = self.debugged & !bit | if is_debugged { bit } else { 0 };
    }

    /// Whether the alarm `alarm` requests its interrupt.
    #[must_use]
    pub fn is_requested(&self, alarm: usize) -> bool {
        self.requested() >> alarm & 1 != 0
    }

    /// The alarms that will come and interrupt, a bit each.
    #[must_use]
    pub const fn awaited(&self) -> u32 {
        self.armed & self.enabled
    }

    /// The time in ticks.
    #[must_use]
    pub const fn time(&self) -> u64 {
        self.time
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    pub(crate) const fn requested(&self) -> u32 {
        self.fired & self.enabled | self.forced
    }

    pub(crate) const fn halves(&self) -> (u32, u32) {
        ((self.time >> 32) as u32, self.time as u32)
    }

    /// Alarms whose time is there fire.
    fn compare(&mut self) {
        let now = self.halves().1;
        for (at, alarm) in self.alarms.iter().enumerate() {
            let bit = 1 << at;
            if self.armed & bit != 0 && *alarm == now {
                self.armed &= !bit;
                self.fired |= bit;
            }
        }
    }
}

impl Block for Timer {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let (high, low) = self.halves();
        Some(match offset {
            TIMEHR => self.kept.take().unwrap_or(high),
            TIMELR => {
                self.kept = Some(high);
                low
            }
            ALARM0..=ALARM3 => self.alarms[(offset - ALARM0) as usize / 4],
            ARMED => self.armed,
            TIMERAWH => high,
            TIMERAWL => low,
            DBGPAUSE => self.pauses,
            PAUSE => self.is_paused.into(),
            INTR => self.fired,
            INTE => self.enabled,
            INTF => self.forced,
            INTS => self.requested(),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            TIMEHW => {
                self.time = u64::from(data) << 32 | u64::from(self.low);
                self.compare();
            }
            TIMELW => self.low = data,
            ALARM0..=ALARM3 => {
                let at = (offset - ALARM0) as usize / 4;
                self.alarms[at] = change.of(self.alarms[at], data);
                self.armed |= 1 << at;
                self.compare();
            }
            ARMED => self.armed &= !data,
            DBGPAUSE => self.pauses = change.of(self.pauses, data) & DBG,
            PAUSE => self.is_paused = change.of(self.is_paused.into(), data) & 1 != 0,
            INTR => self.fired &= !data,
            INTE => self.enabled = change.of(self.enabled, data) & EACH,
            INTF => self.forced = change.of(self.forced, data) & EACH,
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
