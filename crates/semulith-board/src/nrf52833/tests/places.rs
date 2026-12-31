//! Every device at its place: its interrupt, its events and tasks in the interconnect, what its work does to the chip's rest, and what a
//! reset leaves of it.
use super::*;

/// The first generator of events and the last two, which start and hear what the interconnect carries.
const EGU4: u64 = 0x4001_8000;
const EGU5: u64 = 0x4001_9000;
const PPI: u64 = 0x4001_F000;
/// The clock control starts the slow clock.
const SLOW_CLOCK: (u64, u64) = (0x4000_0008, 1);
/// Cycles of 16 MHz until the oscillator of the slow clock gives it, and in one of its periods.
const SLOW_START: u64 = 16_000;
const PERIOD: u64 = 489;

/// Something that a device does.
pub(super) struct Deed {
    pub number: u32,
    /// What is written before.
    before: Vec<(u64, u64)>,
    /// The offsets of the task that starts it and of the event at its end, and the bit of its interrupt.
    pub task: u64,
    pub event: u64,
    pub bit: u32,
    /// The cycles that it takes.
    pub takes: u64,
    /// The device is at rest afterwards.
    ends: bool,
}

impl Deed {
    pub fn base(&self) -> u64 {
        0x4000_0000 + 0x1000 * u64::from(self.number)
    }
}

/// A deed of every device that can interrupt, some of those with two.
pub(super) fn deeds() -> Vec<Deed> {
    let mut all = Vec::new();
    let mut add = |number: u32, before: &[(u64, u64)], how: [u64; 3], takes, ends| {
        let base = 0x4000_0000 + 0x1000 * u64::from(number);
        let place = |&(at, data): &(u64, u64)| (if at < 0x1000 { base + at } else { at }, data);
        let [task, event, bit] = how;
        all.push(Deed {
            number,
            before: before.iter().map(place).collect(),
            task,
            event,
            bit: bit as u32,
            takes,
            ends,
        });
    };
    // The crystal of 32 MHz: 60 microseconds until it swings, and 256 until it is believed (§5.4.1).
    add(0, &[], [0, 0x100, 0], 316 * 16, true);
    add(0, &[], [8, 0x104, 1], SLOW_START, true);
    // The port begins after 16 cycles. Two characters of ten bits, each of them 138 cycles long.
    for (number, pin) in [(2, 6), (40, 32)] {
        let before = [
            (0x50C, pin),
            (0x500, 8),
            (0x524, 0x01D7_E000),
            (0x544, 0x2000_0100),
            (0x548, 2),
        ];
        add(number, &before, [8, 0x120, 8], 16 + 20 * 138, true);
    }
    // An address that nobody answers, at 100,000 bits a second: the master begins after 24 cycles, and there are START and nine bits.
    for number in [3, 4] {
        let before = [
            (0x508, 8),
            (0x50C, 16),
            (0x500, 6),
            (0x524, 0x0198_0000),
            (0x588, 0x19),
            (0x544, 0x2000_0100),
            (0x548, 1),
        ];
        add(number, &before, [8, 0x124, 9], 24 + 10 * 160, true);
    }
    // A byte at 8 Mbps: the first bit comes after a microsecond, and each of them has two cycles.
    for number in [3, 4, 35, 47] {
        let before = [
            (0x508, 13),
            (0x500, 7),
            (0x524, 0x8000_0000),
            (0x544, 0x2000_0100),
            (0x548, 1),
        ];
        add(number, &before, [0x10, 0x118, 6], 16 + 8 * 2, true);
    }
    // The radio is ready 140 microseconds after it was turned on, to send or to receive. A packet with nothing but its preamble and an address of
    // three bytes has 32 bits of 16 cycles. A transmitter is off 6 microseconds after its task.
    add(1, &[], [0, 0x100, 0], 140 * 16, true);
    add(1, &[], [4, 0x100, 0], 140 * 16, true);
    add(1, &[(0, 1)], [8, 0x10C, 3], 32 * 16, true);
    add(1, &[(0, 1)], [0x10, 0x110, 4], 6 * 16, true);
    // A channel that listens for 3 microseconds: 80 cycles.
    let before = [
        (0x500, 1),
        (0x510, 1),
        (0x518, 0),
        (0x62C, 0x2000_0100),
        (0x630, 1),
        (0x000, 1),
    ];
    add(7, &before, [4, 0x104, 1], 80, true);
    // A sequence with one value and periods of a hundred cycles. A shortcut stops the unit at the end of the first one.
    for number in [28, 33, 34, 45] {
        let before = [
            (0x500, 1),
            (0x508, 100),
            (0x520, 0x2000_0100),
            (0x524, 1),
            (0x560, 13),
            (0x200, 1),
        ];
        add(number, &before, [8, 0x118, 6], 100, true);
    }
    // A hundred cycles, and the timer stops there. The last two have six registers for it.
    for number in [8, 9, 10, 26, 27] {
        let before = [(0x540, 100), (0x510, 0), (0x200, 1 << 8)];
        add(number, &before, [0, 0x140, 16], 100, true);
    }
    for number in [26, 27] {
        let before = [(0x554, 100), (0x510, 0), (0x200, 1 << 13)];
        add(number, &before, [0, 0x154, 21], 100, true);
    }
    // Periods of the slow clock, 488.28 cycles each: four and a half here, and fifteen and a half for the watchdog.
    for number in [11, 17, 36] {
        add(
            number,
            &[SLOW_CLOCK, (0x540, 4), (0x344, 1 << 16)],
            [0, 0x140, 16],
            2197,
            false,
        );
    }
    // The thermometer needs 36 microseconds (§6.29), a random number 128 and 30 (§6.19.4).
    add(12, &[], [0, 0x100, 0], 36 * 16, true);
    add(13, &[(0x200, 1)], [0, 0x100, 0], 158 * 16, true);
    add(16, &[SLOW_CLOCK, (0x504, 15)], [0, 0x100, 0], 7568, false);
    // The older serial port, which shares its place with a newer one, stops to listen after four more characters at 250,000 bits a second.
    add(
        2,
        &[(0x514, 6), (0x524, 0x0400_0000), (0x500, 4), (0, 1)],
        [4, 0x144, 17],
        4 * 10 * 64,
        true,
    );
    for number in 20..26 {
        let n = u64::from(number) - 20;
        add(number, &[], [4 * n, 0x100 + 4 * n, n], 0, true);
    }
    all
}

