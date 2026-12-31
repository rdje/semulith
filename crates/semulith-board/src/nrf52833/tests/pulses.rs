//! The four pulse units in the chip: their pins, their values in the memory, and who starts them.
use super::*;

/// The units, one after the other.
const UNITS: [u64; 4] = [0x4001_C000, 0x4002_1000, 0x4002_2000, 0x4002_D000];
/// Where their values are.
const PLACE: u64 = 0x2000_0400;
/// A value whose pin is high at the beginning of a period.
const HIGH: u64 = 0x8000;

impl Bench {
    /// A unit is on, and has a sequence with these values, one for all pins. A period has 100 cycles, and each value has one of them.
    fn pulses(&mut self, unit: u64, values: &[u64]) {
        for (n, value) in (0..).zip(values) {
            let at = PLACE + n / 2 * 4;
            let before = self.word(at);
            let shift = 16 * (n % 2);
            let word = u64::from(before) & !(0xFFFF << shift) | value << shift;
            self.store(at, word).expect("the memory");
        }
        for (offset, data) in [
            (0x500, 1),
            (0x508, 100),
            (0x520, PLACE),
            (0x524, values.len() as u64),
            (0x528, 0),
        ] {
            self.store(unit + offset, data).expect("the unit");
        }
    }

    /// What the chip does with a pin: the level that it drives, if it does.
    fn drives(&self, pin: u32) -> Option<bool> {
        let ours = self.chip.levels();
        (ours.driven >> pin & 1 != 0).then_some(ours.high >> pin & 1 != 0)
    }
}

/// Every unit drives each of its four pins, in both ports, with the values of the memory.
#[test]
fn every_unit_drives_its_pins() {
    for unit in UNITS {
        for channel in 0..4 {
            for pin in [13, 41] {
                let name = format!("{unit:#x}, channel {channel}, pin {pin}");
                let mut bench = Bench::new("main: b main");
                bench.pulses(unit, &[HIGH | 30, HIGH | 60]);
                let place = unit + 0x560 + 4 * channel;
                bench.store(place, pin.into()).expect("the unit");
                let from = bench.chip.ticks();
                bench.store(unit + 8, 1).expect("the task");
                bench.run_to(from + 250);
                let edges: Vec<_> = bench.outside.edges(pin);
                let wanted = [
                    (1, true),
                    (30, false),
                    (100, true),
                    (160, false),
                    (200, true),
                ];
                let wanted = wanted.map(|(at, level)| (from + at, level));
                assert_eq!(edges, wanted, "{name}");
            }
        }
    }
}

/// Before and after the pulses a pin has the level of its register. So it is when the unit loses the pin or is turned off.
#[test]
fn an_idle_pin_belongs_to_its_register() {
    for is_high in [false, true] {
        for (offset, data) in [(0x560, 1 << 31), (0x500, 0)] {
            let mut bench = Bench::new("main: b main");
            bench.pulses(UNITS[1], &[if is_high { HIGH } else { HIGH | 100 }]);
            bench.store(UNITS[1] + 0x560, 13).expect("the unit");
            assert_eq!(bench.drives(13), None, "an input");
            let level = if is_high { 0x5000_0508 } else { 0x5000_050C };
            bench.store(level, 1 << 13).expect("the port");
            bench.store(0x5000_0518, 1 << 13).expect("the port");
            bench.run_to(bench.chip.ticks() + 10);
            assert_eq!(bench.drives(13), Some(is_high), "an output");
            bench.store(UNITS[1] + 8, 1).expect("the task");
            bench.run_to(bench.chip.ticks() + 150);
            assert_eq!(bench.drives(13), Some(!is_high), "a pin of the unit");
            bench.store(UNITS[1] + offset, data).expect("the unit");
            bench.run_to(bench.chip.ticks() + 10);
            assert_eq!(bench.drives(13), Some(is_high), "{offset:#x}");
            bench
                .store(UNITS[1] + offset, if data == 0 { 1 } else { 13 })
                .expect("the unit");
            bench.store(UNITS[1] + 8, 1).expect("the task");
            bench.run_to(bench.chip.ticks() + 150);
            assert_eq!(bench.drives(13), Some(!is_high), "it is back");
            bench.store(UNITS[1] + 4, 1).expect("the task");
            bench.run_to(bench.chip.ticks() + 110);
            assert_eq!(bench.drives(13), Some(is_high), "after a stop");
        }
    }
}

