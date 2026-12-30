//! What goes on in a sleep, what ends it, and when the program goes on (§10, §13.1, §18.9).
use super::*;

/// INT0 is pin 2 of port D, and pin 5 of it says that the handler has begun.
const PIN: u32 = 1 << 18;
const SIGN: u32 = 21;

fn low(pins: u32) -> Levels {
    Levels {
        driven: pins,
        high: 0,
    }
}

/// From a low level at INT0 to the store at the pin in its handler, in cycles of the source, in the sleep `mode`.
fn to_the_handler(fuses: Fuses, mode: u8, before: &str) -> u64 {
    let mut bench = Bench::with(&made(
        program(&format!(
            "
        sbi 10, 5 $ sbi 11, 2 $ ldi r16, 1 $ out 0x1D, r16 $ ldi r16, {} $ out 0x33, r16
        sei $ {before}
        sleep $ rjmp end
vector_1: sbi 11, 5 $ ldi r16, 0 $ out 0x1D, r16 $ reti
",
            mode << 1 | 1
        )),
        fuses,
    ));
    // The crystal lets the program begin after 1,040,398 cycles.
    bench.outside.plan = vec![(1_100_000, low(PIN))];
    bench.cycles(1_120_000);
    bench.outside.edges(SIGN)[0].0 - 1_100_000
}

/// One cycle to see the level, eight until the interrupt has begun (§7.7.1), three for the jump at the vector and two for the store. Where the
/// source of the clock stands still, it needs its time before that: six cycles, or 16,384 for a crystal (Tables 9-4, 9-12 and 9-16). Without the
/// watch over the supply there are 60 microseconds at least (§10.2).
#[test]
fn how_long_it_takes_to_wake() {
    let inside = Fuses { low: 0xC2, ..QUICK };
    let crystal = Fuses {
        low: 0xFF,
        extended: 0xFD,
        ..QUICK
    };
    let watched = Fuses {
        extended: 0xFD,
        ..QUICK
    };
    let unwatch = "ldi r17, 0x60 $ ldi r18, 0x40 $ out 0x35, r17 $ out 0x35, r18";
    for (fuses, mode, before, more) in [
        (QUICK, 0, "", 0),
        (QUICK, 1, "", 0),
        (QUICK, 2, "", 6),
        (QUICK, 3, "", 6),
        (inside, 2, "", 6),
        (crystal, 0, "", 0),
        (crystal, 2, "", 16_384),
        (crystal, 3, "", 16_384),
        (crystal, 6, "", 6),
        (crystal, 7, "", 6),
        (watched, 2, "", 6),
        (watched, 2, unwatch, 960),
        (QUICK, 2, unwatch, 6),
    ] {
        assert_eq!(
            to_the_handler(fuses, mode, before),
            14 + more,
            "{fuses:?} {mode} {before}"
        );
    }
}

/// Every pin that can interrupt wakes the chip from the deepest sleep if its group and its mask say so, and no other pin does (§13).
#[test]
fn which_pin_wakes() {
    for (group, mask, first) in [(0, 0x6B, 0), (1, 0x6C, 8), (2, 0x6D, 16)] {
        for bit in [0, 1, 5] {
            for pin in [0, 1, 5, 8, 9, 13, 16, 17, 21] {
                let mut bench = Bench::new(&format!(
                    "
        ldi r16, {} $ sts 0x68, r16 $ ldi r16, {} $ sts {mask}, r16 $ ldi r16, 5 $ out 0x33, r16
        sei $ sleep $ rjmp end
vector_{}: ldi r20, 1 $ reti
",
                    1 << group,
                    1 << bit,
                    3 + group
                ));
                bench.outside.plan = vec![
                    (0, low(ALL)),
                    (
                        500,
                        Levels {
                            driven: ALL,
                            high: 1 << pin,
                        },
                    ),
                ];
                bench.cycles(1_000);
                let is_it = pin == first + bit;
                assert_eq!(
                    (bench.r(20), bench.chip.asleep().is_none()),
                    (u8::from(is_it), is_it),
                    "{group} {bit} {pin}"
                );
            }
        }
    }
}

/// With the bit I at 0 the processor sleeps on, whatever the other bits of the status say.
#[test]
fn the_other_bits_of_the_status_wake_nobody() {
    let mut bench = Bench::new("ldi r16, 1 $ out 0x1D, r16 $ out 0x33, r16 $ ldi r16, 0x7F $ out 0x3F, r16 $ sleep $ inc r21");
    bench.outside.plan = vec![(0, low(PIN))];
    bench.cycles(1_000);
    assert_eq!(bench.chip.processor().sreg(), 0x7F);
    assert!(bench.chip.asleep().is_some());
}

