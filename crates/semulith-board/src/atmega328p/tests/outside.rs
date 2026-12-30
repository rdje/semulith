//! What stands at the pins (§14).
use super::*;

/// A pin that nobody drives is high with its resistor on, and MCUCR switches all of them off. The outside is stronger.
#[test]
fn the_resistors() {
    let mut bench = Bench::new(
        "
        ldi r16, 0x0F $ out 0x05, r16 $ nop $ nop $ in r20, 0x03
        ldi r16, 0x10 $ out 0x35, r16 $ nop $ nop $ in r21, 0x03
",
    );
    bench.outside.plan = vec![(
        0,
        Levels {
            driven: 0x21,
            high: 0x20,
        },
    )];
    bench.ends();
    assert_eq!([bench.r(20), bench.r(21)], [0x2E, 0x20]);
}

/// The fuse RSTDISBL makes the pin RESET a pin of port C (Table 28-8). Otherwise a program does not reach it.
#[test]
fn the_pin_of_the_reset() {
    for (high, wanted) in [(0xDF, 0), (0x5F, 1 << 14)] {
        let mut bench = Bench::with(&made(
            program("sbi 7, 6 $ sbi 8, 6 $ nop $ nop $ in r20, 0x06"),
            Fuses { high, ..QUICK },
        ));
        bench.ends();
        assert_eq!(bench.chip.levels().driven, wanted, "{high:#x}");
        assert_eq!(u32::from(bench.r(20)) << 8, wanted);
        // A low level resets the chip only in one of the two cases.
        bench.outside.plan = vec![(
            0,
            Levels {
                driven: 1 << 14,
                high: 0,
            },
        )];
        bench.cycles(10);
        assert_eq!(bench.chip.notes().resets, u64::from(wanted == 0));
    }
}

/// What a program says and how the pins stand then: those that the chip drives, and those that are high.
#[test]
fn who_decides_at_a_pin() {
    let outputs = "ldi r16, 0xFF $ out 0x04, r16 $ out 0x0A, r16 $ out 0x07, r16";
    // Port B has its pin 6 for the clock, and port C its pin 6 for the reset.
    let all = 0x00FF_3FBF;
    for (what, body, driven, high) in [
        ("nothing", "", 0, 0),
        ("the ports", outputs, all, 0),
        (
            "OC0A",
            "ldi r16, 0xC0 $ out 0x24, r16 $ ldi r16, 0x80 $ out 0x25, r16",
            all,
            1 << 22,
        ),
        (
            "OC0B",
            "ldi r16, 0x30 $ out 0x24, r16 $ ldi r16, 0x40 $ out 0x25, r16",
            all,
            1 << 21,
        ),
        (
            "OC1A",
            "ldi r16, 0xC0 $ sts 0x80, r16 $ ldi r16, 0x80 $ sts 0x82, r16",
            all,
            1 << 1,
        ),
        (
            "OC1B",
            "ldi r16, 0x30 $ sts 0x80, r16 $ ldi r16, 0x40 $ sts 0x82, r16",
            all,
            1 << 2,
        ),
        (
            "OC2A",
            "ldi r16, 0xC0 $ sts 0xB0, r16 $ ldi r16, 0x80 $ sts 0xB1, r16",
            all,
            1 << 3,
        ),
        (
            "OC2B",
            "ldi r16, 0x30 $ sts 0xB0, r16 $ ldi r16, 0x40 $ sts 0xB1, r16",
            all,
            1 << 19,
        ),
        (
            "RXD is an input",
            "ldi r16, 0x10 $ sts 0xC1, r16",
            all & !(1 << 16),
            0,
        ),
        (
            "TXD rests high",
            "ldi r16, 0x08 $ sts 0xC1, r16",
            all,
            1 << 17,
        ),
        (
            "a master reads MISO",
            "ldi r16, 0x50 $ out 0x2C, r16",
            all & !(1 << 4),
            0,
        ),
        (
            "a slave without its select",
            "ldi r16, 0x40 $ out 0x2C, r16",
            all & !(0x3C),
            0,
        ),
        (
            "the two wires",
            "ldi r16, 0x04 $ sts 0xBC, r16",
            all & !(3 << 12),
            0,
        ),
        (
            "the two wires with their resistors",
            "ldi r16, 0x30 $ out 0x08, r16 $ ldi r16, 0x04 $ sts 0xBC, r16",
            all & !(3 << 12),
            3 << 12,
        ),
    ] {
        let start = if what == "nothing" { "" } else { outputs };
        let mut bench = Bench::new(&format!("{start}\n{body}"));
        if what.contains("select") {
            // Its select is high, so it gives nothing.
            bench.outside.plan = vec![(
                0,
                Levels {
                    driven: 1 << 2,
                    high: 1 << 2,
                },
            )];
        }
        bench.ends().cycles(4);
        let Levels {
            driven: is,
            high: up,
        } = bench.chip.levels();
        let high = if what.contains("select") {
            high | 1 << 2
        } else {
            high
        };
        assert_eq!((is, up & !pins::RESET), (driven, high), "{what}");
    }
    // Without its port the transmitter has its pin too, and the clock can leave the chip.
    let mut bench = Bench::new("ldi r16, 0x08 $ sts 0xC1, r16");
    bench.ends().cycles(4);
    assert_eq!(bench.chip.levels().driven, 1 << 17);
    let mut bench = Bench::with(&made(program(""), Fuses { low: 0x80, ..QUICK }));
    bench.ends().cycles(4);
    assert_eq!(bench.chip.levels().driven, 1);
}

