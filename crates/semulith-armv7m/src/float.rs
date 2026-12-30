//! The manual's floating-point arithmetic (Armv7-M, §A2.5.4): single precision, and half precision as a form to store.
//!
//! A number is taken apart into a sign, a whole number and a power of two. Sums, products, quotients and roots are then exact, or known to lie
//! a little above a whole number, and `round` makes a number of 24 bits of them, as the manual's `FPRound` does. Every function takes the
//! register FPSCR, which says how to round and what to do with NaNs and with very small numbers, and remembers in its lowest byte what happened.

use std::cmp::Ordering;

/// The bits of FPSCR that remember what happened: an operation without meaning, a division by zero, a result that is too large, one that is
/// too small, one that was rounded, and a very small operand that was taken as zero.
pub const INVALID: u32 = 1;
/// A division by zero.
pub const BY_ZERO: u32 = 1 << 1;
/// Too large.
pub const OVERFLOW: u32 = 1 << 2;
/// Too small.
pub const UNDERFLOW: u32 = 1 << 3;
/// Rounded.
pub const INEXACT: u32 = 1 << 4;
/// A very small operand was taken as zero.
pub const SMALL_INPUT: u32 = 1 << 7;
/// The bits that say how to work: very small numbers are zero, every NaN is the same one, half precision has no infinities.
pub const FLUSH: u32 = 1 << 24;
/// Every NaN is the same one.
pub const DEFAULT_NAN: u32 = 1 << 25;
/// Half precision has no infinities and no NaNs.
pub const ALTERNATIVE: u32 = 1 << 26;
/// To the nearest, up, down, and towards zero (bits 23 and 22).
const MODE: u32 = 22;
const TOWARDS_ZERO: u32 = 3;

const SIGN: u32 = 1 << 31;
const INFINITY: u32 = 0x7F80_0000;
const NAN: u32 = 0x7FC0_0000;
/// The bit that makes a NaN a quiet one.
const QUIET: u32 = 1 << 22;

/// Exactly `mantissa` × 2^`exponent`, or a little more if `more` is set.
#[derive(Clone, Copy, Debug)]
struct Real {
    sign: bool,
    mantissa: u128,
    exponent: i32,
    more: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Number,
    Infinity,
    Quiet,
    Signalling,
}

/// `FPUnpack` of a single: a zero is a number whose mantissa is 0.
fn unpack(x: u32, fpscr: &mut u32) -> (Kind, Real) {
    let (exponent, fraction) = (x >> 23 & 0xFF, x & 0x7F_FFFF);
    let real = |mantissa: u32, exponent: i32| Real {
        sign: x & SIGN != 0,
        mantissa: mantissa.into(),
        exponent,
        more: false,
    };
    match exponent {
        0 if fraction != 0 && *fpscr & FLUSH != 0 => {
            *fpscr |= SMALL_INPUT;
            (Kind::Number, real(0, 0))
        }
        0 => (Kind::Number, real(fraction, -149)),
        0xFF if fraction == 0 => (Kind::Infinity, real(0, 0)),
        0xFF if x & QUIET != 0 => (Kind::Quiet, real(0, 0)),
        0xFF => (Kind::Signalling, real(0, 0)),
        _ => (
            Kind::Number,
            real(1 << 23 | fraction, exponent as i32 - 150),
        ),
    }
}

fn signed(sign: bool, magnitude: u32) -> u32 {
    u32::from(sign) << 31 | magnitude
}

/// The result of an operation without meaning.
fn invalid(fpscr: &mut u32) -> u32 {
    *fpscr |= INVALID;
    NAN
}

/// The result if an operand is no number (`FPProcessNaNs`): the first signalling one, made quiet, else the first quiet one.
fn no_number(operands: &[(Kind, u32)], fpscr: &mut u32) -> Option<u32> {
    let first = |kind| operands.iter().find(|x| x.0 == kind);
    let nan = if let Some(x) = first(Kind::Signalling) {
        *fpscr |= INVALID;
        x.1 | QUIET
    } else {
        first(Kind::Quiet)?.1
    };
    Some(if *fpscr & DEFAULT_NAN != 0 { NAN } else { nan })
}

