use super::*;

/// The controller with the levels of its lines and the hart's `mie`.
struct Bench(Xh3irq, u64, u64);

impl Bench {
    fn new() -> Self {
        Self(Xh3irq::new(), 0, 0)
    }
    fn at(&mut self, address: u16, change: Change) -> u32 {
        self.0
            .access(address, change, true, self.1, &mut self.2)
            .unwrap()
    }
    /// Enables `line` with `priority`.
    fn enable(&mut self, line: u32, priority: u32) {
        self.at(MEIEA, Change::Set((line / 16) | (1 << (16 + line % 16))));
        let place = 16 + 4 * (line % 4);
        self.at(MEIPRA, Change::Clear((line / 4) | (0xF << place)));
        self.at(MEIPRA, Change::Set((line / 4) | (priority << place)));
    }
    fn asserted(&self) -> bool {
        self.0.asserted(self.1)
    }
}

#[test]
fn the_values_after_a_reset() {
    let mut b = Bench::new();
    for (address, value) in [
        (MEIEA, 0),
        (MEIPA, 0),
        (MEIFA, 0),
        (MEIPRA, 0),
        (MEINEXT, 1 << 31),
        (MEICONTEXT, 1 << 15),
    ] {
        assert_eq!(b.at(address, Change::Nothing), value, "{address:#x}");
    }
    assert_eq!(b.0, Xh3irq::default());
    let mut mie = 0;
    for address in [MEIEA - 1, MEICONTEXT + 1] {
        assert_eq!(
            b.0.access(address, Change::Nothing, true, 0, &mut mie),
            None
        );
    }
}

#[test]
fn an_operand_names_the_window_that_is_read_and_changed() {
    for address in [MEIEA, MEIFA] {
        let mut b = Bench::new();
        // The data sheet's example: 0xa5a5 to the bits 47 to 32.
        assert_eq!(b.at(address, Change::Write(0xA5A5_0002)), 0);
        assert_eq!(b.at(address, Change::Nothing), 0);
        assert_eq!(b.at(address, Change::Set(0x0002_0002)), 0xA5A5_0000);
        // To clear bits, the operand names the window as well.
        assert_eq!(b.at(address, Change::Clear(0x0005_0002)), 0xA5A7_0000);
        assert_eq!(b.at(address, Change::Set(2)), 0xA5A2_0000);
        // Four lines stand in the last window, and none behind it.
        b.at(address, Change::Write(0xFFFF_0003));
        assert_eq!(b.at(address, Change::Set(3)), 0x000F_0000);
        for window in 4..32 {
            assert_eq!(b.at(address, Change::Write(0xFFFF_0000 | window)), 0);
            assert_eq!(b.at(address, Change::Set(window)), 0);
        }
        assert_eq!(b.at(address, Change::Set(0)), 0);
        assert_eq!(b.at(address, Change::Set(1)), 0);
    }
}

#[test]
fn a_priority_has_four_bits_and_a_window_four_of_them() {
    let mut b = Bench::new();
    assert_eq!(b.at(MEIPRA, Change::Write(0x4321_000C)), 0);
    assert_eq!(b.0.priority[48..], [1, 2, 3, 4]);
    assert_eq!(b.at(MEIPRA, Change::Clear(0x0021_000C)), 0x4321_0000);
    assert_eq!(b.at(MEIPRA, Change::Set(12)), 0x4300_0000);
    assert_eq!(b.at(MEIPRA, Change::Write(0xFFFF_000D)), 0);
    assert_eq!(b.at(MEIPRA, Change::Set(13)), 0);
    assert_eq!(b.at(MEIPRA, Change::Set(11)), 0);
}

#[test]
fn a_line_is_pending_by_its_level_or_by_force() {
    let mut b = Bench::new();
    b.1 = 1 << 20 | 1 << 63;
    b.at(MEIFA, Change::Write(0x0008_0003));
    assert_eq!(b.at(MEIPA, Change::Set(1)), 0x0010_0000);
    assert_eq!(b.at(MEIPA, Change::Write(0xFFFF_0003)), 0x0008_0000);
    assert_eq!(b.at(MEIPA, Change::Set(3)), 0x0008_0000, "it is read-only");
    assert!(!b.asserted(), "no line is enabled");
    b.1 = 0;
    assert_eq!(b.at(MEIPA, Change::Set(1)), 0);
}

#[test]
fn the_highest_priority_comes_first_and_then_the_lowest_number() {
    let mut b = Bench::new();
    for (line, priority) in [(0, 2), (5, 3), (9, 7), (30, 7), (51, 6)] {
        b.enable(line, priority);
    }
    b.1 = 1 | 1 << 5 | 1 << 9 | 1 << 30 | 1 << 51 | 1 << 2;
    for line in [9u32, 30, 51, 5, 0] {
        assert!(b.asserted());
        assert_eq!(b.at(MEINEXT, Change::Nothing), line << 2);
        b.1 &= !(1 << line);
    }
    assert!(!b.asserted());
    assert_eq!(b.at(MEINEXT, Change::Nothing), 1 << 31);
}

