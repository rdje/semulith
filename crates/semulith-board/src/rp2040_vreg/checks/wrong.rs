//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The controls of the regulator and those of the detection are exchanged.
    RegistersExchanged,
    /// After a power-up 1.05 V are selected.
    StartsAtLowPower,
    /// The regulator holds the voltage of the next code.
    VoltageOfTheNextCode,
    /// High impedance and shutdown are exchanged.
    ModesExchanged,
    /// `ROK` rises at 80%.
    RokAtEighty,
    /// It falls where it rises.
    RokFallsAtNinety,
    /// A higher voltage leaves it set.
    RaisedKeepsRok,
    /// A pin that is let go leaves it set.
    ReleasedKeepsRok,
    /// So does a pin that is pulled down.
    ShutKeepsRok,
    /// Any voltage starts the chip.
    StartsAtAnyVoltage,
    /// A voltage below the first threshold resets the chip, without a detection.
    FallsWithThePower,
    /// There is no detection.
    NoBrownOut,
    /// A brown-out has no delay.
    ShortOnesCount,
    /// The detection is active as soon as the chip runs.
    ActiveAtOnce,
    /// It cannot be switched off.
    DetectsAlways,
    /// It is active as soon as it is switched on.
    EnabledAtOnce,
    /// It is active right after a reset of its register.
    ResetIsActiveAtOnce,
    /// The threshold is that of the next code.
    ThresholdOfTheNextCode,
    /// A new threshold counts at once.
    ProgrammedAtOnce,
    /// A second change counts when the first one would have.
    FirstChangeCounts,
    /// The delays have their greatest length.
    DelaysAreTheGreatest,
    /// The first threshold has its greatest value.
    ThresholdIsTheGreatest,
    /// A reset leaves the regulator as it is.
    StaysShut,
    /// A regulator that is shut down is on again after a millisecond.
    ShutdownEnds,
    /// `RUN` does nothing.
    RunIsIgnored,
    /// A high `RUN` starts the chip, whatever else holds it.
    RunIsEnough,
    /// The debugger leaves no flag.
    RescueSetsNoFlag,
    /// The reasons of all resets are kept.
    ReasonsAdd,
    /// Of two causes the last one is told.
    LastReasonCounts,
    /// The flag cannot be cleared.
    FlagStays,
    /// A reset by `RUN` leaves the flag.
    RunKeepsTheFlag,
    /// A new start of the sequence clears the reason.
    RestartClearsTheReason,
}

/// The block behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    supply: Supply,
    wrong: Option<Wrong>,
    grounded: u64,
}

const SHAPE: Shape = Shape {
    plain: (VREG, 0xF3),
    written: &[(VREG, 0xF3), (BOD, 0xF1), (CHIP_RESET, 0)],
    gaps: &[0xC, 0x100, 0xFFC],
    read_only: &[
        (VREG, ROK),
        (CHIP_RESET, HAD_POR | HAD_RUN | HAD_PSM_RESTART),
    ],
};

impl Port {
    /// A block without power yet.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            supply: Supply::new(),
            wrong,
            grounded: 0,
        };
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Supply;
    fn deref(&self) -> &Supply {
        &self.supply
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Supply {
        &mut self.supply
    }
}