/// Whether a magnitude is rounded to the next one: `rest` is what is left over, compared with one half, `None` if nothing is.
fn rounds_up(mode: u32, sign: bool, is_odd: bool, rest: Option<Ordering>) -> bool {
    match (mode, rest) {
        (_, None) => false,
        (0, Some(rest)) => rest == Ordering::Greater || rest == Ordering::Equal && is_odd,
        (1, _) => !sign,
        (2, _) => sign,
        _ => false,
    }
}

/// `mantissa` / 2^`places`, and what is left over, compared with one half.
fn shifted(mantissa: u128, more: bool, places: u32) -> (u128, Option<Ordering>) {
    let whole = mantissa.checked_shr(places).unwrap_or(0);
    // Twice the rest, against 2^places; behind 128 places nothing reaches the half.
    let rest = match places {
        0 => Ordering::Less,
        1..=128 => (mantissa << (128 - places)).cmp(&(1 << 127)),
        _ => Ordering::Less,
    };
    let is_exact = !more && whole.checked_shl(places).unwrap_or(0) == mantissa;
    let rest = if rest == Ordering::Equal && more {
        Ordering::Greater
    } else {
        rest
    };
    (whole, (!is_exact).then_some(rest))
}

/// `FPRound` to a form with `width` bits, of which `fraction` are the fraction: 32 and 23, or 16 and 10. The number is not zero.
fn round_to(x: Real, width: u32, fraction: u32, fpscr: &mut u32) -> u32 {
    let sign = u32::from(x.sign) << (width - 1);
    let exponents = width - 1 - fraction;
    let least = 2 - (1 << (exponents - 1));
    let exponent = x.exponent + 127 - x.mantissa.leading_zeros() as i32;
    if *fpscr & FLUSH != 0 && width == 32 && exponent < least {
        *fpscr |= UNDERFLOW;
        return sign;
    }
    // The value of the last place, and how far below it the mantissa ends.
    let last = exponent.max(least) - fraction as i32;
    let (mut whole, rest) = if x.exponent >= last {
        (
            x.mantissa << (x.exponent - last),
            x.more.then_some(Ordering::Less),
        )
    } else {
        shifted(x.mantissa, x.more, (last - x.exponent) as u32)
    };
    if exponent < least && rest.is_some() {
        *fpscr |= UNDERFLOW;
    }
    let mode = *fpscr >> MODE & 3;
    if rounds_up(mode, x.sign, whole % 2 == 1, rest) {
        whole += 1;
    }
    // The hidden one adds 1 to the exponent, and a carry out of the fraction one more.
    let biased = (exponent.max(least) - least) as u128;
    let bits = (biased << fraction) + whole;
    let is_alternative = width == 16 && *fpscr & ALTERNATIVE != 0;
    if is_alternative && bits >> 15 != 0 {
        *fpscr |= INVALID;
        return sign | 0x7FFF;
    }
    let infinity = ((1 << exponents) - 1) << fraction;
    if !is_alternative && bits >= u128::from(infinity) {
        *fpscr |= OVERFLOW | INEXACT;
        // Rounding away from zero ends at infinity, the other way at the largest number.
        return sign
            | if rounds_up(mode, x.sign, true, Some(Ordering::Equal)) {
                infinity
            } else {
                infinity - 1
            };
    }
    if rest.is_some() {
        *fpscr |= INEXACT;
    }
    sign | bits as u32
}

fn round(x: Real, fpscr: &mut u32) -> u32 {
    round_to(x, 32, 23, fpscr)
}

/// The sum of two numbers, of which at most one has more than 24 bits, and that one at most 48.
fn sum(x: Real, y: Real) -> Real {
    let (high, low) = if x.exponent >= y.exponent {
        (x, y)
    } else {
        (y, x)
    };
    let distance = (high.exponent - low.exponent) as u32;
    if high.mantissa == 0 {
        return low;
    }
    // Beyond 70 places the lower one is less than the last place of what is left: it only pushes a little up or down.
    let is_far = distance > 70 && low.mantissa != 0;
    let places = distance.min(70);
    let above = (high.mantissa << places) as i128;
    let below = if distance > 70 {
        0
    } else {
        low.mantissa as i128
    };
    let below = if high.sign == low.sign { below } else { -below };
    let pulled = i128::from(is_far && high.sign != low.sign);
    let total = above + below - pulled;
    Real {
        sign: high.sign != (total < 0),
        mantissa: total.unsigned_abs(),
        exponent: high.exponent - places as i32,
        more: is_far,
    }
}