/// The lines of the two-wire masters are 1 while nobody pulls them down.
const WIRES: Levels = Levels {
    driven: 0,
    pulled: 1 << 8 | 1 << 16,
    high: 1 << 8 | 1 << 16,
};

/// A chip whose processor sleeps for good, with all that comes before `deed`, once nothing is at work any more.
fn before(deed: &Deed) -> Bench {
    before_with(deed, "main: wfi; b main")
}

/// The same with a program that sleeps after a few instructions.
pub(super) fn before_with(deed: &Deed, body: &str) -> Bench {
    let mut bench = Bench::new(body);
    bench.outside.plan = vec![(0, WIRES)];
    bench.run_to(40);
    for (addr, data) in &deed.before {
        bench.store(*addr, *data).expect("a register");
    }
    let from = bench.chip.ticks();
    while !bench.chip.rests() {
        bench.step();
        assert!(
            bench.chip.ticks() < from + 2 * SLOW_START,
            "{}: it never rests",
            deed.number
        );
    }
    bench
}

impl Bench {
    /// One cycle of the devices alone.
    fn tick(&mut self) -> Option<Reset> {
        self.chip.rest.tick(&mut self.outside)
    }
}

/// A store or an event starts each device; its own interrupt comes in time and no other one, and two tasks begin with its event.
#[test]
fn every_device_is_heard() {
    for deed in deeds() {
        for by_an_event in [false, true] {
            let name = format!("{} {:#x} {by_an_event}", deed.number, deed.event);
            let mut bench = before(&deed);
            let base = deed.base();
            bench
                .store(base + 0x304, 1 << deed.bit)
                .expect("a register");
            // Channel 0 begins it. Channels 1 and 2 hear the event, and channel 3 hears one that never comes.
            let silent = if deed.event == 0x100 { 0x104 } else { 0x100 };
            for (channel, (event, task)) in [
                (EGU4 + 0x130, base + deed.task),
                (base + deed.event, EGU5 + 0x3C),
                (base + deed.event, EGU5 + 0x38),
                (base + silent, EGU5 + 0x34),
            ]
            .into_iter()
            .enumerate()
            {
                let at = PPI + 0x510 + 8 * channel as u64;
                bench.store(at, event).expect("the interconnect");
                bench.store(at + 4, task).expect("the interconnect");
            }
            bench.store(PPI + 0x504, 0b1111).expect("the interconnect");
            assert_eq!(bench.chip.rest.lines, 0, "{name}");
            let from = bench.chip.ticks();
            if by_an_event {
                bench.store(EGU4 + 0x30, 1).expect("the generator");
                // The task begins with the next cycle, which is the first one of its work.
            } else {
                bench.store(base + deed.task, 1).expect("the task");
            }
            while bench.chip.rest.lines == 0 {
                assert!(
                    bench.chip.ticks() - from <= deed.takes,
                    "{name}: it does not come"
                );
                assert_eq!(bench.tick(), None, "{name}");
            }
            let took = bench.chip.ticks() - from;
            let takes = if by_an_event {
                deed.takes.max(1)
            } else {
                deed.takes
            };
            assert_eq!(took, takes, "{name}");
            assert_eq!(bench.chip.rest.lines, 1 << deed.number, "{name}");
            for _ in 0..2 {
                bench.tick();
            }
            let heard = [0x13C, 0x138, 0x134].map(|event| bench.load(EGU5 + event));
            assert_eq!(heard, [Ok(1), Ok(1), Ok(0)], "{name}");
            bench.store(base + deed.event, 0).expect("the event");
            assert_eq!(bench.chip.rest.lines, 0, "{name}");
        }
    }
}

