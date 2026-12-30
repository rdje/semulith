//! Watchdogs that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A watchdog that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The first two scratch registers are exchanged with what stands before them.
    RegistersExchanged,
    /// A tick takes a cycle more.
    TickIsOneLonger,
    /// `COUNT` has the cycles that have passed.
    CountsUp,
    /// With 0 cycles a tick comes in each.
    ZeroIsOne,
    /// A write to `TICK` leaves the interval that has begun.
    IntervalGoesOn,
    /// `COUNT` still has a number when the ticks are stopped.
    CountStays,
    /// `RUNNING` is `ENABLE`.
    RunningIsEnable,
    /// No tick comes unless the watchdog is enabled.
    TickNeedsEnable,
    /// `LOAD` does nothing unless the watchdog is enabled.
    LoadNeedsEnable,
    /// `LOAD` reads the counter.
    LoadReadsTheCounter,
    /// `LOAD` is taken at the first place alone.
    OtherPlacesIgnored,
    /// `TIME` is the number of ticks.
    TimeIsInTicks,
    /// A tick takes one.
    CountsOnce,
    /// The counter never stands.
    RunsWithoutEnable,
    /// The tick after the last one resets the chip.
    FiresATickLate,
    /// A watchdog that is enabled at 0 fires at once.
    ZeroFiresAtOnce,
    /// The two processors are exchanged.
    DebugExchanged,
    /// JTAG pauses nothing.
    JtagIgnored,
    /// `TRIGGER` does nothing unless the watchdog is enabled.
    TriggerNeedsEnable,
    /// `TRIGGER` reads 1 once it was written.
    TriggerStays,
    /// The two reasons are exchanged.
    ReasonsExchanged,
    /// A reset by the watchdog clears the scratch registers.
    ScratchIsLost,
    /// The watchdog stays enabled after its reset.
    StaysEnabled,
    /// The pin RUN leaves the scratch registers.
    ScratchSurvivesRun,
}

/// The watchdog behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    watchdog: Watchdog,
    wrong: Option<Wrong>,
    /// What else a broken rule has to remember.
    memory: u32,
}

const SHAPE: Shape = Shape {
    plain: (0x18, u32::MAX),
    written: &[(0x0C, u32::MAX), (0x28, u32::MAX), (0x2C, 0xF_FFFF)],
    gaps: &[0x30, 0x100, 0xFFC],
    read_only: &[(0x00, TIME), (0x08, u32::MAX), (0x2C, 0xF_FC00)],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            watchdog: Watchdog::new(),
            wrong,
            memory: 0,
        };
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Watchdog;
    fn deref(&self) -> &Watchdog {
        &self.watchdog
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Watchdog {
        &mut self.watchdog
    }
}

impl Odd {
    pub fn cycle(&mut self) -> bool {
        let is_enabled = self.watchdog.controls & ENABLE != 0;
        let before = self.watchdog.clone();
        let is_last = before.is_running() && before.left == 1;
        match self.wrong {
            Some(Wrong::TickIsOneLonger) if is_last && self.memory == 0 => {
                self.memory = 1;
                return false;
            }
            Some(Wrong::ZeroIsOne) if before.tick == TICKS => return true,
            Some(Wrong::TickNeedsEnable) if !is_enabled => return false,
            Some(Wrong::CountsOnce) if is_enabled && is_last => self.watchdog.counter += 1,
            Some(Wrong::RunsWithoutEnable) => self.watchdog.controls |= ENABLE,
            Some(Wrong::FiresATickLate) if is_enabled && is_last && before.counter > 0 => {
                self.watchdog.counter += PER_TICK;
                let came = self.watchdog.cycle();
                self.watchdog.counter = before.counter.saturating_sub(PER_TICK);
                return came;
            }
            Some(Wrong::JtagIgnored) => self.watchdog.holds &= !PAUSE_JTAG,
            _ => {}
        }
        self.memory = 0;
        let came = self.watchdog.cycle();
        if self.wrong == Some(Wrong::RunsWithoutEnable) && !is_enabled {
            self.watchdog.controls &= !ENABLE;
        }
        self.has_fired(&before);
        came
    }

    pub fn reset(&mut self) {
        let scratch = self.watchdog.scratch;
        self.watchdog.reset();
        if self.wrong == Some(Wrong::ScratchSurvivesRun) {
            self.watchdog.scratch = scratch;
        }
    }

    pub fn set_debugged(&mut self, processor: usize, is_debugged: bool) {
        let which = match self.wrong {
            Some(Wrong::DebugExchanged) => 1 - processor,
            _ => processor,
        };
        self.watchdog.set_debugged(which, is_debugged);
    }

    /// The state after a reset once more, by the broken rule.
    fn has_fired(&mut self, before: &Watchdog) {
        if !self.watchdog.fires || before.fires {
            return;
        }
        match self.wrong {
            Some(Wrong::ReasonsExchanged) => self.watchdog.reason ^= BY_TIMER | BY_FORCE,
            Some(Wrong::ScratchIsLost) => self.watchdog.scratch = [0; 8],
            Some(Wrong::StaysEnabled) => {
                self.watchdog.controls = before.controls;
                (self.watchdog.tick, self.watchdog.left) = (before.tick, before.tick & CYCLES);
            }
            _ => {}
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.watchdog.read(offset);
        let is_running = self.watchdog.is_running();
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), REASON) => self.watchdog.read(SCRATCH0),
            (Some(Wrong::RegistersExchanged), SCRATCH0) => self.watchdog.read(REASON),
            (Some(Wrong::CountsUp), TICK) if is_running => {
                let passed = (self.watchdog.tick & CYCLES) - self.watchdog.left;
                Some((passed << COUNT) | RUNNING | self.watchdog.tick)
            }
            (Some(Wrong::CountStays), TICK) if !is_running => {
                Some(self.memory << COUNT | self.watchdog.tick)
            }
            (Some(Wrong::RunningIsEnable), TICK) if self.watchdog.tick & TICKS != 0 => {
                word.map(|word| word | RUNNING)
            }
            (Some(Wrong::LoadReadsTheCounter), LOAD) => Some(self.watchdog.counter),
            (Some(Wrong::TimeIsInTicks), CTRL) => {
                Some(self.watchdog.controls | (self.watchdog.counter / 2))
            }
            (Some(Wrong::TriggerStays), CTRL) => word.map(|word| word | self.memory),
            _ => word,
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.watchdog.clone();
        let is_enabled = before.controls & ENABLE != 0;
        let done = self.watchdog.write(offset, change, data);
        match (self.wrong, offset) {
            (Some(Wrong::IntervalGoesOn), TICK) if before.is_running() => {
                self.watchdog.left = before.left
            }
            (Some(Wrong::CountStays), TICK) => self.memory = before.left,
            (Some(Wrong::LoadNeedsEnable), LOAD) if !is_enabled => self.watchdog = before.clone(),
            (Some(Wrong::OtherPlacesIgnored), LOAD) if change != Change::Write => {
                self.watchdog = before.clone();
            }
            (Some(Wrong::ZeroFiresAtOnce), CTRL)
                if self.watchdog.controls & ENABLE != 0 && self.watchdog.counter == 0 =>
            {
                self.watchdog.fire(BY_TIMER);
            }
            (Some(Wrong::TriggerNeedsEnable), CTRL) if !is_enabled && self.watchdog.fires => {
                self.watchdog = before.clone();
            }
            (Some(Wrong::TriggerStays), CTRL) if self.watchdog.fires => self.memory = TRIGGER,
            _ => {}
        }
        self.has_fired(&before);
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.watchdog.strays()
    }
}