#[test]
fn a_read_of_meinext_ends_the_force_and_a_write_alone_does_not() {
    let mut b = Bench::new();
    b.enable(46, 0);
    b.enable(47, 0);
    b.at(MEIFA, Change::Write(0xC000_0002));
    let mut mie = 0;
    b.0.access(MEINEXT, Change::Write(0), false, 0, &mut mie);
    assert_eq!(b.at(MEIFA, Change::Set(2)), 0xC000_0000);
    assert_eq!(b.at(MEINEXT, Change::Nothing), 46 << 2);
    assert_eq!(b.at(MEIFA, Change::Set(2)), 0x8000_0000);
    // A level stays.
    b.1 = 1 << 46;
    assert_eq!(b.at(MEINEXT, Change::Nothing), 46 << 2);
    assert_eq!(b.at(MEINEXT, Change::Nothing), 46 << 2);
}

#[test]
fn update_writes_the_line_and_the_next_priority_to_the_context() {
    let mut b = Bench::new();
    b.enable(33, 15);
    b.1 = 1 << 33;
    assert_eq!(b.at(MEINEXT, Change::Clear(1)), 33 << 2);
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 1 << 15, "no update");
    assert_eq!(b.at(MEINEXT, Change::Set(1)), 33 << 2);
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 16 << 16 | 33 << 4);
    assert!(!b.asserted(), "it does not interrupt itself");
    b.1 = 0;
    assert_eq!(b.at(MEINEXT, Change::Set(1)), 1 << 31);
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 16 << 16 | 1 << 15);
}

#[test]
fn a_higher_priority_interrupts_and_the_first_is_not_seen_again() {
    let mut b = Bench::new();
    b.enable(1, 4);
    b.enable(2, 5);
    b.1 = 1 << 1;
    b.0.enter(b.1);
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 5 << 16 | 1 << 15 | 1);
    assert!(!b.asserted(), "4 is less than 5");
    assert_eq!(
        b.at(MEINEXT, Change::Nothing),
        1 << 2,
        "and is to be served"
    );
    b.1 |= 1 << 2;
    assert!(b.asserted(), "5 is enough");
    b.0.enter(b.1);
    assert_eq!(
        b.at(MEICONTEXT, Change::Nothing),
        5 << 24 | 6 << 16 | 1 << 15 | 1
    );
    b.1 = 1 << 1;
    assert_eq!(b.at(MEINEXT, Change::Nothing), 1 << 31, "4 is in progress");
    b.1 = 0;
    b.enable(3, 9);
    b.1 = 1 << 3;
    b.0.enter(b.1);
    assert_eq!(
        b.at(MEICONTEXT, Change::Nothing),
        5 << 28 | 6 << 24 | 10 << 16 | 1 << 15 | 1
    );
    b.0.leave();
    assert_eq!(
        b.at(MEICONTEXT, Change::Nothing),
        5 << 24 | 6 << 16 | 1 << 15
    );
    // Without the flag, a return moves nothing.
    b.0.leave();
    assert_eq!(
        b.at(MEICONTEXT, Change::Nothing),
        5 << 24 | 6 << 16 | 1 << 15
    );
    b.at(MEICONTEXT, Change::Set(1));
    b.0.other_trap();
    b.0.leave();
    assert_eq!(
        b.at(MEICONTEXT, Change::Nothing),
        5 << 24 | 6 << 16 | 1 << 15
    );
    b.at(MEICONTEXT, Change::Set(1));
    b.0.leave();
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 5 << 16 | 1 << 15);
}

#[test]
fn the_context_keeps_its_fields_and_nothing_else() {
    let mut b = Bench::new();
    b.at(MEICONTEXT, Change::Write(!0b1110));
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 0xFF1F_9FF1);
    let uneven = 0x120A_0000 | 0x125 << 4;
    b.at(MEICONTEXT, Change::Write(uneven));
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), uneven);
    b.at(MEICONTEXT, Change::Write(0));
    assert_eq!(b.at(MEICONTEXT, Change::Nothing), 0);
    assert_eq!(b.2, 0);
}

#[test]
fn the_context_saves_clears_and_gives_back_two_enables() {
    let other = 1 << 11;
    for (mie, seen) in [(MTIE, 8), (MSIE, 4), (MTIE | MSIE, 12), (0, 0)] {
        let mut b = Bench::new();
        b.at(MEICONTEXT, Change::Write(0));
        b.2 = mie | other;
        assert_eq!(b.at(MEICONTEXT, Change::Nothing), 0, "only with clearts");
        assert_eq!(b.at(MEICONTEXT, Change::Clear(2)), 0);
        assert_eq!(b.2, mie | other);
        assert_eq!(b.at(MEICONTEXT, Change::Set(2)), seen);
        assert_eq!(b.2, other);
        assert_eq!(b.at(MEICONTEXT, Change::Nothing), 0);
        b.at(MEICONTEXT, Change::Write(seen));
        assert_eq!(b.2, mie | other);
        // Both at once: to clear wins.
        b.at(MEICONTEXT, Change::Write(14));
        assert_eq!(b.2, other);
    }
}
