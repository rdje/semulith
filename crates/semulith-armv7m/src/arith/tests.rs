//! Each function against the manual's own words, bit by bit or in wider numbers.

use super::*;

const VALUES: [u32; 14] = [
    0,
    1,
    2,
    0x7F,
    0x80,
    0xFFFF,
    0x1_0000,
    0x1234_5678,
    0x7FFF_FFFF,
    0x8000_0000,
    0x8000_0001,
    0xA5A5_5A5A,
    0xFFFF_FF80,
    0xFFFF_FFFF,
];

fn bit(value: u32, n: u32) -> bool {
    value >> n & 1 != 0
}

fn word(bits: impl Fn(u32) -> bool) -> u32 {
    (0..32).fold(0, |all, n| all | u32::from(bits(n)) << n)
}

/// Table A5-11: 'abcdefgh' is the byte, 'a' its highest bit.
#[test]
fn twelve_bits_stand_for_a_constant() {
    for twelve in 0..1 << 12 {
        let byte = twelve & 0xFF;
        let (value, carry) = match twelve >> 7 {
            0 | 1 => (byte, None),
            2 | 3 => (byte << 16 | byte, None),
            4 | 5 => (byte << 24 | byte << 8, None),
            6 | 7 => (byte << 24 | byte << 16 | byte << 8 | byte, None),
            // 1bcdefgh, its highest bit at 31 for a rotation by 8, and one place lower for each more
            by => {
                let value = word(|n| {
                    let from = n + by; // the bit of the byte that comes to n is n + by − 32
                    (32..40).contains(&from) && (from == 39 || bit(byte, from - 32))
                });
                (value, Some(bit(value, 31)))
            }
        };
        assert_eq!(expand(twelve), value, "{twelve:#x}");
        for carry_in in [false, true] {
            let expected = u32::from(carry.unwrap_or(carry_in));
            assert_eq!(expand_carry(twelve, carry_in), expected, "{twelve:#x}");
        }
        let repeats = (1..=3).contains(&(twelve >> 8));
        assert_eq!(no_constant(twelve), repeats && byte == 0, "{twelve:#x}");
    }
    // Two of the manual's own forms
    assert_eq!(expand(0b0100_0000_0000), 0x8000_0000);
    assert_eq!(expand(0b1111_1111_1111), 0x0000_01FE);
}

/// §A7.4.2: LSL by 0 to 31, LSR and ASR by 1 to 32, ROR by 1 to 31, and RRX
#[test]
fn a_shift_moves_bits_and_pushes_out_the_carry() {
    for value in VALUES {
        for five in 0..32 {
            for carry_in in [false, true] {
                let by = if five == 0 { 32 } else { five };
                let sign = bit(value, 31);
                let rotated = |n: u32, by| bit(value, (n + by) % 32);
                let expected = [
                    (
                        word(|n| n >= five && bit(value, n - five)),
                        if five == 0 {
                            carry_in
                        } else {
                            bit(value, 32 - five)
                        },
                    ),
                    (
                        word(|n| n + by < 32 && bit(value, n + by)),
                        bit(value, by - 1),
                    ),
                    (
                        word(|n| {
                            if n + by < 32 {
                                bit(value, n + by)
                            } else {
                                sign
                            }
                        }),
                        bit(value, by - 1),
                    ),
                    if five == 0 {
                        (
                            word(|n| if n == 31 { carry_in } else { bit(value, n + 1) }),
                            bit(value, 0),
                        )
                    } else {
                        (word(|n| rotated(n, five)), bit(value, five - 1))
                    },
                ];
                for (kind, (result, carry)) in (0..).zip(expected) {
                    let what = format!("{kind} {five} {value:#x} {carry_in}");
                    assert_eq!(shift(kind, five, value, carry_in), result, "{what}");
                    let out = shift_carry(kind, five, value, carry_in);
                    assert_eq!(out, u32::from(carry), "{what}");
                }
            }
        }
    }
}

#[test]
fn bits_and_bytes_change_their_places() {
    for value in VALUES {
        assert_eq!(reverse_bits(value), word(|n| bit(value, 31 - n)));
        assert_eq!(
            reverse_bytes(value),
            word(|n| bit(value, 24 - n / 8 * 8 + n % 8))
        );
        let zeros = (0..32).take_while(|n| !bit(value, 31 - n)).count();
        assert_eq!(leading_zeros(value) as usize, zeros);
        for other in VALUES {
            let expected = word(|n| {
                if n < 16 {
                    bit(value, n)
                } else {
                    bit(other, n - 16)
                }
            });
            assert_eq!(halves(value, other), expected);
        }
    }
}

#[test]
fn a_product_has_an_upper_word() {
    let signed = |x: u32| i128::from(x) - if bit(x, 31) { 1 << 32 } else { 0 };
    for a in VALUES {
        for b in VALUES {
            let product = u128::from(a) * u128::from(b);
            assert_eq!(u128::from(mul_high(a, b)), product >> 32);
            let product = signed(a) * signed(b);
            let upper = product.div_euclid(1 << 32).rem_euclid(1 << 32);
            assert_eq!(i128::from(mul_high_signed(a, b)), upper, "{a:#x} {b:#x}");
        }
    }
}

