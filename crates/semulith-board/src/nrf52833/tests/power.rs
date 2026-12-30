//! Resets, and the deepest sleep.
use super::*;

/// The reason of the last resets, as a program reads it.
const RESETREAS: u64 = 0x4000_0400;

/// The program counts its beginnings in a register that a soft reset spares, and asks for one.
#[test]
fn a_program_resets_the_chip() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x4000051c; ldr r1, [r0]; adds r1, #1; str r1, [r0]; cmp r1, #3; beq done
         ldr r0, =0x50000000; movs r1, #0x20; str.w r1, [r0, #0x518]
         ldr r0, =0xe000ed0c; ldr r1, =0x05fa0004; str r1, [r0]; wait: b wait
         done: b done",
    );
    bench.run_until("done");
    assert_eq!((bench.r(1), bench.chip.notes().resets), (3, 2));
    assert_eq!(bench.load(RESETREAS), Ok(1 << 2));
    assert_eq!(bench.load(0x5000_0514), Ok(0), "the pins too");
}

/// A processor that cannot go on resets the chip (§5.3.6.8).
#[test]
fn a_lockup_resets_the_chip() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x40000400; ldr r1, [r0]; cmp r1, #0; bne done
         ldr r0, =0xe000ed08; ldr r1, =0x20000000; str r1, [r0]; ldr r2, =0x2000000c; movs r3, #0; str r3, [r2]
         udf #0
         done: b done",
    );
    bench.run_until("done");
    assert_eq!(bench.r(1), 1 << 3);
}

/// The watchdog resets a program that forgets it, after the time that it was given.
#[test]
fn the_watchdog_bites() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x40000400; ldr r1, [r0]; cmp r1, #0; bne done
         ldr r0, =0x40010000; movw r1, #327; str.w r1, [r0, #0x504]; movs r1, #1; str r1, [r0]
         begun: b begun
         done: b done",
    );
    let from = bench.run_until("begun");
    let to = bench.run_until("done");
    assert_eq!(bench.r(1), 1 << 1);
    // 328 periods of the slow clock, after the oscillator has started.
    let periods = (to - from) as f64 / (16_000_000.0 / 32_768.0);
    assert!((328.0..363.0).contains(&periods), "{periods}");
}

/// The processor would go on for the interrupts that its program has switched on, and for no other one.
#[test]
fn an_interrupt_that_the_program_listens_to() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000e100; movs r1, #0x44; str r1, [r0]; movs r1, #0x100; str r1, [r0, #4]
         asleep: wfi; b asleep",
    );
    bench.run_to(3000);
    let listens = (0..48).filter(|line| bench.chip.listens_to(*line));
    assert_eq!(listens.collect::<Vec<_>>(), [2, 6, 40]);
}

/// The pin for the reset, if both of the user's settings name the same one. The chip begins when it goes up again.
#[test]
fn a_pin_resets_the_chip() {
    let program = "main: ldr r0, =0x40000400; ldr r1, [r0]; done: b done";
    for (second, resets) in [(18, true), (17, false)] {
        let mut bench = Bench::with(program, &[(0x200, 18), (0x204, second)]);
        let low = Levels {
            driven: 1 << 18,
            ..Levels::default()
        };
        bench.outside.plan = vec![(1000, low), (3000, Levels::default())];
        bench.run_to(900);
        assert_eq!(bench.r(1), 0);
        bench.run_to(2000);
        assert_eq!(bench.step().is_none(), resets);
        bench.run_to(3100);
        assert_eq!(bench.r(1), u32::from(resets));
    }
}

/// In its deepest sleep nothing runs, and a pin wakes the chip by a reset that spares the pins and what the memory was to keep (§5.3.3).
#[test]
fn a_pin_wakes_the_chip() {
    let mut bench = Bench::new(
        "main:
         ldr r0, =0x40000400; ldr r1, [r0]; cmp r1, #0; bne done
         ldr r2, =0x20000010; movs r1, #77; str r1, [r2]; ldr r2, =0x20003010; str r1, [r2]
         ldr r2, =0x40000904; movs r1, #0x10000; str r1, [r2]                        @ section 0 of part 0 is kept
         ldr r2, =0x50000000; ldr r1, =0x3000c; str.w r1, [r2, #0x738]
         ldr r2, =0x40008000; movs r1, #1; str r1, [r2]
         ldr r2, =0x40000500; str r1, [r2]
         asleep: b asleep
         done: b done",
    );
    bench.run_to(3000);
    assert!(bench.chip.is_off() && bench.chip.rests());
    assert_eq!(bench.step(), None);
    let now = bench.chip.ticks();
    bench.outside.plan = vec![(
        now + 1000,
        Levels {
            driven: 1 << 14,
            ..Levels::default()
        },
    )];
    let woke = bench.run_until("done");
    assert!((now + 1000..now + 1020).contains(&woke), "{now} {woke}");
    assert_eq!(bench.r(1), 1 << 16);
    assert_eq!(bench.word(0x2000_0010), 77);
    assert_ne!(bench.word(0x2000_3010), 77);
    assert_eq!(
        bench.load(0x5000_0738),
        Ok(0x3_000C),
        "the pins keep their settings"
    );
}

/// A section of the memory that is off has lost what it had.
#[test]
fn a_section_that_is_off_forgets() {
    let mut bench = Bench::new("main: b main");
    for address in [0x2000_0FFC, 0x2000_1000, 0x2001_0000, 0x2001_8000] {
        bench.store(address, 9).expect("the memory");
    }
    bench.store(0x4000_0908, 1 << 1).expect("part 0");
    bench.store(0x4000_0988, 1 << 0).expect("part 8");
    assert_eq!(bench.load(0x2000_0FFC), Ok(9));
    assert_eq!(bench.load(0x2000_1000), Ok(0));
    assert_eq!(bench.load(0x2001_0000), Ok(0));
    assert_eq!(bench.load(0x2001_8000), Ok(9));
    assert_eq!(bench.chip.notes().powered_down, 2);
    bench.store(0x4000_0904, 1 << 1).expect("part 0");
    assert_ne!(bench.load(0x2000_1000), Ok(9));
    assert_ne!(bench.load(0x2000_1000), Ok(0));
}
