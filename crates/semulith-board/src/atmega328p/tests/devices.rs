//! The devices at work in the chip: what a program does with them, seen at the pins and in the memories.
use super::*;

/// Three characters at 9600 baud, as the pin TXD gives them. A bit has 16 times 104 cycles, and the line stays high in between.
#[test]
fn characters_at_a_pin() {
    let mut bench = Bench::new(
        "
        ldi r16, 0 $ sts 0xC5, r16 $ ldi r16, 103 $ sts 0xC4, r16
        ldi r16, 0x18 $ sts 0xC1, r16
        ldi r17, 'H' $ rcall send $ ldi r17, 'i' $ rcall send $ ldi r17, 0x80 $ rcall send
        ldi xl, 0 $ ldi xh, 1 $ ldi r18, 3
more:   lds r16, 0xC0 $ sbrs r16, 7 $ rjmp more $ lds r16, 0xC6 $ st x+, r16 $ dec r18 $ brne more
        rjmp end
send:   lds r16, 0xC0 $ sbrs r16, 5 $ rjmp send $ sts 0xC6, r17 $ ret
",
    );
    bench.outside.wires.push((17, 16));
    // The third character would be lost if the program looked at the first one too late: it has two places to wait in.
    bench.ends();
    assert_eq!(bench.outside.heard(17, 1664), vec![b'H', b'i', 0x80]);
    assert_eq!(bench.bytes(3), vec![b'H', b'i', 0x80]);
}

/// The SPI port as a master, with its output wired to its input: eight pulses, each two cycles high and two low (Table 19-5).
#[test]
fn a_byte_goes_round() {
    let mut bench = Bench::new(
        "
        ldi r16, 0x2C $ out 0x04, r16 $ ldi r16, 0x50 $ out 0x2C, r16
        ldi r16, 0xA7 $ out 0x2E, r16
wait:   in r16, 0x2D $ sbrs r16, 7 $ rjmp wait
        in r17, 0x2E
",
    );
    bench.outside.wires.push((3, 4));
    bench.ends();
    assert_eq!(bench.r(17), 0xA7);
    let edges = bench.outside.edges(5);
    assert_eq!(edges.len(), 16);
    assert!(edges.windows(2).all(|two| two[1].0 - two[0].0 == 2));
}

/// Fast PWM with eight bits at OC1A: 64 cycles out of 256 (§16.9.3). The pin follows only because the program has made it an output.
#[test]
fn a_part_of_each_period() {
    for (is_output, wanted) in [("sbi 4, 1", 64), ("", 0)] {
        let mut bench = Bench::new(&format!(
            "{is_output}\nldi r16, 0 $ sts 0x89, r16 $ ldi r16, 63 $ sts 0x88, r16 $ ldi r16, 0x81 $ sts 0x80, r16 $ ldi r16, 0x09 $ sts 0x81, r16"
        ));
        bench.cycles(2000);
        let edges = bench.outside.edges(1);
        let long: Vec<_> = edges
            .windows(2)
            .filter(|two| two[0].1)
            .map(|two| two[1].0 - two[0].0)
            .collect();
        assert!(
            long.iter().skip(1).all(|cycles| *cycles == wanted),
            "{long:?}"
        );
        assert_eq!(long.len() > 5, wanted > 0);
    }
}

/// The converter against the supply: a voltage that the outside gives, a pin that the program drives, the sensor and ground.
#[test]
fn voltages_become_numbers() {
    let mut bench = Bench::new(
        "
        sbi 7, 1 $ sbi 8, 1
        ldi xl, 0 $ ldi xh, 1 $ ldi r16, 0x87 $ sts 0x7A, r16
        ldi r17, 0x40 $ rcall one $ ldi r17, 0x41 $ rcall one $ ldi r17, 0x43 $ rcall one $ ldi r17, 0x07 $ rcall one
        ldi r17, 0xC8 $ rcall one $ ldi r17, 0xCE $ rcall one $ ldi r17, 0x4F $ rcall one
        rjmp end
one:    sts 0x7C, r17 $ rcall both $ ldi r16, 0xC7 $ sts 0x7A, r16
wait:   lds r16, 0x7A $ sbrc r16, 6 $ rjmp wait
        lds r16, 0x78 $ st x+, r16 $ lds r16, 0x79 $ st x+, r16
both:   ret
",
    );
    bench.outside.volts[0] = Some(1_250_000);
    bench.outside.volts[7] = Some(1_000_000);
    bench.outside.volts[10] = Some(2_000_000);
    bench.ends();
    let numbers: Vec<_> = bench
        .bytes(14)
        .chunks_exact(2)
        .map(|two| u16::from_le_bytes([two[0], two[1]]))
        .collect();
    // 1.25 of 5 V, a high pin, a low one, 1 of 2 V at AREF, and of the reference of 1.1 V: 0.314 V and itself. Ground is 0.
    assert_eq!(numbers, [256, 1023, 0, 512, 292, 1023, 0]);
}

/// A byte goes into the EEPROM in 26,368 cycles of the calibrated oscillator (Table 8-1), and the program can read it.
#[test]
fn a_byte_that_stays() {
    let mut bench = Bench::new(
        "
        sbi 4, 0
        ldi r16, 0x01 $ sts 0x42, r16 $ ldi r16, 0x23 $ sts 0x41, r16 $ ldi r16, 0x5A $ sts 0x40, r16
        sbi 5, 0 $ sbi 0x1F, 2 $ sbi 0x1F, 1
wait:   sbic 0x1F, 1 $ rjmp wait
        cbi 5, 0 $ sbi 0x1F, 0 $ lds r17, 0x40
",
    );
    bench.ends();
    assert_eq!(bench.r(17), 0x5A);
    assert_eq!(bench.chip.eeprom()[0x123], 0x5A);
    assert_eq!(
        bench
            .chip
            .eeprom()
            .iter()
            .filter(|byte| **byte != 0xFF)
            .count(),
        1
    );
    let edges = bench.outside.edges(0);
    let took = edges[1].0 - edges[0].0;
    // The other oscillator is half as fast, and the program looks every four cycles.
    assert!((2 * 26_368..2 * 26_368 + 20).contains(&took), "{took}");
}

