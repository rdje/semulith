//! The manual's arithmetic (Armv7-M, §A2.2.1, §A5.3.2, §A7.4.2): what Armv6-M has, and the constants, shifts, saturations and divisions
//! that came with the 32-bit instructions.
//!
//! The definition names these functions; the generated instructions call them.

pub use semulith_armv6m::arith::{
    asr, asr_carry, carry, lsl, lsl_carry, lsr, lsr_carry, overflow, ror, ror_carry, sext,
};

/// `ThumbExpandImm`: the constant that the twelve bits i:imm3:imm8 stand for.
#[inline]
#[must_use]
pub fn expand(twelve: u32) -> u32 {
    let byte = twelve & 0xFF;
    match twelve >> 8 {
        0 => byte,
        1 => byte << 16 | byte,
        2 => byte << 24 | byte << 8,
        3 => byte * 0x0101_0101,
        _ => (byte & 0x7F | 0x80).rotate_right(twelve >> 7),
    }
}

/// The carry that goes with it: the highest bit of a constant that is rotated, and otherwise the carry as it was.
#[inline]
#[must_use]
pub fn expand_carry(twelve: u32, carry_in: bool) -> u32 {
    if twelve >> 10 == 0 {
        u32::from(carry_in)
    } else {
        expand(twelve) >> 31
    }
}

/// Whether the manual gives the twelve bits no meaning: a byte that is repeated and is zero (table A5-11, note b).
#[inline]
#[must_use]
pub fn no_constant(twelve: u32) -> bool {
    matches!(twelve, 0x100 | 0x200 | 0x300)
}

/// The amount of a shift that an instruction holds in five bits: 0 stands for 32, except to the left (`DecodeImmShift`).
#[inline]
fn amount(five: u32) -> u32 {
    if five == 0 {
        32
    } else {
        five
    }
}

/// `value`, shifted as an instruction says in two and five bits. Type 3 with 0 is RRX: one to the right, and the carry comes in.
#[inline]
#[must_use]
pub fn shift(kind: u32, five: u32, value: u32, carry_in: bool) -> u32 {
    match (kind, five) {
        (0, _) => lsl(value, five),
        (1, _) => lsr(value, amount(five)),
        (2, _) => asr(value, amount(five)),
        (_, 0) => u32::from(carry_in) << 31 | value >> 1,
        _ => ror(value, five),
    }
}

/// The last bit that this shift pushes out.
#[inline]
#[must_use]
pub fn shift_carry(kind: u32, five: u32, value: u32, carry_in: bool) -> u32 {
    match (kind, five) {
        (0, _) => lsl_carry(value, five, carry_in),
        (1, _) => lsr_carry(value, amount(five), carry_in),
        (2, _) => asr_carry(value, amount(five), carry_in),
        (_, 0) => value & 1,
        _ => ror_carry(value, five, carry_in),
    }
}

/// Two halfwords in one word: of each value the lower half.
#[inline]
#[must_use]
pub fn halves(low: u32, high: u32) -> u32 {
    high << 16 | low & 0xFFFF
}

/// The four bytes in the other order.
#[inline]
#[must_use]
pub fn reverse_bytes(value: u32) -> u32 {
    value.swap_bytes()
}

/// The 32 bits in the other order.
#[inline]
#[must_use]
pub fn reverse_bits(value: u32) -> u32 {
    value.reverse_bits()
}

/// How many zeros stand before the highest one: 32 if there is none.
#[inline]
#[must_use]
pub fn leading_zeros(value: u32) -> u32 {
    value.leading_zeros()
}

/// The upper word of a product.
#[inline]
#[must_use]
pub fn mul_high(a: u32, b: u32) -> u32 {
    ((u64::from(a) * u64::from(b)) >> 32) as u32
}

/// The upper word of a product of two signed numbers.
#[inline]
#[must_use]
pub fn mul_high_signed(a: u32, b: u32) -> u32 {
    ((i64::from(a as i32) * i64::from(b as i32)) >> 32) as u32
}

/// The signed number nearest to `value` that has `bits` bits, 1 to 32.
#[inline]
#[must_use]
pub fn signed_saturate(bits: u32, value: u32) -> u32 {
    let top = (1_i64 << (bits - 1)) - 1;
    i64::from(value as i32).clamp(-top - 1, top) as u32
}