/// The tasks that stop a device.
fn stops(number: u32) -> &'static [u64] {
    match number {
        0 | 2 | 40 => &[0x04, 0x0C],
        1 => &[0x0C, 0x10, 0x18, 0x20],
        3 | 4 | 35 | 47 => &[0x14],
        7 => &[0x08],
        28 | 33 | 34 | 45 => &[0x04, 0x10],
        8..=10 | 26 | 27 => &[0x04, 0x10],
        11..=13 | 17 | 36 => &[0x04],
        _ => &[],
    }
}

/// Many programs stop a device before they use it. That changes nothing for one that rests.
#[test]
fn a_stop_at_rest_leaves_nothing_behind() {
    for deed in deeds() {
        let is_task = |(addr, _): &(u64, u64)| (deed.base()..deed.base() + 0x80).contains(addr);
        let has_begun = deed.before.iter().any(is_task);
        for is_set_up in [false, true] {
            if is_set_up && has_begun {
                // A stop would end what it has begun.
                continue;
            }
            let takes = |stops: &[u64]| {
                let mut bench = Bench::new("main: wfi; b main");
                bench.outside.plan = vec![(0, WIRES)];
                bench.run_to(40);
                let settings = |bench: &mut Bench| {
                    for (addr, data) in &deed.before {
                        bench.store(*addr, *data).expect("a register");
                    }
                    bench.run_to(bench.chip.ticks() + 2 * SLOW_START);
                };
                if is_set_up {
                    settings(&mut bench);
                }
                for stop in stops {
                    bench.store(deed.base() + stop, 1).expect("a task");
                }
                bench.run_to(bench.chip.ticks() + 100);
                if !is_set_up {
                    settings(&mut bench);
                }
                bench.store(deed.base() + deed.event, 0).expect("the event");
                let from = bench.chip.ticks();
                bench.store(deed.base() + deed.task, 1).expect("the task");
                while bench.load(deed.base() + deed.event) == Ok(0) {
                    let took = bench.chip.ticks() - from;
                    assert!(
                        took <= 2 * deed.takes + 1000,
                        "{}: it does not come",
                        deed.number
                    );
                    bench.tick();
                }
                bench.chip.ticks() - from
            };
            let name = format!("{} {:#x} {is_set_up}", deed.number, deed.event);
            // A counter asks for the slow clock when it is stopped, so that one can be in another part of its period.
            let period = if matches!(deed.number, 11 | 17 | 36) {
                489
            } else {
                1
            };
            let apart = takes(stops(deed.number)).abs_diff(takes(&[]));
            assert!(apart < period, "{name}: {apart}");
        }
    }
}

/// While a device is at work, something may still come. Afterwards nothing does, but for a counter and the watchdog.
#[test]
fn a_device_at_work_is_no_rest() {
    for deed in deeds() {
        let name = format!("{} {:#x}", deed.number, deed.event);
        let mut bench = before(&deed);
        let base = deed.base();
        bench.store(base + deed.task, 1).expect("the task");
        assert_eq!(bench.chip.rests(), deed.takes == 0, "{name}");
        while bench.load(base + deed.event) == Ok(0) {
            assert!(!bench.chip.rests(), "{name}");
            bench.tick();
        }
        let from = bench.chip.ticks();
        bench.run_to(from + 300);
        assert_eq!(bench.chip.rests(), deed.ends, "{name}");
    }
    // The controller of the flash, which has no interrupt.
    let mut bench = Bench::new("main: wfi; b main");
    bench.run_to(100);
    assert!(bench.chip.rests());
    bench.store(0x4001_E504, 2).expect("the controller");
    bench.store(0x4001_E508, 0x1_0000).expect("the controller");
    assert!(!bench.chip.rests());
}

