//! Crystal oscillators that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// An oscillator that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The delay and the counter are exchanged.
    RegistersExchanged,
    /// The two codes are exchanged.
    CodesExchanged,
    /// A code that is not known starts it, as in the RP2040.
    InvalidStarts,
    /// `CTRL` reads the codes of what it does.
    CtrlReadsItsEffect,
    /// No bad write is noticed.
    BadWriteUnnoticed,
    /// Any write to `STATUS` clears the flag.
    AnyWriteClears,
    /// Only a write at the first place clears the flag.
    OnePlaceClears,
    /// `STATUS` does not show the range.
    RangeNotShown,
    /// A code that is not known chooses a range by its last bits.
    InvalidRangeIsTaken,
    /// Another range is set after a power-up.
    StartsInTheLastRange,
    /// `ENABLED` waits for the delay.
    EnabledMeansStable,
    /// `ENABLED` falls in a pause.
    EnabledFallsInAPause,
    /// The delay is one swing too short.
    DelayTooShort,
    /// The factor 4 has no effect.
    FactorIgnored,
    /// The delay is taken at the start.
    DelayTakenAtTheStart,
    /// A start of an oscillator that runs begins the delay again.
    EachStartBeginsAgain,
    /// Its clock comes out from the first swing on.
    ComesOutAtOnce,
    /// A second start needs no delay.
    StaysStable,
    /// The word that pauses it does nothing.
    PauseIgnored,
    /// The clock is stable as soon as it wakes.
    WakesAtOnce,
    /// An invalid word leaves the pause as it is.
    InvalidKeepsThePause,
    /// `DORMANT` reads the word that began the last pause.
    ReadsTheLastPause,
    /// The counter runs one swing longer.
    CountIsOneLonger,
    /// `COUNT` reads what remains, as in the RP2040.
    CountReadsTheNumber,
    /// A count of 1 to 3 is taken as it is.
    SmallCountsAreTaken,
    /// The counter waits until the clock is stable.
    CountWaits,
    /// A running count cannot be replaced.
    CountKeepsRunning,
    /// It runs after a power-up.
    StartsRunning,
}

const SHAPE: Shape = Shape {
    plain: (STARTUP, 0x0010_3FFF),
    written: &[
        (STATUS, 0),
        (STARTUP, 0x0010_3FFF),
        (COUNT, 1),
        (CTRL, 0x00FF_FFFF),
    ],
    gaps: &[0x14, 0x18, 0x1C, 0x20, 0xFFC],
    read_only: &[(0x04, 0x8000_1003)],
};

/// The oscillator under examination: the model, or the model with one thing wrong.
pub struct Odd {
    xosc: Xosc,
    wrong: Option<Wrong>,
    delay: Option<u32>,
    was_paused: bool,
}

/// The same behind the bus.
pub struct Port(Bent<Odd>);

impl Deref for Port {
    type Target = Bent<Odd>;
    fn deref(&self) -> &Bent<Odd> {
        &self.0
    }
}

