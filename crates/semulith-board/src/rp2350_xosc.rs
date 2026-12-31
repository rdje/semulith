//! The crystal oscillator of the RP2350 (data sheet, §8.2), unit `rp2350-xosc-lab-v0`: what drives the crystal
//! beside the chip, waits until it swings well, and counts its swings.
//!
//! It has the registers of the RP2040's, and does other things with them. A code that is not known leaves the
//! oscillator as it is, where the other chip starts it. There are four ranges of frequency. The counter has 16
//! bits, and tells only whether it runs.
//!
//! The block does not know how fast the crystal is. Whoever composes the chip counts the swings and gives them to
//! [`Xosc::advance`], has a clock from it while [`Xosc::has_output`], and calls [`Xosc::wake`] for an event that
//! ends the pause.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Xosc::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FLAG-PLACE`: a 1 clears `BADWRITE` at each of the four places.
//! - `CTRL-READ`: both fields of `CTRL` read what was written, valid or not.
//! - `RANGE-START`: after a power-up the range is the first one, and its field reads 0xAA0.
//! - `ENABLED-PAUSED`: `ENABLED` stays set during a pause.
//! - `DELAY-CHANGED`: the swings since the start are compared with the delay as it stands. Once the clock is
//!   stable, the delay has no effect until the next start.
//! - `OUTPUT-EARLY`: there is no clock before it is stable.
//! - `START-AGAIN`: a second start does nothing to an oscillator that runs. The delay goes on.
//! - `WAKE-READ`: `DORMANT` reads `WAKE` after an event has ended the pause.
//! - `COUNT-UNSTABLE`: the counter counts every swing, before the clock is stable too, and stands without one.
//! - `COUNT-NEW`: a write replaces a count that is running, and 0 ends it.
use crate::rp2040_bus::{Block, Change};

/// Offset of the register that switches the oscillator.
pub const CTRL: u64 = 0x00;
/// Offset of the register that says how it is.
pub const STATUS: u64 = 0x04;
/// Offset of the register that pauses it.
pub const DORMANT: u64 = 0x08;
/// Offset of the register with the delay after a start.
pub const STARTUP: u64 = 0x0C;
/// Offset of the counter.
pub const COUNT: u64 = 0x10;

/// The code in `ENABLE` that stops the oscillator.
const STOP: u32 = 0xD1E;
/// The code that starts it.
const START: u32 = 0xFAB;
/// The word in `DORMANT` that pauses it.
const PAUSE: u32 = 0x636F_6D61;
/// The word in `DORMANT` that ends the pause.
const RESUME: u32 = 0x7761_6B65;

/// The code of the first range. The three others follow.
const RANGE: u32 = 0xAA0;
const FIELD: u32 = 0xFFF;
const STABLE: u32 = 1 << 31;
const BADWRITE: u32 = 1 << 24;
const ENABLED: u32 = 1 << 12;
const DELAY: u32 = 0x3FFF;
const X4: u32 = 1 << 20;
/// The counter counts at least this.
const LEAST: u32 = 4;

/// One oscillator: what a program has written, and the swings since the last start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Xosc {
    ctrl: u32,
    is_enabled: bool,
    range: u32,
    startup: u32,
    bad_write: bool,
    is_paused: bool,
    is_stable: bool,
    swings: u64,
    count: u32,
    off_map: u64,
}

carried!(Xosc {
    ctrl,
    is_enabled,
    range,
    startup,
    bad_write,
    is_paused,
    is_stable,
    swings,
    count,
    off_map
});

impl Default for Xosc {
    fn default() -> Self {
        Self::new()
    }
}

impl Xosc {
    /// The oscillator after a power-up: it is off.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ctrl: STOP << 12 | RANGE,
            is_enabled: false,
            range: 0,
            startup: 0xC4,
            bad_write: false,
            is_paused: false,
            is_stable: false,
            swings: 0,
            count: 0,
            off_map: 0,
        }
    }

    /// The reset that the power-on state machine gives to this block (§7.4).
    pub const fn reset(&mut self) {
        *self = Self {
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Whether the crystal is driven, so that it swings.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.is_enabled && !self.is_paused
    }

    /// Whether the clock can be used, as `STABLE` says.
    #[must_use]
    pub const fn is_stable(&self) -> bool {
        self.is_stable
    }

    /// Whether the block gives a clock.
    #[must_use]
    pub const fn has_output(&self) -> bool {
        self.is_stable
    }

    /// The crystal has swung `cycles` times more. Nothing happens if it is not driven.
    pub fn advance(&mut self, cycles: u64) {
        if !self.is_running() {
            return;
        }
        self.count = u64::from(self.count).saturating_sub(cycles) as u32;
        if !self.is_stable {
            self.swings = self.swings.saturating_add(cycles);
            self.is_stable = self.swings >= self.delay();
        }
    }

    /// An event that a program has chosen for it ends the pause.
    pub const fn wake(&mut self) {
        self.is_paused = false;
    }

    /// Accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The swings that a start needs.
    fn delay(&self) -> u64 {
        let times = if self.startup & X4 != 0 { 4 } else { 1 };
        u64::from(self.startup & DELAY) * 256 * times
    }

    /// An oscillator that stands has to begin again.
    fn begins_again_if_it_stands(&mut self) {
        if !self.is_running() {
            self.is_stable = false;
            self.swings = 0;
        }
    }
}

impl Block for Xosc {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let flag = |is_set: bool, bit| if is_set { bit } else { 0 };
        Some(match offset {
            CTRL => self.ctrl,
            STATUS => {
                flag(self.is_stable, STABLE)
                    | flag(self.bad_write, BADWRITE)
                    | flag(self.is_enabled, ENABLED)
                    | self.range
            }
            DORMANT if self.is_paused => PAUSE,
            DORMANT => RESUME,
            STARTUP => self.startup,
            COUNT => u32::from(self.count != 0),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let old = self.read(offset)?;
        let new = change.of(old, data);
        match offset {
            CTRL => {
                self.ctrl = new & (FIELD << 12 | FIELD);
                match self.ctrl >> 12 {
                    START => self.is_enabled = true,
                    STOP => self.is_enabled = false,
                    _ => self.bad_write = true,
                }
                match self.ctrl & FIELD {
                    code @ RANGE..=0xAA3 => self.range = code - RANGE,
                    _ => self.bad_write = true,
                }
                self.begins_again_if_it_stands();
            }
            STATUS => self.bad_write &= data & BADWRITE == 0,
            DORMANT => {
                self.is_paused = new == PAUSE;
                self.bad_write |= !matches!(new, PAUSE | RESUME);
                self.begins_again_if_it_stands();
            }
            STARTUP => self.startup = new & (DELAY | X4),
            _ => {
                self.count = match data & 0xFFFF {
                    0 => 0,
                    count => count.max(LEAST),
                }
            }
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
