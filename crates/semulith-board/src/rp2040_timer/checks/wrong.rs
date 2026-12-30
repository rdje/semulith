//! Timers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A timer that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The two registers that read the time as it is are exchanged.
    RegistersExchanged,
    /// A tick adds two.
    CountsTwice,
    /// The last number stays.
    StopsAtTheEnd,
    /// A read of `TIMERAWL` keeps the upper half.
    RawLatches,
    /// `TIMEHR` is the upper half as it is.
    HighIsLive,
    /// What is kept stays after it was read.
    LatchStays,
    /// The second read of `TIMELR` keeps nothing.
    FirstLatchStays,
    /// A write to `TIMELW` sets the time.
    LowAtOnce,
    /// `TIMEHW` clears the lower half.
    LowIsLost,
    /// `TIMELW` reads the time.
    WriteOnlyReadsTime,
    /// A new time is taken at the first place alone.
    OtherPlacesIgnored,
    /// A write to an alarm does not arm it.
    ArmsNothing,
    /// An alarm fires if its time has passed.
    FiresWhenPast,
    /// An alarm for the present time does not fire.
    NeedsATick,
    /// An alarm fires each time that the lower half comes round.
    StaysArmed,
    /// A write to `ARMED` does nothing.
    DisarmIgnored,
    /// A write of 0 clears `INTR`.
    AnyWriteClears,
    /// A write to `INTR` at + 0x3000 does nothing.
    ClearPlaceKeeps,
    /// A write to a flag at another place does nothing, but for the one that clears.
    FlagsNeedTheirPlace,
    /// `INTE` holds back what `INTF` asks for.
    ForceIsMasked,
    /// All alarms request the first line.
    OneLine,
    /// `PAUSE` does nothing.
    PauseIgnored,
    /// The two processors are exchanged in `DBGPAUSE`.
    DebugExchanged,
    /// A reset leaves the time.
    TimeSurvives,
}

/// The timer behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    timer: Timer,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    plain: (0x18, u32::MAX),
    written: &[
        (0x10, u32::MAX),
        (0x2C, 6),
        (0x30, 1),
        (0x38, 0xF),
        (0x3C, 0xF),
    ],
    gaps: &[0x44, 0x100, 0xFFC],
    read_only: &[
        (0x08, u32::MAX),
        (0x0C, u32::MAX),
        (0x24, u32::MAX),
        (0x28, u32::MAX),
        (0x40, u32::MAX),
    ],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let timer = Timer::new();
        Self::new(Odd { timer, wrong }, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Timer;
    fn deref(&self) -> &Timer {
        &self.timer
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Timer {
        &mut self.timer
    }
}

impl Odd {
    pub fn tick(&mut self) {
        let before = self.timer.clone();
        self.timer.tick();
        match self.wrong {
            Some(Wrong::CountsTwice) => self.timer.tick(),
            Some(Wrong::StopsAtTheEnd) if before.time == u64::MAX => self.timer = before,
            Some(Wrong::PauseIgnored) if before.is_paused => {
                self.timer.is_paused = false;
                self.timer.tick();
                self.timer.is_paused = true;
            }
            _ => {}
        }
        self.fires();
    }

    pub fn set_debugged(&mut self, processor: usize, is_debugged: bool) {
        let which = match self.wrong {
            Some(Wrong::DebugExchanged) => 1 - processor,
            _ => processor,
        };
        self.timer.set_debugged(which, is_debugged);
    }

    pub fn is_requested(&self, alarm: usize) -> bool {
        match self.wrong {
            Some(Wrong::OneLine) => alarm == 0 && self.timer.requested() != 0,
            Some(Wrong::ForceIsMasked) => {
                (self.fired | self.forced) & self.enabled & 1 << alarm != 0
            }
            _ => self.timer.is_requested(alarm),
        }
    }

    pub fn reset(&mut self) {
        let time = self.timer.time;
        self.timer.reset();
        if self.wrong == Some(Wrong::TimeSurvives) {
            self.timer.time = time;
        }
    }

    /// Alarms once more, by the broken rule.
    fn fires(&mut self) {
        let now = self.timer.halves().1;
        for at in 0..4 {
            let bit = 1 << at;
            let is_past = self.timer.armed & bit != 0 && self.timer.alarms[at] < now;
            let is_now = self.timer.fired & bit != 0 && self.timer.alarms[at] == now;
            match self.wrong {
                Some(Wrong::FiresWhenPast) if is_past => {
                    self.timer.armed &= !bit;
                    self.timer.fired |= bit;
                }
                Some(Wrong::StaysArmed) if is_now => self.timer.armed |= bit,
                _ => {}
            }
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let (high, low) = self.timer.halves();
        let kept = self.timer.kept;
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), TIMERAWH) => Some(low),
            (Some(Wrong::RegistersExchanged), TIMERAWL) => Some(high),
            (Some(Wrong::RawLatches), TIMERAWL) => self.timer.read(TIMELR),
            (Some(Wrong::HighIsLive), TIMEHR) => Some(high),
            (Some(Wrong::WriteOnlyReadsTime), TIMELW) => Some(low),
            (Some(Wrong::LatchStays), TIMEHR) => {
                let half = self.timer.read(offset);
                self.timer.kept = kept;
                half
            }
            (Some(Wrong::FirstLatchStays), TIMELR) if kept.is_some() => Some(low),
            (Some(Wrong::ForceIsMasked), INTS) => {
                Some((self.timer.fired | self.timer.forced) & self.timer.enabled)
            }
            _ => self.timer.read(offset),
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.timer.clone();
        let is_first = change == Change::Write;
        let done = self.timer.write(offset, change, data);
        match (self.wrong, offset) {
            (Some(Wrong::LowAtOnce), TIMELW) => {
                self.timer.time = before.time >> 32 << 32 | u64::from(data)
            }
            (Some(Wrong::LowIsLost), TIMEHW) => self.timer.time = u64::from(data) << 32,
            (Some(Wrong::OtherPlacesIgnored), TIMEHW | TIMELW) if !is_first => self.timer = before,
            (Some(Wrong::ArmsNothing), ALARM0..=ALARM3) => self.timer.armed = before.armed,
            (Some(Wrong::NeedsATick), ALARM0..=ALARM3) => {
                self.timer.fired = before.fired;
                self.timer.armed = before.armed | 1 << ((offset - ALARM0) / 4);
            }
            (Some(Wrong::NeedsATick), TIMEHW) => {
                (self.timer.fired, self.timer.armed) = (before.fired, before.armed);
            }
            (Some(Wrong::DisarmIgnored), ARMED) => self.timer.armed = before.armed,
            (Some(Wrong::AnyWriteClears), INTR) => self.timer.fired = 0,
            (Some(Wrong::ClearPlaceKeeps), INTR) if change == Change::Clear => self.timer = before,
            (Some(Wrong::FlagsNeedTheirPlace), INTR)
                if matches!(change, Change::Toggle | Change::Set) =>
            {
                self.timer = before;
            }
            (Some(Wrong::FlagsNeedTheirPlace), ARMED) if !is_first => self.timer = before,
            _ => {}
        }
        self.fires();
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.timer.strays()
    }
}
