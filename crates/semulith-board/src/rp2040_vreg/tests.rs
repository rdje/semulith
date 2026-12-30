//! The supply and the reset of the chip against their dossier's expected reads, against its table of registers, and
//! against a second account of the rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const POWER: &str =
    include_str!("../../../../profiles/rp2040-vreg-lab-v0/expectations/power.expected.sexp");
const REGULATOR: &str =
    include_str!("../../../../profiles/rp2040-vreg-lab-v0/expectations/regulator.expected.sexp");
const REASONS: &str =
    include_str!("../../../../profiles/rp2040-vreg-lab-v0/expectations/reasons.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-vreg-lab-v0/registers.sexp");

fn at(name: &str) -> u64 {
    let row = REGISTERS
        .lines()
        .find(|row| row.contains(&format!("(id \"{name}\")")));
    let digits = row
        .unwrap()
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

fn load(supply: &mut Supply, offset: u64) -> u32 {
    supply.load(offset, W).unwrap() as u32
}

fn store(supply: &mut Supply, offset: u64, data: u32) {
    supply.store(offset, W, data.into()).unwrap();
}

/// A core that hangs on the regulator has so many millivolts now.
fn volt(supply: &mut Supply, millivolts: u32) {
    supply.set_core(millivolts);
    supply.set_output(millivolts);
}

/// A chip that has just started.
fn started() -> Supply {
    let mut supply = Supply::new();
    volt(&mut supply, 1100);
    supply.advance(3_001);
    assert!(!supply.is_held());
    supply
}

type Act<'a> = &'a dyn Fn(&mut Supply);

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut supply: Supply, stimulus: &[Act<'_>]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut supply);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let signal = match (*name, supply.output()) {
                ("held", _) => Some(u32::from(supply.is_held()).to_string()),
                ("output", Output::Regulated(millivolts)) => Some(millivolts.to_string()),
                ("output", Output::Released) => Some("released".into()),
                ("output", Output::Grounded) => Some("grounded".into()),
                _ => None,
            };
            if let Some(signal) = signal {
                assert_eq!(signal, *value, "step {}: {name}", index + 1);
                continue;
            }
            let found = load(&mut supply, at(name));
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
fn a_power_up_and_a_brown_out() {
    let lasts = |millivolts: u32, nanoseconds: u64| {
        move |supply: &mut Supply| {
            volt(supply, millivolts);
            supply.advance(nanoseconds);
        }
    };
    hold(
        POWER,
        Supply::new(),
        &[
            &|supply| supply.advance(1_000_000),
            &lasts(1100, 3_000),
            &|supply| supply.advance(1),
            &|supply| {
                supply.advance(100_000);
                volt(supply, 850);
                supply.advance(3_000);
            },
            &|supply| supply.advance(1),
            &|supply| {
                volt(supply, 1100);
                supply.advance(4_000);
                store(supply, BOD, 0x90);
            },
            &lasts(800, 1_000_000_000),
        ],
    );
}

#[test]
fn the_regulator_and_its_status() {
    let gives = |millivolts: u32| move |supply: &mut Supply| supply.set_output(millivolts);
    let selects = |data: u32| move |supply: &mut Supply| store(supply, VREG, data);
    hold(
        REGULATOR,
        Supply::new(),
        &[
            &gives(989),
            &gives(990),
            &gives(957),
            &gives(956),
            &gives(989),
            &|supply| {
                supply.set_output(1100);
                store(supply, VREG, 0xF1);
            },
            &gives(1300),
            &selects(0x51),
            &selects(0x73),
            &selects(0x72),
        ],
    );
}

#[test]
fn why_the_chip_has_started() {
    hold(
        REASONS,
        started(),
        &[
            &|supply| supply.set_run(false),
            &|supply| supply.set_run(true),
            &|supply| {
                supply.set_rescue(true);
                assert!(supply.is_held());
                supply.set_rescue(false);
            },
            &|supply| store(supply, CHIP_RESET, 0),
            &|supply| store(supply, CHIP_RESET, 0x100_0000),
        ],
    );
}

/// All codes against the two tables of the data sheet, as they are printed there.
#[test]
fn the_tables_of_voltages() {
    let regulator = [
        800, 800, 800, 800, 800, 800, 850, 900, 950, 1000, 1050, 1100, 1150, 1200, 1250, 1300,
    ];
    let detection = [
        473, 516, 559, 602, 645, 688, 731, 774, 817, 860, 903, 946, 989, 1032, 1075, 1118,
    ];
    for code in 0..16 {
        assert_eq!(
            (volts(code), threshold(code)),
            (regulator[code as usize], detection[code as usize])
        );
    }
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % end as u64) as usize
    }

    fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.below(list.len())]
    }
}

