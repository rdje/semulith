//! Clocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A clock that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `PRR` and `OSCCAL` are exchanged.
    ModuleAndCalibrationExchanged,
    /// CKSEL at 6 and 7 is the watch crystal, as the text of §9.5 has it.
    WatchCrystalAsInTheText,
    /// CKSEL at 1 is a clock from outside too.
    ReservedIsOutside,
    /// The calibrated oscillator has the frequency of the shipped chip after its division.
    InsideIs1Megahertz,
    /// CKOUT does nothing.
    GivesNoClock,
    /// 1K is 1000.
    KIsAThousand,
    /// After a reset only the additional cycles pass.
    ResetForgetsTheStart,
    /// RSTDISBL changes no time.
    ForgetsTheMissingPin,
    /// SUT at 3 is no delay.
    ReservedIsNoDelay,
    /// 0 divides by 2, 1 by 4 and so on.
    DividesTwiceAsMuch,
    /// 9 to 15 divide as 8 does.
    ReservedDividesBy256,
    /// CKDIV8 does nothing.
    BeginsUndivided,
    /// CLKPS can always be written.
    DividesWithoutTheKey,
    /// CLKPCE does not go away.
    KeyStays,
    /// CLKPCE again is four cycles again.
    KeyStartsAgain,
    /// The next cycle has the new length already.
    DividesAtOnce,
    /// The first cycle of the new length is twice as long.
    SwitchesAsLateAsItCan,
    /// A store with CLKPCE and another bit ends the four cycles.
    BothBitsEndTheKey,
    /// `OSCCAL` begins at 0.
    CalibrationIsZero,
    /// The upper range of `OSCCAL` is twice as fast.
    CalibrationChangesTheRate,
    /// SE does nothing.
    SleepsWithoutTheBit,
    /// Power-down is power-save.
    SavesInsteadOfGoingDown,
    /// The reserved modes are idle.
    ReservedIsIdle,
    /// Without a crystal the standby modes do nothing.
    StandbyNeedsACrystal,
    /// Noise reduction does not stop the devices.
    DevicesRunInNoiseReduction,
    /// Standby is power-down.
    SourceStopsInStandby,
    /// In power-save timer 2 needs a clock of its own.
    Timer2StopsInPowerSave,
    /// In extended standby it does.
    Timer2NeedsItsOwnClock,
    /// Every interrupt ends every sleep.
    EverythingWakes,
    /// The clock is there at once.
    WakesAtOnce,
    /// After idle the clock needs time.
    IdleNeedsSixCyclesToo,
    /// BODS can always be set.
    NeedsNoKeyForTheSupply,
    /// BODS does not go away.
    SupplyBitStays,
    /// The watch can be turned off in idle too.
    IdleLeavesTheSupply,
    /// It takes no time until the supply is watched again.
    SupplyIsBackAtOnce,
    /// BODSE reads 0.
    SupplyKeyIsHidden,
    /// IVSEL does nothing.
    VectorsStay,
    /// IVSEL can always be written.
    MovesWithoutTheKey,
    /// Interrupts do not wait for the change of the vectors.
    InterruptsComeBetween,
    /// IVCE again changes nothing.
    VectorsKeyDoesNotRenew,
    /// PUD can only be written with the key of IVSEL.
    PullUpsNeedTheKey,
    /// `PRR` does nothing.
    ShutsNothing,
    /// `PRR` shuts timer 2 whatever its clock.
    ShutsTimer2Always,
    /// A reset does not end the sleep.
    SleepsThroughAReset,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub clock: Clock,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    absent: &[(SMCR, 0xF0), (MCUCR, 0x8C), (CLKPR, 0x70), (PRR, 0x10)],
    read_only: &[],
};

/// The calibration byte of the chips in the examinations.
pub const FACTORY: u8 = 0xA7;

