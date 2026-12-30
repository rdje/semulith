//! Supply, resets and sleep.
use super::*;

/// The levels while the outside holds one pin low.
fn low(pin: u32) -> Levels {
    Levels {
        driven: 1 << pin,
        high: 0,
    }
}

/// A program that counts its starts in the memory, writes the cause of each one behind the count, and clears it. At the first start it says so
/// by a pattern, because the memory holds anything then.
const STARTS: &str = "
        ldi xl, 0 $ ldi xh, 1 $ lds r18, 0x0110 $ cpi r18, 0xA5 $ breq again
        ldi r18, 0xA5 $ sts 0x0110, r18 $ ldi r18, 0 $ sts 0x0100, r18
again:  lds r18, 0x0100 $ inc r18 $ sts 0x0100, r18 $ mov xl, r18
        in r16, 0x34 $ st x, r16 $ ldi r16, 0 $ out 0x34, r16
";

/// Each cause of a reset has its flag in MCUSR (§11.9.1), and the memory keeps its bytes.
#[test]
fn every_reset_has_its_cause() {
    let fuses = Fuses {
        extended: 0xFD,
        ..QUICK
    };
    let mut bench = Bench::with(&made(
        program(&format!(
            "{STARTS}
        cpi r18, 4 $ breq done
        ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x08 $ sts 0x60, r16  ; the watchdog resets after 16 ms
here:   rjmp here
done:   wdr $ in r16, 0x34 $ ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0 $ sts 0x60, r16"
        )),
        fuses,
    ));
    bench.cycles(2_000);
    assert_eq!(bench.bytes(2), [1, 1]);
    bench.outside.plan = vec![(0, low(14)), (6_000, Levels::default())];
    bench.cycles(3_000);
    assert_eq!(bench.chip.levels().driven, 0);
    assert_eq!(bench.chip.step(&mut bench.outside), None);
    bench.cycles(2_000);
    assert_eq!(bench.bytes(3), [2, 1, 2]);
    bench.chip.set_supply(2_500);
    bench.cycles(1_000);
    bench.chip.set_supply(5_000);
    bench.cycles(2_000);
    assert_eq!(bench.bytes(4), [3, 1, 2, 4]);
    // 2,048 cycles of 128 kHz are 16 ms, 256,000 cycles here.
    bench.cycles(256_000);
    assert_eq!(bench.bytes(5), [4, 1, 2, 4, 8]);
    assert_eq!(bench.chip.notes().resets, 3);
    bench.cycles(300_000);
    assert_eq!(
        bench.bytes(1),
        [4],
        "and the program has stopped the watchdog"
    );
}

/// The time before the first instruction can be much longer than that of the watchdog. It belongs to the reset (§11.1), so the watchdog
/// counts from its end, whether the program has switched it on or the fuse WDTON.
#[test]
fn the_watchdog_waits_for_the_program() {
    // The internal oscillator with the longest start: 6 and 14 cycles, and 8,192 cycles of the watchdog's oscillator (Tables 9-2 and 9-12).
    let slow = Fuses { low: 0xE2, ..QUICK };
    let start = 14 + 8_192 * 125 / 2;
    // The watchdog's shortest time is 2,048 cycles of 128 kHz (Table 11-2), and 8 MHz have 62.5 in each of them.
    let time = 2_048 * 125 / 2;
    let text = format!(
        "{STARTS}\n ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x08 $ sts 0x60, r16\nhere: rjmp here"
    );
    for (what, fuses, body) in [
        ("the program", slow, text.as_str()),
        ("the fuse", Fuses { high: 0xCF, ..slow }, STARTS),
    ] {
        let mut bench = Bench::with(&made(program(body), fuses));
        for resets in 0..4 {
            assert_eq!(bench.chip.notes().resets, resets, "{what}");
            bench.cycles(start + 100);
            assert_eq!(
                bench.bytes(1),
                [resets as u8 + 1],
                "{what}: the program has begun"
            );
            bench.cycles(time - 200);
            assert_eq!(
                bench.chip.notes().resets,
                resets,
                "{what}: not before its time"
            );
            let latest = bench.outside.time + 200;
            while bench.chip.notes().resets == resets {
                bench.cycles(5);
                assert!(bench.outside.time < latest, "{what}: and then soon");
            }
        }
    }
}

