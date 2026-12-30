//! Clock controls that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use super::place;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use semulith_core::env::AccessWidth::W;

/// A clock control that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The interval of the timer and the time to settle are exchanged.
    RegistersExchanged,
    /// The crystal of the fast clock runs with the next cycle.
    StartsAtOnce,
    /// It needs no time to power up.
    PowersUpAtOnce,
    /// It settles in half of the time.
    SettlesInHalfTheTime,
    /// 0 in `HFXODEBOUNCE` is like 1.
    ZeroCountsAsOne,
    /// A new time counts for a crystal that starts.
    NewTimeCountsAtOnce,
    /// The crystal of the fast clock cannot be stopped.
    CrystalGoesOn,
    /// A second start makes no event.
    SecondStartIsSilent,
    /// A start that is stopped makes its event.
    EventAfterTheStop,
    /// `HFCLKRUN` reads 1 when the crystal runs.
    RunWaitsForTheCrystal,
    /// Both registers for a start read 1 after the stop, too.
    RunStays,
    /// `HFCLKSTAT` never names the crystal.
    StateSaysInternal,
    /// `HFCLKSTAT` says that the oscillator inside the chip runs.
    InternalOneRuns,
    /// The source is always the RC oscillator.
    AlwaysTheRc,
    /// There is no slow clock while its crystal starts.
    SilentUntilTheCrystal,
    /// `LFXODEBOUNCE` changes nothing.
    LongTimeIsShort,
    /// The RC oscillator runs with the next cycle.
    RcAtOnce,
    /// The event for the clock that is made from the fast one does not come at once.
    MadeALittleLater,
    /// A signal from outside needs no time.
    OutsideAtOnce,
    /// The source 3 is the RC oscillator.
    ThreeIsTheRc,
    /// A new source counts for a clock that runs.
    NewSourceCountsAtOnce,
    /// `LFCLKSRCCOPY` reads `LFCLKSRC`.
    CopyFollows,
    /// `LFCLKSTAT` names the source that a program wants.
    StateSaysTheWantedOne,
    /// `LFCLKRUN` reads 1 when the clock runs.
    RunWaitsForTheClock,
    /// The slow clock cannot be stopped.
    SlowClockGoesOn,
    /// Each half of a period begins with a whole cycle.
    RoundsThePeriod,
    /// The RC oscillator is 1.6 % slow.
    RcIsSlow,
    /// A period begins anew with another source.
    SwitchBeginsAnew,
    /// The watchdog does not turn the RC oscillator on.
    WatchdogWaits,
    /// Every reset stops the RC oscillator.
    ResetStopsTheRc,
    /// System OFF changes nothing.
    RunsInSystemOff,
    /// `CAL` does nothing.
    NeverDone,
    /// A calibration takes one cycle more.
    CalibratesLonger,
    /// `DONE` comes without the crystal of the fast clock.
    DoneWithoutTheCrystal,
    /// A second `CAL` begins the calibration again.
    CalibrationBeginsAnew,
    /// `DONE` comes when the RC oscillator stops.
    DoneAtTheStop,
    /// The calibration timer counts half of its interval.
    TimerCountsHalf,
    /// The timer takes a stop before it has begun.
    TakesEveryTask,
    /// `CTSTOP` does nothing while the timer runs.
    TimerCannotBeStopped,
    /// A task that changes nothing makes no event.
    SecondTaskIsSilent,
    /// A second `CTSTART` begins the count again.
    TimerBeginsAnew,
    /// The timer begins and ends with its task.
    AnswersAtOnce,
    /// The timer counts without the slow clock.
    CountsWithoutAClock,
    /// 0 in `CTIV` is the longest interval.
    ZeroIsAWholeRound,
    /// `TRACECONFIG` reads 0.
    TraceForgets,
    /// Every reset clears `CTIV`.
    IntervalIsCleared,
    /// The settings outlive a reset.
    SettingsSurvive,
}

/// The clock control behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub clock: Clock,
    wrong: Option<Wrong>,
    /// A program has started the fast crystal, and the slow clock.
    was_started: [bool; 2],
    /// Cycles without the slow clock.
    idle: u32,
}