impl DerefMut for Port {
    fn deref_mut(&mut self) -> &mut Bent<Odd> {
        &mut self.0
    }
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            xosc: Xosc::new(),
            wrong,
            delay: None,
            was_paused: false,
        };
        odd.begins();
        Self(Bent::new(odd, SHAPE, fault))
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        if self.is(Wrong::StartsRunning) {
            self.xosc.is_enabled = true;
        }
        if self.is(Wrong::StartsInTheLastRange) {
            (self.xosc.range, self.xosc.ctrl) = (3, STOP << 12 | 0xAA3);
        }
    }

    pub fn reset(&mut self) {
        self.xosc.reset();
        self.begins();
    }

    pub fn is_running(&self) -> bool {
        self.xosc.is_running()
    }

    pub fn is_stable(&self) -> bool {
        self.xosc.is_stable()
    }

    pub fn has_output(&self) -> bool {
        self.xosc.has_output() || self.is(Wrong::ComesOutAtOnce) && self.is_running()
    }

    pub fn wake(&mut self) {
        self.xosc.wake();
        if self.is(Wrong::WakesAtOnce) {
            self.xosc.is_stable = true;
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        let (kept, count) = (self.xosc.startup, self.xosc.count);
        match self.wrong {
            Some(Wrong::FactorIgnored) => self.xosc.startup &= !X4,
            Some(Wrong::DelayTakenAtTheStart) => self.xosc.startup = self.delay.unwrap_or(kept),
            _ => {}
        }
        let was_stable = self.xosc.is_stable;
        self.xosc.advance(cycles);
        self.xosc.startup = kept;
        match self.wrong {
            Some(Wrong::DelayTooShort) if self.is_running() => {
                self.xosc.is_stable |= self.xosc.swings + 1 >= self.xosc.delay();
            }
            Some(Wrong::CountWaits) if !was_stable => self.xosc.count = count,
            _ => {}
        }
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            STARTUP | COUNT if self.is(Wrong::RegistersExchanged) => STARTUP + COUNT - offset,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let value = self.xosc.read(self.place(offset))?;
        Some(match (offset, self.wrong) {
            (CTRL, Some(Wrong::CtrlReadsItsEffect)) => {
                let code = if self.xosc.is_enabled { START } else { STOP };
                code << 12 | RANGE | self.xosc.range
            }
            (STATUS, Some(Wrong::RangeNotShown)) => value & !3,
            (COUNT, Some(Wrong::CountReadsTheNumber)) => self.xosc.count,
            (STATUS, Some(Wrong::BadWriteUnnoticed)) => value & !BADWRITE,
            (STATUS, Some(Wrong::EnabledMeansStable)) if value & STABLE == 0 => value & !ENABLED,
            (STATUS, Some(Wrong::EnabledFallsInAPause)) if self.xosc.is_paused => value & !ENABLED,
            (DORMANT, Some(Wrong::ReadsTheLastPause)) if self.was_paused => PAUSE,
            _ => value,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let offset = self.place(offset);
        let before = self.xosc.clone();
        let old = self.read(offset)?;
        let new = change.of(old, data);
        self.xosc.write(offset, change, data)?;
        let xosc = &mut self.xosc;
        match (offset, self.wrong) {
            (CTRL, Some(Wrong::CodesExchanged)) => match new >> 12 {
                START => xosc.is_enabled = false,
                STOP => xosc.is_enabled = true,
                _ => {}
            },
            (CTRL, Some(Wrong::InvalidStarts)) if new >> 12 != STOP => xosc.is_enabled = true,
            (CTRL, Some(Wrong::InvalidRangeIsTaken)) => xosc.range = new & 3,
            (CTRL, Some(Wrong::DelayTakenAtTheStart)) => self.delay = Some(xosc.startup),
            (CTRL, Some(Wrong::EachStartBeginsAgain)) => (xosc.swings, xosc.is_stable) = (0, false),
            (CTRL, Some(Wrong::StaysStable)) => xosc.is_stable = before.is_stable,
            (STATUS, Some(Wrong::AnyWriteClears)) => xosc.bad_write = false,
            (STATUS, Some(Wrong::OnePlaceClears)) if change != Change::Write => {
                xosc.bad_write = before.bad_write;
            }
            (DORMANT, Some(Wrong::PauseIgnored)) => {
                (xosc.is_paused, xosc.is_stable) = (false, before.is_stable);
            }
            (DORMANT, Some(Wrong::InvalidKeepsThePause)) if !matches!(new, PAUSE | RESUME) => {
                xosc.is_paused = before.is_paused;
            }
            (COUNT, Some(Wrong::CountKeepsRunning)) if before.count != 0 => {
                xosc.count = before.count;
            }
            (COUNT, Some(Wrong::CountIsOneLonger)) if xosc.count != 0 => xosc.count += 1,
            (COUNT, Some(Wrong::SmallCountsAreTaken)) => xosc.count = data & 0xFFFF,
            _ => {}
        }
        self.was_paused |= self.xosc.is_paused;
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.xosc.strays()
    }
}
