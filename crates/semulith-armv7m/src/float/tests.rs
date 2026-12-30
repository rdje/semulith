//! Values worked out by hand, and fingerprints of what a real Arm processor gives.

use super::*;

mod cases;

const ONE: u32 = 0x3F80_0000;
const MINUS_ONE: u32 = 0xBF80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3F00_0000;
const INFINITY: u32 = 0x7F80_0000;
const LARGEST: u32 = 0x7F7F_FFFF;
const SMALLEST: u32 = 1;
const QUIET: u32 = 0x7FC0_1234;
const SIGNALLING: u32 = 0x7F80_5678;
const MINUS: u32 = 0x8000_0000;
/// The four ways of rounding, as FPSCR has them.
const UP: u32 = 1 << 22;
const DOWN: u32 = 2 << 22;
const TO_ZERO: u32 = 3 << 22;

/// The result and the flags of an operation that works in this way.
fn done(how: u32, operation: impl Fn(&mut u32) -> u32) -> [u32; 2] {
    let mut status = how;
    let result = operation(&mut status);
    [result, status ^ how]
}

/// `examples/judge_float.rs` printed these for seed 0 and 10 thousand cases. They are the answers of an Apple M4 Pro.
const FINGERPRINTS: [u64; 25] = [
    0xc9e8_c0d4_9a54_7f37,
    0xbee7_6794_7ebe_c657,
    0xfe38_6ed2_085d_8ad7,
    0x53c7_2ff1_91ce_9840,
    0xd499_c5b7_1236_db39,
    0x81a8_110d_8509_00ea,
    0xbef1_b264_2c69_f1ee,
    0x9342_1074_4abe_a57e,
    0xe0c1_66ba_e04c_a53e,
    0x5965_ba3f_8251_0b64,
    0xb3d6_ec57_1335_03f8,
    0x3cb0_85de_fd29_8dc8,
    0x71df_17ec_7d01_60a8,
    0x9437_02da_aafd_0276,
    0xdeac_6896_3724_6713,
    0x3f1a_2f71_741c_deb8,
    0x240d_a702_206e_e129,
    0x8075_67d0_df57_6db9,
    0xa09b_028d_36f3_3891,
    0xafb9_203e_c5d7_a1d2,
    0x9001_6c16_16b1_d80e,
    0x3bba_dac7_60cf_b135,
    0xa6d0_4933_1ff7_3302,
    0x425c_59e6_a378_f5f0,
    0x1423_0aa1_e6b7_df54,
];

#[test]
fn the_results_and_flags_are_those_of_a_real_processor() {
    for (which, (name, operation)) in cases::OPERATIONS.into_iter().enumerate() {
        let print = cases::Cases::new(which, 0)
            .take(10_000)
            .fold(0, |all, (how, [a, b, c])| {
                let [result, flags] = done(how, |status| operation(a, b, c, status));
                cases::mix(all, result, flags)
            });
        assert_eq!(print, FINGERPRINTS[which], "{name}");
    }
}

#[test]
fn a_third_is_rounded_in_four_ways() {
    let third = |how| done(how, |s| div(ONE, 0x4040_0000, s));
    assert_eq!(third(0), [0x3EAA_AAAB, INEXACT]);
    assert_eq!(third(UP), [0x3EAA_AAAB, INEXACT]);
    assert_eq!(third(DOWN), [0x3EAA_AAAA, INEXACT]);
    assert_eq!(third(TO_ZERO), [0x3EAA_AAAA, INEXACT]);
    // Half of the last place goes to the even neighbour.
    let ulp = 0x3400_0000; // 2^-23
    let half = 0x3380_0000;
    assert_eq!(done(0, |s| add(ONE, half, s)), [ONE, INEXACT]);
    assert_eq!(done(0, |s| add(ONE + 1, half, s)), [ONE + 2, INEXACT]);
    assert_eq!(done(0, |s| add(ONE, ulp, s)), [ONE + 1, 0]);
}

