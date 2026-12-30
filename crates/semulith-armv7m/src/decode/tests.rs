use super::*;

/// A halfword with one of 0b11101, 0b11110 and 0b11111 on top is the first of two (§A5.1).
#[test]
fn three_values_of_the_upper_five_bits_announce_a_second_halfword() {
    let wide: Vec<u32> = (0..32).filter(|top| is_wide(top << 11 | 0x7FF)).collect();
    assert_eq!(wide, [0b11101, 0b11110, 0b11111]);
    for top in 0..32 {
        assert_eq!(is_wide(top << 11), wide.contains(&top));
    }
}

/// Every first halfword, and with some second ones: the table's answer is the first row that fits.
#[test]
fn the_table_finds_the_first_row_that_fits() {
    let table = table();
    let first = |wide: bool, op: u32| {
        let row = PATTERNS
            .iter()
            .position(|p| p.wide == wide && op & p.mask == p.value);
        row.map_or(NONE, |row| row as u16)
    };
    let mut random = 0x1234_5678_u32;
    let (mut narrow, mut found, mut missing) = (0, 0, 0);
    for halfword in 0..1 << 16 {
        match table.first(halfword) {
            First::Narrow(row) => {
                assert!(!is_wide(halfword));
                assert_eq!(row, first(false, halfword), "{halfword:#x}");
                assert_eq!(table.row(halfword), row);
                narrow += 1;
            }
            First::Wide(list) => {
                assert!(is_wide(halfword));
                for _ in 0..8 {
                    random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let op = halfword << 16 | random >> 16;
                    let row = first(true, op);
                    assert_eq!(table.wide(list, op), row, "{op:#x}");
                    assert_eq!(table.row(op), row, "{op:#x}");
                    *(if row == NONE {
                        &mut missing
                    } else {
                        &mut found
                    }) += 1;
                }
            }
        }
    }
    assert_eq!(narrow, 29 << 11);
    assert!(found > 5000 && missing > 5000, "{found} {missing}");
}
