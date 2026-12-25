//! What the serial line shows while one character crosses it (SLLS177I §7.7.7, Tables 7-6 and 7-7).
use super::{BI, FE, PARITY, PE, STOP};

/// LCR bit 4: even parity, or with [`STICK`] a parity bit of 0.
const EVEN: u8 = 1 << 4;
/// LCR bit 5: the parity bit does not depend on the character.
const STICK: u8 = 1 << 5;

/// The levels of the line, one for each half bit time, from the start bit on.
///
/// A line at rest marks, which is a 1. The start bit is a space, a 0. After it come the data bits
/// from the lowest, a parity bit where the format has one, and the stop bits, which mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Bit n is the level in half bit time n.
    levels: u32,
    /// How many half bit times the character takes.
    half_bits: u8,
}

/// Where the receiver looks in a character of LCR's format: the half bit time in which each bit's
/// middle lies.
struct Places {
    word: u8,
    parity: Option<u8>,
    stop: u8,
}

impl Places {
    fn of(lcr: u8) -> Self {
        let word = 5 + (lcr & 3);
        let parity = (lcr & PARITY != 0).then_some(middle(1 + word));
        let stop = middle(1 + word + u8::from(parity.is_some()));
        Self { word, parity, stop }
    }
}

/// The middle of bit `n`, counted from the start bit: its second half bit time begins there.
const fn middle(n: u8) -> u8 {
    2 * n + 1
}

/// The parity bit that goes with `word`, the data bits alone.
fn parity(word: u8, lcr: u8) -> bool {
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
        let Places { word: bits, .. } = Places::of(lcr);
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
        Self { levels, half_bits }
    }

    /// A line held at the spacing level for as long as a character of LCR's format takes.
    #[must_use]
    pub fn space(lcr: u8) -> Self {
        Self {
            levels: 0,
            half_bits: half_bits(lcr),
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

    /// The half bit times of the parity bit in LCR's format, and those of the first stop bit.
    #[cfg(test)]
    pub fn parity_and_stop(lcr: u8) -> (u32, u32) {
        let Places { parity, stop, .. } = Places::of(lcr);
        let both = |middle: u8| 0b11 << (middle - 1);
        (parity.map_or(0, both), both(stop))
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

    /// What a receiver set to LCR's format makes of the line: the data bits, and the errors in the
    /// bits of LSR ([`PE`], [`FE`], [`BI`]). It looks at each bit once, in its middle, and at the
    /// first stop bit only.
    #[must_use]
    pub fn received(&self, lcr: u8) -> (u8, u8) {
        let places = Places::of(lcr);
        let mut word = 0;
        for bit in 0..places.word {
            word |= u8::from(self.marks(middle(1 + bit))) << bit;
        }
        let mut errors = 0;
        // The input at the spacing level for a whole character. It has no stop bit either.
        if (0..half_bits(lcr)).all(|half| !self.marks(half)) {
            errors |= BI;
        }
        if places
            .parity
            .is_some_and(|at| self.marks(at) != parity(word, lcr))
        {
            errors |= PE;
        }
        if !self.marks(places.stop) {
            errors |= FE;
        }
        (word, errors)
    }
}

/// How long a character of LCR's format is on the line, in half bit times: its start bit, its word,
/// its parity bit and its stop bits.
#[must_use]
pub fn half_bits(lcr: u8) -> u8 {
    let places = Places::of(lcr);
    let stop = match (lcr & STOP != 0, places.word) {
        (false, _) => 2,
        (true, 5) => 3,
        (true, _) => 4,
    };
    places.stop - 1 + stop
}
