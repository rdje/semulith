//! The manual's arithmetic (Armv6-M, §A2.2.1): addition with carry and overflow, and the four shifts by any amount.
//!
//! The definition names these functions; the generated instructions call them. A shift by a register takes its amount from eight
//! bits, so that every amount from 0 to 255 has a meaning. A shift by 0 leaves the value and the carry as they were.

/// The carry out of `a + b + carry_in`: 1 or 0.
#[inline]
#[must_use]
pub fn carry(a: u32, b: u32, carry_in: u32) -> u32 {
    u32::from(u64::from(a) + u64::from(b) + u64::from(carry_in) > u64::from(u32::MAX))
}

/// Whether `a + b + carry_in`, read as signed numbers, does not fit into 32 bits: 1 or 0.
#[inline]
#[must_use]
pub fn overflow(a: u32, b: u32, carry_in: u32) -> u32 {
    let sum = a.wrapping_add(b).wrapping_add(carry_in);
    (!(a ^ b) & (a ^ sum)) >> 31
}

/// The lowest `bits` bits of `value` as a signed number, 32 bits wide.
#[inline]
#[must_use]
pub fn sext(bits: u32, value: u32) -> u32 {
    let unused = 32 - bits;
    (((value << unused) as i32) >> unused) as u32
}

/// To the left; zeros come in.
#[inline]
#[must_use]
pub fn lsl(value: u32, amount: u32) -> u32 {
    value.checked_shl(amount).unwrap_or(0)
}

/// The last bit that a shift to the left pushes out.
#[inline]
#[must_use]
pub fn lsl_carry(value: u32, amount: u32, carry_in: bool) -> u32 {
    match amount {
        0 => u32::from(carry_in),
        33.. => 0,
        _ => (value >> (32 - amount)) & 1,
    }
}

/// To the right; zeros come in.
#[inline]
#[must_use]
pub fn lsr(value: u32, amount: u32) -> u32 {
    value.checked_shr(amount).unwrap_or(0)
}

/// The last bit that a shift to the right pushes out.
#[inline]
#[must_use]
pub fn lsr_carry(value: u32, amount: u32, carry_in: bool) -> u32 {
    match amount {
        0 => u32::from(carry_in),
        33.. => 0,
        _ => (value >> (amount - 1)) & 1,
    }
}

/// To the right; copies of the sign come in.
#[inline]
#[must_use]
pub fn asr(value: u32, amount: u32) -> u32 {
    ((value as i32) >> amount.min(31)) as u32
}

/// The last bit that an arithmetic shift pushes out.
#[inline]
#[must_use]
pub fn asr_carry(value: u32, amount: u32, carry_in: bool) -> u32 {
    match amount {
        0 => u32::from(carry_in),
        33.. => value >> 31,
        _ => (value >> (amount - 1)) & 1,
    }
}

/// Round to the right.
#[inline]
#[must_use]
pub fn ror(value: u32, amount: u32) -> u32 {
    value.rotate_right(amount % 32)
}

/// The highest bit after a rotation.
#[inline]
#[must_use]
pub fn ror_carry(value: u32, amount: u32, carry_in: bool) -> u32 {
    if amount == 0 {
        u32::from(carry_in)
    } else {
        ror(value, amount) >> 31
    }
}

#[cfg(test)]
mod tests;