impl Port {
    /// The clock control of a chip that has just got its supply. The crystal needs 60 microseconds to power up.
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::with_crystal(wrong, 60)
    }

    pub fn with_crystal(wrong: Option<Wrong>, power_up: u32) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (HFCLKSTART, |odd: &mut Odd| {
                std::mem::replace(&mut odd.clock.fast, Oscillator::Stands) != Oscillator::Stands
            }),
            written: &[
                (LFCLKSRC, 0x3_0003),
                (HFXODEBOUNCE, 0xFF),
                (LFXODEBOUNCE, 1),
                (CTIV, 0x7F),
                (TRACECONFIG, 0x3_0003),
            ],
            gaps: &[
                0x1C, 0x78, 0x108, 0x114, 0x124, 0x130, 0x200, 0x300, 0x400, 0x410, 0x420, 0x514,
                0x51C, 0x524, 0x530, 0x534, 0x53C, 0x558, 0x560, 0xFFC,
            ],
            read_only: &[
                (HFCLKRUN, 1),
                (HFCLKSTAT, 0x1_0001),
                (LFCLKRUN, 1),
                (LFCLKSTAT, 0x1_0003),
                (LFCLKSRCCOPY, 3),
            ],
        };
        let is_quick = wrong == Some(Wrong::PowersUpAtOnce);
        let odd = Odd {
            clock: Clock::new(if is_quick { 0 } else { power_up }),
            wrong,
            was_started: [false; 2],
            idle: 0,
        };
        Self::new(odd, shape, fault)
    }

    pub fn resets(&mut self, why: Reset) {
        let odd = &mut self.block;
        let before = odd.clock.clone();
        odd.clock.reset(why);
        match odd.wrong {
            Some(Wrong::ResetStopsTheRc) if before.is_needed => {
                odd.clock.rc = Oscillator::Starts(RC_START);
            }
            Some(Wrong::IntervalIsCleared) => odd.clock.interval = 0,
            Some(Wrong::SettingsSurvive) => odd.clock.fast_settling = before.fast_settling,
            _ => {}
        }
        odd.was_started = [false; 2];
    }
}

impl Odd {
    /// A cycle, with the edge of the slow clock.
    pub fn tick(&mut self) -> Option<bool> {
        let it = &mut self.clock;
        let source = it.slow_source();
        if self.wrong == Some(Wrong::RcIsSlow) && source == Some(RC) {
            it.beat = it.beat.saturating_sub(1);
        }
        if self.wrong == Some(Wrong::CountsWithoutAClock) && source.is_none() {
            self.idle += 1;
            if self.idle.is_multiple_of(488) {
                it.count();
            }
        }
        let timer = it.timer;
        let edge = it.tick();
        if edge.is_some() && self.wrong == Some(Wrong::RoundsThePeriod) {
            it.beat = 0;
        }
        self.switched(source);
        self.counted(timer);
        edge
    }

    /// A step of the slow clock, for the calibration timer alone.
    pub fn step(&mut self) {
        let timer = self.clock.timer;
        self.clock.count();
        self.counted(timer);
    }

    /// The timer was at `before` until this step.
    fn counted(&mut self, before: Timer) {
        let it = &mut self.clock;
        if before != Timer::Begins || it.timer == Timer::Begins {
            return;
        }
        match (self.wrong, it.timer) {
            (Some(Wrong::TimerCountsHalf), Timer::Counts(left)) => {
                it.timer = Timer::Counts(left / 2);
            }
            (Some(Wrong::ZeroIsAWholeRound), Timer::Stands) => {
                it.timer = Timer::Counts(128 * INTERVAL);
                self.forget(CTTO);
            }
            _ => {}
        }
    }

    fn switched(&mut self, before: Option<u32>) {
        let source = self.clock.slow_source();
        if self.wrong == Some(Wrong::SwitchBeginsAnew) && before != source {
            (self.clock.beat, self.clock.is_high) = (0, false);
        }
    }

    fn forget(&mut self, event: u32) {
        self.clock
            .store(place(event), W, 0)
            .expect("the register is there");
    }

    pub fn need(&mut self, is_needed: bool) {
        if self.wrong != Some(Wrong::WatchdogWaits) {
            self.clock.need(is_needed);
        }
    }

    pub fn turn_off(&mut self) {
        if self.wrong != Some(Wrong::RunsInSystemOff) {
            self.clock.turn_off();
        }
    }

    pub fn has_crystal(&self) -> bool {
        self.clock.has_crystal()
    }

    /// What is wrong before the model does a task. The answer is whether it does it at all.
    fn before(&mut self, task: u32) -> bool {
        let it = &mut self.clock;
        let Some(wrong) = self.wrong else { return true };
        match (wrong, task) {
            (Wrong::CrystalGoesOn, HFCLKSTOP)
            | (Wrong::SlowClockGoesOn, LFCLKSTOP)
            | (Wrong::NeverDone, CAL) => return false,
            (Wrong::SecondStartIsSilent, HFCLKSTART) => return !it.has_crystal(),
            (Wrong::SecondStartIsSilent, LFCLKSTART) => return !it.is_started,
            (Wrong::SecondTaskIsSilent, CTSTART) => return it.timer == Timer::Stands,
            (Wrong::SecondTaskIsSilent, CTSTOP) => return it.timer != Timer::Stands,
            (Wrong::TimerCannotBeStopped, CTSTOP) => return it.timer == Timer::Stands,
            (Wrong::EventAfterTheStop, HFCLKSTOP) if matches!(it.fast, Oscillator::Starts(_)) => {
                it.happen(HFCLKSTARTED);
            }
            (Wrong::EventAfterTheStop, LFCLKSTOP) if matches!(it.rc, Oscillator::Starts(_)) => {
                it.happen(LFCLKSTARTED);
            }
            (Wrong::DoneAtTheStop, LFCLKSTOP) if it.calibrates.is_some() => it.happen(DONE),
            (Wrong::DoneWithoutTheCrystal, CAL) if !it.has_crystal() => it.happen(DONE),
            (Wrong::CalibrationBeginsAnew, CAL) => it.calibrates = None,
            (Wrong::TakesEveryTask, CTSTOP) if it.timer == Timer::Begins => {
                it.timer = Timer::Stands;
            }
            (Wrong::TimerBeginsAnew, CTSTART) => {
                if let Timer::Counts(left) = &mut it.timer {
                    *left = it.interval * INTERVAL;
                }
            }
            _ => {}
        }
        true
    }

