//! The power-on state machine against its dossier's expected reads, against its table of registers, and against a
//! second account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const START: &str =
    include_str!("../../../../profiles/rp2040-psm-lab-v0/expectations/start.expected.sexp");
const WATCHDOG: &str =
    include_str!("../../../../profiles/rp2040-psm-lab-v0/expectations/watchdog.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-psm-lab-v0/registers.sexp");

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

fn load(psm: &mut Psm, offset: u64) -> u32 {
    psm.load(offset, W).unwrap() as u32
}

fn store(psm: &mut Psm, offset: u64, data: u32) {
    psm.store(offset, W, data.into()).unwrap();
}

/// A chip that has started.
fn ready() -> Psm {
    let mut psm = Psm::new();
    psm.advance(10, true);
    assert_eq!(psm.out(), PARTS);
    psm
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut psm: Psm, stimulus: &[&dyn Fn(&mut Psm)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut psm);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = load(&mut psm, at(name));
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
fn the_start_of_the_chip() {
    let cycle = |psm: &mut Psm| psm.advance(1, true);
    let mut stimulus: Vec<&dyn Fn(&mut Psm)> = vec![&|psm| psm.advance(100, false)];
    stimulus.extend([&cycle as &dyn Fn(&mut Psm); 8]);
    hold(START, Psm::new(), &stimulus);
}

#[test]
fn what_a_program_and_the_watchdog_reset() {
    let fires = |parts: u32| {
        move |psm: &mut Psm| {
            store(psm, WDSEL, parts);
            psm.fire();
        }
    };
    hold(
        WATCHDOG,
        ready(),
        &[
            &|psm| store(psm, FRCE_OFF + 0x2000, PROC1),
            &|psm| {
                store(psm, FRCE_OFF + 0x3000, PROC1);
                psm.advance(10, false);
            },
            &fires(0x1_FFFC),
            &|psm| psm.advance(10, false),
            &fires(XIP),
        ],
    );
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % u64::from(end)) as u32
    }
}

/// The rules told another way: each part has a place in the sequence, and looks at the parts of the place before.
struct Told {
    on: u32,
    off: u32,
    selected: u32,
    is_out: [bool; 17],
    has_swung: bool,
}

impl Told {
    /// By the number of its bit, when a part comes.
    const PLACES: [u32; 17] = [0, 1, 2, 3, 7, 6, 6, 6, 6, 6, 6, 6, 5, 4, 8, 8, 8];

    fn is_done(&self, part: usize) -> bool {
        self.is_out[part] && (part > 0 || self.has_swung)
    }

    fn may_leave(&self, part: usize) -> bool {
        (0..17).all(|other| Self::PLACES[other] + 1 != Self::PLACES[part] || self.is_done(other))
    }

    /// One look at every part, in the order of the sequence.
    fn look(&mut self, may_leave: &dyn Fn(usize) -> bool) {
        let mut order: Vec<usize> = (0..17).collect();
        order.sort_by_key(|part| Self::PLACES[*part]);
        for part in order {
            let stays = self.is_out[part] || may_leave(part);
            self.is_out[part] = match (self.off >> part & 1, self.on >> part & 1) {
                (1, _) => false,
                (_, 1) => true,
                _ => stays && self.may_leave(part),
            };
            self.has_swung &= self.is_out[0];
        }
    }

    fn cycle(&mut self, is_stable: bool) {
        self.has_swung |= is_stable && self.is_out[0];
        let before: Vec<bool> = (0..17).map(|part| self.may_leave(part)).collect();
        self.look(&|part| before[part]);
    }
}

#[test]
fn random_steps_beside_a_second_account() {
    let mut dice = Dice(0x5EED_0FF0_0757);
    for round in 0..300 {
        let mut psm = Psm::new();
        let mut told = Told {
            on: 0,
            off: 0,
            selected: 0,
            is_out: [false; 17],
            has_swung: false,
        };
        for step in 0..200 {
            // a few parts, or none
            let parts = (0..dice.below(3)).fold(0, |parts, _| parts | 1 << dice.below(17));
            match dice.below(12) {
                0 => {
                    store(&mut psm, FRCE_ON, parts);
                    told.on = parts;
                    told.look(&|_| false);
                }
                1 | 2 => {
                    store(&mut psm, FRCE_OFF, parts);
                    told.off = parts;
                    told.look(&|_| false);
                }
                3 => {
                    store(&mut psm, WDSEL, parts);
                    told.selected = parts;
                }
                4 => {
                    psm.fire();
                    (0..17).for_each(|part| told.is_out[part] &= told.selected >> part & 1 == 0);
                    told.look(&|_| false);
                }
                _ => {}
            }
            let (cycles, is_stable) = (dice.below(5), dice.below(3) > 0);
            psm.advance(cycles.into(), is_stable);
            (0..cycles).for_each(|_| told.cycle(is_stable));
            let out = (0..17).fold(0, |out, part| out | u32::from(told.is_out[part]) << part);
            let done = if told.has_swung { out } else { out & !1 };
            assert_eq!(
                (psm.out(), load(&mut psm, DONE)),
                (out, done),
                "round {round}, step {step}"
            );
        }
    }
}

/// Many cycles at once end where one after another do, and a machine that rests does so at once.
#[test]
fn a_machine_that_rests() {
    let mut psm = Psm::new();
    psm.advance(u64::MAX, false);
    assert_eq!((psm.out(), load(&mut psm, DONE)), (ROSC, 0));
    psm.advance(u64::MAX, true);
    assert_eq!((psm.out(), load(&mut psm, DONE)), (PARTS, PARTS));
    // after a reset of the chip only the count is left that no program sees
    store(&mut psm, 0x10, 1);
    store(&mut psm, WDSEL, 5);
    psm.reset();
    assert_eq!(psm.off_map(), 1);
    assert_eq!(
        psm,
        Psm {
            off_map: 1,
            ..Psm::new()
        }
    );
}

#[test]
fn single_bits_of_every_register() {
    single_bits_of_each(
        Psm::new,
        &[(FRCE_ON, PARTS), (FRCE_OFF, PARTS), (WDSEL, PARTS)],
    );
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Psm::new);
}
