//! What goes from one part of the chip to another, or from a pin to a device: each wire by itself.
use super::*;

/// The pins of the three ports, as in [`Levels`].
const fn pb(bit: u32) -> u32 {
    1 << bit
}
const fn pc(bit: u32) -> u32 {
    1 << (8 + bit)
}
const fn pd(bit: u32) -> u32 {
    1 << (16 + bit)
}

/// The seven flags that can start the converter (Table 24-6). Each of them does so if ADTS chooses it, and only then.
#[test]
fn what_starts_the_converter() {
    let causes = [
        "sbi 11, 6",                                                     // the comparator
        "sbi 11, 2",                                                     // INT0
        "ldi r16, 0x10 $ sts 0x46, r16 $ sts 0x45, r17",                 // timer 0 comes to OCR0A,
        "ldi r16, 0xF8 $ sts 0x46, r16 $ sts 0x45, r17",                 // or overflows
        "ldi r16, 0x10 $ sts 0x84, r16 $ sts 0x81, r17",                 // timer 1 comes to OCR1B,
        "sts 0x85, r18 $ ldi r16, 0xF8 $ sts 0x84, r16 $ sts 0x81, r17", // or overflows
        "sbi 5, 0",                                                      // ICP1
    ];
    for (n, cause) in causes.iter().enumerate() {
        for select in 1..=7 {
            let mut bench = Bench::new(&format!(
                "
        ldi r17, 1 $ ldi r18, 0xFF $ ldi r19, 0
        sbi 4, 0 $ sbi 10, 2 $ sbi 10, 6 $ sts 0x69, r17
        ; the matches at 24, and the others at 128 or 0x8000
        ldi r16, 0x18 $ sts 0x47, r16 $ ldi r16, 0x80 $ sts 0x48, r16
        sts 0x89, r16 $ sts 0x88, r19 $ sts 0x8B, r19 $ ldi r16, 0x18 $ sts 0x8A, r16
        ldi r16, 0x40 $ sts 0x81, r16
        ldi r16, 0x40 $ sts 0x7C, r16 $ ldi r16, {select} $ sts 0x7B, r16 $ ldi r16, 0xA1 $ sts 0x7A, r16
        {cause}
        ; the timers stop again before they come to anything else
        ldi r16, 0 $ nop $ nop $ nop $ nop $ nop $ nop $ nop $ nop $ nop $ nop $ sts 0x45, r16 $ sts 0x81, r16
        ldi r16, 60
wait:   dec r16 $ brne wait
        lds r20, 0x7A
"
            ));
            bench.ends();
            // ADIF, after 25 periods of two cycles.
            assert_eq!(
                bench.r(20) & 0x10 != 0,
                n + 1 == select,
                "{cause} with {select}"
            );
        }
    }
}

/// While the converter is off, nobody asks for the voltages of its pins.
#[test]
fn the_voltages_are_asked_for_when_they_count() {
    for (control, count) in [(0x2F, 0), (0x8F, 8)] {
        let mut bench = Bench::new(&format!("ldi r16, {control} $ sts 0x7A, r16"));
        bench.ends().cycles(10);
        bench.outside.looks = 0;
        bench.cycles(10);
        assert_eq!(bench.outside.looks, 10 * count);
    }
}

/// A pin for which the outside gives no voltage has that of its level: ADC0 to ADC5 are the pins of port C. ADC6 and ADC7 have no port.
#[test]
fn levels_as_voltages() {
    for channel in 0..8 {
        for is_high in [true, false] {
            // Either this pin alone is high, or all others are.
            let own = if channel < 6 { pc(channel) } else { 0 };
            let high = if is_high { own } else { ALL & !own };
            let mut bench = Bench::new(&format!(
                "
        ldi r16, {} $ sts 0x7C, r16 $ ldi r16, 0xC1 $ sts 0x7A, r16
wait:   lds r16, 0x7A $ sbrc r16, 6 $ rjmp wait
        lds r20, 0x78 $ lds r21, 0x79
",
                0x40 | channel
            ));
            bench.drive(ALL, high);
            bench.ends();
            let wanted = if is_high && channel < 6 { 1023 } else { 0 };
            assert_eq!(
                u16::from_le_bytes([bench.r(20), bench.r(21)]),
                wanted,
                "ADC{channel} {is_high}"
            );
        }
    }
}

