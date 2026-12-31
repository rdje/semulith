//! Ring oscillators that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use super::RING;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// An oscillator that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The drives of the two halves are exchanged.
    RegistersExchanged,
    /// The two codes are exchanged.
    CodesExchanged,
    /// An invalid setting stops it.
    InvalidStops,
    /// `CTRL` reads what it does.
    CtrlReadsItsEffect,
    /// No bad write is noticed.
    BadWriteUnnoticed,
    /// The range after a reset is a bad write.
    UnsetRangeIsBad,
    /// Any write to `STATUS` clears the flag.
    AnyWriteClears,
    /// Only a write at the first place clears the flag.
    OnePlaceClears,
    /// Every ring is as fast as the nominal one.
    RingIsFixed,
    /// Four stages and two are exchanged, as if the codes counted up.
    HighAndTooHighExchanged,
    /// An unknown range has six stages.
    UnknownRangeIsMedium,
    /// More drive makes a stage slower.
    DriveSlows,
    /// More drive shortens only one half of a stage's delay.
    HalfTheDelayIsFixed,
    /// The stages outside of the ring count too.
    AllStagesCount,
    /// The drives count with any word above them.
    AnyWordApplies,
    /// The two bits for a random drive do nothing.
    RandomIgnored,
    /// A stage whose drive is random has every bit set.
    RandomIsTheFastest,
    /// The two bits for a random drive need `0x9696`.
    RandomNeedsTheWord,
    /// `RANDOM` always reads its first value.
    SeedIsLost,
    /// A divider of 0 divides by 1.
    NoDividerIsOne,
    /// The divider is 32 after a reset.
    DividerStartsAt32,
    /// With an invalid divider the clock is the ring's.
    InvalidDividerIsOne,
    /// `DIV` reads the number that divides.
    DivReadsTheNumber,
    /// The second output cannot be switched off.
    SecondOutputAlwaysOn,
    /// The divider is never seen to run.
    DividerNeverRuns,
    /// It is stable at the second look after a start.
    StableLater,
    /// `ENABLED` falls in a pause.
    EnabledFallsInAPause,
    /// The word that pauses it does nothing.
    PauseIgnored,
    /// An interrupt does not wake it.
    NeverWakes,
    /// An invalid word leaves the pause as it is.
    InvalidKeepsThePause,
    /// `DORMANT` reads the word that began the last pause.
    ReadsTheLastPause,
    /// A pause puts the drives back.
    ForgetsInAPause,
    /// The counter goes on below 0.
    CountWraps,
    /// The counter counts the ring.
    CountsTheRing,
    /// The counter goes on without a clock.
    CountsWithoutAClock,
    /// A running count cannot be replaced.
    CountKeepsRunning,
    /// Every bit is 1.
    AlwaysOne,
    /// Time moves the sequence too.
    TimeMovesTheSequence,
    /// The bits change without a clock.
    ChangesWithoutAClock,
    /// It is off after a power-up.
    StartsOff,
}

const SHAPE: Shape = Shape {
    plain: (FREQA, 0xFFFF_77FF),
    written: &[
        (STATUS, 0x8001_1000),
        (FREQA, 0xFFFF_77FF),
        (FREQB, 0xFFFF_7777),
        (RANDOM, u32::MAX),
        (DIV, 0xFFFF),
        (PHASE, 0xFFF),
        (COUNT, 0xFFFF),
        (CTRL, 0xFF_FFFF),
    ],
    gaps: &[0x28, 0x2C, 0x800, 0xFFC],
    // Not `RANDOMBIT`, which changes by itself.
    read_only: &[(0x1C, 0x8001_1000)],
};