#[test]
fn what_is_too_large_or_too_small_has_its_flags() {
    assert_eq!(
        done(0, |s| mul(LARGEST, TWO, s)),
        [INFINITY, OVERFLOW | INEXACT]
    );
    assert_eq!(
        done(TO_ZERO, |s| mul(LARGEST, TWO, s)),
        [LARGEST, OVERFLOW | INEXACT]
    );
    assert_eq!(
        done(DOWN, |s| mul(LARGEST | MINUS, TWO, s)),
        [INFINITY | MINUS, OVERFLOW | INEXACT]
    );
    assert_eq!(
        done(0, |s| mul(SMALLEST, HALF, s)),
        [0, UNDERFLOW | INEXACT]
    );
    assert_eq!(
        done(UP, |s| mul(SMALLEST, HALF, s)),
        [SMALLEST, UNDERFLOW | INEXACT]
    );
    // A small result that is exact raises nothing, and is a zero where small ones are not wanted.
    let small = 0x0080_0000;
    assert_eq!(done(0, |s| mul(small, HALF, s)), [0x0040_0000, 0]);
    assert_eq!(done(FLUSH, |s| mul(small, HALF, s)), [0, UNDERFLOW]);
    assert_eq!(
        done(FLUSH, |s| add(SMALLEST | MINUS, 0, s)),
        [0, SMALL_INPUT]
    );
    assert_eq!(done(0, |s| div(ONE, MINUS, s)), [INFINITY | MINUS, BY_ZERO]);
}

#[test]
fn operations_without_a_meaning_give_the_usual_nan() {
    for operation in [
        |s: &mut u32| div(0, 0, s),
        |s: &mut u32| div(INFINITY, INFINITY, s),
        |s: &mut u32| mul(0, INFINITY, s),
        |s: &mut u32| sub(INFINITY, INFINITY, s),
        |s: &mut u32| sqrt(MINUS_ONE, s),
        |s: &mut u32| mul_add(ONE, INFINITY, 0, s),
        |s: &mut u32| mul_add(QUIET, INFINITY, 0, s),
    ] {
        assert_eq!(done(0, operation), [0x7FC0_0000, INVALID]);
    }
    assert_eq!(done(0, |s| sqrt(MINUS, s)), [MINUS, 0]);
    // A NaN goes on, one that signals first and made quiet, unless FPSCR asks for the usual one.
    assert_eq!(done(0, |s| add(QUIET, ONE, s)), [QUIET, 0]);
    assert_eq!(
        done(0, |s| add(QUIET, SIGNALLING, s)),
        [SIGNALLING | 1 << 22, INVALID]
    );
    assert_eq!(done(DEFAULT_NAN, |s| add(QUIET, ONE, s)), [0x7FC0_0000, 0]);
}

#[test]
fn a_fused_product_is_rounded_once() {
    // (1 + 2^-12)² - 1 is 2^-11 + 2^-24: the last part is lost if the product is rounded.
    let near = ONE + 0x800;
    assert_eq!(
        done(0, |s| mul_add(MINUS_ONE, near, near, s)),
        [0x3A00_0400, 0]
    );
    let in_two = |s: &mut u32| {
        let product = mul(near, near, s);
        add(MINUS_ONE, product, s)
    };
    assert_eq!(done(0, in_two), [0x3A00_0000, INEXACT]);
}

#[test]
fn a_comparison_gives_four_flags() {
    let compared = |a, b, strict| {
        done(0, |s| compare(a, b, strict, s)).map(|x| if x > 0xFFFF { x >> 28 } else { x })
    };
    assert_eq!(compared(ONE, TWO, false), [0b1000, 0]);
    assert_eq!(compared(TWO, ONE, false), [0b0010, 0]);
    assert_eq!(compared(0, MINUS, false), [0b0110, 0]);
    assert_eq!(compared(MINUS_ONE, MINUS_ONE, true), [0b0110, 0]);
    assert_eq!(compared(QUIET, ONE, false), [0b0011, 0]);
    assert_eq!(compared(QUIET, ONE, true), [0b0011, INVALID]);
    assert_eq!(compared(SIGNALLING, ONE, false), [0b0011, INVALID]);
}