/// The sum of two numbers, rounded; the sign of a zero is that of both, or else what the way of rounding says.
fn add_numbers(x: Real, y: Real, fpscr: &mut u32) -> u32 {
    let total = sum(x, y);
    if total.mantissa != 0 {
        return round(total, fpscr);
    }
    let are_zeros = x.mantissa == 0 && y.mantissa == 0 && x.sign == y.sign;
    signed(
        if are_zeros {
            x.sign
        } else {
            *fpscr >> MODE & 3 == 2
        },
        0,
    )
}

/// `FPAdd`
#[must_use]
pub fn add(a: u32, b: u32, fpscr: &mut u32) -> u32 {
    let ((kind_a, x), (kind_b, y)) = (unpack(a, fpscr), unpack(b, fpscr));
    if let Some(nan) = no_number(&[(kind_a, a), (kind_b, b)], fpscr) {
        return nan;
    }
    match (kind_a, kind_b) {
        (Kind::Infinity, Kind::Infinity) if x.sign != y.sign => invalid(fpscr),
        (Kind::Infinity, _) => a,
        (_, Kind::Infinity) => b,
        _ => add_numbers(x, y, fpscr),
    }
}

/// `FPSub`: a NaN keeps its sign, so that this is not the sum with the other sign.
#[must_use]
pub fn sub(a: u32, b: u32, fpscr: &mut u32) -> u32 {
    let is_nan = b & !SIGN > INFINITY;
    add(a, if is_nan { b } else { b ^ SIGN }, fpscr)
}

fn product(x: Real, y: Real) -> Real {
    Real {
        sign: x.sign != y.sign,
        mantissa: x.mantissa * y.mantissa,
        exponent: x.exponent + y.exponent,
        more: false,
    }
}

/// `FPMul`
#[must_use]
pub fn mul(a: u32, b: u32, fpscr: &mut u32) -> u32 {
    let ((kind_a, x), (kind_b, y)) = (unpack(a, fpscr), unpack(b, fpscr));
    if let Some(nan) = no_number(&[(kind_a, a), (kind_b, b)], fpscr) {
        return nan;
    }
    let is_zero = |kind, x: Real| kind == Kind::Number && x.mantissa == 0;
    let of = product(x, y);
    if kind_a == Kind::Infinity || kind_b == Kind::Infinity {
        if is_zero(kind_a, x) || is_zero(kind_b, y) {
            return invalid(fpscr);
        }
        return signed(of.sign, INFINITY);
    }
    if of.mantissa == 0 {
        return signed(of.sign, 0);
    }
    round(of, fpscr)
}

/// `FPDiv`
#[must_use]
pub fn div(a: u32, b: u32, fpscr: &mut u32) -> u32 {
    let ((kind_a, x), (kind_b, y)) = (unpack(a, fpscr), unpack(b, fpscr));
    if let Some(nan) = no_number(&[(kind_a, a), (kind_b, b)], fpscr) {
        return nan;
    }
    let sign = x.sign != y.sign;
    match (kind_a, kind_b) {
        (Kind::Infinity, Kind::Infinity) => return invalid(fpscr),
        (Kind::Infinity, _) => return signed(sign, INFINITY),
        (_, Kind::Infinity) => return signed(sign, 0),
        _ => {}
    }
    match (x.mantissa, y.mantissa) {
        (0, 0) => invalid(fpscr),
        (_, 0) => {
            *fpscr |= BY_ZERO;
            signed(sign, INFINITY)
        }
        (0, _) => signed(sign, 0),
        _ => {
            // The quotient has 57 bits or more. If it goes on, no 24 zeros follow each other in it, as the divisor has 24 bits: so what is
            // behind the first 24 bits and the next one is not zero, and says as much as the rest would.
            let quotient = Real {
                sign,
                mantissa: (x.mantissa << 80) / y.mantissa,
                exponent: x.exponent - y.exponent - 80,
                more: false,
            };
            round(quotient, fpscr)
        }
    }
}