impl Bench {
    pub fn with(wrong: Option<Wrong>, fuses: Fuses) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            clock: Clock::new(fuses, FACTORY),
            wrong,
        };
        odd.begin();
        Self::of(odd, SHAPE, fault)
    }

    pub fn new(wrong: Option<Wrong>) -> Self {
        Self::with(wrong, Fuses::SHIPPED)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begin(&mut self) {
        if self.is(Wrong::BeginsUndivided) {
            (self.clock.divide, self.clock.length) = (0, 1);
        }
        if self.is(Wrong::CalibrationIsZero) {
            self.clock.calibration = 0;
        }
    }

    pub fn reset(&mut self) {
        let before = self.clock.clone();
        self.clock.reset();
        self.begin();
        if self.is(Wrong::SleepsThroughAReset) {
            (self.clock.asleep, self.clock.sleep) = (before.asleep, before.sleep);
        }
    }

    pub fn cycle(&mut self) -> u32 {
        let (may_divide, leaves) = (self.clock.may_divide, self.clock.leaves_the_supply);
        let before = self.clock.divide;
        let length = self.clock.cycle();
        if self.is(Wrong::KeyStays) && may_divide.is_open() {
            self.clock.may_divide = may_divide;
        }
        if self.is(Wrong::SupplyBitStays) && leaves.is_open() {
            self.clock.leaves_the_supply = leaves;
        }
        let divide = self.clock.divide;
        match self.wrong {
            Some(Wrong::DividesTwiceAsMuch) => return length * 2,
            Some(Wrong::ReservedDividesBy256) if divide > 8 => self.clock.length = 256,
            Some(Wrong::DividesAtOnce) => self.clock.length = 1 << divide,
            // The cycle after this one is the first of the new length.
            Some(Wrong::SwitchesAsLateAsItCan)
                if before == divide && self.clock.length != length =>
            {
                self.clock.length = 2 << divide;
            }
            _ => {}
        }
        length
    }

    pub fn source(&self) -> Option<Source> {
        match (self.wrong, self.clock.fuses.low & 15) {
            (Some(Wrong::WatchCrystalAsInTheText), 6 | 7) => Some(Source::Watch),
            (Some(Wrong::ReservedIsOutside), 1) => Some(Source::External),
            _ => self.clock.fuses.source(),
        }
    }

    pub fn hertz(&self) -> Option<u32> {
        let hertz = self.clock.hertz()?;
        Some(match self.wrong {
            Some(Wrong::InsideIs1Megahertz) => hertz / 8,
            Some(Wrong::CalibrationChangesTheRate) if self.clock.calibration & 0x80 == 0 => {
                hertz / 2
            }
            _ => hertz,
        })
    }

    pub fn gives_the_clock(&self) -> bool {
        self.clock.fuses.give_the_clock() && !self.is(Wrong::GivesNoClock)
    }

    pub fn start(&self) -> u32 {
        let cycles = self.clock.fuses.start();
        if self.is(Wrong::KIsAThousand) {
            cycles / 1024 * 1000 + cycles % 1024
        } else {
            cycles
        }
    }

    pub fn after_a_reset(&self) -> Delay {
        let mut fuses = self.clock.fuses;
        if self.is(Wrong::ForgetsTheMissingPin) {
            fuses.high |= 0x80;
        }
        let mut delay = fuses.after_a_reset();
        if self.is(Wrong::ResetForgetsTheStart) {
            delay.cycles -= fuses.start();
        }
        if self.is(Wrong::ReservedIsNoDelay) && fuses.low & 15 < 6 && fuses.low & 0x30 == 0x30 {
            delay.watchdog = 0;
        }
        delay
    }

    pub fn sleep(&mut self) -> Option<Mode> {
        let sleep = self.clock.sleep;
        let has_crystal = matches!(
            self.source(),
            Some(Source::Crystal | Source::FullSwing | Source::Watch)
        );
        match self.wrong {
            Some(Wrong::SleepsWithoutTheBit) => self.clock.sleep |= SLEEP_ENABLE,
            Some(Wrong::ReservedIsIdle) if matches!(sleep >> 1, 4 | 5) => {
                self.clock.sleep = SLEEP_ENABLE
            }
            Some(Wrong::SavesInsteadOfGoingDown) if sleep >> 1 == 2 => self.clock.sleep |= 1 << 1,
            Some(Wrong::StandbyNeedsACrystal) if sleep >> 1 >= 6 && !has_crystal => return None,
            _ => {}
        }
        let mode = self.clock.sleep();
        self.clock.sleep = sleep;
        if self.is(Wrong::IdleLeavesTheSupply) {
            self.clock.asleep = mode.map(|mode| (mode, self.clock.leaves_the_supply.is_open()));
        }
        mode
    }

    pub fn running(&self, mode: Mode, is_timer2_apart: bool) -> Running {
        let mut running = mode.running(is_timer2_apart);
        match (self.wrong, mode) {
            (Some(Wrong::DevicesRunInNoiseReduction), Mode::NoiseReduction) => {
                running.devices = true
            }
            (Some(Wrong::SourceStopsInStandby), Mode::Standby) => running.source = false,
            (Some(Wrong::Timer2StopsInPowerSave), Mode::PowerSave) => {
                running.timer2 = is_timer2_apart
            }
            (Some(Wrong::Timer2NeedsItsOwnClock), Mode::ExtendedStandby) => {
                running.timer2 = is_timer2_apart
            }
            _ => {}
        }
        running
    }

    pub fn ends(&self, mode: Mode, cause: Cause, is_timer2_apart: bool) -> bool {
        mode.ends_with(cause, is_timer2_apart) || self.is(Wrong::EverythingWakes)
    }

    pub fn wake(&mut self) -> Delay {
        let mode = self.clock.asleep();
        let mut delay = self.clock.wake();
        match self.wrong {
            Some(Wrong::WakesAtOnce) => delay.cycles = 0,
            Some(Wrong::SupplyIsBackAtOnce) => delay.microseconds = 0,
            Some(Wrong::IdleNeedsSixCyclesToo) if mode == Some(Mode::Idle) => delay.cycles = 6,
            _ => {}
        }
        delay
    }

    pub fn holds_interrupts(&mut self) -> bool {
        self.clock.holds_interrupts() && !self.is(Wrong::InterruptsComeBetween)
    }

    pub fn moves_the_vectors(&self) -> bool {
        self.clock.moves_the_vectors() && !self.is(Wrong::VectorsStay)
    }

    pub fn shut(&self, is_timer2_apart: bool) -> u8 {
        match self.wrong {
            Some(Wrong::ShutsNothing) => 0,
            Some(Wrong::ShutsTimer2Always) => self.clock.shut(false),
            _ => self.clock.shut(is_timer2_apart),
        }
    }

    fn place(&self, at: u16) -> u16 {
        match at {
            PRR if self.is(Wrong::ModuleAndCalibrationExchanged) => OSCCAL,
            OSCCAL if self.is(Wrong::ModuleAndCalibrationExchanged) => PRR,
            _ => at,
        }
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let hidden = if self.is(Wrong::SupplyKeyIsHidden) && at == MCUCR {
            SUPPLY_KEY
        } else {
            0
        };
        Some(self.clock.read(self.place(at))? & !hidden)
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let mut data = data;
        let clock = &mut self.clock;
        let mut before = clock.may_move;
        match (self.wrong, at) {
            (Some(Wrong::DividesWithoutTheKey), CLKPR) if data & DIVIDE_KEY == 0 => {
                clock.may_divide.open(1)
            }
            (Some(Wrong::KeyStartsAgain), CLKPR) if data == DIVIDE_KEY => clock.may_divide.close(),
            (Some(Wrong::BothBitsEndTheKey), CLKPR) if data > DIVIDE_KEY => {
                clock.may_divide.close()
            }
            (Some(Wrong::NeedsNoKeyForTheSupply), MCUCR) => clock.may_leave_the_supply.open(1),
            (Some(Wrong::MovesWithoutTheKey), MCUCR) if data & VECTORS_KEY == 0 => {
                clock.may_move.open(1)
            }
            (Some(Wrong::PullUpsNeedTheKey), MCUCR) if !clock.may_move.is_open() => {
                data = data & !PULL_UPS_OFF | clock.control & PULL_UPS_OFF;
            }
            _ => {}
        }
        self.clock.write(self.place(at), data, bits)?;
        self.cycle();
        if self.is(Wrong::VectorsKeyDoesNotRenew) && before.is_open() && data & VECTORS_KEY != 0 {
            before.cycle();
            self.clock.may_move = before;
        }
        Some(())
    }
}