/// The rules told another way: a clock that counts every nanosecond, and the times at which things happen.
struct Told {
    now: u64,
    core: u32,
    is_low: bool,
    is_rescued: bool,
    is_powered: bool,
    /// How many nanoseconds in a row have been good before the start, or bad after it.
    count: u64,
    /// When the detection wakes, and whether it is on.
    wakes: u64,
    is_on: bool,
    /// The threshold that counts, and those to come.
    threshold: u32,
    coming: Vec<(u64, u32)>,
    /// Every cause that has held the chip since it last ran.
    causes: Vec<u32>,
    history: u32,
}

impl Told {
    fn clears(&mut self, sleeps: u64) {
        self.is_on = true;
        self.threshold = 860;
        self.coming.clear();
        self.wakes = self.now + sleeps;
        self.count = 0;
    }

    fn look(&mut self) {
        for (is_true, bit) in [
            (!self.is_powered, 1 << 8),
            (self.is_low, 1 << 16),
            (self.is_rescued, 1 << 20),
        ] {
            if is_true && !self.causes.contains(&bit) {
                if self.causes.iter().all(|other| *other > bit) {
                    self.clears(if bit == 1 << 8 { 55_000 } else { 35_000 });
                }
                self.causes.push(bit);
            }
        }
        if self.is_powered && !self.is_low && !self.is_rescued && !self.causes.is_empty() {
            let first = *self.causes.iter().min().unwrap();
            self.history = first | if first == 1 << 20 { 1 << 24 } else { 0 };
            self.causes.clear();
        }
    }

    fn nanosecond(&mut self) {
        let is_counted = if self.is_powered {
            self.is_on && self.now >= self.wakes && self.core < self.threshold
        } else {
            self.core > 957
        };
        self.now += 1;
        self.count = if is_counted { self.count + 1 } else { 0 };
        if self.count > 3_000 {
            self.is_powered = !self.is_powered;
            self.count = 0;
            self.look();
            self.wakes = if self.is_powered {
                self.now + 55_000
            } else {
                self.wakes
            };
        }
        while self
            .coming
            .first()
            .is_some_and(|(when, _)| *when <= self.now)
        {
            self.threshold = self.coming.remove(0).1;
        }
    }
}

#[test]
fn a_supply_that_jumps_beside_a_second_account() {
    let mut dice = Dice(0x5EED_0B0D_0957);
    let mut supply = Supply::new();
    let mut told = Told {
        now: 0,
        core: 0,
        is_low: false,
        is_rescued: false,
        is_powered: false,
        count: 0,
        wakes: 0,
        is_on: true,
        threshold: 860,
        coming: Vec::new(),
        causes: vec![1 << 8],
        history: 0,
    };
    let (mut starts, mut code) = ([0; 3], 9);
    for step in 0..6_000 {
        match dice.below(8) {
            0..=3 => {
                told.core =
                    dice.of(&[0, 600, 730, 731, 859, 860, 957, 958, 1100, 1100, 1100, 1100]);
                supply.set_core(told.core);
            }
            4 if dice.below(4) == 0 => {
                told.is_low ^= true;
                supply.set_run(!told.is_low);
                told.look();
            }
            5 if dice.below(4) == 0 => {
                told.is_rescued ^= true;
                supply.set_rescue(told.is_rescued);
                told.look();
            }
            6 if told.causes.is_empty() => {
                // a program changes the detection, more often its threshold
                code = if told.threshold == 860 && told.coming.is_empty() {
                    9
                } else {
                    code
                };
                let (next, is_on) = (dice.of(&[6, 9, 9]), dice.below(4) > 0);
                store(&mut supply, BOD, next << 4 | u32::from(is_on));
                if is_on && !told.is_on {
                    told.wakes = told.now + 35_000;
                }
                told.is_on = is_on;
                if next != code {
                    told.coming = vec![(told.now + 20_000, 473 + 43 * next)];
                    code = next;
                }
                let is_bad = told.is_on && told.now >= told.wakes && told.core < told.threshold;
                told.count = if is_bad { told.count } else { 0 };
            }
            _ => {}
        }
        let lasts = dice.of(&[1, 1_499, 1_500, 2_999, 3_000, 3_001, 5_000, 20_000]);
        supply.advance(lasts);
        for _ in 0..lasts {
            told.nanosecond();
        }
        assert_eq!(supply.is_held(), !told.causes.is_empty(), "step {step}");
        let history = load(&mut supply, CHIP_RESET);
        assert_eq!(history, told.history, "step {step}");
        if told.causes.is_empty() {
            starts[[8, 16, 20]
                .iter()
                .position(|bit| history >> bit & 1 != 0)
                .unwrap()] += 1;
        }
    }
    assert!(
        starts.iter().all(|count| *count > 50),
        "the causes are uneven: {starts:?}"
    );
}