/// What the devices have, but for the memories and the random numbers.
fn state(bench: &Bench) -> [String; 18] {
    let rest = &bench.chip.rest;
    [
        format!("{:?}", rest.lists),
        format!("{:?}", rest.clock),
        format!("{:?}", rest.power),
        format!("{:?}", rest.egus),
        format!("{:?}", rest.timers),
        format!("{:?}", rest.counters),
        format!("{:?}", rest.watchdog),
        format!("{:?}", rest.thermometer),
        format!("{:?}", rest.interconnect),
        format!("{:?}", rest.pin_events),
        format!("{:?}", rest.ports),
        format!("{:?}", rest.serials),
        format!("{:?}", rest.older),
        format!("{:?}", rest.masters),
        format!("{:?}", rest.pulses),
        format!("{:?}", rest.radio),
        format!("{:?}", (&rest.spis, rest.is_second)),
        format!(
            "{:?}",
            (
                rest.ahead,
                rest.lines,
                rest.beat,
                bench.chip.part,
                bench.chip.held
            )
        ),
    ]
}

/// The pin for the reset leaves nothing of what a program did with the devices (§5.3.6.8).
#[test]
fn a_reset_reaches_every_device() {
    let fresh = |bench: &mut Bench| {
        // Only the reason tells the two resets from each other.
        bench.chip.reset(Reset::Pin).expect("the contract");
        state(bench)
    };
    let wanted = fresh(&mut Bench::new("main: b main"));
    let more = [
        // A list, the interconnect, the events of pins, a pin, and both kinds of a serial port that listens.
        vec![
            (0x4001_E800, 0x1_0000),
            (0x4001_E804, 0x1000),
            (0x4001_E808, 6),
        ],
        vec![
            (PPI + 0x510, 0x4000_8140),
            (PPI + 0x514, 0x4000_9000),
            (PPI + 0x504, 1),
        ],
        vec![
            (0x4000_6510, 0x0003_0D01),
            (0x5000_0508, 1 << 3),
            (0x5000_0818, 1 << 9),
        ],
        vec![(0x4000_2514, 7), (0x4000_2500, 4), (0x4000_2000, 1)],
        vec![(0x4000_2514, 7), (0x4000_2500, 8), (0x4000_2000, 1)],
        vec![
            (0x4000_0510, 7),
            (0x4000_051C, 5),
            (0x4000_0538, 9),
            (0x4000_055C, 1),
        ],
    ];
    let mut cases: Vec<Vec<(u64, u64)>> = more.to_vec();
    for deed in deeds() {
        let base = deed.base();
        let mut case = deed.before.clone();
        case.extend([(base + 0x304, 1 << deed.bit), (base + deed.task, 1)]);
        cases.push(case);
    }
    let mut changed = [false; 18];
    for case in &cases {
        let mut bench = Bench::new("main: b main");
        for (addr, data) in case {
            bench.store(*addr, *data).expect("a register");
        }
        for _ in 0..50 {
            bench.tick();
        }
        for (changed, (has, wanted)) in changed.iter_mut().zip(state(&bench).iter().zip(&wanted)) {
            *changed |= has != wanted;
        }
        assert_eq!(fresh(&mut bench), wanted, "{case:x?}");
        assert!(!bench.chip.rest.random.is_running() && !bench.chip.rests());
    }
    assert_eq!(
        changed, [true; 18],
        "each of them was something else before"
    );
}

/// Timers 3 and 4 have six registers for a time and the others four; the first counter has three and the others four; the second port has
/// ten pins. So it is after a reset, too.
#[test]
fn how_much_each_one_has() {
    let mut bench = Bench::new("main: b main");
    for _ in 0..2 {
        for (addr, is_there) in [
            (0x4000_854C, true),
            (0x4000_8550, false),
            (0x4000_9550, false),
            (0x4000_A550, false),
            (0x4001_A554, true),
            (0x4001_B554, true),
            (0x4000_B548, true),
            (0x4000_B54C, false),
            (0x4001_154C, true),
            (0x4002_454C, true),
            (0x5000_0A24, true),
            (0x5000_0A28, false),
        ] {
            bench.store(addr, 1).expect("a register");
            assert_eq!(bench.load(addr), Ok(u64::from(is_there)), "{addr:#x}");
        }
        bench.chip.reset(Reset::Pin).expect("the contract");
    }
}

