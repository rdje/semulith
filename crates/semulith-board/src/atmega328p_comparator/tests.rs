//! The comparator against its dossier's expected steps, against its table of registers, and against a list of all
//! answers beside random voltages.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const BATTERY: &str = include_str!(
    "../../../../profiles/atmega328p-comparator-lab-v0/expectations/battery.expected.sexp"
);
const CAPTURE: &str = include_str!(
    "../../../../profiles/atmega328p-comparator-lab-v0/expectations/capture.expected.sexp"
);
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-comparator-lab-v0/registers.sexp");

/// The comparator and its voltages.
struct Wired {
    comparator: Comparator,
    now: Voltages,
}

impl Wired {
    fn new(plus: u32, minus: u32) -> Self {
        let now = Voltages {
            plus,
            minus,
            reference: 1_100_000,
        };
        Self {
            comparator: Comparator::new(),
            now,
        }
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.comparator.cycle(self.now));
    }

    fn store(&mut self, at: u16, data: u8) {
        self.comparator.write(at, data, ALL).unwrap();
        self.cycles(1);
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut wired: Wired, stimulus: &[&dyn Fn(&mut Wired)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut wired);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "acsr" => wired.comparator.read(ACSR).unwrap(),
                "asks" => wired.comparator.requests().into(),
                "capture" => wired.comparator.captures().map_or(2, u8::from),
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                u32::from(found) & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

#[test]
fn a_battery_that_runs_low() {
    let minus = |voltage, cycles| {
        move |wired: &mut Wired| {
            wired.now.minus = voltage;
            wired.cycles(cycles);
        }
    };
    hold(
        BATTERY,
        Wired::new(0, 1_500_000),
        &[
            &|wired| {
                wired.store(ACSR, 0x4B);
                wired.cycles(3);
            },
            &minus(1_000_000, 1),
            &minus(1_000_000, 1),
            &|wired| wired.comparator.taken(),
            &minus(1_500_000, 2),
        ],
    );
}

#[test]
fn the_time_of_a_change() {
    hold(
        CAPTURE,
        Wired::new(2_000_000, 3_000_000),
        &[
            &|wired| wired.cycles(2),
            &|wired| wired.store(ACSR, 4),
            &|wired| {
                wired.now.plus = 4_000_000;
                wired.cycles(1);
            },
            &|wired| wired.cycles(1),
            &|wired| wired.store(ACSR, 0x14),
        ],
    );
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

/// Table 23-2: ACIS, and whether a change to 1 and one to 0 count.
const EDGES: [(u8, bool, bool); 4] = [
    (0, true, true),
    (1, false, false),
    (2, false, true),
    (3, true, false),
];

/// Random voltages and stores beside a list of all answers. ACO is the answer before the last one, and an event is a
/// difference between two that follow each other in the list.
#[test]
fn any_voltages() {
    let mut random = Random(0x1BAD_B002);
    let mut seen = [0; 4];
    for _ in 0..40 {
        let mut wired = Wired::new(0, 0);
        let (mut control, mut cut, mut event) = (0_u8, 0_u8, false);
        let mut answers = Vec::new();
        for _ in 0..2000 {
            if random.below(4) == 0 {
                wired.now = Voltages {
                    plus: random.below(5) * 1_000_000,
                    minus: random.below(5) * 1_000_000,
                    reference: 1_100_000,
                };
            }
            let has_power = control >> 7 == 0;
            let plus = if control >> 6 & 1 != 0 {
                1_100_000
            } else {
                wired.now.plus
            };
            answers.push(has_power && plus > wired.now.minus);
            let mode = usize::from(control & 3);
            let (is_store, mut was_taken) = (random.below(6) == 0, false);
            let (at, data) = (
                if random.below(5) == 0 { DIDR1 } else { ACSR },
                random.below(256) as u8,
            );
            if is_store {
                // Power is rarely off.
                let data = if random.below(4) == 0 {
                    data
                } else {
                    data & 0x7F
                };
                wired.store(at, data);
                if at == ACSR {
                    control = data & 0xCF;
                    event &= data & 0x10 == 0;
                } else {
                    cut = data & 3;
                }
            } else if event && random.below(8) == 0 {
                wired.cycles(1);
                wired.comparator.taken();
                (event, was_taken) = (false, true);
            } else {
                wired.cycles(1);
            }
            let count = answers.len();
            let output = if count == 1 {
                answers[0]
            } else {
                answers[count - 2]
            };
            let before = if count < 3 {
                answers[0]
            } else {
                answers[count - 3]
            };
            let (_, at_rise, at_fall) = EDGES[mode];
            if output != before && if output { at_rise } else { at_fall } && !was_taken {
                event = true;
                seen[mode] += 1;
            }
            let wanted = control | u8::from(output) << 5 | u8::from(event) << 4;
            assert_eq!(
                wired.comparator.read(ACSR),
                Some(wanted),
                "after {count} cycles"
            );
            assert_eq!(wired.comparator.read(DIDR1), Some(cut));
            assert_eq!(wired.comparator.cuts_off(), [cut & 1 != 0, cut & 2 != 0]);
            assert_eq!(wired.comparator.requests(), event && control & 8 != 0);
            assert_eq!(wired.comparator.has_event(), event);
            let captures = (control & 4 != 0).then_some(answers[count - 1]);
            assert_eq!(wired.comparator.captures(), captures);
        }
    }
    assert!(
        seen[0] > 200 && seen[2] > 200 && seen[3] > 200 && seen[1] == 0,
        "{seen:?}"
    );
}

/// A reset forgets a store that has not landed.
#[test]
fn a_reset_before_a_store_lands() {
    let mut wired = Wired::new(0, 0);
    wired.comparator.write(DIDR1, 3, ALL).unwrap();
    wired.comparator.reset();
    wired.cycles(2);
    assert_eq!(wired.comparator.read(DIDR1), Some(0));
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Comparator::new);
}