/// Timer 2 with the clock of the chip counts on in the sleep that saves power, and wakes it (§10.6), unless it is shut. Nothing else in `TIFR2`
/// comes any faster than with a processor that is awake.
#[test]
fn timer_2_in_a_sleep() {
    let body = |shut: u8, mode: u8, select: u8| {
        format!(
            "
        ldi r16, 1 $ sts 0x70, r16 $ ldi r16, {select} $ sts 0xB1, r16 $ ldi r16, {shut} $ sts 0x64, r16
        ldi r16, {} $ out 0x33, r16 $ sbi 10, 5 $ sei
more:   sleep $ rjmp more
vector_9: sbi 9, 5 $ reti
",
            mode << 1 | 1
        )
    };
    for (shut, mode, wakes) in [
        (0x00, 0, true),
        (0x00, 3, true),
        (0xBF, 3, true),
        (0x40, 3, false),
        (0x40, 0, false),
        (0x00, 2, false),
        (0x00, 1, false),
    ] {
        // An overflow comes each 256 cycles, or 256 times eight, and the source of the clock has stood still for none of them.
        for (select, period) in [(1, 256), (2, 2_048)] {
            let mut bench = Bench::new(&body(shut, mode, select));
            bench.cycles(20_000);
            let edges = bench.outside.edges(SIGN);
            assert_eq!(!edges.is_empty(), wakes, "{shut:#x} {mode} {select}");
            assert!(
                edges
                    .windows(2)
                    .all(|two| (two[1].0 - two[0].0).abs_diff(period) <= 6),
                "{edges:?}"
            );
            assert!(!wakes || edges.len() as u64 > 18_000 / period);
        }
    }
}

/// With a crystal of its own, timer 2 counts in the sleep that saves power, and stands still where the crystal does (§18.9). Its own bit in `PRR`
/// does not shut it then (§10.11.3). TCNT2 shows the new count only after an edge of the crystal, for which the program waits as the data sheet
/// tells it to.
#[test]
fn the_crystal_of_timer_2_in_a_sleep() {
    let inside = Fuses { low: 0xC2, ..QUICK };
    for (mode, counts) in [(1, true), (3, true), (7, true), (2, false), (6, false)] {
        for shut in [0, 0x40] {
            let mut bench = Bench::with(&made(
                program(&format!(
                    "
        ldi r16, 0x20 $ sts 0xB6, r16 $ ldi r16, 1 $ sts 0xB1, r16 $ sbi 11, 2
wait:   lds r16, 0xB6 $ andi r16, 0x1F $ brne wait
        ldi r16, {shut} $ sts 0x64, r16
        ldi r16, 1 $ out 0x1D, r16 $ ldi r16, {} $ out 0x33, r16 $ sei $ sleep $ rjmp end
vector_1: sts 0xB4, r16
busy:   lds r16, 0xB6 $ sbrc r16, 2 $ rjmp busy
        lds r20, 0xB2 $ ldi r16, 0 $ out 0x1D, r16 $ reti
",
                    mode << 1 | 1
                )),
                inside,
            ));
            // 100 periods of 32,768 Hz are 24,414 cycles of 8 MHz.
            bench.outside.plan = vec![(24_414, low(PIN))];
            bench.cycles(26_000);
            // Some go by before the sleep and behind it, while the program waits for the crystal.
            let wanted = if counts { 98..=102 } else { 1..=6 };
            assert!(
                wanted.contains(&bench.r(20)),
                "{mode} {shut:#x}: {}",
                bench.r(20)
            );
        }
    }
}

/// A program that sleeps again within a period of the crystal is woken again by the same overflow, until the period is over (§18.9).
#[test]
fn too_early_to_sleep_again() {
    let inside = Fuses { low: 0xC2, ..QUICK };
    let count = |pause: u32| {
        let mut bench = Bench::with(&made(
            program(&format!(
                "
        ldi r16, 0x20 $ sts 0xB6, r16 $ ldi r16, 1 $ sts 0xB1, r16
wait:   lds r16, 0xB6 $ andi r16, 0x1F $ brne wait
        ldi r16, 1 $ sts 0x70, r16 $ ldi r16, 7 $ out 0x33, r16 $ sei
more:   sleep $ ldi r17, {pause}
stay:   dec r17 $ brne stay
        rjmp more
vector_9: inc r20 $ reti
"
            )),
            inside,
        ));
        bench.cycles(80_000);
        bench.r(20)
    };
    // One overflow in 80,000 cycles. A period of the crystal has 244.
    assert_eq!(count(100), 1);
    assert!((5..=9).contains(&count(1)), "{}", count(1));
}

