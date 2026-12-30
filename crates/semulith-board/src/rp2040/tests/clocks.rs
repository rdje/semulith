//! Clocks, time, sleep, and the lines of the interrupts.
use super::*;

/// The PLL of the system for 125 MHz, and the system's clock from it. The peripherals keep the crystal.
const FAST: &str = "
        ldr  r0, =0x40028000        @ PLL_SYS
        movs r1, #1; str r1, [r0]
        movs r1, #125; str r1, [r0, #8]
        ldr  r0, =0x4002b000        @ bits to clear
        movs r1, #0x21; str r1, [r0, #4]
        ldr  r0, =0x40028000
locks:  ldr  r1, [r0]; asrs r1, r1, #31; beq locks
        ldr  r1, =0x62000; str r1, [r0, #12]
        ldr  r0, =0x4002b000
        movs r1, #8; str r1, [r0, #4]
        ldr  r0, =0x40008000
        movs r1, #0; str r1, [r0, #0x3c]
        movs r1, #1; str r1, [r0, #0x3c]
        movs r2, #2
fast:   ldr  r1, [r0, #0x44]; tst r1, r2; beq fast
";

#[test]
fn from_the_ring_to_125_mhz() {
    let body = format!("main: {LET_GO} {FROM_CRYSTAL} slow: nop\n{FAST} done: b done");
    let mut bench = Bench::new(&body);
    bench.until(0, "slow");
    let at = |bench: &Bench, clock| bench.chip.frequency(clock);
    assert_eq!(at(&bench, Clock::Ref), Some(CRYSTAL));
    assert_eq!(at(&bench, Clock::Sys), Some(CRYSTAL));
    assert_eq!(at(&bench, Clock::Peri), Some(CRYSTAL));
    bench.until(0, "done");
    assert_eq!(at(&bench, Clock::Sys), Some(125_000_000));
    assert_eq!(at(&bench, Clock::Peri), Some(125_000_000));
    assert_eq!(at(&bench, Clock::Ref), Some(CRYSTAL));
    // The timer counts microseconds whatever clock the processors have, and it does not drift.
    let (time, count) = (bench.outside.time, bench.read(0x4005_4028));
    let cycles = bench.chip.cycles();
    bench.lasts(20 * MS);
    let passed = bench.outside.time - time;
    let counted = u64::from(bench.read(0x4005_4028) - count);
    assert!(
        counted.abs_diff(passed / 1_000_000) <= 1,
        "{counted} {passed}"
    );
    assert!((bench.chip.cycles() - cycles).abs_diff(passed / 8_000) <= 1);
    // The second PLL gives USB its clock.
    for (addr, value) in [(0x4002_C000, 1), (0x4002_C008, 100), (0x4002_F004, 0x21)] {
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
    assert_eq!(at(&bench, Clock::Usb), Some(48_000_000));
}

/// A clock whose source begins to swing is there without a program that looks.
#[test]
fn a_clock_that_waits_for_the_crystal() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x40008000; ldr r1, =0x880; str r1, [r0, #0x48]
        ldr r0, =0x40024000; movs r1, #47; str r1, [r0, #12]; ldr r1, =0xfabaa0; str r1, [r0]; done: b done",
    );
    bench.until(0, "done");
    assert_eq!(bench.chip.frequency(Clock::Peri), None);
    bench.lasts(2 * MS);
    assert_eq!(bench.chip.frequency(Clock::Peri), Some(CRYSTAL));
}

/// The timer of a processor by the ticks of the watchdog, a microsecond each.
#[test]
fn a_timer_that_counts_microseconds() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {FAST}
        ldr r0, =0xe000e010; ldr r1, =999; str r1, [r0, #4]; str r1, [r0, #8]; movs r1, #1; str r1, [r0]
        first: ldr r1, [r0]; lsls r1, r1, #15; bpl first
        second: ldr r1, [r0]; lsls r1, r1, #15; bpl second
        done: b done"
    ));
    bench.until(0, "second");
    let time = bench.outside.time;
    bench.until(0, "done");
    let period = bench.outside.time - time;
    assert!(period.abs_diff(MS) < 2_000_000, "{period}");
}

