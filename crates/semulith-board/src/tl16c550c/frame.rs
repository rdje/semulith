//! What the serial line shows while one character crosses it (SLLS177I §7.7.7, Tables 7-6 and 7-7).
use super::{PARITY, STOP};

/// LCR bit 4: even parity, or with [`STICK`] a parity bit of 0.
const EVEN: u8 = 1 << 4;
/// LCR bit 5: the parity bit does not depend on the character.
const STICK: u8 = 1 << 5;

/// The levels of the line, one for each half bit time, from the start bit on.
///
/// A line at rest marks, which is a 1. The start bit is a space, a 0. After it come the data bits
/// from the lowest, a parity bit where the format has one, and the stop bits, which mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    /// Bit n is the level in half bit time n.
    levels: u32,
    /// How many half bit times the character takes.
    half_bits: u8,
    /// How many of them have passed in the middle of the first stop bit.
    to_arrive: u8,
}

carried!(Frame {
    levels,
    half_bits,
    to_arrive
});

/// The data bits of a character in LCR's format.
#[must_use]
pub fn data_bits(lcr: u8) -> u8 {
    5 + (lcr & 3)
}

/// The parity bit that goes with `word`, the data bits alone.
#[must_use]
pub fn parity(word: u8, lcr: u8) -> bool {
    let even = lcr & EVEN != 0;
    if lcr & STICK != 0 {
        return !even;
    }
    // An even number of ones with the parity bit counted in, or an odd one.
    (word.count_ones() % 2 == 1) == even
}

impl Frame {
    /// `character` as LCR's format puts it on the line.
    #[must_use]
    pub fn new(character: u8, lcr: u8) -> Self {
        let bits = data_bits(lcr);
        let word = character & (0xFF >> (8 - bits));
        let mut whole = u32::from(word) << 1;
        let mut at = 1 + bits;
        if lcr & PARITY != 0 {
            whole |= u32::from(parity(word, lcr)) << at;
            at += 1;
        }
        let half_bits = half_bits(lcr);
        let mut levels = 0;
        for half in 0..half_bits {
            let bit = half / 2;
            levels |= u32::from(bit >= at || whole >> bit & 1 != 0) << half;
        }
        Self {
            levels,
            half_bits,
            to_arrive: 2 * at + 1,
        }
    }

    /// A line held at the spacing level for as long as a character of LCR's format takes.
    #[must_use]
    pub fn space(lcr: u8) -> Self {
        Self {
            levels: 0,
            half_bits: half_bits(lcr),
            to_arrive: Self::new(0, lcr).to_arrive,
        }
    }

    /// The same, with other levels in the half bit times of `turned`.
    #[cfg(test)]
    pub fn turned(self, turned: u32) -> Self {
        Self {
            levels: self.levels ^ turned,
            ..self
        }
    }

    /// The half bit times until the middle of the first stop bit.
    #[must_use]
    pub fn half_bits_to_arrive(&self) -> u8 {
        self.to_arrive
    }

    /// The half bit times of the parity bit in LCR's format, and those of the first stop bit.
    #[cfg(test)]
    pub fn parity_and_stop(lcr: u8) -> (u32, u32) {
        let after_the_word = 2 * (1 + data_bits(lcr));
        if lcr & PARITY == 0 {
            return (0, 0b11 << after_the_word);
        }
        (0b11 << after_the_word, 0b11 << (after_the_word + 2))
    }

    /// How many half bit times the character takes.
    #[must_use]
    pub fn half_bits(&self) -> u8 {
        self.half_bits
    }

    /// The level in half bit time `half`: `true` marks. After its end the line is at rest.
    #[must_use]
    pub fn marks(&self, half: u8) -> bool {
        half >= self.half_bits || self.levels >> half & 1 != 0
    }
}

/// How long a character of LCR's format is on the line, in half bit times: its start bit, its word,
/// its parity bit and its stop bits.
#[must_use]
pub fn half_bits(lcr: u8) -> u8 {
    let bits = data_bits(lcr);
    let stop = match (lcr & STOP != 0, bits) {
        (false, _) => 2,
        (true, 5) => 3,
        (true, _) => 4,
    };
    2 * (1 + bits + u8::from(lcr & PARITY != 0)) + stop
}