/// PSRASY sets the prescaler of timer 2 back, and reads 1 until that is done. With the crystal that is an edge of it later (§18.10, §17.4.1).
#[test]
fn the_prescaler_of_timer_2() {
    let read = |start: &str| {
        let mut bench = Bench::with(&made(
            program(&format!(
                "
        {start}
        ldi r16, 2 $ out 0x23, r16 $ nop $ in r20, 0x23
        ldi r17, 0
wait:   dec r17 $ brne wait
        in r21, 0x23
"
            )),
            Fuses { low: 0xC2, ..QUICK },
        ));
        bench.ends();
        [bench.r(20), bench.r(21)]
    };
    assert_eq!(read(""), [0, 0]);
    assert_eq!(
        read("ldi r16, 0x20 $ sts 0xB6, r16 $ ldi r16, 1 $ sts 0xB1, r16"),
        [2, 0]
    );
}

/// A conversion goes on in the sleep for less noise, unless the converter is shut, and stands still in a deeper one.
#[test]
fn a_conversion_in_a_sleep() {
    for (mode, shut, is_done) in [(1, 0, true), (1, 1, false), (2, 0, false), (3, 0, false)] {
        let mut bench = Bench::new(&format!(
            "
        sbi 11, 2 $ ldi r16, 0x40 $ sts 0x7C, r16 $ ldi r16, 0xC4 $ sts 0x7A, r16 $ ldi r16, {shut} $ sts 0x64, r16
        ldi r16, 1 $ out 0x1D, r16 $ ldi r16, {} $ out 0x33, r16 $ sei $ sleep $ rjmp end
vector_1: ldi r16, 0 $ out 0x1D, r16 $ sts 0x64, r16 $ lds r20, 0x7A $ reti
",
            mode << 1 | 1
        ));
        bench.outside.plan = vec![(3_000, low(PIN))];
        bench.cycles(3_100);
        assert_eq!(
            bench.r(20),
            if is_done { 0x94 } else { 0xC4 },
            "{mode} {shut}"
        );
    }
}

/// The two wires with a master outside: pin 5 of port C is the clock, pin 4 the data. It sends a START and an address, and looks whether somebody
/// answers. The chip hears its own address without a clock and wakes, but only if the interface is on (§22.5.4, §10.5).
#[test]
fn a_call_in_the_deepest_sleep() {
    for (address, shut, is_heard) in [
        (0x42, 0, true),
        (0x43, 0, false),
        (0x42, 0x80, false),
        (0x42, 0x6F, true),
    ] {
        let mut bench = Bench::new(&format!(
            "
        ldi r16, 0x84 $ sts 0xBA, r16 $ ldi r16, 0x45 $ sts 0xBC, r16 $ ldi r16, {shut} $ sts 0x64, r16
        ldi r16, 5 $ out 0x33, r16 $ sei $ sleep $ rjmp end
vector_24: lds r20, 0xB9 $ lds r21, 0xBB $ ldi r16, 0x04 $ sts 0xBC, r16 $ reti
"
        ));
        let [clock, data] = [1 << 13, 1 << 12];
        // The outside pulls low, and its resistors make the rest high.
        let set = |bench: &mut Bench, high: u32| {
            let pulled = bench.chip.levels().driven & (clock | data);
            bench.drive(clock | data, high & !pulled).cycles(50);
        };
        set(&mut bench, clock | data);
        bench.cycles(1_000);
        set(&mut bench, clock);
        set(&mut bench, 0);
        for bit in (0..8).rev() {
            let level = if address << 1 >> bit & 1 != 0 {
                data
            } else {
                0
            };
            set(&mut bench, level);
            set(&mut bench, level | clock);
            set(&mut bench, level);
        }
        set(&mut bench, data);
        assert_eq!(
            bench.chip.levels().driven & data != 0,
            is_heard,
            "{address:#x} {shut:#x}"
        );
        set(&mut bench, data | clock);
        set(&mut bench, data);
        bench.cycles(200);
        assert_eq!(
            (bench.r(20), bench.r(21)),
            if is_heard { (0x60, 0x84) } else { (0, 0) },
            "{address:#x} {shut:#x}"
        );
    }
}

/// A master without a clock gives none either: the wires stand as they are until the chip is awake.
#[test]
fn a_master_that_sleeps() {
    let mut bench = Bench::new(
        "sbi 8, 4 $ sbi 8, 5 $ ldi r16, 0xA4 $ sts 0xBC, r16 $ ldi r16, 5 $ out 0x33, r16 $ sleep",
    );
    bench.cycles(1_000);
    let seen = bench.outside.waves.len();
    assert!(bench.chip.asleep().is_some());
    bench.cycles(5_000);
    assert_eq!(bench.outside.waves.len(), seen);
}