/// The gates of the clocks: what stands behind one that is shut stands still, and nothing else.
#[test]
fn the_gates_of_the_clocks() {
    const WAKE_EN0: u32 = 0x4000_80A0;
    const WAKE_EN1: u32 = WAKE_EN0 + 4;
    let started = || {
        let mut bench = Bench::new(&format!("main: {LET_GO} {FROM_CRYSTAL} done: b done"));
        bench.until(0, "done").lasts(MS);
        bench
    };
    // The bits of the two serial ports: their own clock, and that of the system.
    for (shut, wanted) in [
        (None, [0, 0]),
        (Some(6), [8, 0]),
        (Some(7), [8, 0]),
        (Some(8), [0, 8]),
        (Some(9), [0, 8]),
    ] {
        let mut bench = started();
        bench.write(WAKE_EN1, 0x7FFF & !shut.map_or(0, |bit| 1 << bit));
        for uart in [0x4003_4000, 0x4003_8000] {
            for (offset, value) in [(0x24, 1), (0x2C, 0x60), (0x30, 0x101), (0, 0x55)] {
                bench.write(uart + offset, value);
            }
        }
        bench.lasts(MS);
        let busy = [0x4003_4018, 0x4003_8018].map(|flags| bench.read(flags) & 8);
        assert_eq!(busy, wanted, "{shut:?}");
    }
    // The divider of the processors needs eight cycles, and the cache 1025 to empty itself.
    for is_open in [true, false] {
        let mut bench = started();
        bench.write(WAKE_EN0, if is_open { !0 } else { !(1 << 23) });
        bench.write(WAKE_EN1, if is_open { 0x7FFF } else { 0x7FFF & !(1 << 13) });
        bench.write(0xD000_0060, 100);
        bench.write(0xD000_0064, 7);
        assert_eq!(bench.read(0xD000_0078) & 1, 0);
        bench.write(0x1400_0004, 1);
        let flush = Request::Load {
            width: AccessWidth::W,
            addr: 0x1400_0004,
        };
        let (_, waits) = bench.access(0, flush);
        assert!((1000..=1026).contains(&waits), "{waits}");
        bench.lasts(MS);
        assert_eq!(bench.read(0xD000_0078) & 1, u32::from(is_open));
        let (_, waits) = bench.access(0, flush);
        assert_eq!(waits == 1, is_open, "{waits}");
    }
}

/// Without a crystal it never becomes stable, and the ring goes on.
#[test]
fn a_chip_without_a_crystal() {
    let mut bench =
        Bench::new("main: ldr r0, =0x40024000; ldr r1, =0xfabaa0; str r1, [r0]; done: b done");
    bench.chip.rest.made.crystal = None;
    bench.chip.rest.crystal.hz = 0;
    bench.until(0, "done").lasts(10 * MS);
    assert_eq!(bench.read(0x4002_4004) >> 31, 0);
    assert_eq!(bench.chip.frequency(Clock::Sys), Some(SLOW));
    // The random numbers of the ring and its counter go on.
    bench.write(0x4006_0020, 0xFF);
    bench.lasts(1_000_000_000 / 1000);
    assert!(bench.read(0x4006_0020) < 0xFF);
}

/// A clock from a pin counts once its pin has the function.
#[test]
fn a_clock_from_a_pin() {
    let mut bench = Bench::new(&format!("main: {LET_GO} done: b done"));
    bench.chip.rest.made.clocks_in = [Some(1_000_000), Some(2_000_000)];
    bench.until(0, "done");
    for (pin, source, wanted) in [(20, 6, 1_000_000), (22, 7, 2_000_000)] {
        let ctrl = 0x4001_4004 + 8 * pin;
        // CLK_PERI, whose fifth and sixth sources these are (Table 225).
        bench.write(0x4000_8048, 1 << 11 | (source - 1) << 5);
        bench.lasts(2_000_000);
        assert_eq!(bench.chip.frequency(Clock::Peri), None);
        bench.write(ctrl, 8);
        bench.lasts(2_000_000);
        assert_eq!(bench.chip.frequency(Clock::Peri), Some(wanted), "pin {pin}");
        bench.write(ctrl, 0x1F);
        bench.lasts(2_000_000);
        assert_eq!(bench.chip.frequency(Clock::Peri), None);
    }
}

