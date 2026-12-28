//! Modulators that each break one of the contract's 24 obligations, for its negative checks.
use super::super::*;

/// A modulator that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The registers lie in reverse order.
    RegistersReversed,
    /// A byte is answered.
    AnswersBytes,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits of `pwmcfg` keep what is written.
    KeepsReservedBits,
    /// Every block has comparators of 16 bits.
    AlwaysSixteenBits,
    /// `pwms` is the lowest bits of the count, whatever the scale.
    NoScale,
    /// A write to `pwms` sets the count.
    PwmsMovesTheCount,
    /// The counter needs no enable.
    CountsWithoutLeave,
    /// An equal count does not reach a compare value.
    MatchesOnlyAbove,
    /// The pending bits are the outputs of the comparators, without a delay.
    PendingAtOnce,
    /// `pwmzerocmp` does nothing.
    NeverZero,
    /// The count begins again after its own last value only.
    WrapsAtItsEnd,
    /// A counter that stands still at the last value goes to 0.
    WrapsWithoutCounting,
    /// `pwmenoneshot` is never cleared.
    ShootsForEver,
    /// `pwmdeglitch` does nothing.
    DeglitchDoesNothing,
    /// `pwmsticky` does nothing.
    StickyDoesNothing,
    /// A write leaves the pending bits as they are.
    PendingCannotBeWritten,
    /// The center bits do nothing.
    CenterDoesNothing,
    /// A pending bit is held in the second half of a centred cycle too.
    HoldsInTheSecondHalf,
    /// A gang bit looks at the comparator before, not at the next one.
    GangsWithTheOneBefore,
    /// An output is the opposite of its pending bit.
    OutputsAreInverted,
    /// Only the first pending bit is an interrupt.
    OnlyTheFirstInterrupts,
    /// A reset leaves the enables as they are.
    ResetLeavesItRunning,
    /// A reset leaves the registers that have no reset value.
    ResetLeavesTheRest,
}

/// The block under examination: the model, or the model with one thing wrong.
pub struct Port {
    pwm: Pwm,
    wrong: Option<Wrong>,
    /// The last word that was stored.
    stored: u32,
}

impl Port {
    pub fn new(width: u32, wrong: Option<Wrong>) -> Self {
        let always = wrong == Some(Wrong::AlwaysSixteenBits);
        Self {
            pwm: Pwm::new(if always { 16 } else { width }),
            wrong,
            stored: 0,
        }
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn off_map(&self) -> u64 {
        self.pwm.off_map()
    }

    pub fn reset(&mut self) {
        let before = self.pwm.clone();
        self.pwm.reset();
        let enables = ENALWAYS | ENONESHOT;
        match self.wrong {
            Some(Wrong::ResetLeavesItRunning) => self.pwm.settings = before.settings & enables,
            Some(Wrong::ResetLeavesTheRest) => {
                self.pwm = before;
                self.pwm.settings &= !enables;
            }
            _ => {}
        }
    }

    pub fn tick(&mut self) {
        // With nothing wrong this is the model, and nothing is put right behind its back.
        if self.wrong.is_none() {
            return self.pwm.tick();
        }
        let before = self.pwm.clone();
        let pwm = &mut self.pwm;
        match self.wrong {
            Some(Wrong::NoScale) => pwm.settings &= !SCALE,
            Some(Wrong::CountsWithoutLeave) => pwm.settings |= ENALWAYS,
            Some(Wrong::MatchesOnlyAbove) => pwm.compare = pwm.compare.map(|value| value + 1),
            Some(Wrong::NeverZero) => pwm.settings &= !ZEROCMP,
            Some(Wrong::DeglitchDoesNothing) => pwm.settings &= !DEGLITCH,
            Some(Wrong::StickyDoesNothing) => pwm.settings &= !STICKY,
            Some(Wrong::CenterDoesNothing) => pwm.settings &= !(0xF << CENTER),
            _ => {}
        }
        pwm.tick();
        let has_ended = before.settings & ENONESHOT != 0 && pwm.settings & ENONESHOT == 0;
        pwm.settings = before.settings;
        pwm.compare = before.compare;
        if has_ended && self.wrong != Some(Wrong::ShootsForEver) {
            pwm.settings &= !ENONESHOT;
        }
        let is_stopped = before.settings & (ENALWAYS | ENONESHOT) == 0;
        match self.wrong {
            Some(Wrong::WrapsAtItsEnd) if pwm.count == 0 && !before.reaches_first() => {
                pwm.count = (before.count + 1) & (pwm.top() << 15 | 0x7FFF);
            }
            Some(Wrong::WrapsWithoutCounting) if is_stopped && before.scaled() == pwm.top() => {
                pwm.count = 0;
            }
            Some(Wrong::HoldsInTheSecondHalf) if before.holds => pwm.pending |= before.pending,
            _ => {}
        }
    }

    pub fn pending(&self) -> u32 {
        match self.wrong {
            Some(Wrong::OnlyTheFirstInterrupts) => self.pwm.pending() & 1,
            Some(Wrong::PendingAtOnce) => self.at_once(),
            _ => self.pwm.pending(),
        }
    }

    /// The pending bits of the next cycle.
    fn at_once(&self) -> u32 {
        let mut next = self.pwm.clone();
        next.tick();
        next.pending()
    }

    pub fn outputs(&self) -> u32 {
        let pending = self.pwm.pending;
        match self.wrong {
            Some(Wrong::OutputsAreInverted) => !pending & 0xF,
            Some(Wrong::GangsWithTheOneBefore) => {
                pending & !(self.pwm.settings >> GANG & (pending << 1 | pending >> 3))
            }
            _ => self.pwm.outputs(),
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let offset = self.at(offset);
        if width == AccessWidth::B && self.is(Wrong::AnswersBytes) {
            return Ok(0);
        }
        let strays = self.pwm.off_map();
        let value = self.pwm.load(offset, width)? as u32;
        let value = match (self.wrong, offset) {
            (Some(Wrong::OnesInTheGaps), _) if self.pwm.off_map() > strays => u32::MAX,
            (Some(Wrong::KeepsReservedBits), PWMCFG) => value | self.stored & 0xF0,
            (Some(Wrong::NoScale), PWMS) => self.pwm.count & self.pwm.top(),
            _ => value,
        };
        Ok(value.into())
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let offset = self.at(offset);
        let pending = self.pwm.pending;
        self.pwm.store(offset, width, data)?;
        self.stored = data as u32;
        match (self.wrong, offset) {
            (Some(Wrong::PendingCannotBeWritten), PWMCFG) => self.pwm.pending = pending,
            (Some(Wrong::PwmsMovesTheCount), PWMS) => self.pwm.count = data as u32 & self.pwm.top(),
            _ => {}
        }
        Ok(())
    }

    fn at(&self, offset: u64) -> u64 {
        if self.is(Wrong::RegistersReversed) && offset <= PWMCMP3 {
            PWMCMP3 - offset
        } else {
            offset
        }
    }
}

impl Pwm {
    /// `pwmcmp0` ends the cycle here.
    fn reaches_first(&self) -> bool {
        self.settings & ZEROCMP != 0 && self.scaled() >= self.compare[0]
    }
}