/// `SignedSatQ` and `UnsignedSatQ` of §A2.2.1
#[test]
fn a_number_without_room_becomes_the_nearest_one() {
    let mut values: Vec<i64> = VALUES.iter().map(|&x| i64::from(x as i32)).collect();
    for bits in 0..32 {
        let edge = 1_i64 << bits;
        values.extend([edge - 1, edge, edge + 1, 1 - edge, -edge, -edge - 1]);
    }
    values.retain(|&x| i32::try_from(x).is_ok());
    for value in values {
        for bits in 0..=32 {
            let (low, high) = (
                -(1_i64 << 32 >> (33 - bits)),
                (1_i64 << 32 >> (33 - bits)) - 1,
            );
            let nearest = |low: i64, high: i64| {
                if value > high {
                    high
                } else if value < low {
                    low
                } else {
                    value
                }
            };
            if bits > 0 {
                let result = nearest(low, high);
                assert_eq!(
                    signed_saturate(bits, value as u32),
                    result as u32,
                    "{value} {bits}"
                );
                assert_eq!(signed_overflow(bits, value as u32), result != value);
            }
            if bits < 32 {
                let result = nearest(0, (1 << bits) - 1);
                assert_eq!(
                    unsigned_saturate(bits, value as u32),
                    result as u32,
                    "{value} {bits}"
                );
                assert_eq!(unsigned_overflow(bits, value as u32), result != value);
            }
        }
    }
}

/// Table 3-1 of the processor's manual: 2 to 12 cycles.
#[test]
fn a_division_takes_two_to_twelve_cycles() {
    let table = [
        (5, 9, 2),
        (7, 7, 3),
        (7, 1, 3),
        (8, 1, 4),
        (64, 1, 5),
        (u32::MAX, 1, 12),
        (1 << 29, 1, 12),
        ((1 << 29) - 1, 1, 12),
        (1 << 27, 1, 12),
        ((1 << 27) - 1, 1, 11),
        (u32::MAX, u32::MAX, 3),
        (1000, 0, 2),
    ];
    for (a, b, cycles) in table {
        assert_eq!(divide_cycles(a, b), cycles, "{a} {b}");
    }
    let minus = |x: u32| x.wrapping_neg();
    for (a, b, cycles) in [
        (minus(5), 9, 2),
        (minus(7), 1, 3),
        (8, minus(1), 4),
        (minus(8), minus(1), 4),
        (0x8000_0000, minus(1), 12),
        (0x8000_0000, 0, 2),
    ] {
        assert_eq!(divide_signed_cycles(a, b), cycles, "{a:#x} {b:#x}");
    }
}

/// Values at the edges of halves and bytes, and others.
fn mixed() -> Vec<u32> {
    let edges = [
        0,
        1,
        0x7F,
        0x80,
        0xFF,
        0x7FFF,
        0x8000,
        0xFFFF,
        0x7FFF_FFFF,
        0x8000_0000,
        0x8000_8000,
        0x7FFF_7FFF,
        0x8080_8080,
        0x7F7F_7F7F,
        u32::MAX,
    ];
    let others = (0..60_u32).map(|i| i.wrapping_mul(0x9E37_79B9).rotate_left(i));
    edges.into_iter().chain(others).collect()
}

#[test]
fn a_register_has_four_bytes_and_two_halves() {
    for value in mixed() {
        let ours = value.to_le_bytes();
        for (i, number) in (0..).zip(ours) {
            assert_eq!(byte(i, value), u32::from(number));
            assert_eq!(signed_byte(i, value) as i32, i32::from(number as i8));
        }
        for i in [0, 1] {
            let number = u16::from_le_bytes([ours[2 * i], ours[2 * i + 1]]);
            assert_eq!(half(i as u32, value), u32::from(number));
            assert_eq!(
                signed_half(i as u32, value) as i32,
                i32::from(number as i16)
            );
        }
        let of = |i| 0xABCD_EF00 | byte(i, value); // only the lowest byte counts
        assert_eq!(bytes(of(0), of(1), of(2), of(3)), value);
        assert_eq!(not_negative(value), value < 0x8000_0000);
    }
}

#[test]
fn sums_that_stop_at_the_limits_and_sums_without_room() {
    let limited = |value: i64| value.clamp(i32::MIN.into(), i32::MAX.into()) as u32;
    let number = |value: u32| i64::from(value as i32);
    let values = mixed();
    for &a in &values {
        for &b in &values {
            assert_eq!(saturating_add(a, b), limited(number(a) + number(b)));
            assert_eq!(saturating_sub(a, b), limited(number(a) - number(b)));
            for &c in &values[..15] {
                let sum = number(a) + number(b) + number(c);
                assert_eq!(
                    no_room(a, b, c),
                    i32::try_from(sum).is_err(),
                    "{a:#x} {b:#x} {c:#x}"
                );
            }
        }
    }
}

#[test]
fn bytes_are_chosen_and_compared_one_by_one() {
    let values = mixed();
    for &a in &values {
        for &b in &values {
            let pairs = || a.to_le_bytes().into_iter().zip(b.to_le_bytes());
            let distance: i32 = pairs()
                .map(|(a, b)| (i32::from(a) - i32::from(b)).abs())
                .sum();
            assert_eq!(byte_differences(a, b), distance as u32);
            for marks in 0..16_u8 {
                let chosen: Vec<u8> = pairs()
                    .enumerate()
                    .map(|(i, (a, b))| if marks >> i & 1 == 1 { a } else { b })
                    .collect();
                assert_eq!(select(marks, a, b).to_le_bytes(), chosen[..]);
            }
        }
    }
}