/// After a reset by the watchdog the program begins as soon as after one by the pin (see `a_reset_ends_a_halt`): PB5 is low for one cycle
/// in which the chip sees it, for the 20, for three of the program, and for one until the pin shows what the second SBI wrote.
#[test]
fn a_reset_of_its_own_takes_no_longer() {
    let text = "sbi 4, 5 $ sbi 5, 5 $ ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x08 $ sts 0x60, r16
        more: nop $ rjmp more";
    let mut bench = Bench::with(&made(assembled(0, text), QUICK));
    bench.cycles(600_000);
    let edges = bench.outside.edges(5);
    let low: Vec<_> = edges[1..]
        .chunks(2)
        .map(|low| low[1].0 - low[0].0)
        .collect();
    assert_eq!(low, [1 + 20 + 3 + 1; 2]);
}

/// Without a supply the memory forgets, and the EEPROM does not.
#[test]
fn what_is_left_without_a_supply() {
    let mut bench = Bench::with(&Made {
        eeprom: vec![1, 2, 3],
        ..made(program("ldi r16, 0x77 $ sts 0x0100, r16"), QUICK)
    });
    bench.ends();
    assert_eq!(bench.bytes(1), [0x77]);
    bench.chip.set_supply(0);
    assert_ne!(bench.bytes(1), [0x77]);
    assert_eq!(bench.chip.step(&mut bench.outside), None);
    bench.chip.set_supply(5_000);
    assert_eq!(bench.chip.eeprom()[..4], [1, 2, 3, 0xFF]);
    bench.ends();
    assert_eq!(bench.bytes(1), [0x77]);
}

/// A sleep ends with an interrupt: its handler runs first, and then the instruction behind SLEEP. In each mode something else can do it
/// (Table 10-1), and the clock needs its time.
#[test]
fn what_ends_a_sleep() {
    // The mode, what the program switches on, the number of the interrupt, and whether it ends the sleep.
    let pin = "sbi 11, 2 $ nop $ nop $ nop $ ldi r16, 1 $ out 0x1D, r16";
    let change = "sbi 11, 2 $ nop $ nop $ nop $ ldi r16, 4 $ sts 0x6D, r16 $ sts 0x68, r16";
    let timer = "ldi r16, 1 $ sts 0x6E, r16 $ ldi r16, 2 $ sts 0x45, r16";
    let watchdog = "ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x40 $ sts 0x60, r16";
    let converter = "ldi r16, 0x40 $ sts 0x7C, r16 $ ldi r16, 0x8F $ sts 0x7A, r16";
    for (mode, what, number, ends) in [
        (0, pin, 1, true),
        (0, change, 5, true),
        (0, timer, 16, true),
        (0, watchdog, 6, true),
        (0, converter, 21, true),
        (1, pin, 1, true),
        (1, timer, 16, false),
        (1, converter, 21, true),
        (2, pin, 1, true),
        (2, change, 5, true),
        (2, timer, 16, false),
        (2, watchdog, 6, true),
        (2, converter, 21, false),
        (3, pin, 1, true),
        (3, timer, 16, false),
        (6, change, 5, true),
        (6, converter, 21, false),
        (7, watchdog, 6, true),
    ] {
        let mut bench = Bench::new(&format!(
            "
        ldi r20, 0 $ ldi r21, 0
        {what}
        ldi r16, {} $ out 0x33, r16 $ sei $ sleep
        inc r21 $ cli $ rjmp end
vector_{number}: inc r20 $ mov r22, r21 $ ldi r16, 0 $ out 0x1D, r16 $ reti
",
            mode << 1 | 1
        ));
        // The pin is low from the cycle 20,000 on.
        bench.outside.plan = vec![(0, Levels::default()), (20_000, low(18))];
        bench.cycles(19_000);
        let is_asleep = bench.chip.asleep().is_some();
        assert_eq!(
            is_asleep,
            ![(0, 16), (0, 21), (1, 21)].contains(&(mode, number)),
            "{mode} {number}"
        );
        bench.cycles(300_000);
        assert_eq!(
            [bench.r(20), bench.r(21)],
            [u8::from(ends); 2],
            "{mode} {number}"
        );
        assert_eq!(bench.chip.asleep().is_none(), ends);
        if ends {
            assert_eq!(bench.r(22), 0, "the handler comes first");
        }
    }
}

