//! A set of exception numbers: 0 to 255, of which 16 and up are the external interrupts.

use crate::exceptions::EXTERNAL;

/// The set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Numbers([u64; 4]);

impl Numbers {
    /// The set of these exceptions, all under 64.
    #[must_use]
    pub const fn low(bits: u64) -> Self {
        Self([bits, 0, 0, 0])
    }

    /// Whether exception `number` is in it.
    #[inline]
    #[must_use]
    pub fn has(&self, number: u8) -> bool {
        self.0[usize::from(number / 64)] >> (number % 64) & 1 != 0
    }

    /// Put exception `number` in, or take it out.
    #[inline]
    pub fn set(&mut self, number: u8, is_in: bool) {
        let bit = 1 << (number % 64);
        let word = &mut self.0[usize::from(number / 64)];
        *word = if is_in { *word | bit } else { *word & !bit };
    }

    /// Whether the two sets have an exception in common.
    #[inline]
    #[must_use]
    pub fn meets(&self, other: &Self) -> bool {
        (0..4).any(|i| self.0[i] & other.0[i] != 0)
    }

    /// The exceptions that are in both.
    #[must_use]
    pub fn both(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] & other.0[i]))
    }

    /// How many there are.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.0.iter().map(|word| word.count_ones()).sum()
    }

    /// The numbers, from the lowest up.
    pub fn iter(&self) -> impl Iterator<Item = u8> + '_ {
        self.0.iter().enumerate().flat_map(|(i, &word)| {
            let mut rest = word;
            std::iter::from_fn(move || {
                (rest != 0).then(|| {
                    let bit = rest.trailing_zeros();
                    rest &= rest - 1;
                    (64 * i) as u8 + bit as u8
                })
            })
        })
    }

    /// The external interrupts 32 × `word` and up, as the interrupt controller's registers show them.
    #[must_use]
    pub fn external(&self, word: u32) -> u32 {
        interrupts(word)
            .filter(|&(_, number)| self.has(number))
            .fold(0, |all, (bit, _)| all | 1 << bit)
    }
}

/// The bits of word `word` of the interrupt controller's registers with the numbers of their exceptions.
pub fn interrupts(word: u32) -> impl Iterator<Item = (u32, u8)> {
    (0..32).filter_map(move |bit| {
        let number = u8::try_from(32 * word + bit + u32::from(EXTERNAL)).ok()?;
        Some((bit, number))
    })
}

#[cfg(test)]
mod tests;
