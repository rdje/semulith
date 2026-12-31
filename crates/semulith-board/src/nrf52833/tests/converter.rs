//! The converter in the chip: what it finds at the pins and at the supplies, and who starts it.
use super::*;

const CONVERTER: u64 = 0x4000_7000;
/// The results in the memory.
const PLACE: u64 = 0x2000_0400;
/// The range is the supply, with a time of 3 microseconds to listen.
const SUPPLY: u64 = 0x1200;
/// The range is 3.6 volts.
const OWN: u64 = 0;

fn driven(pin: u32, is_high: bool) -> Levels {
    Levels {
        driven: 1 << pin,
        pulled: 0,
        high: u64::from(is_high) << pin,
    }
}

fn pulled(pin: u32, is_high: bool) -> Levels {
    Levels {
        driven: 0,
        pulled: 1 << pin,
        high: u64::from(is_high) << pin,
    }
}

impl Bench {
    /// One conversion with 12 bits of the input `value`, as `PSELP` names it.
    fn converts(&mut self, value: u64, config: u64) -> i16 {
        for (offset, data) in [
            (0x500, 1),
            (0x510, value),
            (0x518, config),
            (0x5F0, 2),
            (0x62C, PLACE),
            (0x630, 1),
            (0x104, 0),
            (0x000, 1),
            (0x004, 1),
        ] {
            self.store(CONVERTER + offset, data).expect("the converter");
        }
        self.run_to(self.chip.ticks() + 82);
        assert_eq!(self.load(CONVERTER + 0x104), Ok(1), "it is done");
        self.word(PLACE) as i16
    }
}

/// The eight inputs are the pins that the specification names (§7.1), and each has its own voltage.
#[test]
fn every_input_has_its_pin() {
    let mut bench = Bench::new("main: b main");
    let pins = [2, 3, 4, 5, 28, 29, 30, 31];
    for (n, pin) in (1..).zip(pins) {
        bench.outside.volts.push((0, pin, Some(300_000 * n)));
    }
    for n in 1..=8 {
        let wanted = 300 * i64::from(n) * 4096 / 3600;
        assert_eq!(
            i64::from(bench.converts(n as u64, OWN)),
            wanted,
            "AIN{}",
            n - 1
        );
    }
}

/// A pin that is high or low has the voltage of the supply or none, whoever drives or pulls it.
#[test]
fn a_level_is_a_voltage_too() {
    for (outside, wanted) in [
        (driven(2, true), 3754),
        (driven(2, false), 0),
        (pulled(2, true), 3754),
        (pulled(2, false), 0),
        (Levels::default(), 0),
        // Another pin says nothing about this one.
        (driven(3, true), 0),
    ] {
        let mut bench = Bench::new("main: b main");
        bench.outside.plan = vec![(0, outside)];
        bench.run_to(4);
        assert_eq!(bench.converts(1, OWN), wanted, "{outside:?}");
    }
    // The chip itself: a pin that is an output and high, one that is low, and one that it pulls up.
    for (config, output, wanted) in [
        (1, 1 << 2, 3754),
        (1, 0, 0),
        (0b1100, 0, 3754),
        (0b0100, 1 << 2, 0),
    ] {
        let mut bench = Bench::new("main: b main");
        bench.store(0x5000_0504, output).expect("the pins");
        bench.store(0x5000_0708, config).expect("the pins");
        bench.run_to(4);
        assert_eq!(bench.converts(1, OWN), wanted, "{config:#b}, {output:#x}");
    }
}

/// A low level is no voltage at all: the difference to a pin at 0 volts is 0, and not a little less.
#[test]
fn a_low_level_is_nothing() {
    let mut bench = Bench::new("main: b main");
    bench.outside.plan = vec![(0, driven(3, false))];
    bench.outside.volts = vec![(0, 2, Some(0))];
    bench.run_to(4);
    bench.store(CONVERTER + 0x514, 2).expect("the converter");
    assert_eq!(bench.converts(1, OWN | 1 << 20), 0);
}

/// If nothing drives a pin, the resistors of the converter decide.
#[test]
fn a_loose_pin_follows_the_resistors_of_the_converter() {
    let mut bench = Bench::new("main: b main");
    for (resistors, wanted) in [(0, 0), (1, 0), (2, 3754), (3, 1877)] {
        assert_eq!(bench.converts(1, OWN | resistors), wanted, "{resistors}");
    }
    bench.outside.plan = vec![(0, driven(2, true))];
    assert_eq!(bench.converts(1, OWN | 1), 3754, "it is driven now");
}

/// The two supplies: 3.3 volts here. Without a supply of its own, VDDH has the same.
#[test]
fn the_supplies_can_be_measured() {
    let mut bench = Bench::new("main: b main");
    assert_eq!(bench.converts(9, OWN), 3754);
    assert_eq!(bench.converts(13, OWN), 750);
    for (vdd, vddh, supply, high) in [(3000, Some(5000), 3413, 1137), (1800, None, 2048, 409)] {
        bench
            .chip
            .supply(Supply { vdd, vddh })
            .expect("the contract");
        assert_eq!(bench.converts(9, OWN), supply);
        assert_eq!(bench.converts(13, OWN), high);
        assert_eq!(bench.converts(9, SUPPLY), 4095, "the whole range");
    }
    // The half of the supply, whatever that is.
    for vdd in [1800, 3300] {
        bench
            .chip
            .supply(Supply { vdd, vddh: None })
            .expect("the contract");
        bench.outside.volts = vec![(0, 2, Some(500 * vdd as i32))];
        assert_eq!(bench.converts(1, SUPPLY), 2048);
    }
}

