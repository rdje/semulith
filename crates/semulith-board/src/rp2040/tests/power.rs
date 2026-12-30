//! From the first volt to the first instruction, and every way back to it.
use super::*;

#[test]
fn from_power_to_the_first_instruction() {
    let mut bench = Bench::new("main: nop; done: b done");
    assert_eq!((bench.chip.is_out(0), bench.chip.is_out(1)), (false, false));
    while !bench.chip.is_out(0) {
        assert_eq!(bench.step(), None);
        assert_eq!(bench.chip.is_out(0), bench.chip.is_out(1));
    }
    // The supply has to be good for a while (§2.12.2.1), and the sequence behind it takes some cycles of the ring.
    let begin = bench.outside.time;
    let cycles = (begin - 3_000_000) * SLOW / 1_000_000_000_000;
    assert!((8..=10).contains(&cycles), "{cycles}");
    assert_eq!(bench.chip.frequency(Clock::Sys), Some(SLOW));
    let start = bench.rom.value("start").expect("a label");
    for which in [0, 1] {
        assert_eq!(bench.chip.processor(which).pc(), start);
        assert_eq!(bench.chip.processor(which).r(13), 0x2004_2000);
    }
    // Both run at the same time, and processor 0 is the first in each cycle.
    let order: Vec<_> = (0..4).map(|_| bench.step().expect("a step").0).collect();
    assert_eq!(order, [0, 1, 0, 1]);
    bench.until(0, "done");
}

/// Power is not enough: the pin has to be high too. Whenever it is low the chip begins again, and tells why.
#[test]
fn the_pin_run() {
    const REASON: u32 = 0x4006_4008;
    let mut bench =
        Bench::new("main: ldr r7, =0x20000000; ldr r6, [r7]; str r7, [r7]; done: b done");
    bench.chip.set_run(false);
    bench.lasts(MS / 10);
    assert!(!bench.chip.is_out(0));
    bench.chip.set_run(true);
    bench.until(0, "done");
    // The memory had what a memory has that nobody has written.
    assert_eq!(bench.r(6), !0x2000_0000);
    // Of two causes at the same time the supply is told.
    assert_eq!(bench.read(REASON), 1 << 8);
    bench.write(0x4005_8010, 5);
    bench.write(0x4000_F000, 1 << 13);
    bench.chip.set_run(false);
    bench.lasts(1_000_000);
    assert!(!bench.chip.is_out(0) && !bench.chip.is_out(1));
    bench.chip.set_run(true);
    bench.until(0, "done");
    // The memories keep what they hold (§2.13 resets their interfaces), and everything else begins anew.
    assert_eq!(bench.r(6), 0x2000_0000);
    assert_eq!(bench.read(REASON), 1 << 16);
    assert_eq!(bench.read(0x4005_8010), 0);
    assert_eq!(bench.read(0x4000_C000), 0x1FF_FFFF);
}

/// A program can take the supply away. The regulator is all there is, so the chip begins again.
#[test]
fn a_program_that_switches_the_regulator_off() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x40064000; ldr r1, [r0, #8]; ldr r7, =0x20000000; ldr r6, [r7]
        cmp r6, #1; beq done; movs r2, #1; str r2, [r7]
        ldr r3, =100000
        wait: subs r3, #1; bne wait
        movs r2, #0; str r2, [r0]; loop: b loop; done: b done",
    );
    bench.until(0, "done");
    assert_eq!(bench.r(1), 1 << 8, "the supply is the reason");
}

