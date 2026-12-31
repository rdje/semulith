//! Events, tasks and interrupts, and the clocks that drive them.
use super::*;

/// A timer toggles a pin through the interconnect while the processor sleeps, exactly in time.
#[test]
fn a_timer_moves_a_pin_without_the_processor() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x40006510; ldr r1, =0x00030d03; str r1, [r0]      @ channel 0: a task, pin 13, toggles, begins at 0
         ldr r0, =0x4001f510; ldr r1, =0x40008140; str r1, [r0]      @ from COMPARE[0] of timer 0
         ldr r1, =0x40006000; str r1, [r0, #4]                      @ to OUT[0]
         ldr r0, =0x4001f504; movs r1, #1; str r1, [r0]
         ldr r0, =0x40008000; movs r1, #0; str.w r1, [r0, #0x510]   @ 16 MHz
         movs r1, #100; str.w r1, [r0, #0x540]
         movs r1, #1; str.w r1, [r0, #0x200]                        @ begins again at COMPARE[0]
         str r1, [r0]
         done: wfi; b done",
    );
    bench.run_to(2000);
    let edges = bench.outside.edges(13);
    assert!(edges.len() > 15, "{edges:?}");
    for (n, pair) in edges[1..].windows(2).enumerate() {
        assert_eq!(pair[1].0 - pair[0].0, 100, "{n}: {edges:?}");
        assert_ne!(pair[1].1, pair[0].1);
    }
}

/// An interrupt of a timer wakes the processor, whose own timer stood while it slept (§4.1).
#[test]
fn an_interrupt_ends_the_sleep() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0xe000e010; ldr r1, =0xffffff; str r1, [r0, #4]; str r1, [r0, #8]; movs r1, #5; str r1, [r0]
         ldr r0, =0xe000e100; movs r1, #0x100; str r1, [r0]
         ldr r0, =0x40008000; movs r1, #0; str.w r1, [r0, #0x510]; movw r1, #5000; str.w r1, [r0, #0x540]
         movs r1, #0x10000; str.w r1, [r0, #0x304]; movs r1, #1; str r1, [r0]
         asleep: wfi; done: b done
         irq: ldr r0, =0x40008140; movs r1, #0; str r1, [r0]; ldr r1, [r0]; adds r7, #1; bx lr",
    );
    let from = bench.run_until("asleep");
    let before = *bench.chip.processor().timer();
    let to = bench.run_until("irq");
    assert!((4990..5015).contains(&(to - from)), "{}", to - from);
    let passed = before.until_zero().expect("it counts")
        - bench
            .chip
            .processor()
            .timer()
            .until_zero()
            .expect("it counts");
    assert!(passed < 60, "{passed}");
    bench.run_until("done");
    assert_eq!(bench.r(7), 1);
    bench.run_to(to + 200);
    assert_eq!(bench.r(7), 1, "the event is gone");
}

/// Two devices at one place: the clock control and the power control share the registers for interrupts.
#[test]
fn the_clock_and_the_supply_share_a_place() {
    let mut bench = Bench::new("main: b main");
    // HFCLKSTARTED is bit 0, and POFWARN bit 2.
    bench.store(0x4000_0304, 0b101).expect("the register");
    assert_eq!(bench.load(0x4000_0304), Ok(0b101));
    bench.store(0x4000_0000, 1).expect("the task");
    assert_eq!(bench.chip.rest.lines & 1, 0);
    bench.run_to(MS);
    assert_eq!(bench.load(0x4000_0100), Ok(1));
    assert_eq!(bench.chip.rest.lines & 1, 1);
    bench.store(0x4000_0100, 0).expect("the event");
    assert_eq!(bench.chip.rest.lines & 1, 0);
    assert_eq!(bench.load(0x4000_0904), Ok(0xFFFF));
    assert_eq!(bench.chip.notes().strays, 0);
    assert_eq!(bench.load(0x4000_0FF0), Ok(0));
    assert_eq!(bench.chip.notes().strays, 1);
}

/// The slow clock has 32,768 cycles in a second, and it begins with a counter that needs it.
#[test]
fn a_counter_counts_the_slow_clock() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x40000000; movs r1, #0; str.w r1, [r0, #0x518]; movs r1, #1; str r1, [r0, #8]
         ldr r0, =0x4000b000; str r1, [r0]
         done: wfi; b done",
    );
    bench.run_to(200 * MS);
    let first = bench.load(0x4000_B504).expect("the counter");
    bench.run_to(1200 * MS);
    let second = bench.load(0x4000_B504).expect("the counter");
    assert_eq!(second - first, 32_768);
}

/// Every flag of the floating-point unit asks for interrupt 38 until the program clears it (§4.1.1).
#[test]
fn the_floating_point_unit_interrupts() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0xe000ed88; movs r1, #0xf00000; str r1, [r0]
         ldr r0, =0xe000e104; movs r1, #0x40; str r1, [r0]
         vmov.f32 s0, #1.0; movs r1, #0; vmov s1, r1; divide: vdiv.f32 s2, s0, s1; nop; nop
         done: b done
         irq: mrs r5, ipsr; adds r7, #1
         vmrs r4, fpscr                                             @ saves the registers of the program first
         ldr r2, =0xe000ef38; ldr r2, [r2]; movs r3, #0; str r3, [r2, #0x40]; vmsr fpscr, r3; bx lr",
    );
    bench.run_until("irq");
    bench.run_until("done");
    assert_eq!((bench.r(5), bench.r(7)), (16 + 38, 1));
}

/// A task of a device without a model is counted, and one that is no task at all is not.
#[test]
fn an_event_can_reach_a_device_that_is_not_there() {
    let mut bench = Bench::new("main: b main");
    for (offset, data) in [
        (0x510, 0x4001_4100_u64),
        (0x514, 0x4000_5000),
        (0x910, 0x4001_4100),
        (0x504, 1),
    ] {
        bench
            .store(0x4001_F000 + offset, data)
            .expect("the interconnect");
    }
    bench.store(0x4001_4000, 1).expect("the task");
    let now = bench.chip.ticks();
    bench.run_to(now + 5);
    assert_eq!(bench.chip.notes().unmodelled, 1);
}