/// An interrupt that was asked for before a reset is not there afterwards.
#[test]
fn a_reset_forgets_the_interrupts() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000e100; mvns r1, r1; str r1, [r0]; str r1, [r0, #4]; done: b done
         irq: b irq",
    );
    bench.store(0x4001_4000 + 0x304, 1).expect("a register");
    bench.store(0x4001_4000, 1).expect("the task");
    bench.step();
    assert_eq!(bench.chip.rest.lines, 1 << 20);
    bench.chip.reset(Reset::Pin).expect("the contract");
    bench.run_to(1000);
    assert_eq!(bench.chip.processor().pc(), bench.at("done"));
}

/// The watchdog goes on after a reset that a program asks for, with its interrupt and its time (§6.33.3).
#[test]
fn the_watchdog_outlives_a_soft_reset() {
    let mut bench = Bench::new("main: b main");
    for (offset, data) in [(0x504, 99), (0x304, 1), (0, 1)] {
        bench
            .store(0x4001_0000 + offset, data)
            .expect("the watchdog");
    }
    let from = bench.chip.ticks();
    while bench.chip.rest.lines == 0 {
        assert_eq!(bench.tick(), None);
        if (bench.chip.ticks() - from).is_multiple_of(9000) {
            bench.chip.reset(Reset::Soft).expect("the contract");
        }
    }
    let took = bench.chip.ticks() - from;
    assert!(
        (SLOW_START + 99 * PERIOD - 60..SLOW_START + 102 * PERIOD).contains(&took),
        "{took}"
    );
    bench.chip.reset(Reset::Soft).expect("the contract");
    assert_eq!(bench.chip.rest.lines, 1 << 16);
    let from = bench.chip.ticks();
    while bench.tick().is_none() {}
    assert!(bench.chip.ticks() - from <= 3 * PERIOD);
}

/// With 0 in `CONFIG` the watchdog stands while the processor sleeps (§6.33.2).
#[test]
fn the_watchdog_can_sleep_with_the_processor() {
    for (config, sleeps, bites) in [(0, true, false), (0, false, true), (1, true, true)] {
        let wait = if sleeps { "wfi" } else { "nop" };
        let mut bench = Bench::new(&format!("main: {wait}; b main"));
        for (offset, data) in [(0x504, 15), (0x50C, config), (0, 1)] {
            bench
                .store(0x4001_0000 + offset, data)
                .expect("the watchdog");
        }
        bench.run_to(SLOW_START + 40 * PERIOD);
        assert_eq!(bench.chip.notes().resets > 0, bites, "{config} {sleeps}");
    }
}

/// Every flag of the floating-point unit is its interrupt, and no other bit of FPSCR is.
#[test]
fn the_flags_of_the_floating_point_unit() {
    for bit in 0..32 {
        let mut bench = Bench::new(&format!(
            "main: ldr r0, =0xe000ed88; movs r1, #0xf00000; str r1, [r0]; dsb; isb
             ldr r1, =1 << {bit}; vmsr fpscr, r1; done: b done"
        ));
        bench.run_until("done");
        let asks = matches!(bit, 0..=4 | 7);
        assert_eq!(bench.chip.lines(), u64::from(asks) << 38, "{bit}");
    }
}

/// A counter asks for the clock only while it runs.
#[test]
fn a_counter_that_stops_lets_the_chip_rest() {
    let deeds = deeds();
    let deed = deeds
        .iter()
        .find(|deed| deed.number == 11)
        .expect("the first counter");
    let mut bench = before(deed);
    bench.store(0x4000_B000, 1).expect("the task");
    bench.run_to(bench.chip.ticks() + 10 * PERIOD);
    assert!(!bench.chip.rests());
    bench.store(0x4000_B004, 1).expect("the task");
    bench.run_to(bench.chip.ticks() + 10 * PERIOD);
    assert!(bench.chip.rests());
}

/// The registers of tasks are the first 32 of a device.
#[test]
fn a_task_ends_before_the_events() {
    // The last offset of a task in a device without a model is counted, and the next one is no task.
    for (offset, counts) in [(0x7C, 1), (0x80, 0)] {
        let mut bench = Bench::new("main: b main");
        for (at, data) in [
            (0x510, EGU5 + 0x100),
            (0x514, 0x4000_5000 + offset),
            (0x504, 1),
        ] {
            bench.store(PPI + at, data).expect("the interconnect");
        }
        bench.store(EGU5, 1).expect("the task");
        for _ in 0..3 {
            bench.tick();
        }
        assert_eq!(bench.chip.notes().unmodelled, counts, "{offset:#x}");
    }
}
