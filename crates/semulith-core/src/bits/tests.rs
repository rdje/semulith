use super::*;

/// The bits of `v`, the lowest first: the slow way, for comparison.
fn bits(v: u64, w: u32) -> Vec<bool> {
    (0..w).map(|i| v >> i & 1 == 1).collect()
}

fn number(bits: &[bool]) -> u64 {
    bits.iter().rev().fold(0, |v, bit| v << 1 | u64::from(*bit))
}

/// Every single bit, every block of ones from either end, and numbers without a pattern.
fn values() -> Vec<u64> {
    let mut all = vec![0, u64::MAX];
    all.extend((0..64).flat_map(|i| [1 << i, u64::MAX << i, u64::MAX >> i]));
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    all.extend((0..200).map(|_| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    }));
    all
}

#[test]
fn counts_are_those_of_the_single_bits_at_every_width() {
    // Under Miri, which is far slower (`CI-RECOVERY.7`), ten widths, 1 and 64 among them.
    for w in (1..=64).step_by(if cfg!(miri) { 7 } else { 1 }) {
        for v in values() {
            let bits = bits(v, w);
            let above = bits.iter().rev().take_while(|bit| !**bit).count() as u64;
            let below = bits.iter().take_while(|bit| !**bit).count() as u64;
            let ones = bits.iter().filter(|bit| **bit).count() as u64;
            assert_eq!(
                [clz(v, w), ctz(v, w), popcount(v, w)],
                [above, below, ones],
                "{v:#x} at {w}"
            );
        }
    }
}

#[test]
fn halves_go_to_the_even_and_the_odd_places_and_back() {
    for w in [2, 8, 16, 32, 64] {
        for v in values() {
            let bits = bits(v, w);
            let (low, high) = bits.split_at(bits.len() / 2);
            let mixed: Vec<bool> = low.iter().zip(high).flat_map(|(l, h)| [*l, *h]).collect();
            assert_eq!(interleave(v, w), number(&mixed), "{v:#x} at {w}");
            assert_eq!(
                deinterleave(number(&mixed), w),
                number(&bits),
                "{v:#x} at {w}"
            );
        }
    }
}