    /// What is wrong after it.
    fn after(&mut self, task: u32, was_new: bool) {
        let it = &mut self.clock;
        let Some(wrong) = self.wrong else { return };
        match (wrong, task) {
            (Wrong::StartsAtOnce, HFCLKSTART) if was_new => it.fast = Oscillator::Starts(1),
            (Wrong::SettlesInHalfTheTime, HFCLKSTART) if was_new => {
                it.fast = Oscillator::Starts(it.power_up + it.fast_settling * SETTLING / 2);
            }
            (Wrong::ZeroCountsAsOne, HFCLKSTART) if was_new && it.fast_settling == 0 => {
                it.fast = Oscillator::Starts(it.power_up + SETTLING);
            }
            (Wrong::SilentUntilTheCrystal, LFCLKSTART) if it.copy == CRYSTAL => {
                it.rc = Oscillator::Stands;
            }
            (Wrong::LongTimeIsShort, LFCLKSTART) if it.crystal != Oscillator::Stands => {
                it.crystal = Oscillator::Starts(QUARTER_SECOND);
            }
            (Wrong::RcAtOnce, LFCLKSTART) if it.rc != Oscillator::Stands => {
                it.rc = Oscillator::Starts(1);
            }
            (Wrong::MadeALittleLater, LFCLKSTART) if it.copy == SYNTHESIZED => {
                self.forget(LFCLKSTARTED);
            }
            (Wrong::OutsideAtOnce, LFCLKSTART) if it.source & 0x2_0003 == 0x2_0001 => {
                it.crystal = Oscillator::Starts(1);
            }
            (Wrong::CalibratesLonger, CAL) => {
                it.calibrates = it.calibrates.map(|left| left + 1);
            }
            (Wrong::AnswersAtOnce, CTSTART | CTSTOP) => it.count(),
            _ => {}
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.clock.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.clock.signals()
    }

    fn start(&mut self, task: u32) {
        let was_new = match task {
            HFCLKSTART => self.clock.fast == Oscillator::Stands,
            _ => !self.clock.is_started,
        };
        if !self.before(task) {
            return;
        }
        let source = self.clock.source;
        match self.wrong {
            Some(Wrong::AlwaysTheRc) => self.clock.source = RC,
            Some(Wrong::ThreeIsTheRc) if source & 3 == 3 => self.clock.source = RC,
            _ => {}
        }
        self.clock.start(task);
        self.clock.source = source;
        match task {
            HFCLKSTART => self.was_started[0] = true,
            LFCLKSTART => self.was_started[1] = true,
            _ => {}
        }
        self.after(task, was_new);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.clock.read(offset);
        let it = &self.clock;
        match (self.wrong, offset) {
            (Some(Wrong::RunWaitsForTheCrystal), HFCLKRUN) => Some(it.has_crystal().into()),
            (Some(Wrong::RunStays), HFCLKRUN) => Some(self.was_started[0].into()),
            (Some(Wrong::RunStays), LFCLKRUN) => Some(self.was_started[1].into()),
            (Some(Wrong::StateSaysInternal), HFCLKSTAT) => word.map(|word| word & !1),
            (Some(Wrong::InternalOneRuns), HFCLKSTAT) => word.map(|word| word | RUNS),
            (Some(Wrong::CopyFollows), LFCLKSRCCOPY) => Some(it.source & 3),
            (Some(Wrong::StateSaysTheWantedOne), LFCLKSTAT) => {
                Some(it.slow_source().map_or(0, |_| RUNS | it.copy))
            }
            (Some(Wrong::RunWaitsForTheClock), LFCLKRUN) => {
                Some((it.is_started && it.slow_source().is_some()).into())
            }
            (Some(Wrong::TraceForgets), TRACECONFIG) => Some(0),
            _ => word,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let place = match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), CTIV) => HFXODEBOUNCE,
            (Some(Wrong::RegistersExchanged), HFXODEBOUNCE) => CTIV,
            _ => offset,
        };
        let answer = self.clock.write(place, data);
        let it = &mut self.clock;
        match (self.wrong, offset) {
            (Some(Wrong::NewTimeCountsAtOnce), HFXODEBOUNCE) => {
                if let Oscillator::Starts(left) = &mut it.fast {
                    *left = it.power_up + it.fast_settling * SETTLING;
                }
            }
            (Some(Wrong::NewSourceCountsAtOnce), LFCLKSRC) if it.is_started => {
                it.start(LFCLKSTOP);
                it.start(LFCLKSTART);
            }
            _ => {}
        }
        answer
    }
}