/// The voltage counts that is there when the channel has listened for its time: 48 cycles here.
#[test]
fn a_voltage_counts_at_one_moment() {
    for (change, wanted) in [(-1, 1024), (0, 2048)] {
        let mut bench = Bench::new("main: b main");
        bench.run_to(100);
        let now = bench.outside.time;
        bench.outside.volts = vec![
            (0, 2, Some(1_800_000)),
            (now.saturating_add_signed(48 + change), 2, Some(900_000)),
        ];
        assert_eq!(bench.converts(1, OWN), wanted, "{change} cycles from it");
    }
}

/// A program that sleeps while the converter works, and wakes with its interrupt, whose number is 7.
#[test]
fn a_program_sleeps_until_the_result_is_there() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x40007000; movs r1, #1; str.w r1, [r0, #0x500]; str.w r1, [r0, #0x510]
         movs r2, #0; str.w r2, [r0, #0x518]; ldr r2, =0x20000400; str.w r2, [r0, #0x62c]; str.w r1, [r0, #0x630]
         movs r3, #2; str.w r3, [r0, #0x304]; ldr r4, =0xe000e100; movs r3, #0x80; str r3, [r4]
         str r1, [r0]; str r1, [r0, #4]
         sleep: wfi
         done: b done
         irq: mrs r5, ipsr; movs r1, #0; str.w r1, [r0, #0x104]; ldr.w r1, [r0, #0x104]; ldrsh r6, [r2]; ldr.w r7, [r0, #0x634]; bx lr",
    );
    bench.outside.volts = vec![(0, 2, Some(1_800_000))];
    let from = bench.run_until("sleep");
    let took = bench.run_until("irq") - from;
    assert!((78..90).contains(&took), "{took}");
    bench.run_until("done");
    assert_eq!((bench.r(5), bench.r(6), bench.r(7)), (16 + 7, 512, 1));
    bench.run_to(bench.chip.ticks() + 10);
    assert!(bench.chip.rests());
}

/// A timer takes the samples through the interconnect, and the end of a buffer begins it again. So does a program that listens to a sound.
#[test]
fn a_timer_fills_a_buffer_again_and_again() {
    let mut bench = Bench::new("main: wfi; b main");
    for (address, data) in [
        // The timer: 16 MHz, and it starts again after 200 cycles.
        (0x4000_8510, 0),
        (0x4000_8540, 200),
        (0x4000_8200, 1),
        // From the timer to SAMPLE, and from END to START.
        (0x4001_F510, 0x4000_8140),
        (0x4001_F514, 0x4000_7004),
        (0x4001_F518, 0x4000_7104),
        (0x4001_F51C, 0x4000_7000),
        (0x4001_F504, 0b11),
        (CONVERTER + 0x500, 1),
        (CONVERTER + 0x510, 1),
        (CONVERTER + 0x518, 0),
        (CONVERTER + 0x62C, PLACE),
        (CONVERTER + 0x630, 4),
        (CONVERTER, 1),
        (0x4000_8000, 1),
    ] {
        bench.store(address, data).expect("a register");
    }
    let from = bench.outside.time;
    // A stair with a step for each sample.
    bench.outside.volts = (0..12)
        .map(|n| (from + 200 * n + 100, 2, Some(36_000 * n as i32)))
        .collect();
    let steps =
        |first: i64| -> Vec<i64> { (first..first + 4).map(|n| 36 * n * 1024 / 3600).collect() };
    for round in 0..3 {
        bench.run_to(from + 200 * (4 * round + 4) + 100);
        let words = [bench.word(PLACE), bench.word(PLACE + 4)];
        let found: Vec<_> = words
            .into_iter()
            .flat_map(|word| [i64::from(word as i16), i64::from((word >> 16) as i16)])
            .collect();
        assert_eq!(found, steps(4 * round as i64), "round {round}");
    }
    assert!(!bench.chip.rests());
}

/// The converter reaches the memory by itself, but not a section that is off.
#[test]
fn a_result_for_a_section_that_is_off_is_lost() {
    let mut bench = Bench::new("main: b main");
    bench.outside.volts = vec![(0, 2, Some(1_800_000))];
    assert_eq!(bench.converts(1, OWN), 2048);
    let before = bench.word(PLACE + 0x1000);
    bench.store(0x4000_0908, 0b10).expect("the power control");
    for (offset, data) in [(0x62C, PLACE + 0x1000), (0x000, 1), (0x004, 1)] {
        bench
            .store(CONVERTER + offset, data)
            .expect("the converter");
    }
    bench.run_to(bench.chip.ticks() + 82);
    assert_eq!(bench.load(CONVERTER + 0x634), Ok(1), "it has been sent");
    assert_ne!(bench.word(PLACE + 0x1000) as i16, 2048, "{before:#x}");
    assert_eq!(bench.word(PLACE) as i16, 2048, "the other section");
}

/// A reset ends what goes on.
#[test]
fn a_reset_ends_a_conversion() {
    let mut bench = Bench::new("main: b main");
    bench.converts(1, OWN);
    for (offset, data) in [(0x5F8, 0x1000 | 160), (0, 1)] {
        bench
            .store(CONVERTER + offset, data)
            .expect("the converter");
    }
    bench.run_to(bench.chip.ticks() + 20);
    assert!(!bench.chip.rests(), "its timer runs");
    let supply = |vdd| Supply { vdd, vddh: None };
    bench.chip.supply(supply(1000)).expect("the contract");
    bench.chip.supply(supply(3300)).expect("the contract");
    for (offset, wanted) in [(0x500, 0), (0x510, 0), (0x5F8, 0), (0x100, 0)] {
        assert_eq!(bench.load(CONVERTER + offset), Ok(wanted), "{offset:#x}");
    }
    bench.run_to(bench.chip.ticks() + 400);
    assert_eq!(bench.load(CONVERTER + 0x108), Ok(0));
    assert!(bench.chip.rests());
}