#[test]
fn whole_numbers_and_numbers_with_a_fixed_point() {
    let two_and_a_half = 0x4020_0000;
    assert_eq!(
        done(0, |s| to_fixed(two_and_a_half, 32, 0, false, true, s)),
        [2, INEXACT]
    );
    assert_eq!(
        done(UP, |s| to_fixed(two_and_a_half, 32, 0, false, false, s)),
        [3, INEXACT]
    );
    assert_eq!(
        done(0, |s| to_fixed(two_and_a_half, 32, 1, false, true, s)),
        [5, 0]
    );
    // What does not fit stops at the end of the range, with its sign in the bits above.
    assert_eq!(
        done(0, |s| to_fixed(0xC780_0001, 16, 0, false, true, s)),
        [0xFFFF_8000, INVALID]
    );
    assert_eq!(
        done(0, |s| to_fixed(MINUS_ONE, 16, 0, true, true, s)),
        [0, INVALID]
    );
    assert_eq!(
        done(0, |s| to_fixed(QUIET, 32, 0, false, true, s)),
        [0, INVALID]
    );
    assert_eq!(
        done(0, |s| from_fixed(0xABCD_FFFF, 16, 0, false, true, s)),
        [MINUS_ONE, 0]
    );
    assert_eq!(
        done(0, |s| from_fixed(0xABCD_8000, 16, 15, true, true, s)),
        [ONE, 0]
    );
    // Only the conversions of whole numbers ask how to round.
    let many = 0x0100_0001;
    assert_eq!(
        done(UP, |s| from_fixed(many, 32, 0, false, false, s)),
        [0x4B80_0001, INEXACT]
    );
    assert_eq!(
        done(UP, |s| from_fixed(many, 32, 0, false, true, s)),
        [0x4B80_0000, INEXACT]
    );
}

#[test]
fn halves_have_two_formats() {
    assert_eq!(done(0, |s| from_half(0x3C00, s)), [ONE, 0]);
    assert_eq!(done(0, |s| from_half(1, s)), [0x3380_0000, 0]);
    assert_eq!(done(0, |s| from_half(0x7C00, s)), [INFINITY, 0]);
    // The other format has no infinity and no NaN: these are the largest numbers.
    assert_eq!(
        done(ALTERNATIVE, |s| from_half(0x7C00, s)),
        [0x4780_0000, 0]
    );
    assert_eq!(
        done(0, |s| to_half(0x4780_0000, s)),
        [0x7C00, OVERFLOW | INEXACT]
    );
    assert_eq!(done(ALTERNATIVE, |s| to_half(0x4780_0000, s)), [0x7C00, 0]);
    assert_eq!(
        done(ALTERNATIVE, |s| to_half(0x4800_0000, s)),
        [0x7FFF, INVALID]
    );
    assert_eq!(done(ALTERNATIVE, |s| to_half(QUIET, s)), [0, INVALID]);
    assert_eq!(done(0, |s| to_half(QUIET, s)), [0x7E00, 0]);
    // FPSCR.FZ does not touch a half.
    assert_eq!(done(FLUSH, |s| to_half(0x3380_0000, s)), [1, 0]);
}

#[test]
fn a_constant_has_a_sign_three_bits_of_exponent_and_four_of_fraction() {
    // Table A6-6: (-1)^S × 2^exp × mantissa, from 0.125 to 31.
    for x in 0..=0xFF_u32 {
        let exponent = ((x >> 6 & 1 ^ 1) << 2 | x >> 4 & 3) as i32 - 3;
        let value = f32::from(16 + (x & 15) as u8) / 16.0 * 2.0_f32.powi(exponent);
        let value = if x >> 7 == 1 { -value } else { value };
        assert_eq!(constant(x), value.to_bits(), "{x:#x}");
    }
    assert_eq!(
        [constant(0x70), constant(0x40), constant(0x3F)],
        [ONE, 0x3E00_0000, 0x41F8_0000]
    );
}