/// `FPMulAdd`: `addend` + `a` × `b`, rounded once.
#[must_use]
pub fn mul_add(addend: u32, a: u32, b: u32, fpscr: &mut u32) -> u32 {
    let ((kind_c, z), (kind_a, x), (kind_b, y)) =
        (unpack(addend, fpscr), unpack(a, fpscr), unpack(b, fpscr));
    let is_zero = |kind, x: Real| kind == Kind::Number && x.mantissa == 0;
    let is_infinite = kind_a == Kind::Infinity || kind_b == Kind::Infinity;
    let has_no_product = is_infinite && (is_zero(kind_a, x) || is_zero(kind_b, y));
    let nan = no_number(&[(kind_c, addend), (kind_a, a), (kind_b, b)], fpscr);
    if has_no_product && nan.is_none_or(|_| kind_c == Kind::Quiet) {
        return invalid(fpscr);
    }
    if let Some(nan) = nan {
        return nan;
    }
    let of = product(x, y);
    match (kind_c == Kind::Infinity, is_infinite) {
        (true, true) if z.sign != of.sign => invalid(fpscr),
        (true, _) => addend,
        (_, true) => signed(of.sign, INFINITY),
        _ => add_numbers(z, of, fpscr),
    }
}

/// `FPSqrt`
#[must_use]
pub fn sqrt(a: u32, fpscr: &mut u32) -> u32 {
    let (kind, x) = unpack(a, fpscr);
    if let Some(nan) = no_number(&[(kind, a)], fpscr) {
        return nan;
    }
    if kind == Kind::Number && x.mantissa == 0 {
        return signed(x.sign, 0);
    }
    if x.sign {
        return invalid(fpscr);
    }
    if kind == Kind::Infinity {
        return a;
    }
    // An even power of two, so that its half is whole. The root has 50 bits or more. The square of a number of 25 bits has at most 50, so a
    // root that is not such a number differs from each of them in its first 50 bits: here too the bits behind say enough.
    let places = 100 + x.exponent.rem_euclid(2);
    let result = Real {
        sign: false,
        mantissa: (x.mantissa << places).isqrt(),
        exponent: (x.exponent - places) / 2,
        more: false,
    };
    round(result, fpscr)
}

/// `FPCompare`: the four flags N, Z, C and V in the bits 31 to 28. `strict` makes a quiet NaN an operation without meaning too.
#[must_use]
pub fn compare(a: u32, b: u32, strict: bool, fpscr: &mut u32) -> u32 {
    let ((kind_a, x), (kind_b, y)) = (unpack(a, fpscr), unpack(b, fpscr));
    let is_nan = |kind| matches!(kind, Kind::Quiet | Kind::Signalling);
    if is_nan(kind_a) || is_nan(kind_b) {
        if strict || kind_a == Kind::Signalling || kind_b == Kind::Signalling {
            *fpscr |= INVALID;
        }
        return 0b0011 << 28;
    }
    // A number of 32 bits that is in order: a zero, also one that was a very small number, is 0.
    let place = |kind, x: Real, bits: u32| {
        let magnitude = if kind == Kind::Number && x.mantissa == 0 {
            0
        } else {
            (bits & !SIGN) as i32
        };
        if x.sign {
            -magnitude
        } else {
            magnitude
        }
    };
    match place(kind_a, x, a).cmp(&place(kind_b, y, b)) {
        Ordering::Equal => 0b0110 << 28,
        Ordering::Less => 0b1000 << 28,
        Ordering::Greater => 0b0010 << 28,
    }
}

/// The number that an instruction holds in eight bits (table A6-6): a sign, three bits of exponent, four of fraction.
#[must_use]
pub fn constant(x: u32) -> u32 {
    let exponent = if x >> 6 & 1 != 0 { 0x7C } else { 0x80 } | x >> 4 & 3;
    (x >> 7 & 1) << 31 | exponent << 23 | (x & 0xF) << 19
}

