//! The one piece of arithmetic that the definition names.

/// The lowest `bits` bits of `value` as a signed number, 32 bits wide.
#[inline]
#[must_use]
pub fn sext(bits: u32, value: u32) -> u32 {
    let unused = 32 - bits;
    (((value << unused) as i32) >> unused) as u32
}

#[cfg(test)]
mod tests {
    use super::sext;

    #[test]
    fn signs() {
        assert_eq!(sext(8, 0x7F), 0x7F);
        assert_eq!(sext(8, 0x80), 0xFFFF_FF80);
        assert_eq!(sext(12, 0x17FF), 0x7FF);
        assert_eq!(sext(7, 0x40), 0xFFFF_FFC0);
        assert_eq!(sext(1, 1), 0xFFFF_FFFF);
    }
}
