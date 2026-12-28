//! A pulse-width modulator of the FE310-G002 (manual v1p7, §20), unit `sifive-pwm-lab-v0`: a counter that is
//! compared with four values, and four outputs made from the comparisons.
//!
//! The chip has three of these, one with comparators of 8 bits and two with 16. [`Pwm::tick`] is one cycle of
//! the clock of the bus, and [`Pwm::advance`] many. [`Pwm::pending`] has a bit for each of the four interrupts,
//! and [`Pwm::outputs`] one for each signal on its way to a pin.
//!
//! The manual leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `RESERVED`, `RESERVED-BITS`: they read 0 and ignore writes. [`Pwm::off_map`] counts the accesses to an
//!   offset without a register.
//! - `PWMS-WRITE`: a write to `pwms` is ignored.
//! - `CARRY-STOPPED`: a counter that does not count does not begin again either, unless `pwmcmp0` says so.
//! - `CENTER-HOLD`: in the second half of a centred cycle the comparison itself is taken, as the figure has it.
//! - `RESET-KEPT`: what has no value after a reset is 0.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the settings and the pending bits.
pub const PWMCFG: u64 = 0x00;
/// Offset of the count.
pub const PWMCOUNT: u64 = 0x08;
/// Offset of the scaled count.
pub const PWMS: u64 = 0x10;
/// Offset of the first of four compare values.
pub const PWMCMP: u64 = 0x20;
/// Offset of the last.
pub const PWMCMP3: u64 = 0x2C;

const SCALE: u32 = 0xF;
const STICKY: u32 = 1 << 8;
const ZEROCMP: u32 = 1 << 9;
const DEGLITCH: u32 = 1 << 10;
const ENALWAYS: u32 = 1 << 12;
const ENONESHOT: u32 = 1 << 13;
/// Where the four bits of each kind begin.
const CENTER: u32 = 16;
const GANG: u32 = 24;
const IP: u32 = 28;
/// The settings that a program can write, without the pending bits.
const SETTINGS: u32 = 0x0F0F_370F;

/// One block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pwm {
    /// How many bits are compared: 8 or 16.
    width: u32,
    settings: u32,
    count: u32,
    compare: [u32; 4],
    pending: u32,
    /// Pending bits that are set stay so in this cycle.
    holds: bool,
    off_map: u64,
}

carried!(Pwm {
    width,
    settings,
    count,
    compare,
    pending,
    holds,
    off_map
});

impl Pwm {
    /// A block after a reset whose comparators have `width` bits (Table 90: 8 in the first, 16 in the others).
    ///
    /// # Panics
    /// If `width` is 0 or more than 16.
    #[must_use]
    pub fn new(width: u32) -> Self {
        assert!(
            (1..=16).contains(&width),
            "the comparators have 1 to 16 bits"
        );
        Self {
            width,
            settings: 0,
            count: 0,
            compare: [0; 4],
            pending: 0,
            holds: false,
            off_map: 0,
        }
    }

    /// The reset that the chip gives its devices.
    pub fn reset(&mut self) {
        *self = Self {
            off_map: self.off_map,
            ..Self::new(self.width)
        };
    }

    /// Let `cycles` pass.
    pub fn advance(&mut self, cycles: u64) {
        for _ in 0..cycles {
            let before = self.clone();
            self.tick();
            // What a cycle has not changed, no cycle will.
            if *self == before {
                break;
            }
        }
    }

    /// One cycle of the clock (Figure 10).
    pub fn tick(&mut self) {
        let scaled = self.scaled();
        let is_second_half = scaled >> (self.width - 1) != 0;
        let mut fires = [false; 4];
        let mut pending = 0;
        for (which, fires) in fires.iter_mut().enumerate() {
            let is_mirrored = self.settings >> (CENTER as usize + which) & 1 != 0 && is_second_half;
            let position = if is_mirrored {
                self.top() - scaled
            } else {
                scaled
            };
            *fires = position >= self.compare[which];
            let stays = !is_mirrored && self.holds && self.pending >> which & 1 != 0;
            pending |= u32::from(*fires || stays) << which;
        }
        self.pending = pending;
        let counts = self.settings & (ENALWAYS | ENONESHOT) != 0;
        let next = self.count + u32::from(counts);
        let carries = (next ^ self.count) >> self.width >> (self.settings & SCALE) != 0;
        let begins_again = carries || self.settings & ZEROCMP != 0 && fires[0];
        self.count = if begins_again { 0 } else { next };
        self.holds = self.settings & STICKY != 0 || self.settings & DEGLITCH != 0 && !begins_again;
        if begins_again {
            self.settings &= !ENONESHOT;
        }
    }

    /// The four interrupts, the first in bit 0.
    #[must_use]
    pub fn pending(&self) -> u32 {
        self.pending
    }

    /// The four signals for the pins, the first in bit 0.
    #[must_use]
    pub fn outputs(&self) -> u32 {
        let neighbours = self.pending >> 1 | self.pending << 3 & 0b1000;
        self.pending & !(self.settings >> GANG & neighbours)
    }

    /// Accesses to an offset without a register, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The greatest value that is compared.
    fn top(&self) -> u32 {
        (1 << self.width) - 1
    }

    fn scaled(&self) -> u32 {
        self.count >> (self.settings & SCALE) & self.top()
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        one_word(offset, width)?;
        let value = match offset {
            PWMCFG => self.settings | self.pending << IP,
            PWMCOUNT => self.count,
            PWMS => self.scaled(),
            PWMCMP..=PWMCMP3 => self.compare[(offset / 4 % 4) as usize],
            _ => {
                self.off_map += 1;
                0
            }
        };
        Ok(value.into())
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Pwm::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        one_word(offset, width)?;
        let data = data as u32;
        match offset {
            PWMCFG => (self.settings, self.pending) = (data & SETTINGS, data >> IP),
            PWMCOUNT => self.count = data & (self.top() << 15 | 0x7FFF),
            PWMS => {}
            PWMCMP..=PWMCMP3 => self.compare[(offset / 4 % 4) as usize] = data & self.top(),
            _ => self.off_map += 1,
        }
        Ok(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
