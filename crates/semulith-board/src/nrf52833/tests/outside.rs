//! What stands behind the pins.
use super::*;

const fn wire(pins: u64, high: u64) -> Levels {
    Levels {
        driven: pins,
        pulled: 0,
        high,
    }
}

/// A line of text leaves the chip at 115,200 bits a second, from a buffer in the memory.
#[test]
fn a_program_says_hello() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x20000100; ldr r1, =0x21696848; str r1, [r0]                      @ Hhi!
         ldr r2, =0x50000000; movs r1, #0x40; str.w r1, [r2, #0x508]; str.w r1, [r2, #0x518]
         ldr r2, =0x40002000; ldr r1, =0x01d7e000; str.w r1, [r2, #0x524]
         movs r1, #6; str.w r1, [r2, #0x50c]; movs r1, #8; str.w r1, [r2, #0x500]
         str.w r0, [r2, #0x544]; movs r1, #4; str.w r1, [r2, #0x548]
         movs r1, #1; str r1, [r2, #8]
         wait: ldr.w r3, [r2, #0x120]; cmp r3, #0; beq wait
         done: b done",
    );
    bench.run_until("done");
    assert_eq!(bench.outside.heard(6, 139), "Hhi!");
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// One of the serial ports hears the other one over a wire.
#[test]
fn two_serial_ports_talk_over_a_wire() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x20000100; ldr r1, =0x64636261; str r1, [r0]
         ldr r2, =0x50000000; movs r1, #0; str.w r1, [r2, #0x71c]                    @ pin 7 is an input with a buffer
         ldr r2, =0x40028000; movs r1, #7; str.w r1, [r2, #0x514]; movs r1, #8; str.w r1, [r2, #0x500]
         ldr r1, =0x20000200; str.w r1, [r2, #0x534]; movs r1, #4; str.w r1, [r2, #0x538]; movs r1, #1; str r1, [r2]
         ldr r2, =0x40002000; movs r1, #6; str.w r1, [r2, #0x50c]; movs r1, #8; str.w r1, [r2, #0x500]
         str.w r0, [r2, #0x544]; movs r1, #4; str.w r1, [r2, #0x548]; movs r1, #1; str r1, [r2, #8]
         ldr r2, =0x40028000
         wait: ldr.w r3, [r2, #0x110]; cmp r3, #0; beq wait
         done: b done",
    );
    bench.outside.wires = vec![(6, 7)];
    bench.outside.plan = vec![(0, wire(1 << 7, 1 << 7))];
    bench.run_until("done");
    assert_eq!(bench.word(0x2000_0200), 0x6463_6261);
}

/// A program asks a device on two wires for four of its registers: the number of the first one goes out, and they come back.
#[test]
fn a_program_reads_a_device_on_two_wires() {
    for (base, at) in [("0x40003000", 3), ("0x40004000", 4)] {
        let mut bench = Bench::new(&format!(
            "main:
             ldr r0, =0x20000100; movs r1, #0x0f; strb r1, [r0]
             ldr r2, =0x50000000; movw r1, #0x60c; str.w r1, [r2, #0x720]; str.w r1, [r2, #0x740]  @ never 1, with a resistor
             ldr r2, ={base}; movs r1, #8; str.w r1, [r2, #0x508]; movs r1, #16; str.w r1, [r2, #0x50c]
             movs r1, #6; str.w r1, [r2, #0x500]; ldr r1, =0x06400000; str.w r1, [r2, #0x524]
             movs r1, #0x19; str.w r1, [r2, #0x588]; str.w r0, [r2, #0x544]; movs r1, #1; str.w r1, [r2, #0x548]
             ldr r1, =0x20000200; str.w r1, [r2, #0x534]; movs r1, #4; str.w r1, [r2, #0x538]
             movw r1, #0x1080; str.w r1, [r2, #0x200]                                              @ read then, and stop then
             movs r1, #2; str.w r1, [r2, #0x304]; ldr r3, =0xe000e100; movs r1, #{}; str r1, [r3]
             movs r1, #1; str r1, [r2, #8]
             sleep: wfi; b sleep
             irq: b irq",
            1 << at
        ));
        let mut other = Other::new(0x19);
        other.gives.extend([0x33, 0x44, 0x55, 0x66]);
        other.holds = 100;
        bench.outside.other = Some((other, [8, 16]));
        assert!(!bench.chip.rests());
        bench.run_until("irq");
        assert_eq!(bench.word(0x2000_0200), 0x6655_4433);
        let (other, _) = bench.outside.other.as_mut().unwrap();
        other.sees(true, true);
        assert_eq!(other.said(), "S32+0f+S33+33+44+55+66-P");
        assert_eq!(bench.chip.notes(), Notes::default());
    }
}

/// The levels of the pins: driven, pulled from outside, pulled from inside, and nothing.
#[test]
fn a_pin_has_the_level_of_the_strongest() {
    let mut bench = Bench::new("main: b main");
    // Pins 3 and 4 drive low and high; 5 pulls up, 6 down; P1.02 (34) pulls up; 7 only looks.
    for (offset, data) in [
        (0x508, 1 << 4),
        (0x70C, 1),
        (0x710, 1),
        (0x714, 0b1100),
        (0x718, 0b0100),
        (0x71C, 0),
        (0xA08, 0b1100),
    ] {
        bench.store(0x5000_0000 + offset, data).expect("the pins");
    }
    bench.run_to(4);
    let ours = bench.chip.levels();
    assert_eq!(ours.driven, 0b1_1000);
    assert_eq!(ours.pulled, 1 << 5 | 1 << 6 | 1 << 34);
    assert_eq!(ours.high, 1 << 4 | 1 << 5 | 1 << 34);
    // Its own output is an input too, if the buffer is connected.
    assert_eq!(bench.load(0x5000_0510), Ok(1 << 4 | 1 << 5));
    assert_eq!(bench.load(0x5000_0810), Ok(1 << 2));
    // The outside drives 5 and 34 low and 7 high, and pulls 6 up.
    bench.outside.plan = vec![(
        0,
        Levels {
            driven: 1 << 5 | 1 << 34 | 1 << 7,
            pulled: 1 << 6,
            high: 1 << 6 | 1 << 7,
        },
    )];
    bench.run_to(bench.chip.ticks() + 2);
    assert_eq!(bench.load(0x5000_0510), Ok(1 << 4 | 1 << 6 | 1 << 7));
    assert_eq!(bench.load(0x5000_0810), Ok(0));
    assert_eq!(bench.chip.notes().fights, 0);
    // It drives 4 low, against the chip.
    bench.outside.plan = vec![(0, wire(1 << 4, 0))];
    bench.run_to(bench.chip.ticks() + 3);
    assert!(
        (2..5).contains(&bench.chip.notes().fights),
        "{:?}",
        bench.chip.notes()
    );
}

/// Pins 9 and 10 are the antenna of the NFC tag until the user's settings say otherwise (§4.5.1.6).
#[test]
fn two_pins_belong_to_the_antenna() {
    let run = |settings: &[(usize, u32)]| {
        let mut bench = Bench::with("main: b main", settings);
        for pin in [8, 9, 10, 11] {
            bench
                .store(0x5000_0700 + 4 * pin, 0b1101)
                .expect("the pins");
        }
        bench.run_to(4);
        bench.chip.levels().driven
    };
    assert_eq!(run(&[]), 1 << 8 | 1 << 11);
    assert_eq!(run(&[(0x20C, 0xFFFF_FFFE)]), 0xF << 8);
}

/// An edge at a pin interrupts, and a pin that sees its level does so as well (§6.10).
#[test]
fn a_button_interrupts() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x50000000; ldr r1, =0x3000c; str.w r1, [r0, #0x738]               @ pin 14 pulls up and waits for a 0
         ldr r0, =0x40006000; ldr r1, =0x80000000; movs r2, #0; str.w r2, [r0, #0x17c]; str.w r1, [r0, #0x304]
         ldr r0, =0xe000e100; movs r1, #0x40; str r1, [r0]
         done: wfi; b done
         irq: ldr r0, =0x4000617c; movs r1, #0; str r1, [r0]; ldr r1, [r0]; adds r7, #1; bx lr",
    );
    bench.outside.plan = vec![
        (2000, wire(1 << 14, 0)),
        (5000, wire(0, 0)),
        (7000, wire(1 << 14, 0)),
    ];
    bench.run_to(1900);
    assert_eq!(bench.r(7), 0);
    bench.run_to(2100);
    assert_eq!(bench.r(7), 1);
    bench.run_to(6900);
    assert_eq!(bench.r(7), 1);
    bench.run_to(7100);
    assert_eq!(bench.r(7), 2);
}
