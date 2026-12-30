//! The clock against its dossier's expected steps, against its table of registers, against the tables of the data
//! sheet, written down here a second time, and against a list of random stores.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const DIVIDE: &str =
    include_str!("../../../../profiles/atmega328p-clock-lab-v0/expectations/divide.expected.sexp");
const KEY: &str =
    include_str!("../../../../profiles/atmega328p-clock-lab-v0/expectations/key.expected.sexp");
const SLEEP: &str =
    include_str!("../../../../profiles/atmega328p-clock-lab-v0/expectations/sleep.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-clock-lab-v0/registers.sexp");

/// The clock, and what a step can see of it beside the registers.
struct Rig {
    clock: Clock,
    source: u32,
    is_asleep: bool,
    delay: Delay,
}

impl Rig {
    fn new(fuses: Fuses) -> Self {
        Self {
            clock: Clock::new(fuses, 0x80),
            source: 0,
            is_asleep: false,
            delay: Delay::default(),
        }
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.source += self.clock.cycle());
    }

    /// A store and its cycle.
    fn store(&mut self, at: u16, data: u8) {
        self.clock.write(at, data, ALL).unwrap();
        self.cycles(1);
    }

    fn sleep(&mut self) {
        self.is_asleep = self.clock.sleep().is_some();
        self.delay = self.clock.wake();
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, fuses: Fuses, stimulus: &[&dyn Fn(&mut Rig)]) {
    let mut rig = Rig::new(fuses);
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        rig.source = 0;
        act(&mut rig);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let mut register = |at| u32::from(rig.clock.read(at).unwrap());
            let found = match *name {
                "clkpr" => register(CLKPR),
                "mcucr" => register(MCUCR),
                "smcr" => register(SMCR),
                "source" => rig.source,
                "asleep" => rig.is_asleep.into(),
                "cycles" => rig.delay.cycles,
                "micros" => rig.delay.microseconds,
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

#[test]
fn as_microchip_ships_it() {
    hold(
        DIVIDE,
        Fuses::SHIPPED,
        &[
            &|rig| rig.cycles(2),
            &|rig| rig.store(CLKPR, 0),
            &|rig| rig.store(CLKPR, 0x80),
            &|rig| rig.store(CLKPR, 0),
            &|rig| rig.cycles(2),
            &|rig| {
                rig.store(CLKPR, 0x80);
                rig.store(CLKPR, 8);
            },
            &|rig| rig.cycles(2),
        ],
    );
}

#[test]
fn four_cycles_for_the_second_store() {
    let fuses = Fuses {
        low: 0xFF,
        ..Fuses::SHIPPED
    };
    hold(
        KEY,
        fuses,
        &[
            &|rig| {
                rig.store(CLKPR, 0x80);
                rig.cycles(3);
            },
            &|rig| rig.store(CLKPR, 1),
            &|rig| {
                rig.store(CLKPR, 0x80);
                rig.cycles(4);
            },
            &|rig| rig.store(CLKPR, 2),
            &|rig| {
                rig.store(MCUCR, 1);
                rig.store(MCUCR, 2);
            },
            &|rig| {
                rig.store(MCUCR, 1);
                rig.cycles(4);
                rig.store(MCUCR, 0);
            },
            &|rig| rig.store(MCUCR, 0x10),
        ],
    );
}

#[test]
fn to_sleep_and_to_wake() {
    let fuses = Fuses {
        low: 0xE0,
        high: 0xD9,
        extended: 0xFD,
    };
    hold(
        SLEEP,
        fuses,
        &[
            &|rig| {
                rig.store(SMCR, 4);
                rig.sleep();
            },
            &|rig| {
                rig.store(SMCR, 5);
                rig.sleep();
            },
            &|rig| {
                rig.store(MCUCR, 0x60);
                rig.store(MCUCR, 0x40);
            },
            &Rig::sleep,
            &|rig| rig.cycles(3),
            &Rig::sleep,
        ],
    );
}

/// The rows of Tables 9-4 and 9-6, by CKSEL0 and SUT1 to SUT0: the start from power-down, and the milliseconds after a
/// reset.
const CRYSTAL: [(u8, u8, u32, f64); 8] = [
    (0, 0b00, 258, 4.1),
    (0, 0b01, 258, 65.0),
    (0, 0b10, 1024, 0.0),
    (0, 0b11, 1024, 4.1),
    (1, 0b00, 1024, 65.0),
    (1, 0b01, 16 * 1024, 0.0),
    (1, 0b10, 16 * 1024, 4.1),
    (1, 0b11, 16 * 1024, 65.0),
];

/// All 256 values of the low byte, with and without a pin for the reset.
#[test]
fn every_low_fuse_byte() {
    for (low, has_pin) in (0..=255).flat_map(|low| [(low, true), (low, false)]) {
        let fuses = Fuses {
            low,
            high: if has_pin { 0xD9 } else { 0x59 },
            extended: 0xFF,
        };
        let (choice, slowly) = (low & 15, low >> 4 & 3);
        // Tables 9-9, 9-12, 9-14 and 9-16. The last row is reserved, and the choice of the model.
        let others = [0.0, 4.1, 65.0, 65.0][usize::from(slowly)];
        let inside = if has_pin || others > 0.0 { others } else { 4.1 };
        let crystal = || {
            let row = CRYSTAL
                .iter()
                .find(|row| (row.0, row.1) == (choice & 1, slowly))
                .unwrap();
            (row.2, 14, row.3)
        };
        let (source, (start, more, millis)) = match choice {
            0b1000..=0b1111 => (Some(Source::Crystal), crystal()),
            0b0110 | 0b0111 => (Some(Source::FullSwing), crystal()),
            0b0101 => (Some(Source::Watch), (32 * 1024, 4, others)),
            0b0100 => (Some(Source::Watch), (1024, 4, others)),
            0b0011 => (Some(Source::Slow), (6, 14, inside)),
            0b0010 => (Some(Source::Calibrated), (6, 14, inside)),
            0b0000 => (Some(Source::External), (6, 14, others)),
            _ => (None, (6, 14, others)),
        };
        let watchdog = if millis == 4.1 {
            512
        } else if millis == 65.0 {
            8 * 1024
        } else {
            0
        };
        assert_eq!(
            (fuses.source(), fuses.start()),
            (source, start),
            "{low:#04x}"
        );
        let wanted = Delay {
            cycles: start + more,
            watchdog,
            microseconds: 0,
        };
        assert_eq!(fuses.after_a_reset(), wanted, "{low:#04x}, {has_pin}");
        assert_eq!(fuses.give_the_clock(), low & 0x40 == 0);
        let mut clock = Clock::new(fuses, 0);
        assert_eq!(clock.read(CLKPR), Some(if low & 0x80 == 0 { 3 } else { 0 }));
        assert_eq!(clock.fuses(), fuses);
    }
}

/// BODLEVEL at 7 is no watch over the supply, and the bits above it are no fuses.
#[test]
fn every_extended_fuse_byte() {
    for extended in 0..=255 {
        let fuses = Fuses {
            extended,
            ..Fuses::SHIPPED
        };
        assert_eq!(
            fuses.watch_the_supply(),
            extended % 8 != 7,
            "{extended:#04x}"
        );
        assert_eq!(Clock::new(fuses, 0).watches_the_supply(), extended % 8 != 7);
    }
}

/// The rows of Table 10-1 as they are printed there: the clocks of the devices, of the converter and of timer 2, the
/// source, and what wakes the chip: pins, address, timer 2, memories, converter, watchdog and the others. A `2` is for a
/// timer 2 with a clock of its own.
const TABLE: [(u8, &str, &str); 6] = [
    (0, "XXXX", "XXXXXXX"),
    (1, "-X2X", "XX2XXX-"),
    (2, "----", "XX---X-"),
    (3, "--X-", "XXX--X-"),
    (6, "---X", "XX---X-"),
    (7, "--XX", "XXX--X-"),
];

#[test]
fn every_way_to_sleep() {
    use Cause::{Address, Converter, Memory, Other, Pins, Timer2, Watchdog};
    let causes = [Pins, Address, Timer2, Memory, Converter, Watchdog, Other];
    for select in 0..8 {
        let mut rig = Rig::new(Fuses::SHIPPED);
        rig.store(SMCR, select << 1 | 1);
        let mode = rig.clock.sleep();
        let Some((_, runs, wakes)) = TABLE.iter().find(|row| row.0 == select) else {
            assert_eq!(mode, None);
            continue;
        };
        let mode = mode.unwrap();
        for is_apart in [false, true] {
            let mark = |text: &str, at| match text.as_bytes()[at] {
                b'X' => true,
                b'2' => is_apart,
                _ => false,
            };
            let running = mode.running(is_apart);
            assert_eq!(
                [running.devices, running.converter, running.timer2],
                [0, 1, 2].map(|at| mark(runs, at)),
                "{mode:?}"
            );
            // In power-save the source runs if timer 2 needs it, says the text.
            assert_eq!(
                running.source,
                mark(runs, 3) || select == 3 && !is_apart,
                "{mode:?}"
            );
            for (at, cause) in causes.iter().enumerate() {
                assert_eq!(
                    mode.ends_with(*cause, is_apart),
                    mark(wakes, at),
                    "{mode:?}, {cause:?}"
                );
            }
        }
    }
}

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }
}

