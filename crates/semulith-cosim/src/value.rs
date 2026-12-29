//! What a port has: some bits, each of which is 0, 1, unknown or not driven.
use std::fmt;

/// The value of a port of up to 128 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Value {
    width: u32,
    /// The level of each bit that has one. Of the others, 1 is `z` and 0 is `x`.
    bits: u128,
    /// The bits without a level.
    open: u128,
}

/// So many of the lowest bits.
const fn mask(width: u32) -> u128 {
    if width >= 128 {
        u128::MAX
    } else {
        (1 << width) - 1
    }
}

impl Value {
    /// The widest port.
    pub const WIDEST: u32 = 128;

    /// A number of `width` bits. None if it does not fit, or if there is no such port.
    #[must_use]
    pub const fn of(width: u32, number: u128) -> Option<Self> {
        if width == 0 || width > Self::WIDEST || number & !mask(width) != 0 {
            return None;
        }
        Some(Self {
            width,
            bits: number,
            open: 0,
        })
    }

    /// One bit.
    #[must_use]
    pub const fn bit(level: bool) -> Self {
        Self {
            width: 1,
            bits: level as u128,
            open: 0,
        }
    }

    /// `width` unknown bits, as a register has them before it was reset.
    ///
    /// # Panics
    /// If there is no port of this width.
    #[must_use]
    pub const fn unknown(width: u32) -> Self {
        assert!(width > 0 && width <= Self::WIDEST);
        Self {
            width,
            bits: 0,
            open: mask(width),
        }
    }

    /// One character for each bit, the highest first.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let width = u32::try_from(text.len()).ok()?;
        if width == 0 || width > Self::WIDEST {
            return None;
        }
        let (mut bits, mut open) = (0, 0);
        for letter in text.bytes() {
            let (level, is_open) = match letter {
                b'0' => (0, 0),
                b'1' => (1, 0),
                b'x' => (0, 1),
                b'z' => (1, 1),
                _ => return None,
            };
            (bits, open) = (bits << 1 | level, open << 1 | is_open);
        }
        Some(Self { width, bits, open })
    }

    /// How many bits it has.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The number, if every bit has a level.
    #[must_use]
    pub const fn number(&self) -> Option<u128> {
        if self.open == 0 {
            Some(self.bits)
        } else {
            None
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        for at in (0..self.width).rev() {
            let letter = match (self.open >> at & 1, self.bits >> at & 1) {
                (0, 0) => "0",
                (0, _) => "1",
                (_, 0) => "x",
                _ => "z",
            };
            to.write_str(letter)?;
        }
        Ok(())
    }
}
