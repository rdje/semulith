//! Who has a pin (§14.3): the port, a device, or the clock and the reset of the chip.
use super::*;

/// The pins 6 and 7 of port B are those of the clock (Table 14-3): both for a crystal, one for a signal from outside, and none for an oscillator
/// in the chip, unless timer 2 has a crystal there. A program does not get them: it can make no output of them, and reads 0.
#[test]
fn the_pins_of_the_clock() {
    for (low, both) in [
        (0xC0, 0x80),
        (0xC2, 0xC0),
        (0xC3, 0xC0),
        (0xC4, 0),
        (0xC5, 0),
        (0xC6, 0),
        (0xC7, 0),
        (0xC8, 0),
        (0xCF, 0),
    ] {
        let made = made(
            program("in r21, 0x03 $ ldi r16, 0xC0 $ out 0x04, r16 $ nop $ nop $ in r20, 0x04"),
            Fuses { low, ..QUICK },
        );
        let mut bench = Bench::with(&made);
        bench.drive(ALL, ALL);
        bench.ends();
        assert_eq!(
            (bench.chip.levels().driven, u32::from(bench.r(20))),
            (both, both),
            "{low:#x}"
        );
        assert_eq!(u32::from(bench.r(21)), 0x3F | both, "{low:#x}");
    }
    let apart = program(
        "ldi r16, 0xC0 $ out 0x04, r16 $ ldi r16, 0x20 $ sts 0xB6, r16 $ nop $ nop $ in r20, 0x04",
    );
    let mut bench = Bench::with(&made(apart, Fuses { low: 0xC2, ..QUICK }));
    bench.ends();
    assert_eq!((bench.chip.levels().driven, bench.r(20)), (0, 0));
}

/// RESET is high by its resistor, and low when somebody pulls it down. As a pin of port C it is what the port makes of it.
#[test]
fn the_level_of_the_reset() {
    const RESET: u32 = 1 << 14;
    for (high, idle) in [(0xDF, RESET), (0x5F, 0)] {
        let mut bench = Bench::with(&made(program(""), Fuses { high, ..QUICK }));
        assert_eq!(bench.ends().chip.levels().high, idle, "{high:#x}");
        bench.drive(RESET, RESET).cycles(2);
        assert_eq!(bench.chip.levels().high, RESET, "{high:#x}");
        bench.drive(RESET, 0).cycles(2);
        assert_eq!(bench.chip.levels().high, 0, "{high:#x}");
    }
}

/// With the fuse CKOUT the clock is at the pin 0 of port B, whatever the port says (Table 14-4). The model shows a low level for it.
#[test]
fn the_clock_at_a_pin() {
    for (low, wanted) in [(0xC0, 1), (0x80, 0)] {
        for direction in ["cbi", "sbi"] {
            let mut bench = Bench::with(&made(
                program(&format!("{direction} 4, 0 $ sbi 5, 0")),
                Fuses { low, ..QUICK },
            ));
            bench.ends().cycles(3);
            let levels = bench.chip.levels();
            assert_eq!(levels.high & 1, wanted, "{low:#x} {direction}");
            assert_eq!(
                levels.driven & 1,
                u32::from(low == 0x80 || direction == "sbi"),
                "{low:#x} {direction}"
            );
        }
    }
}

/// Where a device makes an output of the port an input, the resistor of the pin is on if the bit in `PORT` is 1 (Tables 14-4, 14-5, 14-8 and
/// 14-11), and PUD switches it off.
#[test]
fn resistors_behind_a_device() {
    for (what, start, pins) in [
        ("MISO of a master", "ldi r16, 0x50 $ out 0x2C, r16", 1 << 4),
        (
            "the other three of a slave",
            "ldi r16, 0x40 $ out 0x2C, r16",
            0x2C,
        ),
        ("RXD", "ldi r16, 0x10 $ sts 0xC1, r16", 1 << 16),
        ("the two wires", "ldi r16, 0x04 $ sts 0xBC, r16", 3 << 12),
    ] {
        // What the program has written to the three ports, from port B in the lowest byte on.
        for (ports, control) in [
            (0xFF_FFFF_u32, 0x00),
            (0, 0x00),
            (0x0000FF, 0x00),
            (0x00FF00, 0x00),
            (0xFF0000, 0x00),
            (0xFF_FFFF, 0x10),
        ] {
            let [b, c, d, _] = ports.to_le_bytes();
            let mut bench = Bench::new(&format!(
                "
        ldi r16, 0xFF $ out 0x04, r16 $ out 0x07, r16 $ out 0x0A, r16
        ldi r16, {b} $ out 0x05, r16 $ ldi r16, {c} $ out 0x08, r16 $ ldi r16, {d} $ out 0x0B, r16
        ldi r16, {control} $ out 0x35, r16
        {start}"
            ));
            bench.ends().cycles(3);
            let levels = bench.chip.levels();
            assert_eq!(levels.driven & pins, 0, "{what}");
            let wanted = if control == 0 { pins & ports } else { 0 };
            assert_eq!(levels.high & pins, wanted, "{what} {ports:#x} {control:#x}");
            // The pins beside them are outputs as before.
            assert_eq!(levels.driven | pins | 1 << 4, 0x00FF_3FBF, "{what}");
        }
    }
}

/// `DIDR0` and `DIDR1` cut the pins of the converter and of the comparator off, each bit its own, and no pin of port B.
#[test]
fn which_inputs_are_cut_off() {
    for (first, second, wanted) in [
        (0x00, 0, [0xBF, 0x3F, 0xFF]),
        (0x3F, 0, [0xBF, 0x00, 0xFF]),
        (0x01, 0, [0xBF, 0x3E, 0xFF]),
        (0x20, 0, [0xBF, 0x1F, 0xFF]),
        (0x00, 1, [0xBF, 0x3F, 0xBF]),
        (0x00, 2, [0xBF, 0x3F, 0x7F]),
    ] {
        let mut bench = Bench::new(&format!(
            "ldi r16, {first} $ sts 0x7E, r16 $ ldi r16, {second} $ sts 0x7F, r16 $ nop $ nop $ nop $ in r20, 0x03 $ in r21, 0x06 $ in r22, 0x09"
        ));
        bench.drive(ALL, ALL).ends();
        assert_eq!(
            [20, 21, 22].map(|n| bench.r(n)),
            wanted,
            "{first:#x} {second:#x}"
        );
    }
}

/// A reset lets all pins go at once, also those that a device has (§11.1).
#[test]
fn a_reset_lets_go() {
    let mut bench = Bench::new(
        "
        ldi r16, 0xFF $ out 0x04, r16 $ out 0x07, r16 $ out 0x0A, r16 $ out 0x05, r16 $ out 0x08, r16 $ out 0x0B, r16
        ldi r16, 0x08 $ sts 0xC1, r16 $ ldi r16, 0xF3 $ sts 0x80, r16 $ ldi r16, 0xC0 $ sts 0x82, r16 $ ldi r16, 0x40 $ out 0x2C, r16
        ldi r16, 0x04 $ sts 0xBC, r16
",
    );
    bench.ends().cycles(3);
    assert_ne!(bench.chip.levels().driven, 0);
    bench.drive(1 << 14, 0);
    bench.chip.step(&mut bench.outside);
    assert_eq!(bench.chip.levels(), Levels::default());
}
