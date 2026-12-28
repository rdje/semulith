//! The two shift registers of a serial port, bit by bit. They count periods of the clock that is 16
//! times the baud rate: BAUDOUT for the transmitter, and RCLK for the receiver (SLLS177I §7.7.8 and
//! §7.7.11, and "False-Start Bit Detection" in §1).
//!
//! The part has one of each. So has whatever is at the other end of its line.
use super::frame::{data_bits, half_bits, parity, Frame};
use super::{BI, FE, PARITY, PE};
use crate::carry::{Carrier, Carry, Damaged};

/// The periods in half a bit time.
pub const HALF_BIT: u16 = 8;
/// The periods in a bit time.
pub const BIT: u16 = 2 * HALF_BIT;

/// How many periods a character of LCR's format takes.
#[must_use]
pub fn character_periods(lcr: u8) -> u16 {
    u16::from(half_bits(lcr)) * HALF_BIT
}

/// A character that is leaving, bit after bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leaving {
    frame: Frame,
    passed: u16,
}

carried!(Leaving { frame, passed });

impl Leaving {
    /// The start bit of `frame` begins.
    #[must_use]
    pub fn new(frame: Frame) -> Self {
        Self { frame, passed: 0 }
    }

    /// The level of the line now: `true` marks.
    #[must_use]
    pub fn marks(&self) -> bool {
        self.frame.marks((self.passed / HALF_BIT) as u8)
    }

    /// The periods until the level may change.
    #[must_use]
    pub fn next(&self) -> u16 {
        HALF_BIT - self.passed % HALF_BIT
    }

    /// `periods` pass, no more than [`Leaving::next`].
    pub fn pass(&mut self, periods: u16) {
        debug_assert!(periods <= self.next());
        self.passed += periods;
    }

    /// Whether this is the middle of the first stop bit, where a receiver has the character.
    #[must_use]
    pub fn arrives(&self) -> bool {
        self.passed == u16::from(self.frame.half_bits_to_arrive()) * HALF_BIT
    }

    /// The periods until the character has left.
    #[must_use]
    pub fn left(&self) -> u16 {
        u16::from(self.frame.half_bits()) * HALF_BIT - self.passed
    }
}

/// What the receiver is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Hearing {
    /// It waits for a start bit.
    #[default]
    Nothing,
    /// A start bit began `passed` periods ago. The bits sampled since are in `bits`, the first one
    /// lowest, and the line has been spacing all the time if `spaced`.
    Character {
        lcr: u8,
        passed: u16,
        bits: u16,
        spaced: bool,
    },
    /// A break: the next character waits until the line has marked for two samples, of which it
    /// has seen `marks`.
    Break { marks: u8 },
}

impl Carry for Hearing {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut what = match self {
            Self::Nothing => 0u8,
            Self::Character { .. } => 1,
            Self::Break { .. } => 2,
        };
        what.carry(by)?;
        let (mut lcr, mut passed, mut bits, mut spaced, mut marks) = (0, 0, 0, false, 0);
        if let Self::Character {
            lcr: a,
            passed: b,
            bits: c,
            spaced: d,
        } = *self
        {
            (lcr, passed, bits, spaced) = (a, b, c, d);
        }
        if let Self::Break { marks: seen } = *self {
            marks = seen;
        }
        lcr.carry(by)?;
        passed.carry(by)?;
        bits.carry(by)?;
        spaced.carry(by)?;
        marks.carry(by)?;
        *self = match what {
            0 => Self::Nothing,
            1 => Self::Character {
                lcr,
                passed,
                bits,
                spaced,
            },
            2 => Self::Break { marks },
            _ => return Err(Damaged("what the receiver does")),
        };
        Ok(())
    }
}

/// The receiver's shift register: it samples the line in the middle of each bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ear {
    /// The line is at the spacing level.
    spaces: bool,
    hearing: Hearing,
}

carried!(Ear { spaces, hearing });

impl Ear {
    /// The line has this level from now on: `true` marks. A start bit begins a character, which the
    /// receiver takes in LCR's format.
    pub fn hear(&mut self, marks: bool, lcr: u8) {
        self.spaces = !marks;
        match self.hearing {
            Hearing::Nothing if self.spaces => {
                self.hearing = Hearing::Character {
                    lcr,
                    passed: 0,
                    bits: 0,
                    spaced: true,
                };
            }
            Hearing::Break { .. } if self.spaces => self.hearing = Hearing::Break { marks: 0 },
            _ => {}
        }
    }

