//! A PLL of the RP2350 (data sheet, §8.6), unit `rp2350-pll-lab-v0`: it multiplies a clock and divides the
//! result, and can interrupt when it loses its lock. The chip has two of them.
//!
//! The block has no time of its own. Whoever composes the chip says with [`Pll::set_reference`] how fast its
//! reference is, and reads with [`Pll::output`] how fast its output is, in Hz and rounded down.
//! [`Pll::interrupt`] is its interrupt line.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Pll::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `LOCK-DELAY`: none. A PLL with allowed settings has locked at once.
//! - `RANGE`, `REFDIV-0`, `POSTDIV-0`: a PLL with settings that the data sheet does not allow never locks, and
//!   one with a last divider of 0 gives no clock, so a mistake of a program shows.
//! - `NO-REFERENCE`: without a reference it does not lock and gives no clock.
//! - `BYPASS-OFF`: a PLL that is powered down gives no clock with `BYPASS` either.
//! - `LOSS-LEVEL`: only the moment counts in which a lock is lost. A PLL that has not locked yet has lost none.
//! - `LOSS-WANTED`: a program that powers the PLL down makes it lose its lock too.
//! - `LOSS-ONE-FLAG`: `CS` and `INTR` show one flag, and a 1 at either of them clears it.
//! - `FLAG-PLACE`: a 1 clears it at each of the four places of these registers.
use crate::rp2040_bus::{Block, Change};

/// Offset of the register with the lock, the bypass and the divider of the reference.
pub const CS: u64 = 0x0;
/// Offset of the register that powers the parts down.
pub const PWR: u64 = 0x4;
/// Offset of the register with the factor.
pub const FBDIV_INT: u64 = 0x8;
/// Offset of the register with the two dividers behind the oscillator.
pub const PRIM: u64 = 0xC;
/// Offset of the register with the flag of a lost lock.
pub const INTR: u64 = 0x10;
/// Offset of the register that lets the flag interrupt.
pub const INTE: u64 = 0x14;
/// Offset of the register that interrupts without the flag.
pub const INTF: u64 = 0x18;
/// Offset of the register with the interrupt itself.
pub const INTS: u64 = 0x1C;

const LOCK: u32 = 1 << 31;
/// The PLL has lost its lock. A 1 clears it.
const LOCK_N: u32 = 1 << 30;
const BYPASS: u32 = 1 << 8;
const REFDIV: u32 = 0x3F;
/// The whole PLL is powered down.
const PD: u32 = 1 << 0;
/// The modulator is powered down, which makes no difference.
const DSMPD: u32 = 1 << 2;
/// The dividers behind the oscillator are powered down.
const POSTDIVPD: u32 = 1 << 3;
/// The oscillator is powered down.
const VCOPD: u32 = 1 << 5;
const FBDIV: u32 = 0xFFF;
const POSTDIVS: u32 = 7 << 16 | 7 << 12;

const MHZ: u64 = 1_000_000;

/// One PLL: how fast its reference is, what a program has written, and whether a lock was lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pll {
    reference: Option<u64>,
    cs: u32,
    pwr: u32,
    fbdiv: u32,
    prim: u32,
    has_lost: bool,
    enabled: u32,
    forced: u32,
    off_map: u64,
}

carried!(Pll {
    reference,
    cs,
    pwr,
    fbdiv,
    prim,
    has_lost,
    enabled,
    forced,
    off_map
});

impl Default for Pll {
    fn default() -> Self {
        Self::new()
    }
}

impl Pll {
    /// The PLL after a power-up: powered down, without a reference.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            reference: None,
            cs: 1,
            pwr: VCOPD | POSTDIVPD | DSMPD | PD,
            fbdiv: 0,
            prim: POSTDIVS,
            has_lost: false,
            enabled: 0,
            forced: 0,
            off_map: 0,
        }
    }

    /// The reset that the reset controller gives to this block (§7.5).
    pub const fn reset(&mut self) {
        *self = Self {
            reference: self.reference,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// How fast the reference is, in Hz. `None` if there is none.
    pub fn set_reference(&mut self, hz: Option<u64>) {
        let was_locked = self.is_locked();
        self.reference = hz;
        self.notice(was_locked);
    }

    /// Note a lock that is lost.
    fn notice(&mut self, was_locked: bool) {
        self.has_lost |= was_locked && !self.is_locked();
    }

    /// The oscillator's frequency times the divider of the reference, and that divider, once the PLL has locked.
    fn oscillator(&self) -> Option<(u64, u64)> {
        let reference = self.reference?;
        let (divide, multiply) = (u64::from(self.cs & REFDIV), u64::from(self.fbdiv));
        let product = reference * multiply;
        let is_allowed = divide != 0
            && reference >= 5 * MHZ * divide
            && (16..=320).contains(&multiply)
            && (750 * MHZ * divide..=1600 * MHZ * divide).contains(&product);
        (self.pwr & (PD | VCOPD) == 0 && is_allowed).then_some((product, divide))
    }

    /// Whether the PLL has locked.
    #[must_use]
    pub fn is_locked(&self) -> bool {
        self.oscillator().is_some()
    }

    /// Whether the PLL requests its interrupt.
    #[must_use]
    pub const fn interrupt(&self) -> bool {
        self.requested() != 0
    }

    const fn requested(&self) -> u32 {
        self.has_lost as u32 & self.enabled | self.forced
    }

    /// How fast the output is, in Hz. `None` if there is no clock.
    #[must_use]
    pub fn output(&self) -> Option<u64> {
        if self.cs & BYPASS != 0 {
            return self.reference.filter(|_| self.pwr & PD == 0);
        }
        let (product, divide) = self.oscillator()?;
        let last = u64::from((self.prim >> 16 & 7) * (self.prim >> 12 & 7));
        (self.pwr & POSTDIVPD == 0 && last != 0).then(|| product / (divide * last))
    }

    /// Accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for Pll {
    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            CS => {
                let lock = if self.is_locked() { LOCK } else { 0 };
                let lost = if self.has_lost { LOCK_N } else { 0 };
                Some(self.cs | lock | lost)
            }
            PWR => Some(self.pwr),
            FBDIV_INT => Some(self.fbdiv),
            PRIM => Some(self.prim),
            INTR => Some(self.has_lost.into()),
            INTE => Some(self.enabled),
            INTF => Some(self.forced),
            INTS => Some(self.requested()),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let was_locked = self.is_locked();
        match offset {
            CS => {
                self.cs = change.of(self.cs, data) & (BYPASS | REFDIV);
                self.has_lost &= data & LOCK_N == 0;
            }
            PWR => self.pwr = change.of(self.pwr, data) & (VCOPD | POSTDIVPD | DSMPD | PD),
            FBDIV_INT => self.fbdiv = change.of(self.fbdiv, data) & FBDIV,
            PRIM => self.prim = change.of(self.prim, data) & POSTDIVS,
            INTR => self.has_lost &= data & 1 == 0,
            INTE => self.enabled = change.of(self.enabled, data) & 1,
            INTF => self.forced = change.of(self.forced, data) & 1,
            _ => return None,
        }
        self.notice(was_locked);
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