/// BODS and then SLEEP: nobody watches the supply in the sleep, and it can fall below the level of the fuses. When the chip wakes and it is still
/// too low, that is a reset (§10.2, §11.5).
#[test]
fn a_low_supply_in_a_sleep() {
    for (is_unwatched, resets) in [(false, 1), (true, 0)] {
        let unwatch = if is_unwatched {
            "ldi r17, 0x60 $ ldi r18, 0x40 $ out 0x35, r17 $ out 0x35, r18"
        } else {
            ""
        };
        let mut bench = Bench::with(&made(
            program(&format!("sbi 11, 2 $ ldi r16, 1 $ out 0x1D, r16 $ ldi r16, 5 $ out 0x33, r16 $ sei $ {unwatch}\n sleep")),
            Fuses { extended: 0xFD, ..QUICK },
        ));
        bench.cycles(1_000);
        bench.chip.set_supply(2_000);
        bench.cycles(1_000);
        assert_eq!(bench.chip.notes().resets, resets);
        bench.drive(PIN, 0).cycles(10);
        assert_eq!(bench.chip.notes().resets, 1);
        assert!(!bench.chip.is_out());
    }
}

/// WDR sets the watchdog back. A program that does it in time goes on for ever.
#[test]
fn the_watchdog_is_set_back() {
    for (what, resets) in [("wdr", 0), ("nop", 1)] {
        let mut bench = Bench::new(&format!(
            "
        ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x08 $ sts 0x60, r16
again:  {what} $ ldi r24, 0 $ ldi r25, 100
wait:   sbiw r24, 1 $ brne wait
        rjmp again
"
        ));
        // The program does it every 102,400 cycles, and the watchdog waits for 256,000.
        bench.cycles(500_000);
        assert_eq!(bench.chip.notes().resets, resets, "{what}");
    }
}

/// A reset does not wait for the instruction that runs: from the end of its cause the program begins after the same time in each case.
#[test]
fn a_reset_in_an_instruction() {
    let mut times = Vec::new();
    for moment in 1_000..1_012 {
        let mut bench = Bench::new("sbi 4, 5 $ sbi 5, 5 $ sbi 0x1F, 2\nmore: rcall there $ sbi 0x1F, 0 $ rjmp more\nthere: ret");
        bench.outside.plan = vec![(moment, low(1 << 14)), (moment + 1, Levels::default())];
        bench.cycles(1_100);
        assert_eq!(bench.chip.notes().resets, 1);
        let edges = bench.outside.edges(5);
        assert_eq!(edges.len(), 3);
        assert!(edges[1].0 - moment <= 1, "the pin is let go at once");
        times.push(edges[2].0 - moment);
    }
    // One cycle of the cause, 20 until the first instruction (Table 9-16), three for the jump at the vector and four for the two stores.
    assert_eq!(times, [28; 12]);
}

/// Time without a clock: the chip that waits for its crystal never begins, and a step is a millionth of a second.
#[test]
fn a_chip_without_its_crystal() {
    let mut bench = Bench::with(&Made {
        clock: None,
        ..made(program("inc r20"), QUICK)
    });
    bench.cycles(3_000);
    assert_eq!(bench.chip.time(), (3_000, 1_000_000));
    assert!(!bench.chip.is_out() && !bench.chip.rests());
    let mut bench = Bench::new("inc r20");
    bench.cycles(100);
    assert_eq!(bench.chip.time(), (bench.outside.time, HZ));
}

/// The chip rests when its program is at an end, and not while a reset lets it begin again.
#[test]
fn when_the_chip_rests() {
    let mut bench = Bench::new("sbi 4, 5 $ sbi 5, 5 $ nop $ nop");
    bench.ends();
    assert!(bench.chip.rests());
    bench.drive(1 << 14, 0);
    bench.chip.step(&mut bench.outside);
    bench.drive(0, 0);
    let mut steps = 0;
    while !bench.chip.rests() {
        assert!(bench.chip.processor().sreg() == 0 && steps < 100);
        bench.chip.step(&mut bench.outside);
        steps += 1;
    }
    // The program has gone through its four instructions again.
    assert_eq!(bench.chip.levels().driven, 1 << 5);
    assert!(steps > 20 + 5);
}

/// It does not rest while a character is on its way, unless the sleep holds the serial port as well.
#[test]
fn a_character_before_the_rest() {
    for (mode, goes_on) in [(0x01, true), (0x05, false)] {
        let mut bench = Bench::new(&format!(
            "sec $ ldi r16, 8 $ sts 0xC1, r16 $ ldi r16, 0x55 $ sts 0xC6, r16 $ ldi r16, {mode} $ out 0x33, r16 $ sleep"
        ));
        while bench.chip.step(&mut bench.outside) != Some(Step::Asleep) {}
        assert_eq!(bench.chip.rests(), !goes_on, "{mode}");
        // A character has ten bits of 16 cycles.
        bench.cycles(200);
        assert!(bench.chip.rests(), "{mode}");
        let edges = bench.outside.edges(17).len();
        assert_eq!(edges, if goes_on { 11 } else { edges.min(3) }, "{mode}");
    }
}