/// The oscillator under examination: the model, or the model with one thing wrong.
pub struct Odd {
    rosc: Rosc,
    wrong: Option<Wrong>,
    looks: u32,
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
        Self::with_ring(wrong, RING)
    }

    pub fn with_ring(wrong: Option<Wrong>, ring: u64) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let ring = if wrong == Some(Wrong::RingIsFixed) {
            RING
        } else {
            ring
        };
        let mut odd = Odd {
            rosc: Rosc::new(ring),
            wrong,
            looks: 1,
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
        if self.is(Wrong::StartsOff) {
            self.rosc.ctrl = STOP << 12 | 0xAA0;
        }
        if self.is(Wrong::DividerStartsAt32) {
            self.rosc.div = DIV_PASS + 32;
        }
    }

    pub fn reset(&mut self) {
        self.rosc.reset();
        self.begins();
    }

    pub fn wake(&mut self) {
        if !self.is(Wrong::NeverWakes) {
            self.rosc.wake();
        }
    }

    /// The model, as it would be with the settings that a wrong oscillator believes in.
    fn believed(&self) -> Rosc {
        let mut rosc = self.rosc.clone();
        let range = rosc.ctrl & 0xFFF;
        let is_known = matches!(range, LOW | MEDIUM | HIGH | TOO_HIGH);
        match self.wrong {
            Some(Wrong::HighAndTooHighExchanged) if range & !1 == TOO_HIGH => rosc.ctrl ^= 1,
            Some(Wrong::UnknownRangeIsMedium) if !is_known => {
                rosc.ctrl = rosc.ctrl & !0xFFF | MEDIUM;
            }
            Some(Wrong::AllStagesCount) if is_known => rosc.ctrl = rosc.ctrl & !0xFFF | LOW,
            Some(Wrong::AnyWordApplies) => {
                rosc.freqa = rosc.freqa & 0xFFFF | PASS << 16;
                rosc.freqb = rosc.freqb & 0xFFFF | PASS << 16;
            }
            Some(Wrong::NoDividerIsOne) if rosc.div == DIV_PASS => rosc.div += 1,
            Some(Wrong::InvalidDividerIsOne) if rosc.div & !127 != DIV_PASS => {
                rosc.div = DIV_PASS + 1;
            }
            Some(Wrong::RandomIgnored) => rosc.freqa &= !AT_RANDOM,
            Some(Wrong::RandomIsTheFastest) => {
                let drives = (0..2).fold(rosc.freqa, |drives, stage| {
                    match drives >> (4 * stage) & 8 {
                        0 => drives,
                        _ => drives | 7 << (4 * stage),
                    }
                });
                rosc.freqa = PASS << 16 | drives & DRIVES;
            }
            Some(Wrong::RandomNeedsTheWord) if rosc.freqa >> 16 != PASS => rosc.freqa &= !AT_RANDOM,
            _ => {}
        }
        rosc
    }

    pub fn output(&self) -> Option<u64> {
        let rosc = self.believed();
        let hz = rosc.output()?;
        let drives: Vec<u64> = (0..8).map(|stage| rosc.delay(stage)).collect();
        let sum: u64 = drives.iter().sum();
        Some(match self.wrong {
            // The same amount, in the other direction.
            Some(Wrong::DriveSlows) => hz * sum / SLOWEST * sum / SLOWEST,
            Some(Wrong::HalfTheDelayIsFixed) => {
                let whole = |delay: u64| match delay {
                    48 => 72,
                    32 => 64,
                    24 => 60,
                    _ => delay,
                };
                hz * sum / drives.into_iter().map(whole).sum::<u64>()
            }
            // Twice as fast as the drives alone say, in a ring of half the length.
            Some(Wrong::AllStagesCount) => {
                let stages = match self.rosc.ctrl & 0xFFF {
                    MEDIUM => 6,
                    HIGH => 4,
                    TOO_HIGH => 2,
                    _ => 8,
                };
                hz * 8 / stages
            }
            _ => hz,
        })
    }

    pub fn second_output(&self) -> Option<u64> {
        match self.wrong {
            Some(Wrong::SecondOutputAlwaysOn) => self.output(),
            _ => self.rosc.second_output(),
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        let count = self.rosc.count;
        let cycles = match self.wrong {
            Some(Wrong::CountsTheRing) if self.rosc.div == DIV_PASS + 8 => 8 * cycles,
            _ => cycles,
        };
        self.rosc.advance(cycles);
        match self.wrong {
            Some(Wrong::CountWraps) if self.rosc.is_running() => {
                self.rosc.count = count.wrapping_sub(cycles as u32) & 0xFFFF;
            }
            Some(Wrong::CountsWithoutAClock) => {
                self.rosc.count = u64::from(count).saturating_sub(cycles) as u32;
            }
            Some(Wrong::TimeMovesTheSequence) => self.rosc.random ^= cycles as u32,
            _ => {}
        }
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            FREQA | FREQB if self.is(Wrong::RegistersExchanged) => FREQA + FREQB - offset,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let value = self.rosc.read(self.place(offset))?;
        if offset == STATUS {
            self.looks += 1;
        }
        Some(match (offset, self.wrong) {
            (CTRL, Some(Wrong::CtrlReadsItsEffect)) if value >> 12 != STOP => START << 12 | LOW,
            (DORMANT, Some(Wrong::ReadsTheLastPause)) if self.was_paused => PAUSE,
            (RANDOM, Some(Wrong::SeedIsLost)) => FIRST_SEED,
            (DIV, Some(Wrong::DivReadsTheNumber)) => value & 127,
            (STATUS, Some(Wrong::BadWriteUnnoticed)) => value & !BADWRITE,
            (STATUS, Some(Wrong::DividerNeverRuns)) => value & !DIV_RUNNING,
            (STATUS, Some(Wrong::StableLater)) if self.looks == 1 => value & !STABLE,
            (STATUS, Some(Wrong::EnabledFallsInAPause)) if self.rosc.is_paused => value & !ENABLED,
            (RANDOMBIT, Some(Wrong::AlwaysOne)) => 1,
            (RANDOMBIT, Some(Wrong::ChangesWithoutAClock)) if !self.rosc.is_running() => {
                self.looks += 1;
                self.looks & 1
            }
            _ => value,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let offset = self.place(offset);
        let before = self.rosc.clone();
        self.rosc.write(offset, change, data)?;
        self.looks = 0;
        let rosc = &mut self.rosc;
        let (code, range) = (rosc.ctrl >> 12, rosc.ctrl & 0xFFF);
        match (offset, self.wrong) {
            (CTRL, Some(Wrong::CodesExchanged)) => match code {
                START => rosc.ctrl = STOP << 12 | range,
                STOP => rosc.ctrl = START << 12 | range,
                _ => {}
            },
            (CTRL, Some(Wrong::InvalidStops)) if code != START => {
                rosc.ctrl = STOP << 12 | range;
            }
            (CTRL, Some(Wrong::UnsetRangeIsBad)) => rosc.bad_write |= range == UNSET,
            (STATUS, Some(Wrong::AnyWriteClears)) => rosc.bad_write = false,
            (STATUS, Some(Wrong::OnePlaceClears)) if change != Change::Write => {
                rosc.bad_write = before.bad_write;
            }
            (DORMANT, Some(Wrong::PauseIgnored)) => rosc.is_paused = false,
            (DORMANT, Some(Wrong::InvalidKeepsThePause)) if data != PAUSE && data != RESUME => {
                rosc.is_paused = before.is_paused;
            }
            (DORMANT, Some(Wrong::ForgetsInAPause)) => (rosc.freqa, rosc.freqb) = (0, 0),
            (COUNT, Some(Wrong::CountKeepsRunning)) if before.count != 0 => {
                rosc.count = before.count;
            }
            _ => {}
        }
        self.was_paused |= self.rosc.is_paused;
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.rosc.strays()
    }
}