/// A boot loader begins at its fuse's place, writes a page of the erased memory, and goes to what it has written: a light at a pin.
#[test]
fn a_boot_loader() {
    let light = assembled(0, "sbi 4, 5 $ sbi 5, 5\nhere: rjmp here");
    let bytes: Vec<String> = light.iter().map(u8::to_string).collect();
    let loader = format!(
        "
        ldi zl, 0 $ ldi zh, 0 $ ldi r16, 0x03 $ rcall write            ; erase the page
        ldi xl, 0 $ ldi xh, 1 $ ldi r17, {count}                      ; the words go into the buffer
        ldi yl, lo8(light) $ ldi yh, hi8(light)
next:   movw r30, r28 $ lpm r0, z+ $ lpm r1, z+ $ movw r28, r30
        movw r30, r24 $ ldi r16, 0x01 $ rcall write $ adiw r24, 2
        dec r17 $ brne next
        ldi zl, 0 $ ldi zh, 0 $ ldi r16, 0x05 $ rcall write            ; the page
        ldi r16, 0x11 $ rcall write                                    ; the memory can be read again
        jmp 0
write:  sts 0x57, r16 $ spm
wait:   lds r16, 0x57 $ sbrc r16, 0 $ rjmp wait $ ret
light:  .byte {bytes}
",
        count = light.len() / 2,
        bytes = bytes.join(", ")
    );
    let mut bench = Bench::with(&with_loader(&[], &loader));
    bench.ends();
    let pc = bench.chip.processor().pc();
    assert_eq!(pc, 2);
    let words: Vec<u16> = light
        .chunks_exact(2)
        .map(|two| u16::from_le_bytes([two[0], two[1]]))
        .collect();
    assert_eq!(bench.chip.program()[..3], words);
    assert!(bench.chip.program()[3..0x3F00]
        .iter()
        .all(|word| *word == 0xFFFF));
    assert_eq!(bench.chip.levels().driven, 1 << 5);
    assert_eq!(bench.chip.levels().high >> 5 & 1, 1);
}

/// Two chips on two wires. One sends two bytes to the address 0x42, the other one answers to it and stores them. Both write down the status of
/// each step (Tables 22-2 and 22-4). Their own resistors pull the wires up.
#[test]
fn two_chips_on_two_wires() {
    let step = "
step:   sts 0xBC, r16
wait:   lds r16, 0xBC $ sbrs r16, 7 $ rjmp wait
        lds r16, 0xB9 $ st x+, r16 $ ret
";
    let leads = format!(
        "
        sbi 8, 4 $ sbi 8, 5 $ ldi xl, 0 $ ldi xh, 1 $ ldi r16, 72 $ sts 0xB8, r16
        ldi r16, 0xA4 $ rcall step
        ldi r16, 0x84 $ sts 0xBB, r16 $ ldi r16, 0x84 $ rcall step
        ldi r16, 0xC3 $ sts 0xBB, r16 $ ldi r16, 0x84 $ rcall step
        ldi r16, 0x5A $ sts 0xBB, r16 $ ldi r16, 0x84 $ rcall step
        ldi r16, 0x94 $ sts 0xBC, r16 $ rjmp end
        {step}"
    );
    let follows = format!(
        "
        sbi 8, 4 $ sbi 8, 5 $ ldi xl, 0 $ ldi xh, 1 $ ldi r16, 0x84 $ sts 0xBA, r16
        ldi r16, 0xC4 $ rcall step
        ldi r16, 0xC4 $ rcall step $ lds r16, 0xBB $ st x+, r16
        ldi r16, 0xC4 $ rcall step $ lds r16, 0xBB $ st x+, r16
        ldi r16, 0xC4 $ rcall step $ rjmp end
        {step}"
    );
    let mut chips = [Bench::new(&leads), Bench::new(&follows)];
    for _ in 0..200_000 {
        let next = usize::from(chips[1].outside.time < chips[0].outside.time);
        let other = chips[1 - next].outside.ours;
        let low = other.driven & !other.high & (3 << 12);
        chips[next].outside.plan = vec![(
            0,
            Levels {
                driven: low,
                high: 0,
            },
        )];
        let Bench { chip, outside } = &mut chips[next];
        chip.step(outside);
    }
    assert_eq!(chips[0].bytes(4), [0x08, 0x18, 0x28, 0x28]);
    assert_eq!(chips[1].bytes(6), [0x60, 0x80, 0xC3, 0x80, 0x5A, 0xA0]);
    // 16 MHz by 16 + 2 times 72 are 100 kHz (§22.5.2): between two rising edges within a byte there are 160 cycles.
    let rises: Vec<_> = chips[0]
        .outside
        .edges(13)
        .into_iter()
        .filter(|(_, is_high)| *is_high)
        .map(|(time, _)| time)
        .collect();
    let gaps: Vec<_> = rises.windows(2).map(|two| two[1] - two[0]).collect();
    assert!(
        gaps.iter().filter(|gap| **gap == 160).count() >= 24,
        "{gaps:?}"
    );
}
