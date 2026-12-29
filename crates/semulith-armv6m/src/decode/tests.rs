//! The table against the definition.

use super::*;

#[test]
fn the_table_holds_the_definitions_answer_for_every_halfword() {
    let (mut wide_ones, mut none) = (0, 0);
    for (halfword, &row) in (0u32..).zip(table()) {
        let fits: Vec<usize> = (0..PATTERNS.len())
            .filter(|&i| !PATTERNS[i].wide && halfword & PATTERNS[i].mask == PATTERNS[i].value)
            .collect();
        match row {
            WIDE => {
                wide_ones += 1;
                assert!(halfword >> 11 > 0b11100 && fits.is_empty(), "{halfword:#x}");
            }
            NONE => {
                none += 1;
                assert!(fits.is_empty(), "{halfword:#x}");
            }
            row => assert_eq!(fits.first(), Some(&usize::from(row)), "{halfword:#x}"),
        }
    }
    // Three values of the upper five bits begin a 32-bit instruction. The others that are none are in the miscellaneous space alone: of
    // its 4,096 halfwords, table A5-6 gives 2,032 a meaning (§A5.2.5).
    assert_eq!((wide_ones, none), (3 << 11, 4096 - 2032));
}

#[test]
fn a_wide_instruction_is_found_by_both_halves() {
    let name = |op: u32| PATTERNS.get(usize::from(wide(op))).map(|p| p.name);
    assert_eq!(name(0xF3EF_8008), Some("mrs"));
    assert_eq!(name(0xF380_8808), Some("msr"));
    assert_eq!(name(0xF000_F800), Some("bl"));
    assert_eq!(name(0xF3BF_8F4F), Some("dsb"));
    assert_eq!(name(0xF3BF_8F5F), Some("dmb"));
    assert_eq!(name(0xF3BF_8F6F), Some("isb"));
    assert_eq!(name(0xF7F0_A000), Some("udf-2"));
    // B.W of Armv7-M, and a load with a wide offset.
    for op in [0xF000_B800, 0xF8D0_0000, 0xE92D_4000] {
        assert_eq!(name(op), None, "{op:#x}");
    }
}
