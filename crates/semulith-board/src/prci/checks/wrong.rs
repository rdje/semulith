//! Clock generators that each break one of the contract's 25 obligations, for its negative checks.
use super::super::*;

/// A clock generator that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The first four registers lie in reverse order.
    RegistersReversed,
    /// A byte is answered.
    AnswersBytes,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits of `hfrosccfg` keep what is written.
    KeepsReservedBits,
    /// `procmoncfg` keeps what is written.
    ProcmonKeeps,
    /// No oscillator can be switched off.
    NeverOff,
    /// The ready bits are what was written.
    WritableReady,
    /// An oscillator is ready at the second look.
    ReadyLater,
    /// The ring is divided by the value of its field, and by 1 for 0.
    DividesByTheValue,
    /// The trim changes nothing.
    NoTrim,
    /// The ring has a frequency of its own at each trim, not the board's.
    OwnCurve,
    /// The crystal has 16 MHz, whatever the board says.
    SixteenAlways,
    /// The PLL takes the other oscillator.
    ReferenceReversed,
    /// The PLL multiplies by `pllf` + 1.
    FactorNotDoubled,
    /// The PLL divides its reference by up to 8.
    DividesByMoreThanFour,
    /// The PLL divides by 1 for `pllq` = 0.
    QuotientOne,
    /// The PLL runs outside of its ranges.
    AnyRange,
    /// A PLL that is bypassed gives no clock.
    BypassGivesNothing,
    /// A PLL that is bypassed has locked.
    LockedInBypass,
    /// The lock bit is set at the second look.
    LocksAtTheSecondLook,
    /// The PLL drives the core whether it is selected or not.
    AlwaysThePll,
    /// The last divider halves a clock that it should let pass.
    OutputHalved,
    /// Only the lowest bit of `plloutdivby1` counts.
    OnlyBitEight,
    /// The ring starts again when the core's clock stops.
    RingComesBack,
    /// A reset leaves the PLL as it is.
    ResetKeepsThePll,
}

/// The block under examination: the model, or the model with one thing wrong.
pub struct Port {
    prci: Prci,
    wrong: Option<Wrong>,
    /// The last word that was stored.
    stored: u32,
    /// Loads since the last store.
    looks: u32,
}

impl Port {
    pub fn new(sources: Sources, wrong: Option<Wrong>) -> Self {
        Self {
            prci: Prci::new(sources),
            wrong,
            stored: 0,
            looks: 0,
        }
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn off_map(&self) -> u64 {
        self.prci.off_map()
    }

    pub fn reset(&mut self) {
        let pllcfg = self.prci.pllcfg;
        self.prci.reset();
        if self.is(Wrong::ResetKeepsThePll) {
            self.prci.pllcfg = pllcfg;
        }
    }

    /// The block as the wrong one understands its settings.
    fn understood(&self) -> Prci {
        let mut prci = self.prci.clone();
        let Some(wrong) = self.wrong else { return prci };
        let divide = bits(prci.pllcfg, 0, 3) as u32 + 1;
        let multiply = bits(prci.pllcfg, 4, 6) as u32 + 1;
        match wrong {
            Wrong::DividesByTheValue => {
                prci.hfrosccfg -= u32::from(bits(prci.hfrosccfg, 0, 6) != 0);
            }
            Wrong::NoTrim => prci.sources.ring = [prci.sources.ring[16]; 32],
            Wrong::OwnCurve => prci.sources.ring[16] = 72_000_000,
            Wrong::SixteenAlways => prci.sources.crystal = 16_000_000,
            Wrong::ReferenceReversed => prci.pllcfg ^= FROM_CRYSTAL,
            Wrong::FactorNotDoubled => {
                prci.pllcfg = prci.pllcfg & !(0x3F << 4) | (multiply / 2).saturating_sub(1) << 4;
            }
            Wrong::DividesByMoreThanFour if divide > 4 => {
                prci.sources.crystal /= divide;
                prci.pllcfg &= !7;
            }
            Wrong::AlwaysThePll => prci.pllcfg |= SELECT,
            Wrong::OnlyBitEight => prci.plloutdiv &= 0x013F,
            _ => {}
        }
        prci
    }

    pub fn hfclk(&self) -> Option<u64> {
        let prci = self.understood();
        let is_selected = prci.pllcfg & SELECT != 0;
        let clock = prci.hfclk();
        match self.wrong {
            Some(Wrong::QuotientOne) if is_selected && bits(prci.pllcfg, 10, 2) == 0 => {
                let mut half = prci;
                half.pllcfg |= 1 << 10;
                half.hfclk().map(|hz| 2 * hz)
            }
            Some(Wrong::AnyRange) if is_selected && clock.is_none() => prci.crystal(),
            Some(Wrong::BypassGivesNothing) if is_selected && prci.pllcfg & BYPASS != 0 => None,
            Some(Wrong::OutputHalved) if is_selected && prci.plloutdiv >> 8 != 0 => {
                clock.map(|hz| hz / 2)
            }
            Some(Wrong::RingComesBack) if clock.is_none() => Some(1),
            _ => clock,
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let offset = self.place(offset);
        if width == AccessWidth::B && self.is(Wrong::AnswersBytes) {
            return Ok(0);
        }
        // What is ready follows from the settings as they are understood.
        let value = self.understood().load(offset, width)?;
        let value = self.prci.load(offset, width)? & !u64::from(READY) | value & u64::from(READY);
        self.looks += 1;
        let first = self.looks == 1;
        let oscillator = matches!(offset, HFROSCCFG | HFXOSCCFG);
        let named = matches!(offset, HFROSCCFG..=PLLOUTDIV | PROCMONCFG);
        let (stored, ready) = (u64::from(self.stored), u64::from(READY));
        Ok(match self.wrong {
            Some(Wrong::OnesInTheGaps) if !named => u32::MAX.into(),
            Some(Wrong::KeepsReservedBits) if offset == HFROSCCFG => value | stored & 0xFFC0,
            Some(Wrong::ProcmonKeeps) if offset == PROCMONCFG => stored,
            Some(Wrong::WritableReady) if oscillator => value & !ready | stored & ready,
            Some(Wrong::ReadyLater) if oscillator && first => value & !ready,
            Some(Wrong::LockedInBypass) if offset == PLLCFG => value | ready,
            Some(Wrong::LocksAtTheSecondLook) if offset == PLLCFG && first => value & !ready,
            _ => value,
        })
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let offset = self.place(offset);
        let keeps_on = self.is(Wrong::NeverOff) && matches!(offset, HFROSCCFG | HFXOSCCFG);
        let data = data | if keeps_on { ENABLE.into() } else { 0 };
        self.prci.store(offset, width, data)?;
        self.stored = data as u32;
        self.looks = 0;
        Ok(())
    }

    fn place(&self, offset: u64) -> u64 {
        if self.is(Wrong::RegistersReversed) && offset <= PLLOUTDIV {
            PLLOUTDIV - offset
        } else {
            offset
        }
    }
}
