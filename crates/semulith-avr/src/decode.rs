//! From a word of the program to its row in [`crate::definition::PATTERNS`].
//!
//! The first word decides alone, also for the four instructions of two words. So a table of all 65,536 answers is made once.

use crate::definition::PATTERNS;
use std::sync::OnceLock;

/// The answer for a word that is no instruction.
pub const NONE: u8 = 0xFF;

/// One answer for each word.
pub type Table = [u8; 1 << 16];

/// The row that takes this word as its first one.
fn find(word: u32) -> u8 {
    PATTERNS
        .iter()
        .position(|p| {
            let up = if p.wide { 16 } else { 0 };
            word & p.mask >> up == p.value >> up
        })
        .map_or(NONE, |row| {
            u8::try_from(row).expect("the definition has fewer than 255 rows")
        })
}

/// The table, made when it is asked for the first time.
#[must_use]
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Box<Table>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let all: Vec<u8> = (0..1 << 16).map(find).collect();
        all.into_boxed_slice().try_into().expect("65,536 answers")
    })
}

/// Whether the instruction that begins with this word has a second one.
#[must_use]
pub fn is_wide(table: &Table, word: u16) -> bool {
    PATTERNS
        .get(usize::from(table[usize::from(word)]))
        .is_some_and(|p| p.wide)
}

#[cfg(test)]
mod tests;