/// `FPToFixed`: a whole number of `bits` bits, with or without a sign, of the value times 2^`places`. It is the nearest that fits.
#[must_use]
pub fn to_fixed(
    a: u32,
    bits: u32,
    places: u32,
    is_unsigned: bool,
    towards_zero: bool,
    fpscr: &mut u32,
) -> u32 {
    let (kind, x) = unpack(a, fpscr);
    let (least, most) = if is_unsigned {
        (0, (1_i128 << bits) - 1)
    } else {
        (-(1 << (bits - 1)), (1 << (bits - 1)) - 1)
    };
    let (value, is_exact) = match kind {
        Kind::Quiet | Kind::Signalling => {
            *fpscr |= INVALID;
            return 0;
        }
        Kind::Infinity => (1 << 100, true),
        Kind::Number => {
            let exponent = x.exponent + places as i32;
            let (whole, rest) = if exponent >= 0 {
                // No more than 24 bits and 80 places: beyond those it does not fit anyway.
                (x.mantissa << exponent.min(80), None)
            } else {
                shifted(x.mantissa, false, -exponent as u32)
            };
            let mode = if towards_zero {
                TOWARDS_ZERO
            } else {
                *fpscr >> MODE & 3
            };
            let whole = whole + u128::from(rounds_up(mode, x.sign, whole % 2 == 1, rest));
            (whole as i128, rest.is_none())
        }
    };
    let value = if x.sign { -value } else { value };
    let near = value.clamp(least, most);
    if near != value {
        *fpscr |= INVALID;
    } else if !is_exact {
        *fpscr |= INEXACT;
    }
    near as u32
}

/// `FixedToFP`: the lowest `bits` bits of `x`, with or without a sign, × 2^−`places`. `nearest` does not ask how to round.
#[must_use]
pub fn from_fixed(
    x: u32,
    bits: u32,
    places: u32,
    is_unsigned: bool,
    nearest: bool,
    fpscr: &mut u32,
) -> u32 {
    let left = x << (32 - bits);
    let sign = !is_unsigned && left >> 31 != 0;
    let value = if is_unsigned {
        left >> (32 - bits)
    } else {
        (left as i32 >> (32 - bits)).unsigned_abs()
    };
    if value == 0 {
        return 0;
    }
    let real = Real {
        sign,
        mantissa: value.into(),
        exponent: -(places as i32),
        more: false,
    };
    let mode = *fpscr & 3 << MODE;
    if nearest {
        *fpscr ^= mode;
    }
    let result = round(real, fpscr);
    *fpscr |= mode;
    result
}

/// `FPHalfToSingle`
#[must_use]
pub fn from_half(half: u32, fpscr: &mut u32) -> u32 {
    let (sign, exponent, fraction) = (half >> 15 & 1 != 0, half >> 10 & 0x1F, half & 0x3FF);
    if exponent == 0x1F && *fpscr & ALTERNATIVE == 0 {
        if fraction == 0 {
            return signed(sign, INFINITY);
        }
        if fraction & 0x200 == 0 {
            *fpscr |= INVALID;
        }
        let is_default = *fpscr & DEFAULT_NAN != 0;
        return if is_default {
            NAN
        } else {
            signed(sign, NAN | fraction << 13)
        };
    }
    if exponent == 0 && fraction == 0 {
        return signed(sign, 0);
    }
    let x = Real {
        sign,
        mantissa: (fraction | u32::from(exponent != 0) << 10).into(),
        exponent: exponent.max(1) as i32 - 25,
        more: false,
    };
    round(x, fpscr)
}

/// `FPSingleToHalf`
#[must_use]
pub fn to_half(a: u32, fpscr: &mut u32) -> u32 {
    let (kind, x) = unpack(a, fpscr);
    let sign = u32::from(x.sign) << 15;
    let is_alternative = *fpscr & ALTERNATIVE != 0;
    match kind {
        Kind::Quiet | Kind::Signalling => {
            if is_alternative || kind == Kind::Signalling {
                *fpscr |= INVALID;
            }
            if is_alternative {
                sign
            } else if *fpscr & DEFAULT_NAN != 0 {
                0x7E00
            } else {
                sign | 0x7E00 | a >> 13 & 0x1FF
            }
        }
        Kind::Infinity if is_alternative => {
            *fpscr |= INVALID;
            sign | 0x7FFF
        }
        Kind::Infinity => sign | 0x7C00,
        Kind::Number if x.mantissa == 0 => sign,
        Kind::Number => round_to(x, 16, 10, fpscr),
    }
}

#[cfg(test)]
mod tests;