/// With the bit I at 0 nothing wakes the processor but a reset.
#[test]
fn a_sleep_without_an_end() {
    let mut bench = Bench::new("ldi r16, 1 $ out 0x1D, r16 $ out 0x33, r16 $ sleep $ inc r21");
    bench.outside.plan = vec![(0, low(18))];
    bench.cycles(100_000);
    assert!(bench.chip.asleep().is_some());
    bench.outside.plan = vec![(0, low(14))];
    bench.cycles(10);
    assert!(bench.chip.asleep().is_none());
    assert_eq!(bench.chip.notes().resets, 1);
}

/// A level that is gone before the clock is back wakes the chip, but there is no interrupt (§13.1).
#[test]
fn a_level_that_does_not_stay() {
    let uno = Fuses { low: 0xDF, ..QUICK };
    let body = "sbi 11, 2 $ nop $ nop $ nop $ ldi r16, 1 $ out 0x1D, r16 $ ldi r16, 5 $ out 0x33, r16 $ sei $ sleep\n inc r21 $ rjmp end\nvector_1: inc r20 $ ldi r16, 0 $ out 0x1D, r16 $ reti";
    for (long, wanted) in [(100, 0), (20_000, 1)] {
        let mut bench = Bench::with(&made(program(body), uno));
        bench.outside.plan = vec![
            (0, Levels::default()),
            (50_000, low(18)),
            (50_000 + long, Levels::default()),
        ];
        bench.cycles(50_000);
        let before = [20, 21].map(|n| bench.r(n));
        assert!(bench.chip.asleep().is_some());
        // The crystal needs 16,384 cycles.
        bench.cycles(16_000);
        assert_eq!([20, 21].map(|n| bench.r(n)), before);
        bench.cycles(1_000);
        assert_eq!(
            [bench.r(20) - before[0], bench.r(21) - before[1]],
            [wanted, 1]
        );
    }
}

/// With a watch crystal, timer 2 wakes the chip from the sleep that saves power 128 times in a second.
#[test]
fn a_clock_that_goes_on() {
    let inside = Fuses { low: 0xC2, ..QUICK };
    let mut bench = Bench::with(&made(
        program(
            "
        ldi r16, 0x20 $ sts 0xB6, r16 $ ldi r16, 1 $ sts 0xB1, r16
wait:   lds r16, 0xB6 $ andi r16, 0x1F $ brne wait
        ldi r16, 7 $ sts 0x37, r16 $ ldi r16, 1 $ sts 0x70, r16
        ldi r16, 7 $ out 0x33, r16 $ sei
more:   sleep $ inc r21
        sts 0xB4, r21
busy:   lds r16, 0xB6 $ sbrc r16, 2 $ rjmp busy
        rjmp more
vector_9: inc r20 $ reti
",
        ),
        inside,
    ));
    assert_eq!(bench.chip.time().1, 8_000_000);
    bench.cycles(8_000_000 / 4);
    assert!((31..=32).contains(&bench.r(20)), "{}", bench.r(20));
    assert_eq!(bench.r(20), bench.r(21));
}

