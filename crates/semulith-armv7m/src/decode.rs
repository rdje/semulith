//! From an instruction's bits to its row in [`crate::definition::PATTERNS`].
//!
//! The first halfword decides alone for every 16-bit instruction. For a 32-bit instruction it leaves a few rows, among which the second
//! halfword decides. A table of all 65,536 first halfwords is made once.

use crate::definition::PATTERNS;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The answer for bits that are no instruction.
pub const NONE: u16 = u16::MAX;

/// What a first halfword says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// A 16-bit instruction: its row, or [`NONE`].
    Narrow(u16),
    /// The first half of a 32-bit instruction: which of the table's lists has the rows that are possible.
    Wide(u16),
}

/// The answers.
#[derive(Debug)]
pub struct Table {
    first: Box<[First]>,
    lists: Vec<Vec<u16>>,
}

impl Table {
    /// What the first halfword says.
    #[inline]
    #[must_use]
    pub fn first(&self, halfword: u32) -> First {
        self.first[halfword as usize]
    }

    /// The row of the 32-bit instruction `op`, whose first halfword is its upper half and has said `list`.
    #[inline]
    #[must_use]
    pub fn wide(&self, list: u16, op: u32) -> u16 {
        self.lists[usize::from(list)]
            .iter()
            .copied()
            .find(|&row| {
                let p = &PATTERNS[usize::from(row)];
                op & p.mask == p.value
            })
            .unwrap_or(NONE)
    }

    /// The row of an instruction, 16 or 32 bits wide.
    #[must_use]
    pub fn row(&self, op: u32) -> u16 {
        let upper = op >> 16;
        match self.first(if is_wide(upper) { upper } else { op & 0xFFFF }) {
            First::Narrow(row) => row,
            First::Wide(list) => self.wide(list, op),
        }
    }
}

/// Whether a halfword is the first of two (Armv7-M, §A5.1).
#[must_use]
pub fn is_wide(halfword: u32) -> bool {
    matches!(halfword >> 11, 0b11101..=0b11111)
}

/// The rows, in their order, of the wide or of the narrow instructions that `fits` chooses.
fn rows(wide: bool, fits: impl Fn(u32, u32) -> bool) -> impl Iterator<Item = u16> {
    (0..)
        .zip(&PATTERNS)
        .filter(move |(_, p)| p.wide == wide && fits(p.mask, p.value))
        .map(|(row, _)| row)
}

/// The table, made when it is asked for the first time.
#[must_use]
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut lists: Vec<Vec<u16>> = Vec::new();
        let mut known: HashMap<Vec<u16>, u16> = HashMap::new();
        let first = (0..=u16::MAX).map(u32::from).map(|halfword| {
            if !is_wide(halfword) {
                let row = rows(false, |mask, value| halfword & mask == value).next();
                return First::Narrow(row.unwrap_or(NONE));
            }
            let list: Vec<u16> =
                rows(true, |mask, value| halfword & mask >> 16 == value >> 16).collect();
            First::Wide(*known.entry(list).or_insert_with_key(|list| {
                lists.push(list.clone());
                (lists.len() - 1) as u16
            }))
        });
        let first = first.collect();
        Table { first, lists }
    })
}

#[cfg(test)]
mod tests;
