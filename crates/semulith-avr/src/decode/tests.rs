use super::{is_wide, table, NONE};
use crate::definition::PATTERNS;

#[test]
fn every_word_has_the_narrowest_row_that_fits() {
    for word in 0..=u16::MAX {
        let fits = PATTERNS.iter().enumerate().filter(|(_, p)| {
            let (mask, value) = if p.wide {
                (p.mask >> 16, p.value >> 16)
            } else {
                (p.mask, p.value)
            };
            u32::from(word) & mask == value
        });
        let fits: Vec<_> = fits.map(|(row, _)| row).collect();
        // No two opcodes of this core overlap.
        assert!(fits.len() <= 1, "{word:#06x}");
        let expected = fits.first().map_or(NONE, |&row| row as u8);
        assert_eq!(table()[usize::from(word)], expected, "{word:#06x}");
    }
}

#[test]
fn four_instructions_have_two_words() {
    let wide: Vec<_> = PATTERNS.iter().filter(|p| p.wide).map(|p| p.name).collect();
    assert_eq!(wide, ["lds", "sts", "call", "jmp"]);
    assert!(is_wide(table(), 0x940C) && is_wide(table(), 0x95FF));
    assert!(is_wide(table(), 0x9000) && is_wide(table(), 0x93F0));
    assert!(!is_wide(table(), 0x9001) && !is_wide(table(), 0x0000));
    // A word that is no instruction has no second word.
    assert!(!is_wide(table(), 0xFF08));
}