/// CLKPR divides the clock (§9.12.2): the same loop takes eight times as long, and the crystal goes on as before.
#[test]
fn a_slower_clock() {
    let mut bench = Bench::new(
        "ldi r16, 0x80 $ ldi r17, 3 $ sts 0x61, r16 $ sts 0x61, r17 $ sbi 4, 5\nagain: sbi 5, 5 $ cbi 5, 5 $ rjmp again",
    );
    bench.cycles(2_000);
    let edges = bench.outside.edges(5);
    let gaps: Vec<_> = edges.windows(2).map(|two| two[1].0 - two[0].0).collect();
    assert!(gaps.len() > 20);
    assert!(gaps.chunks_exact(2).all(|two| two == [16, 32]), "{gaps:?}");
}

/// A pin that goes low with a reset is no change for the program that begins after it, not even for its first instruction.
#[test]
fn a_reset_is_no_change_at_a_pin() {
    // PCMSK0 gets what R16 had before the reset, and PCIFR is read before and after the pin goes high again.
    let text = "sts 0x6B, r16 $ nop $ nop $ nop $ in r20, 0x1B $ ldi r16, 0xFF $ sbi 4, 0 $ sbi 5, 0 $ nop $ nop $ nop $ in r21, 0x1B\nend: rjmp end";
    let mut bench = Bench::with(&made(assembled(0, text), QUICK));
    bench.ends();
    assert_eq!((bench.r(20), bench.r(21)), (0, 0));
    bench.drive(1 << 14, 0).cycles(100);
    bench.drive(0, 0);
    bench.ends();
    assert_eq!((bench.r(16), bench.r(20), bench.r(21)), (0xFF, 0, 1));
}

/// A chip that a short level has woken goes on as soon as its clock is back, whether timer 2 has a crystal or not.
#[test]
fn a_level_that_is_gone_costs_nothing() {
    let first = |crystal: &str| {
        let body = format!("{crystal} sbi 4, 5 $ sbi 11, 2 $ ldi r16, 1 $ out 0x1D, r16 $ ldi r16, 5 $ out 0x33, r16 $ sei $ sleep $ sbi 5, 5 $ rjmp end\nvector_1: rjmp end");
        let mut bench = Bench::with(&made(program(&body), Fuses { low: 0xC2, ..QUICK }));
        bench.outside.plan = vec![
            (0, Levels::default()),
            (50_000, low(18)),
            (50_003, Levels::default()),
        ];
        bench.cycles(60_000);
        bench.outside.edges(5)[0].0 - 50_000
    };
    let long = [first(""), first("ldi r16, 0x20 $ sts 0xB6, r16 $")];
    // One in which the chip sees the level, the six of Table 9-12, the first one of SBI, and one until the pin shows it.
    assert_eq!(long, [1 + 6 + 1 + 1; 2]);
}

/// The first instruction runs 6 and 14 cycles after the pin RESET is let go (Table 9-16), also if the reset has cut off a time in which the processor stood (§8.6.3).
#[test]
fn a_reset_ends_a_halt() {
    for before in ["", "ldi r17, 1 $ out 0x1F, r17"] {
        let text = format!("sbi 4, 5 $ sbi 5, 5\nmore: {before}\n rjmp more");
        let mut bench = Bench::with(&made(assembled(0, &text), QUICK));
        bench.cycles(200);
        for wait in 0..12 {
            bench.cycles(wait);
            bench.drive(1 << 14, 0).cycles(50);
            let free = bench.outside.time;
            bench.drive(0, 0).cycles(100);
            let edge = bench.outside.edges(5).last().unwrap().0;
            // One in which the chip sees it, the 20, three of the program, and one until the pin shows it.
            assert_eq!(edge - free, 1 + 20 + 3 + 1, "{before} {wait}");
        }
    }
}
