//! The clock generator of the FE310-G002 (manual v1p7, §6), unit `sifive-prci-lab-v0`: two oscillators, a PLL
//! and the choice between them.
//!
//! The block has no time of its own. What it holds is what a program has written, and what it gives is a
//! frequency, [`Prci::hfclk`], for whoever composes the chip. The low-frequency oscillator is not here: its
//! register is in the always-on domain.
//!
//! The manual leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `HFROSC-CURVE`, `HFXOSC-RATE`: the frequencies are the board's, [`Sources`].
//! - `READY-DELAY`, `LOCK-DELAY`: none. What is switched on is ready, and a PLL with allowed settings locked.
//! - `PLL-R-BITS`, `PLL-Q-0`, `PLL-RANGE`: a PLL set to something that the manual does not allow never locks
//!   and gives no clock, so a mistake of a program shows.
//! - `OUTDIV-BY1-BITS`: every value of the field but 0 means that the clock is not divided.
//! - `STOPPED`: a clock without a source stands still ([`Prci::hfclk`] is `None`).
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `RESERVED`, `RESERVED-BITS`: they read 0 and ignore writes. [`Prci::off_map`] counts the accesses to an
//!   offset that the map does not name.
//! - `PROCMON`: the register that the map names and nothing describes reads 0 and ignores writes.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the ring oscillator's register.
pub const HFROSCCFG: u64 = 0x00;
/// Offset of the crystal oscillator's register.
pub const HFXOSCCFG: u64 = 0x04;
/// Offset of the PLL's register.
pub const PLLCFG: u64 = 0x08;
/// Offset of the register of the divider behind the PLL.
pub const PLLOUTDIV: u64 = 0x0C;
/// Offset of the process monitor's register.
pub const PROCMONCFG: u64 = 0xF0;

/// An oscillator is switched on.
const ENABLE: u32 = 1 << 30;
/// An oscillator is ready, or the PLL has locked.
const READY: u32 = 1 << 31;
const SELECT: u32 = 1 << 16;
const FROM_CRYSTAL: u32 = 1 << 17;
const BYPASS: u32 = 1 << 18;

const MHZ: u64 = 1_000_000;

/// What swings on the chip and beside it, which its board knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sources {
    /// The ring oscillator's frequency in Hz at each value of its trim, before it is divided.
    pub ring: [u32; 32],
    /// The frequency in Hz of the crystal, or of the clock at its pad. 0 if there is neither.
    pub crystal: u32,
}

carried!(Sources { ring, crystal });

/// One block: its sources and what was written to its registers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prci {
    sources: Sources,
    hfrosccfg: u32,
    hfxosccfg: u32,
    pllcfg: u32,
    plloutdiv: u32,
    off_map: u64,
}

carried!(Prci {
    sources,
    hfrosccfg,
    hfxosccfg,
    pllcfg,
    plloutdiv,
    off_map
});

impl Prci {
    /// The block of a chip with these sources, after a reset.
    #[must_use]
    pub fn new(sources: Sources) -> Self {
        Self {
            sources,
            hfrosccfg: ENABLE | 16 << 16 | 4,
            hfxosccfg: ENABLE,
            pllcfg: BYPASS | FROM_CRYSTAL | 3 << 10 | 0x1F << 4 | 1,
            plloutdiv: 1 << 8,
            off_map: 0,
        }
    }

    /// The reset that the chip gives when power is applied and at every wakeup (§6.3 to §6.6).
    pub fn reset(&mut self) {
        *self = Self {
            off_map: self.off_map,
            ..Self::new(self.sources.clone())
        };
    }

    /// The frequency in Hz of the clock that drives the core and the bus, rounded down. `None` if it stands
    /// still.
    #[must_use]
    pub fn hfclk(&self) -> Option<u64> {
        if self.pllcfg & SELECT == 0 {
            return self.ring();
        }
        let undivided = bits(self.plloutdiv, 8, 6) != 0;
        let ratio = 2 * (bits(self.plloutdiv, 0, 6) + 1);
        Some(self.pll()? / if undivided { 1 } else { ratio })
    }

    /// Accesses to an offset that the map does not name, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The ring oscillator behind its divider.
    fn ring(&self) -> Option<u64> {
        let ring = self.sources.ring[bits(self.hfrosccfg, 16, 5) as usize];
        let ratio = bits(self.hfrosccfg, 0, 6) + 1;
        (self.hfrosccfg & ENABLE != 0).then_some(u64::from(ring) / ratio)
    }

    fn crystal(&self) -> Option<u64> {
        let is_on = self.hfxosccfg & ENABLE != 0 && self.sources.crystal != 0;
        is_on.then_some(self.sources.crystal.into())
    }

    /// The PLL's output, before the divider behind it.
    fn pll(&self) -> Option<u64> {
        let reference = if self.pllcfg & FROM_CRYSTAL != 0 {
            self.crystal()
        } else {
            self.ring()
        }?;
        if self.pllcfg & BYPASS != 0 {
            return Some(reference);
        }
        let divide = bits(self.pllcfg, 0, 3) + 1;
        let multiply = 2 * (bits(self.pllcfg, 4, 6) + 1);
        let shift = bits(self.pllcfg, 10, 2);
        let within = |hz, least, most| (least * MHZ * divide..=most * MHZ * divide).contains(&hz);
        // Whatever keeps these keeps the ranges of the reference and of the output too.
        let is_allowed = divide <= 4
            && shift != 0
            && within(reference, 6, 12)
            && within(reference * multiply, 384, 768);
        is_allowed.then_some(reference * multiply / (divide << shift))
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        one_word(offset, width)?;
        let ready = |is_ready| if is_ready { READY } else { 0 };
        let value = match offset {
            HFROSCCFG => self.hfrosccfg | ready(self.ring().is_some()),
            HFXOSCCFG => self.hfxosccfg | ready(self.crystal().is_some()),
            PLLCFG => {
                let is_running = self.pllcfg & BYPASS == 0;
                self.pllcfg | ready(is_running && self.pll().is_some())
            }
            PLLOUTDIV => self.plloutdiv,
            PROCMONCFG => 0,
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
    /// As [`Prci::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        one_word(offset, width)?;
        let data = data as u32;
        match offset {
            HFROSCCFG => self.hfrosccfg = data & (ENABLE | 0x1F << 16 | 0x3F),
            HFXOSCCFG => self.hfxosccfg = data & ENABLE,
            PLLCFG => {
                self.pllcfg = data & (BYPASS | FROM_CRYSTAL | SELECT | 3 << 10 | 0x3F << 4 | 7);
            }
            PLLOUTDIV => self.plloutdiv = data & 0x3F3F,
            PROCMONCFG => {}
            _ => self.off_map += 1,
        }
        Ok(())
    }
}

/// The `count` bits of `register` from bit `low` on.
fn bits(register: u32, low: u32, count: u32) -> u64 {
    (register >> low & ((1 << count) - 1)).into()
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