/// What a program has just given to a pin comes back to it after one NOP, and not without it (§14.2.4). SBI takes two cycles and STS too.
#[test]
fn a_pin_read_back() {
    for store in ["out 0x05, r16", "sts 0x25, r16", "sbi 5, 0"] {
        let mut bench = Bench::new(&format!(
            "sbi 4, 0 $ ldi r16, 1\n {store}\n in r20, 0x03 $ cbi 5, 0 $ nop $ nop\n {store}\n nop $ in r21, 0x03"
        ));
        bench.ends();
        assert_eq!([bench.r(20) & 1, bench.r(21) & 1], [0, 1], "{store}");
    }
}

/// DIDR0 and DIDR1 cut the digital inputs off, but not that of a pin which can interrupt (Tables 14-8 and 14-11).
#[test]
fn inputs_for_voltages_only() {
    let mut bench = Bench::new(
        "
        ldi r16, 0x3F $ out 0x08, r16 $ ldi r16, 0xC0 $ out 0x0B, r16
        nop $ nop $ in r20, 0x06 $ in r21, 0x09
        ldi r16, 0x05 $ sts 0x7E, r16 $ ldi r16, 0x01 $ sts 0x7F, r16
        nop $ nop $ in r22, 0x06 $ in r23, 0x09
        ldi r16, 0x04 $ sts 0x6C, r16 $ ldi r16, 0x40 $ sts 0x6D, r16
        nop $ nop $ in r24, 0x06 $ in r25, 0x09
        ldi r16, 0x06 $ sts 0x68, r16
        nop $ nop $ in r26, 0x06 $ in r27, 0x09
",
    );
    bench.ends();
    assert_eq!([bench.r(20), bench.r(21)], [0x3F, 0xC0]);
    assert_eq!([bench.r(22), bench.r(23)], [0x3A, 0x80]);
    assert_eq!(
        [bench.r(24), bench.r(25)],
        [0x3A, 0x80],
        "the group is not switched on yet"
    );
    assert_eq!([bench.r(26), bench.r(27)], [0x3E, 0xC0]);
}

/// The comparator between two pins, with the reference, and with a pin of the converter (§23.2). Its edge stops timer 1's count for a program.
#[test]
fn which_voltage_is_higher() {
    let mut bench = Bench::new(
        "
        nop $ nop $ nop $ in r20, 0x30                                  ; AIN0 over AIN1
        ldi r16, 0x40 $ out 0x30, r16 $ nop $ nop $ nop $ in r21, 0x30  ; the reference instead of AIN0
        ldi r16, 0 $ out 0x30, r16 $ ldi r16, 0x40 $ sts 0x7B, r16 $ ldi r16, 3 $ sts 0x7C, r16
        nop $ nop $ nop $ in r22, 0x30                                  ; ADC3 instead of AIN1
        ; Timer 1 looks at the comparator from here on. That can look like an edge, so its flag is cleared behind it (§16.6.1).
        ldi r16, 0 $ sts 0x7B, r16 $ ldi r16, 0x41 $ sts 0x81, r16 $ ldi r16, 0x04 $ out 0x30, r16
        nop $ nop $ nop $ nop $ ldi r16, 0x20 $ out 0x16, r16 $ nop $ in r23, 0x16
        ldi r16, 0x44 $ out 0x30, r16 $ nop $ nop $ nop $ nop $ nop $ nop $ in r24, 0x16
        ldi r16, 0x04 $ out 0x30, r16 $ nop $ nop $ nop $ nop $ nop $ nop $ in r25, 0x16
",
    );
    bench.outside.volts[8] = Some(3_000_000);
    bench.outside.volts[9] = Some(2_900_000);
    bench.outside.volts[3] = Some(3_100_000);
    bench.ends();
    let output = |n| bench.r(n) >> 5 & 1;
    assert_eq!([output(20), output(21), output(22)], [1, 0, 0]);
    assert_eq!(
        [23, 24, 25].map(|n| bench.r(n) >> 5 & 1),
        [0, 0, 1],
        "only the rising edge"
    );
}

/// A program can move its vectors to the boot loader (§12.4): MCUCR has to get IVCE first, and then IVSEL alone.
#[test]
fn vectors_of_the_boot_loader() {
    let main = "ldi r16, 1 $ out 0x35, r16 $ ldi r16, 2 $ out 0x35, r16 $ sbi 10, 2 $ ldi r16, 1 $ out 0x1D, r16 $ sei $ nop";
    let mut code = program(&format!(
        "{main}\nrjmp end\nvector_1: ldi r20, 1 $ ldi r16, 0 $ out 0x1D, r16 $ reti"
    ));
    code.resize(0x7E00, 0xFF);
    let boot =
        "jmp here\njmp here\n.org 0x40\nhere: ldi r20, 2 $ ldi r16, 0 $ out 0x1D, r16 $ reti";
    code.extend(
        assemble(0x7E00, boot)
            .unwrap_or_else(|refused| panic!("{refused}"))
            .bytes,
    );
    let mut bench = Bench::with(&made(
        code,
        Fuses {
            high: 0xDF,
            ..QUICK
        },
    ));
    bench.ends().cycles(100);
    assert_eq!(bench.r(20), 2);
}