/// Time in one piece and in pieces of a nanosecond is the same.
#[test]
fn time_in_pieces() {
    for core in [700, 860, 1100] {
        let (mut whole, mut pieces) = (started(), started());
        for supply in [&mut whole, &mut pieces] {
            store(supply, BOD, 0x61);
            volt(supply, core);
        }
        whole.advance(80_000);
        (0..80_000).for_each(|_| pieces.advance(1));
        assert_eq!(whole, pieces);
        assert_eq!(whole.is_held(), core == 700);
    }
}

/// The chip is held after exactly so many nanoseconds.
fn falls_after(supply: &mut Supply, nanoseconds: u64, why: &str) {
    supply.advance(nanoseconds - 1);
    assert!(!supply.is_held(), "{why}: too early");
    supply.advance(1);
    assert!(supply.is_held(), "{why}: too late");
}

/// Each delay of the detection to the nanosecond. A core that is too low has to be so for 3,001 of them.
#[test]
fn the_delays_of_the_detection() {
    let mut supply = started();
    volt(&mut supply, 700);
    falls_after(&mut supply, 55_000 + 3_001, "after a start");
    let awake = || {
        let mut supply = started();
        supply.advance(100_000);
        supply
    };
    let mut supply = awake();
    volt(&mut supply, 900);
    store(&mut supply, BOD, 0xB1);
    falls_after(&mut supply, 20_000 + 3_001, "a new threshold");
    // The same threshold once more is not a new one.
    let mut supply = awake();
    volt(&mut supply, 900);
    store(&mut supply, BOD, 0xB1);
    supply.advance(10_000);
    store(&mut supply, BOD, 0xB1);
    falls_after(&mut supply, 10_000 + 3_001, "the threshold written twice");
    let mut supply = awake();
    store(&mut supply, BOD, 0x90);
    volt(&mut supply, 700);
    supply.advance(100_000);
    store(&mut supply, BOD, 0x91);
    falls_after(&mut supply, 35_000 + 3_001, "switched on");
    let mut supply = awake();
    volt(&mut supply, 700);
    supply.reset();
    falls_after(&mut supply, 35_000 + 3_001, "a reset by the sequence");
}

/// Between 87% and 90% the status stays as it is, but a higher voltage has to be reached first.
#[test]
fn a_higher_voltage_has_to_be_reached() {
    for (selection, given, is_regulated) in [
        // 1010 mV are 91.8% of 1100 mV, 87.8% of 1150 mV and 96.2% of 1050 mV
        (0xB1, 1010, true),
        (0xC1, 1010, false),
        (0xA1, 1010, true),
        (0xC1, 1035, true),
    ] {
        let mut supply = started();
        supply.set_output(1010);
        store(&mut supply, VREG, selection);
        supply.set_output(given);
        assert_eq!(
            load(&mut supply, VREG) & ROK != 0,
            is_regulated,
            "{selection:#x} at {given}"
        );
    }
}

/// After a new start of the power-on state machine only its own registers are new.
#[test]
fn a_new_start_of_the_sequence() {
    let mut supply = started();
    store(&mut supply, VREG, 0xF1);
    store(&mut supply, BOD, 0x60);
    store(&mut supply, 0xC, 0);
    supply.reset();
    let read = [VREG, BOD, CHIP_RESET].map(|offset| load(&mut supply, offset));
    assert_eq!(read, [0x10B1, 0x91, 0x100]);
    assert_eq!(supply.off_map(), 1);
}

#[test]
fn single_bits_of_every_register() {
    single_bits_of_each(started, &[(VREG, 0xF3), (BOD, 0xF1)]);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Supply::new);
}