/// Time goes on by the clock that is there, and what is left of a cycle is not lost when it changes.
#[test]
fn a_cycle_that_is_under_way() {
    let mut rate = Rate {
        hz: 12_000_000,
        part: 0,
    };
    let base = 125_000_000;
    let turns: Vec<_> = (0..125).map(|_| rate.turns(1, base)).collect();
    assert_eq!(turns.iter().sum::<u64>(), 12);
    assert_eq!((turns[9], turns[10], rate.part), (0, 1, 0));
    assert_eq!(rate.turns(15, base), 1);
    // 15 cycles are 1.44 of the crystal's, and the 0.44 stay 0.44.
    assert_eq!(rate.part, 55_000_000);
    rate.rebase(base, 1_000_000);
    assert_eq!(rate.part, 440_000);
    assert_eq!(rate.turns(1, 1_000_000), 12);
}

/// Both processors in deep sleep: the clocks that `SLEEP_EN` leaves out stand, and the timer of a processor with them. The alarm of the
/// chip's timer ends it, if the timer has its clock.
#[test]
fn the_sleep_of_the_chip() {
    let program = |gates: u32, depth: u32| {
        format!(
            "main: {LET_GO} {FROM_CRYSTAL}
        ldr r0, =0x400080ac; ldr r1, ={gates}; str r1, [r0]            @ SLEEP_EN1
        ldr r0, =0x40054000; movs r1, #1; str r1, [r0, #0x38]          @ INTE
        ldr r1, [r0, #0x28]; adds r1, #100; str r1, [r0, #0x10]        @ in 100 microseconds
        ldr r0, =0xe000e100; movs r1, #1; str r1, [r0]
        ldr r0, =0xe000ed10; movs r1, #{depth}; str r1, [r0]
        ldr r0, =0xe000e010; ldr r1, =0xffffff; str r1, [r0, #4]; str r1, [r0, #8]; movs r1, #5; str r1, [r0]
        asleep: wfi; ldr r2, [r0, #8]; done: b done
        irq: ldr r3, =0x40054034; movs r1, #1; str r1, [r3]; bx lr
        other: ldr r0, =0xe000ed10; movs r1, #4; str r1, [r0]; deep: wfi; b deep"
        )
    };
    let ends = |gates, depth| {
        let mut bench = Bench::new(&program(gates, depth));
        bench.until(0, "asleep").lasts(MS);
        (
            bench.chip.processor(0).pc() == bench.rom.value("done").unwrap(),
            bench.r(2),
        )
    };
    // With its clock the alarm comes. The processor's own timer has counted only a few cycles then.
    let (is_awake, left) = ends(0x7FFF, 4);
    assert!(is_awake && left > 0xFF_FFFF - 100, "{left:#x}");
    // In a light sleep that timer goes on, 12 cycles for each microsecond, and nothing in the chip stands.
    let (is_awake, left) = ends(0, 0);
    assert!(
        is_awake && (0xFF_FFFF - 1300..0xFF_FFFF - 1100).contains(&left),
        "{left:#x}"
    );
    // Without a clock for the timer nothing ends the deep sleep.
    assert!(!ends(0x7FFF & !(1 << 5), 4).0);
}

/// Each source of an interrupt, at its number, for the processors that have it.
#[test]
fn the_lines_of_the_interrupts() {
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    bench.write(0x4000_F000, 0x1FF_FFFF);
    // The register that forces an interrupt, its bits, and the lines at both processors.
    for (addr, bits, lines) in [
        (0x4005_403C, 1, [1, 1]),
        (0x4005_403C, 8, [8, 8]),
        (0x4001_4110, 1, [1 << 13, 0]),
        (0x4001_4140, 1, [0, 1 << 13]),
        (0x4001_8038, 1, [1 << 14, 0]),
        (0x4001_8044, 1, [0, 1 << 14]),
        (0x4000_80C0, 1, [1 << 17, 1 << 17]),
    ] {
        bench.write(addr, bits);
        let seen = [0, 1].map(|which| bench.chip.rest.interrupts(which));
        assert_eq!(seen, lines, "{addr:#x}");
        bench.write(addr, 0);
        assert_eq!(bench.chip.rest.interrupts(0), 0, "{addr:#x}");
    }
    // The serial ports: a character on its way leaves room for the next one.
    bench.write(0x4000_8048, 0x800);
    for (n, line) in [(0, 20), (1, 21)] {
        let uart = 0x4003_4000 + 0x4000 * n;
        for (offset, value) in [
            (0x24, 1),
            (0x2C, 0x60),
            (0x30, 0x101),
            (0x38, 1 << 5),
            (0, 0x55),
        ] {
            bench.write(uart + offset, value);
        }
        bench.lasts(100_000_000);
        for which in [0, 1] {
            assert_eq!(bench.chip.rest.interrupts(which), 1 << line, "UART {n}");
        }
        bench.write(uart + 0x38, 0);
    }
    // The interface of the flash memory: its transmit queue is empty.
    bench.write(0x1800_002C, 1);
    bench.write(0x1800_0008, 1);
    assert_eq!(bench.chip.rest.interrupts(1), 1 << 6);
    bench.write(0x1800_002C, 0);
    // The mailboxes: a word for processor 1, and one for processor 0.
    let store = |data| Request::Store {
        width: AccessWidth::W,
        addr: 0xD000_0054,
        data,
    };
    assert_eq!(bench.access(0, store(1)).0, Ok(0));
    assert_eq!(bench.chip.rest.interrupts(0), 1 << 16);
    assert_eq!(bench.access(1, store(1)).0, Ok(0));
    assert_eq!(bench.chip.rest.interrupts(1), 3 << 15);
}

/// The interrupt that cannot be masked, chosen for one processor. The last six numbers have no device, and a program can set them.
#[test]
fn interrupts_reach_a_program() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL}
        ldr r0, =0x40004000; movs r1, #2; str r1, [r0]            @ PROC0_NMI_MASK: TIMER_IRQ_1
        cpsid i
        ldr r0, =0x40054000; movs r1, #2; str r1, [r0, #0x38]
        ldr r1, [r0, #0x28]; adds r1, #20; str r1, [r0, #0x14]
        wait: cmp r7, #0; beq wait
        cpsie i
        ldr r0, =0xe000e100; ldr r1, =1<<31; str r1, [r0]; ldr r2, =0xe000e200; str r1, [r2]
        nop; nop
        done: b done
        nmi: ldr r2, =0x40054034; movs r7, #2; str r7, [r2]; bx lr
        irq: mrs r6, ipsr; bx lr"
    ));
    bench.until(0, "done");
    assert_eq!((bench.r(7), bench.r(6)), (2, 16 + 31));
    assert_eq!(bench.chip.processor(1).r(7), 0);
}

/// An event of one processor wakes the other.
#[test]
fn an_event_reaches_the_other_processor() {
    let mut bench = Bench::new(
        "main: ldr r1, =200; wait: subs r1, #1; bne wait; ldr r2, =0x20000000; movs r3, #7; str r3, [r2]; sev
        done: b done
        other: ldr r2, =0x20000000; movs r3, #0; str r3, [r2]; wfe; ldr r4, [r2]; woken: b woken",
    );
    bench.until(1, "woken");
    assert_eq!(bench.chip.processor(1).r(4), 7);
}

/// The timer does not count while it is held in its reset, and begins at 0.
#[test]
fn the_timer_in_its_reset() {
    const TIMERAWL: u32 = 0x4005_4028;
    let mut bench = Bench::new(&format!("main: {LET_GO} {FROM_CRYSTAL} done: b done"));
    bench.until(0, "done").lasts(MS / 10);
    assert!(bench.read(TIMERAWL) >= 99);
    bench.write(0x4000_E000, 1 << 21);
    bench.lasts(MS / 10);
    bench.write(0x4000_F000, 1 << 21);
    bench.lasts(MS / 200);
    let time = bench.read(TIMERAWL);
    assert!((4..=6).contains(&time), "{time}");
}