/// A sequence wakes a sleeping program when it is over, as one that plays a sound does.
#[test]
fn a_sleeping_program_hears_the_end_of_a_loop() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000e104; movs r1, #4; str r1, [r0]; ldr r0, =0x40022008; movs r1, #1; str r1, [r0]
         sleep: wfi; b sleep
         irq: ldr r0, =0x4002211c; movs r1, #0; str r1, [r0]; ldr r1, [r0]; adds r7, #1; bx lr",
    );
    let unit = UNITS[2];
    bench.pulses(unit, &[HIGH | 10, HIGH | 20, HIGH | 30, HIGH | 40]);
    for (offset, data) in [
        (0x540, PLACE + 4),
        (0x544, 2),
        (0x548, 0),
        (0x524, 2),
        (0x514, 2),
        (0x560, 13),
        (0x304, 1 << 7),
        // LOOPSDONE starts the first sequence again.
        (0x200, 1 << 2),
    ] {
        bench.store(unit + offset, data).expect("the unit");
    }
    bench.run_to(10_000);
    let widths: Vec<_> = bench
        .outside
        .edges(13)
        .chunks_exact(2)
        .map(|edges| edges[1].0 - edges[0].0)
        .collect();
    // The first pulse is a cycle shorter for the outside, which sees the pins at the end of a cycle.
    assert_eq!(widths[0], 9);
    for (n, width) in widths.iter().enumerate().skip(1) {
        assert_eq!(*width, 10 + 10 * (n as u64 % 4), "pulse {n}");
    }
    // Each loop has eight periods.
    let loops = bench.chip.processor().r(7);
    assert!((11..=12).contains(&loops), "{loops} interrupts");
}

/// The interconnect starts a sequence and takes its events.
#[test]
fn an_event_starts_a_sequence() {
    let mut bench = Bench::new("main: b main");
    bench.pulses(UNITS[3], &[HIGH | 30]);
    bench.store(UNITS[3] + 0x560, 13).expect("the unit");
    for (addr, data) in [
        (0x4001_F510, 0x4001_4100),
        (0x4001_F514, UNITS[3] + 8),
        (0x4001_F518, UNITS[3] + 0x118),
        (0x4001_F51C, UNITS[3] + 4),
        (0x4001_F504, 3),
    ] {
        bench.store(addr, data).expect("the interconnect");
    }
    let from = bench.chip.ticks();
    bench.store(0x4001_4000, 1).expect("the generator");
    bench.run_to(from + 1000);
    // The end of the first period stops the unit, which is then in its second one.
    let edges = bench.outside.edges(13);
    let times: Vec<_> = edges
        .iter()
        .map(|(at, level)| (at - edges[0].0, *level))
        .collect();
    assert_eq!(times, [(0, true), (29, false), (99, true), (129, false)]);
    assert_eq!(bench.drives(13), None);
}

/// Values in a section of the memory that is off are 0: a pin that rises at once.
#[test]
fn values_need_their_memory() {
    for (is_on, wanted) in [(true, Some(false)), (false, Some(true))] {
        let mut bench = Bench::new("main: b main");
        bench.pulses(UNITS[0], &[HIGH]);
        bench.store(UNITS[0] + 0x560, 13).expect("the unit");
        if !is_on {
            bench.store(0x4000_0908, 1).expect("the power control");
        }
        bench.store(UNITS[0] + 8, 1).expect("the task");
        bench.run_to(bench.chip.ticks() + 50);
        assert_eq!(bench.drives(13), wanted, "{is_on}");
    }
}
