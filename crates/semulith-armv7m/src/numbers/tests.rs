use super::*;

const SOME: [u8; 10] = [0, 1, 15, 16, 63, 64, 127, 128, 192, 255];

#[test]
fn a_set_holds_what_was_put_in() {
    let mut set = Numbers::default();
    for (i, n) in SOME.into_iter().enumerate() {
        assert!(!set.has(n));
        set.set(n, true);
        set.set(n, true);
        assert_eq!(set.iter().collect::<Vec<_>>(), SOME[..=i]);
        assert_eq!(set.count() as usize, i + 1);
    }
    for (i, n) in SOME.into_iter().enumerate() {
        set.set(n, false);
        set.set(n, false);
        assert!(!set.has(n));
        assert_eq!(set.iter().collect::<Vec<_>>(), SOME[i + 1..]);
    }
    assert_eq!(set, Numbers::default());
    let all = (0..=255).fold(Numbers::default(), |mut all, n| {
        all.set(n, true);
        all
    });
    assert_eq!((all.count(), all.iter().count()), (256, 256));
    assert!(all.iter().eq(0..=255));
    assert!(Numbers::low(1 << 63 | 0b101).iter().eq([0, 2, 63]));
}

#[test]
fn two_sets_have_something_in_common_or_not() {
    let of = |numbers: &[u8]| {
        let mut set = Numbers::default();
        numbers.iter().for_each(|&n| set.set(n, true));
        set
    };
    for n in SOME {
        let (one, others) = (of(&[n]), of(&SOME.map(|m| if m == n { 2 } else { m })));
        assert!(one.meets(&one) && !one.meets(&others) && !others.meets(&one));
        assert!(of(&SOME).meets(&one));
        assert_eq!(of(&SOME).both(&one), one);
        assert_eq!(others.both(&one), Numbers::default());
    }
}

/// Interrupt 0 is exception 16, and there are 240 of them.
#[test]
fn the_registers_begin_with_the_first_interrupt() {
    let mut set = Numbers::low(0xFFFF);
    assert_eq!(
        [0, 1, 2, 3, 4, 5, 6, 7].map(|word| set.external(word)),
        [0; 8]
    );
    for interrupt in 0..240 {
        set.set(16 + interrupt, true);
        for word in 0..8 {
            let expected = if word == u32::from(interrupt) / 32 {
                1 << (interrupt % 32)
            } else {
                0
            };
            assert_eq!(set.external(word), expected, "{interrupt} {word}");
        }
        set.set(16 + interrupt, false);
    }
    assert!(interrupts(1).eq((0..32).map(|bit| (bit, 48 + bit as u8))));
    assert!(interrupts(7).eq((0..16).map(|bit| (bit, 240 + bit as u8))));
    assert_eq!(interrupts(8).count(), 0);
}
