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
    /// `LOAD` does nothing unless the watchdog is enabled.
    LoadNeedsEnable,
    /// `LOAD` reads the counter.
    LoadReadsTheCounter,
    /// `LOAD` is taken at the first place alone.
    OtherPlacesIgnored,
    /// `TIME` is the number before the last tick.
    TimeIsLate,
    /// A tick takes two, as on the RP2040.
    CountsTwice,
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
    /// A debugger that resets a processor changes nothing.
    DebuggerIsUnnoticed,
    /// A reset of the whole chip leaves the reason.
    ReasonSurvivesTheChip,
    /// Every reset by the watchdog clears the scratch registers.
    ScratchIsLost,
    /// The watchdog stays enabled after its reset.
    StaysEnabled,
    /// A reset of the whole chip leaves the scratch registers.
    ScratchSurvivesTheChip,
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
    written: &[(0x0C, u32::MAX), (0x28, u32::MAX), (REASON, 0)],
    gaps: &[0x2C, 0x30, 0x100, 0xFFC],
    read_only: &[(CTRL, TIME), (REASON, u32::MAX)],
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
    pub fn advance(&mut self, ticks: u64) {
        let before = self.watchdog.clone();
        let runs =
            before.controls & ENABLE != 0 && before.controls & before.holds == 0 && ticks > 0;
        match self.wrong {
            Some(Wrong::CountsTwice) => self.watchdog.advance(2 * ticks),
            Some(Wrong::RunsWithoutEnable) => {
                self.watchdog.controls |= ENABLE;
                self.watchdog.advance(ticks);
                if !self.watchdog.fires {
                    self.watchdog.controls = before.controls;
                }
            }
            Some(Wrong::FiresATickLate)
                if runs && before.counter > 0 && ticks == u64::from(before.counter) =>
            {
                self.watchdog.counter = 0;
            }
            Some(Wrong::JtagIgnored) => {
                self.watchdog.holds &= !PAUSE_JTAG;
                self.watchdog.advance(ticks);
            }
            _ => self.watchdog.advance(ticks),
        }
        self.memory = u32::from(runs);
        self.has_fired(&before);
    }

    pub fn reset(&mut self) {
        let before = self.watchdog.clone();
        self.watchdog.reset();
        match self.wrong {
            Some(Wrong::ScratchSurvivesTheChip) => self.watchdog.scratch = before.scratch,
            Some(Wrong::ReasonSurvivesTheChip) => self.watchdog.reason = before.reason,
            _ => {}
        }
    }

    pub fn reset_by_debugger(&mut self) {
        if self.wrong != Some(Wrong::DebuggerIsUnnoticed) {
            self.watchdog.reset_by_debugger();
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
            Some(Wrong::StaysEnabled) => self.watchdog.controls = before.controls,
            _ => {}
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.watchdog.read(offset);
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), REASON) => self.watchdog.read(SCRATCH0),
            (Some(Wrong::RegistersExchanged), SCRATCH0) => self.watchdog.read(REASON),
            (Some(Wrong::LoadReadsTheCounter), LOAD) => Some(self.watchdog.counter),
            (Some(Wrong::TimeIsLate), CTRL) => word.map(|word| word + self.memory),
            (Some(Wrong::TriggerStays), CTRL) => word.map(|word| word | self.memory),
            _ => word,
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.watchdog.clone();
        let is_enabled = before.controls & ENABLE != 0;
        let done = self.watchdog.write(offset, change, data);
        match (self.wrong, offset) {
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
