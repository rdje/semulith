//! Operations on the bits of one value: the semantics language's block of that name (`schema/semantics.sexp`, `MCU-RP2350.1`).
//!
//! Each works at a WIDTH `w` (1..=64), the width of its operand in the evaluator. It reads the lowest `w` bits of `v`,
//! whatever stands above them, and yields a value of `w` bits with zeros above.

#[cfg(test)]
mod tests;

/// The lowest `w` bits of `v`.
fn low(v: u64, w: u32) -> u64 {
    debug_assert!((1..=64).contains(&w), "a width outside 1..=64: {w}");
    v & (u64::MAX >> (64 - w))
}

/// `(clz v)`: how many zeros stand above the highest 1. Of zero, `w`.
///
/// ```
/// use semulith_core::bits::clz;
/// assert_eq!([clz(1, 32), clz(0x8000_0000, 32), clz(0, 32)], [31, 0, 32]);
/// ```
pub fn clz(v: u64, w: u32) -> u64 {
    u64::from(low(v, w).leading_zeros() - (64 - w))
}

/// `(ctz v)`: how many zeros stand below the lowest 1. Of zero, `w`.
///
/// ```
/// use semulith_core::bits::ctz;
/// assert_eq!([ctz(1, 32), ctz(0x8000_0000, 32), ctz(0, 32)], [0, 31, 32]);
/// ```
pub fn ctz(v: u64, w: u32) -> u64 {
    u64::from(low(v, w).trailing_zeros().min(w))
}

/// `(popcount v)`: how many bits are 1.
///
/// ```
/// assert_eq!(semulith_core::bits::popcount(0xF00F, 32), 8);
/// ```
pub fn popcount(v: u64, w: u32) -> u64 {
    u64::from(low(v, w).count_ones())
}

/// `(interleave v)`: bit i of the low half goes to 2i, bit i of the high half to 2i + 1. `w` is even.
///
/// ```
/// // The low half is all ones, the high half all zeros.
/// assert_eq!(semulith_core::bits::interleave(0x0000_FFFF, 32), 0x5555_5555);
/// ```
pub fn interleave(v: u64, w: u32) -> u64 {
    (0..w / 2).fold(0, |all, i| {
        all | (v >> i & 1) << (2 * i) | (v >> (i + w / 2) & 1) << (2 * i + 1)
    })
}

/// `(deinterleave v)`: the inverse of [`interleave`].
///
/// ```
/// assert_eq!(semulith_core::bits::deinterleave(0x5555_5555, 32), 0x0000_FFFF);
/// ```
pub fn deinterleave(v: u64, w: u32) -> u64 {
    (0..w / 2).fold(0, |all, i| {
        all | (v >> (2 * i) & 1) << i | (v >> (2 * i + 1) & 1) << (i + w / 2)
    })
}