/// Random stores. What each register reads is told from the list of the stores before it, with the cycle of each.
#[test]
fn any_program() {
    let mut random = Random(0x1357_9BDF);
    let mut changes = [0; 5];
    for _ in 0..300 {
        let mut rig = Rig::new(Fuses::SHIPPED);
        let (mut divide, mut control, mut plain) = (3, 0, [0, 0, 0x80]);
        // The cycles until which each bit is there.
        let (mut divide_key, mut vectors_key, mut supply_key, mut supply) = (0, 0, 0, 0);
        let mut length = 8;
        let mut holds = 0;
        for now in 1..=200_u32 {
            let next = if divide <= 8 { 1 << divide } else { length };
            let store = (random.below(3) != 0).then(|| {
                let data = [0x80, 0x81, 0x00, 0x05, 0x0C, 0x61, 0x40, 0x12, 0x01, 0x71]
                    [random.below(10) as usize];
                let at = [CLKPR, CLKPR, MCUCR, MCUCR, SMCR, PRR, OSCCAL][random.below(7) as usize];
                (
                    at,
                    if random.below(8) == 0 {
                        random.below(256) as u8
                    } else {
                        data
                    },
                )
            });
            if let Some((at, data)) = store {
                rig.clock.write(at, data, ALL).unwrap();
            }
            assert_eq!(rig.clock.cycle(), length, "cycle {now}");
            length = next;
            match store {
                Some((CLKPR, 0x80)) if divide_key < now => divide_key = now + 4,
                Some((CLKPR, data)) if data < 0x80 && divide_key >= now => {
                    (divide, divide_key) = (data & 15, now);
                    changes[0] += 1;
                }
                Some((MCUCR, data)) => {
                    control = control & 2 | data & 0x10;
                    if data & 1 != 0 {
                        vectors_key = now + 4;
                    } else if vectors_key >= now {
                        control = data & 0x12;
                        (vectors_key, holds) = (now, now);
                        changes[1] += 1;
                    }
                    if data & 0x60 == 0x60 {
                        supply_key = now + 4;
                    } else if data & 0x40 != 0 && supply_key >= now {
                        (supply_key, supply) = (now, now + 3);
                        changes[2] += 1;
                    }
                }
                Some((SMCR, data)) => plain[0] = data & 0x0F,
                Some((PRR, data)) => plain[1] = data & 0xEF,
                Some((OSCCAL, data)) => plain[2] = data,
                _ => {}
            }
            // The next cycle sees a bit until its last one.
            let bit = |until: u32, bit: u8| if until > now { bit } else { 0 };
            assert_eq!(
                rig.clock.read(CLKPR),
                Some(divide | bit(divide_key, 0x80)),
                "cycle {now}"
            );
            let wanted = control | bit(vectors_key, 1) | bit(supply_key, 0x20) | bit(supply, 0x40);
            assert_eq!(rig.clock.read(MCUCR), Some(wanted), "cycle {now}");
            assert_eq!(
                [SMCR, PRR, OSCCAL].map(|at| rig.clock.read(at).unwrap()),
                plain
            );
            assert_eq!(rig.clock.turns_pull_ups_off(), control & 0x10 != 0);
            assert_eq!(rig.clock.moves_the_vectors(), control & 2 != 0);
            let is_held = rig.clock.holds_interrupts();
            assert_eq!(is_held, vectors_key > now || holds == now, "cycle {now}");
            changes[3] += u32::from(is_held);
            changes[4] += u32::from(divide > 8);
        }
    }
    assert!(changes.iter().all(|count| *count > 100), "{changes:?}");
}

/// After a reset only the fuses and the byte of the factory are left.
#[test]
fn a_reset() {
    let mut rig = Rig::new(Fuses::SHIPPED);
    let fresh = rig.clock.clone();
    rig.store(CLKPR, 0x80);
    rig.store(CLKPR, 1);
    for (at, data) in [
        (MCUCR, 0x71),
        (MCUCR, 0x52),
        (PRR, 0xFF),
        (OSCCAL, 1),
        (SMCR, 5),
        (CLKPR, 0x80),
    ] {
        rig.store(at, data);
    }
    rig.clock.sleep();
    rig.clock.write(OSCCAL, 7, ALL).unwrap();
    rig.clock.reset();
    assert_eq!(rig.clock, fresh);
}

/// A chip that is awake does not wake up.
#[test]
fn nothing_to_wake() {
    let mut clock = Clock::new(
        Fuses {
            low: 0xFF,
            ..Fuses::SHIPPED
        },
        0,
    );
    assert_eq!((clock.asleep(), clock.wake()), (None, Delay::default()));
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, || Clock::new(Fuses::SHIPPED, 0));
}