/// The comparator says whether AIN0 is above AIN1, and a high pin has exactly the voltage of the supply.
#[test]
fn the_comparator_at_its_two_pins() {
    let answer = |high: u32, volts: [Option<u32>; 2], control: u8| {
        let mut bench = Bench::new(&format!("ldi r16, {control} $ sts 0x50, r16"));
        [bench.outside.volts[8], bench.outside.volts[9]] = volts;
        bench.drive(ALL, high);
        bench.ends().cycles(20);
        bench.chip.rest.peek(0x50) >> 5 & 1
    };
    for (high, wanted) in [
        (0, 0),
        (pd(6), 1),
        (ALL & !pd(7), 1),
        (pd(7), 0),
        (ALL & !pd(6), 0),
        (ALL, 0),
    ] {
        assert_eq!(answer(high, [None, None], 0), wanted, "{high:#x}");
    }
    for (high, volts, wanted) in [
        (pd(6), [None, Some(5_000_000)], 0),
        (pd(6), [None, Some(4_999_999)], 1),
        (0, [None, Some(0)], 0),
        (pd(7), [Some(5_000_000), None], 0),
        (pd(7), [Some(5_000_001), None], 1),
        (0, [Some(0), None], 0),
        (0, [Some(1), None], 1),
    ] {
        assert_eq!(answer(high, volts, 0), wanted, "{high:#x} {volts:?}");
    }
    // ACBG puts the reference in the place of AIN0: 1.1 volts.
    for (volts, wanted) in [(1_099_999, 1), (1_100_000, 0)] {
        assert_eq!(answer(0, [None, Some(volts)], 0x40), wanted, "{volts}");
    }
}

/// The sensor of the chip gives 314 millivolts at 25 degrees (Table 24-2), and AREF and the supply are what the converter compares with.
#[test]
fn the_other_voltages_of_the_converter() {
    let convert = |select: u8, reference: Option<u32>, channel: Option<u32>| {
        let mut bench = Bench::new(&format!(
            "
        ldi r16, {select} $ sts 0x7C, r16 $ ldi r16, 0xC1 $ sts 0x7A, r16
wait:   lds r16, 0x7A $ sbrc r16, 6 $ rjmp wait
        lds r20, 0x78 $ lds r21, 0x79
"
        ));
        bench.outside.volts[10] = reference;
        bench.outside.volts[2] = channel;
        bench.ends();
        u16::from_le_bytes([bench.r(20), bench.r(21)])
    };
    // 314,000 · 1024 / 1,004,801 is 319.99968, and with a microvolt more it would be 320.0007.
    assert_eq!(convert(0x08, Some(1_004_801), None), 319);
    assert_eq!(convert(0x08, Some(1_004_800), None), 320);
    // 5,000,000 / 1024 is 4882.8 microvolts.
    assert_eq!(convert(0x42, None, Some(4_882)), 0);
    assert_eq!(convert(0x42, None, Some(4_883)), 1);
    // The reference of the chip: 1,100,000 / 1024 is 1074.2.
    assert_eq!(convert(0xC2, None, Some(1_074)), 0);
    assert_eq!(convert(0xC2, None, Some(1_075)), 1);
}

/// T0 and T1 are the pins 4 and 5 of port D (§15.4, §17). Each timer counts the edges of its own, rising or falling ones.
#[test]
fn counting_what_comes_from_outside() {
    for (select, wanted) in [(7, [5, 3]), (6, [4, 3])] {
        let mut bench = Bench::new(&format!(
            "ldi r16, {select} $ sts 0x45, r16 $ sts 0x81, r16"
        ));
        bench.ends();
        let [first, second] = [pd(4), pd(5)];
        // Five pulses at T0, the last without its end, and then three at T1.
        for (pin, stay, times) in [(first, 0, 4), (first, 0, 1), (second, first, 3)] {
            for n in 0..times {
                bench.drive(first | second, stay | pin).cycles(10);
                if times > 1 || n > 0 {
                    bench.drive(first | second, stay).cycles(10);
                }
            }
        }
        let counted = [0x46, 0x84].map(|at| bench.chip.rest.peek(at));
        assert_eq!(counted, wanted, "{select}");
    }
}

/// ICP1 is the pin 0 of port B. A capture takes the count at the edge that the program has chosen (§16.6).
#[test]
fn a_capture_from_outside() {
    for (control, before, flag) in [(0x41, 0, 1), (0x01, 0, 0), (0x41, 1, 0), (0x01, 1, 1)] {
        let mut bench = Bench::new(&format!("ldi r16, {control} $ sts 0x81, r16"));
        // All other pins do the opposite.
        let levels = |icp: u32| if icp == 1 { pb(0) } else { ALL & !pb(0) };
        bench.drive(ALL, levels(before)).ends().cycles(100);
        assert_eq!(bench.chip.rest.peek(0x36) & 0x20, 0);
        bench.drive(ALL, levels(1 - before)).cycles(20);
        assert_eq!(
            bench.chip.rest.peek(0x36) >> 5 & 1,
            flag,
            "{control:#x} {before}"
        );
        let captured = bench.chip.rest.peek(0x86);
        assert_eq!((90..125).contains(&captured), flag == 1, "{captured}");
    }
}