/// Whether the signed number `value` does not have room in `bits` bits.
#[inline]
#[must_use]
pub fn signed_overflow(bits: u32, value: u32) -> bool {
    signed_saturate(bits, value) != value
}

/// The number from 0 to 2^`bits` − 1 that is nearest to the signed number `value`; `bits` is 0 to 31.
#[inline]
#[must_use]
pub fn unsigned_saturate(bits: u32, value: u32) -> u32 {
    (value as i32).clamp(0, ((1_u32 << bits) - 1) as i32) as u32
}

/// Whether the signed number `value` is none of them.
#[inline]
#[must_use]
pub fn unsigned_overflow(bits: u32, value: u32) -> bool {
    unsigned_saturate(bits, value) != value
}

/// The cycles of a division. The processor's manual says "2 to 12", and that it ends early "based on the number of leading ones and
/// zeroes in the input operands" (table 3-1). How it counts is not said: here every three bits of the quotient take a cycle, after two for
/// the rest. That is a choice of the laboratory.
#[inline]
#[must_use]
pub fn divide_cycles(a: u32, b: u32) -> u32 {
    let quotient = a.checked_div(b).unwrap_or(0);
    2 + (32 - quotient.leading_zeros()).div_ceil(3).min(10)
}

/// The same for signed numbers.
#[inline]
#[must_use]
pub fn divide_signed_cycles(a: u32, b: u32) -> u32 {
    divide_cycles((a as i32).unsigned_abs(), (b as i32).unsigned_abs())
}

// ---- the DSP extension: halves and bytes ---------------------------------------------------------------------------------------

/// The byte with this number, 0 to 3, the lowest first.
#[inline]
#[must_use]
pub fn byte(number: u32, value: u32) -> u32 {
    value >> (8 * number) & 0xFF
}

/// The same byte as a signed number.
#[inline]
#[must_use]
pub fn signed_byte(number: u32, value: u32) -> u32 {
    sext(8, byte(number, value))
}

/// The lower half (0) or the upper one (1).
#[inline]
#[must_use]
pub fn half(number: u32, value: u32) -> u32 {
    value >> (16 * number) & 0xFFFF
}

/// The same half as a signed number.
#[inline]
#[must_use]
pub fn signed_half(number: u32, value: u32) -> u32 {
    sext(16, half(number, value))
}

/// Four bytes in one word, the lowest first: of each value the lowest byte.
#[inline]
#[must_use]
pub fn bytes(first: u32, second: u32, third: u32, fourth: u32) -> u32 {
    u32::from_le_bytes([first as u8, second as u8, third as u8, fourth as u8])
}

/// The sum of two signed numbers, or the nearest number that there is.
#[inline]
#[must_use]
pub fn saturating_add(a: u32, b: u32) -> u32 {
    (a as i32).saturating_add(b as i32) as u32
}

/// The difference of two signed numbers, or the nearest number that there is.
#[inline]
#[must_use]
pub fn saturating_sub(a: u32, b: u32) -> u32 {
    (a as i32).saturating_sub(b as i32) as u32
}

/// Whether a signed number is 0 or more.
#[inline]
#[must_use]
pub fn not_negative(value: u32) -> bool {
    value >> 31 == 0
}

/// Whether the sum of three signed numbers does not have room in 32 bits.
#[inline]
#[must_use]
pub fn no_room(a: u32, b: u32, c: u32) -> bool {
    let sum = i64::from(a as i32) + i64::from(b as i32) + i64::from(c as i32);
    sum != i64::from(sum as i32)
}

/// Each byte of `a` whose bit in `marks` is 1, and the others from `b` (SEL).
#[inline]
#[must_use]
pub fn select(marks: u8, a: u32, b: u32) -> u32 {
    let mask = (0..4)
        .filter(|i| marks >> i & 1 != 0)
        .fold(0, |mask, i| mask | 0xFF << (8 * i));
    a & mask | b & !mask
}

/// The sum of the four distances between the bytes of `a` and those of `b`.
#[inline]
#[must_use]
pub fn byte_differences(a: u32, b: u32) -> u32 {
    (0..4).map(|i| byte(i, a).abs_diff(byte(i, b))).sum()
}

#[cfg(test)]
mod tests;