impl Odd {
    fn is_wrong(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn reset(&mut self) {
        self.supply.reset();
        if self.is_wrong(Wrong::ResetIsActiveAtOnce) {
            self.supply.wakes = 0;
        }
        if self.is_wrong(Wrong::RestartClearsTheReason) {
            self.supply.history = 0;
        }
    }

    pub fn output(&self) -> Output {
        match (self.wrong, self.supply.output()) {
            (Some(Wrong::VoltageOfTheNextCode), Output::Regulated(_)) => {
                Output::Regulated(volts((self.supply.regulator >> VSEL & 0xF) + 1))
            }
            (Some(Wrong::ModesExchanged), Output::Released) => Output::Grounded,
            (Some(Wrong::ModesExchanged), Output::Grounded) => Output::Released,
            (_, output) => output,
        }
    }

    pub fn set_core(&mut self, millivolts: u32) {
        let seen = match self.wrong {
            Some(Wrong::StartsAtAnyVoltage) if !self.supply.is_powered && millivolts > 0 => 1100,
            Some(Wrong::ThresholdIsTheGreatest) if !self.supply.is_powered => {
                millivolts.saturating_sub(33)
            }
            _ => millivolts,
        };
        self.supply.set_core(seen);
        if self.is_wrong(Wrong::FallsWithThePower) && self.supply.is_powered && millivolts <= GOOD {
            self.supply.is_powered = false;
            self.after(Supply::hold);
        }
        if self.is_wrong(Wrong::ShortOnesCount)
            && self.supply.is_powered
            && self.supply.is_wanting()
        {
            self.supply.since = BROWN_OUT;
        }
    }

    pub fn set_run(&mut self, level: bool) {
        if self.is_wrong(Wrong::RunIsIgnored) {
            return;
        }
        self.after(|supply| supply.set_run(level));
        if self.is_wrong(Wrong::RunIsEnough) && level {
            self.supply.holds = 0;
        }
    }

    pub fn set_rescue(&mut self, holds: bool) {
        self.after(|supply| supply.set_rescue(holds));
    }

    /// Let the block do something, and repair or spoil what it says of the reset.
    fn after(&mut self, act: impl FnOnce(&mut Supply)) {
        let before = self.supply.clone();
        act(&mut self.supply);
        let supply = &mut self.supply;
        let has_ended = before.holds != 0 && supply.holds == 0;
        match self.wrong {
            Some(Wrong::RescueSetsNoFlag) if has_ended => supply.history &= !PSM_RESTART_FLAG,
            Some(Wrong::ReasonsAdd) if has_ended => supply.history |= before.history,
            Some(Wrong::RunKeepsTheFlag) if has_ended => {
                supply.history |= before.history & PSM_RESTART_FLAG
            }
            Some(Wrong::LastReasonCounts) if supply.holds != 0 => {
                supply.holds = match (supply.is_powered, supply.runs) {
                    (false, _) => HAD_POR,
                    (_, false) => HAD_RUN,
                    _ => HAD_PSM_RESTART,
                };
            }
            Some(Wrong::StaysShut) => supply.regulator = before.regulator,
            Some(Wrong::ActiveAtOnce) if has_ended => supply.wakes = 0,
            _ => {}
        }
    }

    pub fn advance(&mut self, nanoseconds: u64) {
        let is_on = self.supply.detection & EN;
        match self.wrong {
            Some(Wrong::NoBrownOut) => self.supply.detection &= !EN,
            Some(Wrong::DetectsAlways) => self.supply.detection |= EN,
            _ => {}
        }
        let is_slow = self.is_wrong(Wrong::DelaysAreTheGreatest);
        let step = if is_slow {
            nanoseconds * 3 / 10
        } else {
            nanoseconds
        };
        self.after(|supply| supply.advance(step));
        if matches!(self.wrong, Some(Wrong::NoBrownOut | Wrong::DetectsAlways)) {
            self.supply.detection = self.supply.detection & !EN | is_on;
        }
        let is_grounded = self.supply.output() == Output::Grounded;
        self.grounded = if is_grounded {
            self.grounded + nanoseconds
        } else {
            0
        };
        if self.is_wrong(Wrong::ShutdownEnds) && self.grounded >= 1_000_000 {
            self.supply.regulator = REGULATES;
        }
    }

    /// `ROK`, as the wrong blocks see it.
    fn status(&self, word: u32) -> u32 {
        let supply = &self.supply;
        let Output::Regulated(selected) = supply.output() else {
            return word;
        };
        let rises = match self.wrong {
            Some(Wrong::RokAtEighty) => 80,
            Some(Wrong::RokFallsAtNinety) => 90,
            _ => return word,
        };
        let is_set = 100 * supply.given >= rises * selected;
        word & !ROK | if is_set { ROK } else { 0 }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let offset = match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), VREG) => BOD,
            (Some(Wrong::RegistersExchanged), BOD) => VREG,
            _ => offset,
        };
        let word = self.supply.read(offset)?;
        Some(match self.wrong {
            Some(Wrong::StartsAtLowPower)
                if offset == VREG && self.supply.regulator == REGULATES =>
            {
                word - 0x10
            }
            _ if offset == VREG => self.status(word),
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.supply.clone();
        let done = self.supply.write(offset, change, data);
        let supply = &mut self.supply;
        let is_set = |bit: u32| supply.regulator & bit != 0;
        let keeps = match self.wrong {
            Some(Wrong::RaisedKeepsRok) => is_set(EN) && !is_set(HIZ),
            Some(Wrong::ReleasedKeepsRok) => is_set(EN) && is_set(HIZ),
            Some(Wrong::ShutKeepsRok) => !is_set(EN),
            _ => false,
        };
        if keeps && offset == VREG {
            supply.is_regulated = before.is_regulated;
        }
        match (self.wrong, supply.next) {
            (Some(Wrong::EnabledAtOnce), _) if offset == BOD => supply.wakes = 0,
            (Some(Wrong::ThresholdOfTheNextCode), Some((_, after))) => {
                supply.next = Some((threshold((supply.detection >> VSEL) + 1), after));
            }
            (Some(Wrong::ProgrammedAtOnce), Some((next, _))) => {
                supply.threshold = next;
                supply.next = None;
            }
            (Some(Wrong::FirstChangeCounts), Some((next, _))) => {
                supply.next = Some((next, before.next.map_or(PROGRAM, |(_, after)| after)));
            }
            (Some(Wrong::FlagStays), _) => supply.history = before.history,
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.supply.strays()
    }
}