/// The watchdog takes with it what a program has chosen: here the first processor, and the reset of the timer.
#[test]
fn the_watchdog_begins_a_part_anew() {
    let mut bench = Bench::new(&format!(
        "main: ldr r0, =0x40058000; ldr r7, [r0, #8]; cmp r7, #0; bne done
        {LET_GO} {FROM_CRYSTAL}
        ldr r0, =0x40010000; ldr r1, =0x8000; str r1, [r0, #8]      @ PSM: PROC0
        ldr r0, =0x4000c000; ldr r1, =0x200000; str r1, [r0, #4]    @ RESETS: TIMER
        ldr r0, =0x40058000; ldr r1, =0x1234; str r1, [r0, #0xc]
        ldr r1, =200; str r1, [r0, #4]                              @ 100 microseconds
        ldr r1, =0x40000000; str r1, [r0]
        armed: b armed
        done: b done
        other: ldr r0, =0x20000000; movs r1, #0; more: adds r1, #1; str r1, [r0]; b more"
    ));
    bench.until(0, "armed");
    let armed = bench.outside.time;
    let counted = bench.word(0x2000_0000);
    bench.until(0, "done");
    // The watchdog counts two for each microsecond (erratum RP2040-E1).
    let late = bench.outside.time - armed;
    assert!((99_000_000..103_000_000).contains(&late), "{late}");
    assert_eq!(bench.r(7), 1);
    assert_eq!(bench.read(0x4005_800C), 0x1234);
    // Processor 1 has gone on all the time, the clocks are as they were, and only the timer is held again.
    let more = bench.word(0x2000_0000) - counted;
    assert!((190..320).contains(&more), "{more}");
    assert_eq!(bench.chip.frequency(Clock::Sys), Some(CRYSTAL));
    assert_eq!(bench.read(0x4000_C000), 1 << 21);
}

/// A program can hold the other processor in reset, and one that asks for its own reset gets only that.
#[test]
fn one_processor_begins_anew() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x40010000; ldr r1, =0x10000; str r1, [r0, #4]  @ PSM: PROC1
        held: b held
        again: movs r1, #0; str r1, [r0, #4]
        done: b done
        other: ldr r4, =0x20000000; ldr r5, [r4]; adds r5, #1; str r5, [r4]
        cmp r5, #2; beq sleeps; ldr r6, =0x05fa0004; ldr r7, =0xe000ed0c
        cmp r5, #3; bne sleeps; str r6, [r7]
        sleeps: b sleeps",
    );
    bench
        .chip
        .load_image(0x2000_0000, &[0; 4])
        .expect("a memory");
    bench.until(0, "held").lasts(1_000_000);
    assert!(bench.chip.is_out(0) && !bench.chip.is_out(1));
    let stopped = bench.word(0x2000_0000);
    bench.lasts(10_000_000);
    assert_eq!(bench.word(0x2000_0000), stopped);
    bench.write(0x4001_0004, 0);
    bench.until(1, "sleeps");
    assert_eq!(bench.word(0x2000_0000), stopped + 1);
    // Three starts, and with the third a fourth that the program has asked for.
    bench.write(0x4001_0004, 0x1_0000);
    bench.lasts(1_000_000);
    bench
        .chip
        .load_image(0x2000_0000, &[2, 0, 0, 0])
        .expect("a memory");
    bench.write(0x4001_0004, 0);
    bench.lasts(20_000_000);
    assert_eq!(bench.word(0x2000_0000), 4);
    let first = bench.rom.value("held").expect("a label");
    assert_eq!(bench.chip.processor(0).pc(), first);
}

/// A device that goes back into reset has its first values again, and until it is let go it answers nothing.
#[test]
fn each_device_goes_back_into_reset() {
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    // The register, a value that it takes, the bit of the device, and the value after a reset.
    for (addr, value, bit, first) in [
        (0x4000_4000, 7, 18, 0),      // SYSCFG
        (0x4001_4004, 5, 5, 0x1F),    // IO_BANK0
        (0x4001_8004, 5, 6, 0x1F),    // IO_QSPI
        (0x4001_C004, 0x41, 8, 0x56), // PADS_BANK0
        (0x4002_0004, 0x41, 9, 0x56), // PADS_QSPI
        (0x4002_8008, 0x7D, 12, 0),   // PLL_SYS
        (0x4002_C008, 0x7D, 13, 0),   // PLL_USB
        (0x4003_0000, 0x1111, 1, 0),  // BUSCTRL
        (0x4003_4024, 0x1234, 22, 0), // UART0
        (0x4003_8024, 0x1234, 23, 0), // UART1
        (0x4005_4038, 3, 21, 0),      // TIMER
    ] {
        let held = bench.chip.notes().held;
        assert_eq!(bench.read(addr), 0, "{addr:#x}: held");
        bench.write(addr, value);
        assert_eq!(bench.chip.notes().held, held + 2, "{addr:#x}");
        bench.write(0x4000_F000, 1 << bit);
        assert_eq!(bench.read(addr), first, "{addr:#x}: after a reset");
        bench.write(addr, value);
        assert_eq!(bench.read(addr), value, "{addr:#x}: written");
        bench.write(0x4000_E000, 1 << bit);
        assert_eq!(bench.read(addr), 0, "{addr:#x}: held again");
        bench.write(0x4000_F000, 1 << bit);
        assert_eq!(bench.read(addr), first, "{addr:#x}: after another reset");
        assert_eq!(bench.chip.notes().held, held + 3, "{addr:#x}");
        bench.write(0x4000_E000, 1 << bit);
    }
    for (addr, bit, value) in [(0x4000_0000, 19, 0x2000_2927), (0x4006_C000, 20, 1)] {
        assert_eq!(bench.read(addr), 0, "{addr:#x}: held");
        bench.write(0x4000_F000, 1 << bit);
        assert_eq!(bench.read(addr), value, "{addr:#x}");
    }
}

/// What the power-on state machine holds alone, and does not answer meanwhile.
#[test]
fn the_parts_of_the_state_machine() {
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    for (addr, value, bit, first) in [
        (0x1400_0000, 1, 12, 3),    // XIP: the cache
        (0x1800_0014, 6, 12, 0),    // XIP: the interface
        (0xD000_0010, 0x55, 14, 0), // SIO
    ] {
        assert_eq!(bench.read(addr), first, "{addr:#x}");
        bench.write(addr, value);
        assert_eq!(bench.read(addr), value, "{addr:#x}: written");
        let held = bench.chip.notes().held;
        // The processors are behind it in the sequence, so they are forced on.
        bench.write(0x4001_0000, 0x1_8000);
        bench.write(0x4001_0004, 1 << bit);
        assert_eq!(bench.read(addr), 0, "{addr:#x}: held");
        bench.write(addr, value);
        assert_eq!(bench.chip.notes().held, held + 2, "{addr:#x}");
        bench.write(0x4001_0004, 0);
        bench.lasts(3_000_000);
        assert_eq!(bench.read(addr), first, "{addr:#x}: after a reset");
    }
}

/// The debug port for a rescue begins the chip anew and leaves a flag, which a program clears.
#[test]
fn a_rescue_leaves_a_flag() {
    const REASON: u32 = 0x4006_4008;
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    bench.chip.set_rescue(true);
    bench.lasts(1_000_000);
    assert!(!bench.chip.is_out(0));
    bench.chip.set_rescue(false);
    bench.until(0, "main");
    assert_eq!(bench.read(REASON) & (1 << 24 | 1 << 20), 1 << 24 | 1 << 20);
    bench.write(REASON, 1 << 24);
    assert_eq!(bench.read(REASON) & 1 << 24, 0);
}

/// The other parts of the state machine. Here they are looked at when they are back.
#[test]
fn the_parts_that_answer_all_the_time() {
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    for (addr, value, read, bit) in [
        (0x4006_0004, 0x9696_0007, 7, 0), // ROSC: FREQA
        (0x4002_400C, 5, 5, 1),           // XOSC: STARTUP
        (0x4000_8048, 0x20, 0x20, 2),     // CLOCKS: CLK_PERI_CTRL
        (0x4000_C004, 5, 5, 3),           // RESETS: WDSEL
        (0x4006_4000, 0xC1, 0x10C1, 13),  // VREG_AND_CHIP_RESET: VREG
    ] {
        let first = bench.read(addr);
        assert_ne!(first, read);
        bench.write(addr, value);
        bench.lasts(1_000_000);
        assert_eq!(bench.read(addr) & 0xFFFF, read, "{addr:#x}: written");
        bench.write(0x4001_0000, 0x1_FFFF & !(1 << bit));
        bench.write(0x4001_0004, 1 << bit);
        bench.write(0x4001_0004, 0);
        bench.lasts(5_000_000);
        assert_eq!(
            bench.read(addr) & 0xFFFF,
            first & 0xFFFF,
            "{addr:#x}: after a reset"
        );
    }
}

/// The window to the flash memory while its block is held, and a transfer that a reset breaks off.
#[test]
fn a_reset_of_the_interface() {
    let mut bench = Bench::new(&format!("main: {LET_GO} done: b done"));
    bench.until(0, "done");
    for (addr, value) in [
        (0x4001_800C, 0),
        (0x4001_8004, 0),
        (0x1800_0014, 200),
        (0x1800_0000, 31 << 16),
        (0x1800_0010, 1),
        (0x1800_0008, 1),
        (0x1800_0060, 0x0300_0000),
    ] {
        bench.write(addr, value);
    }
    bench.lasts(MS / 10);
    assert_eq!(bench.chip.rest.wiring.is_deselected, Some(false));
    bench.write(0x4001_0000, 0x1_8000);
    bench.write(0x4001_0004, 1 << 12);
    bench.lasts(1_000_000);
    assert_eq!(bench.chip.rest.wiring.is_deselected, Some(true));
    let held = bench.chip.notes().held;
    assert_eq!(bench.read(0x1000_0000), 0);
    assert_eq!(bench.chip.notes().held, held + 1);
}

/// What a held device does at the pins and for the clocks ends at once, and not when it is let go.
#[test]
fn a_held_device_has_no_effect() {
    let mut bench = Bench::new(&format!("main: {LET_GO} {FROM_CRYSTAL} done: b done"));
    bench.until(0, "done");
    for (addr, value) in [
        (0x4001_4014, 5),
        (0xD000_0024, 4),
        (0x4002_C000, 1),
        (0x4002_C008, 100),
        (0x4002_F004, 0x21),
    ] {
        bench.write(addr, value);
    }
    bench.lasts(MS);
    for (addr, value) in [
        (0x4002_C00C, 0x5_5000),
        (0x4002_F004, 8),
        (0x4000_8054, 0x800),
    ] {
        bench.write(addr, value);
    }
    bench.lasts(1_000_000);
    assert_eq!(bench.chip.levels().driven, 4);
    assert_eq!(bench.chip.frequency(Clock::Usb), Some(48_000_000));
    // IO_BANK0, and PLL_USB.
    bench.write(0x4000_E000, 1 << 5);
    bench.lasts(1_000_000);
    assert_eq!(bench.chip.levels().driven, 0);
    bench.write(0x4000_E000, 1 << 13);
    bench.lasts(1_000_000);
    assert_eq!(bench.chip.frequency(Clock::Usb), None);
}

/// What the processors say that they are, and how fast they multiply.
#[test]
fn the_processors_of_the_chip() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000ed00; ldr r1, [r0]; adds r0, #0x90; ldr r2, [r0]
        from: muls r0, r1, r0; muls r0, r1, r0; to: b to",
    );
    bench.until(0, "from");
    let cycles = bench.chip.processor(0).cycles();
    bench.until(0, "to");
    assert_eq!(bench.chip.processor(0).cycles() - cycles, 2);
    // Eight regions for the protection of memory (§2.4.6).
    assert_eq!([bench.r(1), bench.r(2)], [0x410C_C601, 0x800]);
}
