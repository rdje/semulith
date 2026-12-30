//! What the two kinds of serial ports of the nRF52833 have in common (product specification, §6.31 and §6.32): how a byte
//! stands on a line, and how a receiver finds it there.
//!
//! A line at rest is 1. A byte begins with a 0, its bits follow with the lowest one first, then a parity if there is to be
//! one, and one or two stop bits, which are 1. The specification does not say when a receiver reads a bit. An [`Ear`] reads
//! each one in its middle, and has the byte in the middle of the first stop bit.

/// The bit of `CONFIG` for flow control.
pub const FLOW: u32 = 1;
/// Those for a parity. It is there if all of them are 1.
pub const PARITY: u32 = 7 << 1;
/// That for a second stop bit.
pub const TWO_STOPS: u32 = 1 << 4;
/// That for an odd parity.
pub const ODD: u32 = 1 << 8;

/// The bit of `ERRORSRC` for a byte that came while there was no room.
pub const OVERRUN: u32 = 1;
/// That for a wrong parity.
pub const WRONG_PARITY: u32 = 1 << 1;
/// That for a stop bit of 0.
pub const FRAMING: u32 = 1 << 2;
/// That for a line that was 0 for longer than a byte.
pub const BREAK: u32 = 1 << 3;

/// How a byte stands on the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    /// Cycles of a bit.
    pub bit: u64,
    has_parity: bool,
    is_odd: bool,
    /// How many stop bits there are.
    pub stops: u32,
}

impl Format {
    /// What `BAUDRATE` and `CONFIG` say. A bit takes 2^32 / `BAUDRATE` cycles, without the remainder.
    #[must_use]
    pub fn of(baud: u32, config: u32) -> Self {
        Self {
            bit: (1 << 32) / u64::from(baud.max(1)),
            has_parity: config & PARITY == PARITY,
            is_odd: config & ODD != 0,
            stops: 1 + u32::from(config & TWO_STOPS != 0),
        }
    }

    /// Bits of a byte, from the 0 at its beginning to its last stop bit.
    const fn bits(self) -> u32 {
        9 + self.has_parity as u32 + self.stops
    }

    /// Cycles of a byte.
    #[must_use]
    pub const fn time(self) -> u64 {
        self.bits() as u64 * self.bit
    }

    /// The bit that makes the number of ones even, or odd.
    const fn parity(self, byte: u8) -> bool {
        byte.count_ones().is_multiple_of(2) == self.is_odd
    }
}

/// A byte on its way to the other end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sending {
    /// What is left of its bits, the one on the line lowest. Behind them the line is 1.
    frame: u32,
    bits: u32,
    /// Cycles of the bit on the line that are left, and those of a whole one.
    pub(crate) left: u64,
    pub(crate) bit: u64,
}

impl Sending {
    /// Its first bit goes on the line.
    #[must_use]
    pub fn new(byte: u8, format: Format) -> Self {
        let parity = format.has_parity && !format.parity(byte);
        Self {
            frame: !(1 | u32::from(!byte) << 1 | u32::from(parity) << 9),
            bits: format.bits(),
            left: format.bit,
            bit: format.bit,
        }
    }

    /// The level of the line.
    #[must_use]
    pub const fn level(&self) -> bool {
        self.frame & 1 != 0
    }

    /// Cycles until the next bit.
    #[must_use]
    pub const fn left(&self) -> u64 {
        self.left
    }

    /// So many cycles pass, at most [`Sending::left`]. Whether the byte is sent.
    pub fn pass(&mut self, cycles: u64) -> bool {
        self.left -= cycles;
        if self.left == 0 {
            self.frame >>= 1;
            self.bits -= 1;
            self.left = self.bit;
        }
        self.bits == 0
    }
}

/// What a receiver has seen of its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// It is 1, or has not been so yet if `is_fresh` is false.
    Rests { is_fresh: bool },
    /// A byte arrives: the bits so far, their number, and the cycles until the next one is read.
    Arrives {
        bits: u32,
        count: u32,
        left: u64,
        format: Format,
    },
    /// The stop bit was a 0: how many cycles the line has to be 0 in all for a break, if there was none yet.
    Fails(Option<u64>),
}

/// What it has found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// A byte, and whether its parity is wrong.
    Byte(u8, bool),
    /// One whose stop bit is 0.
    Framing,
    /// A line that has been 0 for longer than a byte takes.
    Break,
}

/// The ear of a receiver. It is only asked while the receiver listens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ear {
    pub(crate) line: Line,
    /// For how many cycles the line has been 0.
    low: u64,
}

impl Default for Ear {
    fn default() -> Self {
        Self::new()
    }
}

impl Ear {
    /// It has heard nothing. A byte can begin when the line has been 1.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            line: Line::Rests { is_fresh: false },
            low: 0,
        }
    }

    /// The line has this level now. A byte that begins with it has this format.
    pub fn look(&mut self, level: bool, format: Format) {
        if level {
            self.low = 0;
        }
        match self.line {
            Line::Rests { is_fresh: true } if !level => {
                self.line = Line::Arrives {
                    bits: 0,
                    count: 0,
                    left: (format.bit / 2).max(1),
                    format,
                };
            }
            Line::Rests { .. } | Line::Fails(_) if level => {
                self.line = Line::Rests { is_fresh: true };
            }
            _ => {}
        }
    }

    /// Whether nothing comes of what it has heard so far, if its line stays as it is.
    #[must_use]
    pub const fn is_idle(&self) -> bool {
        matches!(self.line, Line::Rests { .. } | Line::Fails(None))
    }

    /// Cycles until it reads a bit. A break is found later too, because the line stays as it is.
    #[must_use]
    pub const fn left(&self) -> Option<u64> {
        match self.line {
            Line::Arrives { left, .. } => Some(left),
            _ => None,
        }
    }

    /// The line has had this level for so many cycles, at most [`Ear::left`].
    pub fn pass(&mut self, cycles: u64, level: bool) -> Option<Heard> {
        if !level {
            self.low += cycles;
        }
        match &mut self.line {
            Line::Arrives { left, .. } => {
                *left -= cycles;
                if *left == 0 {
                    return self.read(level);
                }
            }
            Line::Fails(Some(all)) if self.low > *all => {
                self.line = Line::Fails(None);
                return Some(Heard::Break);
            }
            _ => {}
        }
        None
    }

    /// It reads a bit.
    fn read(&mut self, level: bool) -> Option<Heard> {
        let Line::Arrives {
            bits,
            count,
            left,
            format,
        } = &mut self.line
        else {
            return None;
        };
        *bits |= u32::from(level) << *count;
        *count += 1;
        *left = format.bit;
        let (bits, count, format) = (*bits, *count, *format);
        if bits & 1 != 0 {
            // It was over in the middle of the first bit.
            self.line = Line::Rests { is_fresh: true };
            return None;
        }
        if count <= format.bits() - format.stops {
            return None;
        }
        if !level {
            self.line = Line::Fails(Some(format.time()));
            return Some(Heard::Framing);
        }
        self.line = Line::Rests { is_fresh: true };
        let byte = (bits >> 1) as u8;
        let is_wrong = format.has_parity && format.parity(byte) != (bits >> 9 & 1 != 0);
        Some(Heard::Byte(byte, is_wrong))
    }
}

#[cfg(test)]
pub(crate) mod tests;
