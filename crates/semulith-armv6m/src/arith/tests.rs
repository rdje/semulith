//! The arithmetic against the same thing done with wider numbers.

use super::*;

const VALUES: [u32; 12] = [
    0,
    1,
    2,
    0x7F,
    0x80,
    0xFFFF,
    0x7FFF_FFFF,
    0x8000_0000,
    0x8000_0001,
    0xFFFF_FFFE,
    0xFFFF_FFFF,
    0x1234_5678,
];

#[test]
fn a_sum_carries_and_overflows_as_wider_numbers_say() {
    for x in VALUES {
        for y in VALUES {
            for c in [false, true] {
                let wide = u64::from(x) + u64::from(y) + u64::from(c);
                let signed = i64::from(x as i32) + i64::from(y as i32) + i64::from(c);
                assert_eq!(
                    carry(x, y, u32::from(c)),
                    (wide >> 32) as u32,
                    "{x:#x} + {y:#x} + {c}"
                );
                assert_eq!(
                    overflow(x, y, u32::from(c)),
                    u32::from(signed != i64::from(signed as i32)),
                    "{x:#x} + {y:#x} + {c}"
                );
            }
        }
    }
}

/// A shift by one: the value and the bit that left it.
fn by_one(op: usize, x: u32) -> (u32, u32) {
    match op {
        0 => (x << 1, x >> 31),
        1 => (x >> 1, x & 1),
        2 => ((x as i32 >> 1) as u32, x & 1),
        _ => (x.rotate_right(1), x & 1),
    }
}

#[test]
fn a_shift_by_any_number_is_that_many_shifts_by_one() {
    for x in VALUES {
        for c in [false, true] {
            let mut slow = [(x, u32::from(c)); 4];
            for n in 0..=255 {
                let ours = [
                    (lsl(x, n), lsl_carry(x, n, c)),
                    (lsr(x, n), lsr_carry(x, n, c)),
                    (asr(x, n), asr_carry(x, n, c)),
                    (ror(x, n), ror_carry(x, n, c)),
                ];
                for (op, ours) in ours.into_iter().enumerate() {
                    assert_eq!(ours, slow[op], "shift {op} of {x:#x} by {n}, carry {c}");
                    slow[op] = by_one(op, slow[op].0);
                }
            }
        }
    }
}

#[test]
fn a_sign_goes_up() {
    for (bits, x, y) in [
        (8, 0x7F, 0x7F),
        (8, 0x80, 0xFFFF_FF80),
        (8, 0xFF7F, 0x7F),
        (16, 0x8000, 0xFFFF_8000),
        (16, 0x1_7FFF, 0x7FFF),
        (9, 0x100, 0xFFFF_FF00),
    ] {
        assert_eq!(sext(bits, x), y, "{x:#x}");
    }
}
