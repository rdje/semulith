//! From a halfword to its row in [`crate::definition::PATTERNS`].
//!
//! The first halfword decides alone for every 16-bit instruction, so a table of all 65,536 answers is made once. The few 32-bit
//! instructions are found by comparing.

use crate::definition::PATTERNS;
use std::sync::OnceLock;

/// The answer for a halfword that is no instruction.
pub const NONE: u8 = 0xFF;
/// The answer for the first halfword of a 32-bit instruction.
pub const WIDE: u8 = 0xFE;

/// One answer for each halfword.
pub type Table = [u8; 1 << 16];

fn find(wide: bool, op: u32) -> u8 {
    PATTERNS
        .iter()
        .position(|p| p.wide == wide && op & p.mask == p.value)
        .map_or(NONE, |row| {
            u8::try_from(row).expect("the definition has fewer than 254 rows")
        })
}

/// Whether a halfword is the first of two (Armv6-M, §A5.1).
#[must_use]
pub fn is_wide(halfword: u32) -> bool {
    matches!(halfword >> 11, 0b11101..=0b11111)
}

/// The table, made when it is asked for the first time.
#[must_use]
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Box<Table>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut all = vec![NONE; 1 << 16];
        for (halfword, answer) in (0u32..).zip(all.iter_mut()) {
            *answer = if is_wide(halfword) {
                WIDE
            } else {
                find(false, halfword)
            };
        }
        all.into_boxed_slice().try_into().expect("65,536 answers")
    })
}

/// The row of a 32-bit instruction; its first halfword is the upper half of `op`.
#[must_use]
pub fn wide(op: u32) -> u8 {
    find(true, op)
}

#[cfg(test)]
mod tests;