    /// The periods until the receiver does something, if the line keeps its level.
    #[must_use]
    pub fn next(&self) -> Option<u16> {
        match self.hearing {
            Hearing::Nothing => None,
            Hearing::Break { marks } => (!self.spaces).then_some(2 - u16::from(marks)),
            Hearing::Character {
                lcr,
                passed,
                spaced,
                ..
            } => Some(if passed < stop_sample(lcr) {
                // To the middle of the next bit. A sample is taken when its period has passed.
                BIT - (passed + HALF_BIT) % BIT
            } else if spaced && self.spaces {
                character_periods(lcr) + 1 - passed
            } else {
                1
            }),
        }
    }

    /// `periods` pass at the line's level, no more than [`Ear::next`] if that is some. Returns a
    /// character that has arrived: its data bits, and its errors in the bits of LSR.
    pub fn pass(&mut self, periods: u16) -> Option<(u8, u8)> {
        debug_assert!(self.next().is_none_or(|next| periods <= next));
        match &mut self.hearing {
            // No time has passed, so no sample is taken.
            _ if periods == 0 => None,
            Hearing::Nothing => None,
            Hearing::Break { .. } if self.spaces => None,
            Hearing::Break { marks } => {
                *marks += periods as u8;
                if *marks == 2 {
                    self.hearing = Hearing::Nothing;
                }
                None
            }
            Hearing::Character { passed, spaced, .. } => {
                *passed += periods;
                *spaced &= self.spaces;
                self.sample()
            }
        }
    }

    /// The first data bit of a character has been received, and not yet the whole character.
    #[must_use]
    pub fn has_a_data_bit(&self) -> bool {
        matches!(self.hearing, Hearing::Character { passed, .. } if passed >= BIT + HALF_BIT)
    }

    /// A character is arriving.
    #[must_use]
    pub fn hears(&self) -> bool {
        matches!(self.hearing, Hearing::Character { .. })
    }

    /// Look at the line, if it is time to.
    fn sample(&mut self) -> Option<(u8, u8)> {
        let Hearing::Character {
            lcr,
            passed,
            ref mut bits,
            spaced,
        } = self.hearing
        else {
            return None;
        };
        let stop = stop_sample(lcr);
        if passed < stop {
            if passed % BIT == HALF_BIT {
                *bits |= u16::from(!self.spaces) << (passed / BIT);
                if *bits & 1 != 0 {
                    // The start bit is over before its middle: it was none.
                    self.hearing = Hearing::Nothing;
                }
            }
            return None;
        }
        let bits = *bits;
        if passed == stop && !self.spaces {
            self.hearing = Hearing::Nothing;
            return Some(read(bits, lcr, 0));
        }
        // No stop bit. If the line has been spacing all the time this may be a break, which is longer
        // than a whole character: wait and see.
        if spaced {
            if passed <= character_periods(lcr) {
                return None;
            }
            self.hearing = Hearing::Break { marks: 0 };
            return Some(read(bits, lcr, FE | BI));
        }
        self.hearing = Hearing::Nothing;
        if passed == stop {
            // This is taken for the next start bit. Its second sample comes a period later.
            self.hearing = Hearing::Character {
                lcr,
                passed: HALF_BIT - 1,
                bits: 0,
                spaced: true,
            };
        }
        Some(read(bits, lcr, FE))
    }
}

/// The periods from the start bit's beginning to the middle of the first stop bit, the last sample.
fn stop_sample(lcr: u8) -> u16 {
    BIT * u16::from(1 + data_bits(lcr) + u8::from(lcr & PARITY != 0)) + HALF_BIT
}

/// The character in the sampled `bits`, with the errors it has beside a parity error.
fn read(bits: u16, lcr: u8, errors: u8) -> (u8, u8) {
    let count = data_bits(lcr);
    let word = (bits >> 1) as u8 & (0xFF >> (8 - count));
    let wrong = lcr & PARITY != 0 && (bits >> (1 + count) & 1 != 0) != parity(word, lcr);
    (word, errors | if wrong { PE } else { 0 })
}