/// The SPI port as a slave (§19.3): the outside gives the select at pin 2 of port B, the clock at pin 5 and the bits at pin 3, and gets those of
/// the chip at pin 4.
#[test]
fn a_byte_from_a_master() {
    let mut bench = Bench::new(
        "
        sbi 4, 4 $ ldi r16, 0x40 $ out 0x2C, r16 $ ldi r16, 0x39 $ out 0x2E, r16
wait:   in r16, 0x2D $ sbrs r16, 7 $ rjmp wait
        in r20, 0x2E
",
    );
    let [select, data, clock] = [pb(2), pb(3), pb(5)];
    let ours = select | data | clock;
    bench.drive(ours, select).cycles(100);
    let mut heard = 0;
    for n in (0..8).rev() {
        let bit = if 0xA6 >> n & 1 != 0 { data } else { 0 };
        bench.drive(ours, bit).cycles(10);
        heard = heard << 1 | (bench.chip.levels().high >> 4 & 1);
        bench.drive(ours, bit | clock).cycles(10);
    }
    bench.drive(ours, 0).ends();
    assert_eq!((bench.r(20), heard), (0xA6, 0x39));
}

/// A master whose select is an input becomes a slave when somebody pulls that low (§19.4.2). As an output the pin is the program's.
#[test]
fn a_master_that_somebody_selects() {
    for (directions, is_master) in [(0x28, 0), (0x2C, 1), (0x24, 1), (0x20, 0)] {
        let mut bench = Bench::new(&format!(
            "ldi r16, {directions} $ out 0x04, r16 $ ldi r16, 0x50 $ out 0x2C, r16"
        ));
        bench.drive(pb(2), 0).ends().cycles(10);
        let [control, status] = [0x4C, 0x4D].map(|at| bench.chip.rest.peek(at));
        assert_eq!(
            (control >> 4 & 1, status >> 7),
            (is_master, 1 - is_master),
            "{directions:#x}"
        );
    }
}

/// The serial port with a clock beside its characters (§20.3.4), at pin 4 of port D: the chip gives it if that is an output, and takes it if not.
/// The data change with its rising edge and are read at the falling one (UCPOL0 is 0).
#[test]
fn characters_with_a_clock() {
    let start = "ldi r16, 3 $ sts 0xC4, r16 $ ldi r16, 0x46 $ sts 0xC2, r16 $ ldi r16, 0x18 $ sts 0xC1, r16";
    // A bit has 2 · (3 + 1) cycles.
    let mut bench = Bench::new(&format!(
        "sbi 10, 4 $ {start} $ ldi r16, 0x5A $ sts 0xC6, r16"
    ));
    bench.ends().cycles(200);
    let [clock, data] = [20, 17].map(|pin| bench.outside.edges(pin));
    assert!(clock.len() > 20 && clock.windows(2).all(|two| two[1].0 - two[0].0 == 4));
    let level = |time: u64| {
        data.iter()
            .rev()
            .find(|(at, _)| *at <= time)
            .is_some_and(|(_, is_high)| *is_high)
    };
    let begin = data.iter().find(|(_, is_high)| !is_high).unwrap().0;
    let bits: Vec<bool> = clock
        .iter()
        .filter(|(at, is_high)| !is_high && *at > begin)
        .take(10)
        .map(|(at, _)| level(*at))
        .collect();
    // A low bit, 0x5A from its lowest bit on, and a high one.
    assert_eq!(bits, [0, 0, 1, 0, 1, 1, 0, 1, 0, 1].map(|bit| bit == 1));
    assert!(
        clock
            .iter()
            .filter(|(_, is_high)| *is_high)
            .any(|(at, _)| *at == begin),
        "the data change with a rising edge"
    );

    let mut bench = Bench::new(&format!(
        "{start}\nwait: lds r16, 0xC0 $ sbrs r16, 7 $ rjmp wait\n lds r20, 0xC6"
    ));
    let [clock, data] = [pd(4), pd(0)];
    bench.drive(clock | data, data).cycles(100);
    for bit in [1, 1, 0, 1, 0, 0, 1, 1, 0, 1, 0, 1] {
        let [data, wrong] = if bit == 1 { [data, 0] } else { [0, data] };
        // The other pins of the port do the opposite of the clock. The data are right around its falling edge, and wrong around the other.
        let all = pd(0) | clock | pd(5) | pd(3);
        for levels in [
            wrong | clock,
            data | clock,
            data | pd(5) | pd(3),
            wrong | pd(5) | pd(3),
        ] {
            bench.drive(all, levels).cycles(5);
        }
    }
    assert_eq!(bench.chip.levels().driven & clock, 0);
    bench.ends();
    // The bits from the third one on: a low one, 1 0 0 1 1 0 1 0, and a high one.
    assert_eq!(bench.r(20), 0b0101_1001);
}
