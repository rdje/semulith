//! The prescaler against its dossier's expected counts, against its table of registers, and against divisions and a
//! list of edges.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const RATES: &str = include_str!(
    "../../../../profiles/atmega328p-prescaler-lab-v0/expectations/rates.expected.sexp"
);
const HELD: &str = include_str!(
    "../../../../profiles/atmega328p-prescaler-lab-v0/expectations/held.expected.sexp"
);
const PINS: &str = include_str!(
    "../../../../profiles/atmega328p-prescaler-lab-v0/expectations/pins.expected.sexp"
);
const TIMER2: &str = include_str!(
    "../../../../profiles/atmega328p-prescaler-lab-v0/expectations/timer2.expected.sexp"
);
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-prescaler-lab-v0/registers.sexp");

/// The prescaler with two timers that count.
#[derive(Clone, Default)]
struct Rig {
    block: Prescaler,
    choices: [u8; 2],
    counts: [u32; 2],
    resets: u32,
}

impl Rig {
    fn run(&mut self, cycles: u32) {
        for _ in 0..cycles {
            let ticks = self.block.cycle();
            for (timer, count) in self.counts.iter_mut().enumerate() {
                *count += u32::from(ticks.of(timer as u32, self.choices[timer]));
            }
            self.resets += u32::from(ticks.resets_timer2);
        }
    }

    /// A store and its cycle, in which the timers are not looked at.
    fn store(&mut self, data: u8) {
        self.block.write(GTCCR, data, ALL).unwrap();
        self.resets += u32::from(self.block.cycle().resets_timer2);
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut rig: Rig, stimulus: &[&dyn Fn(&mut Rig)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        (rig.counts, rig.resets) = ([0; 2], 0);
        act(&mut rig);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "gtccr" => rig.block.read(GTCCR).unwrap().into(),
                "timer0" => rig.counts[0],
                "timer1" => rig.counts[1],
                "reset2" => u32::from(rig.resets != 0),
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(found & mask, bits, "step {}: {name} is {found}", index + 1);
        }
    }
}

#[test]
fn the_rates() {
    let with = |choices| {
        move |rig: &mut Rig, cycles| {
            rig.choices = choices;
            rig.run(cycles);
        }
    };
    hold(
        RATES,
        Rig::default(),
        &[
            &|rig| with([1, 0])(rig, 10),
            &|rig| with([2, 3])(rig, 640),
            &|rig| with([4, 5])(rig, 4096),
        ],
    );
}

#[test]
fn held_and_let_go() {
    let rig = Rig {
        choices: [2, 3],
        ..Rig::default()
    };
    hold(
        HELD,
        rig,
        &[
            &|rig| rig.store(0x01),
            &|rig| {
                rig.store(0x81);
                rig.run(200);
            },
            &|rig| {
                rig.store(0);
                rig.run(64);
            },
        ],
    );
}

#[test]
fn the_edges_of_the_pins() {
    let go = |rig: &mut Rig, pins, cycles| {
        rig.block.connect(pins);
        rig.run(cycles);
    };
    let rig = Rig {
        choices: [6, 7],
        ..Rig::default()
    };
    hold(
        PINS,
        rig,
        &[
            &|rig| go(rig, 0b11, 2),
            &|rig| rig.run(1),
            &|rig| go(rig, 0, 5),
            &|rig| {
                for _ in 0..10 {
                    go(rig, 0b11, 2);
                    go(rig, 0, 2);
                }
                rig.run(5);
            },
        ],
    );
}

#[test]
fn the_bit_for_timer_2() {
    hold(
        TIMER2,
        Rig::default(),
        &[
            &|rig| rig.store(0x02),
            &|rig| rig.run(5),
            &|rig| {
                rig.block.set_timer2_apart(true);
                rig.store(0x02);
                rig.run(5);
            },
            &|rig| rig.block.timer2_was_reset(),
        ],
    );
}

/// Numbers without a pattern, the same in every run.
fn dice(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state >> 7
}

/// Over any stretch of time the clocks of a rate are the difference of two divisions.
#[test]
fn any_stretch_of_time() {
    let mut state = 0x0135_7924;
    for period in [8, 64, 256, 1024] {
        let choice = [8, 64, 256, 1024]
            .iter()
            .position(|other| *other == period)
            .unwrap() as u8
            + 2;
        let mut rig = Rig::default();
        let mut now = 0;
        for _ in 0..200 {
            let (idle, busy) = (dice(&mut state) % 700, dice(&mut state) % 1500);
            rig.choices = [0, 0];
            rig.run(idle);
            (rig.choices, rig.counts) = ([choice, choice], [0; 2]);
            rig.run(busy);
            let (from, to) = (now + idle, now + idle + busy);
            assert_eq!(
                rig.counts,
                [to / period - from / period; 2],
                "{period}, from {from} to {to}"
            );
            now = to;
        }
    }
}

/// Random pins, with a list of their edges beside the model.
#[test]
fn any_pins() {
    let mut state = 0x7531_0246;
    let mut rig = Rig::default();
    let (mut history, mut edges) = (vec![0_u32; 3], 0);
    for _ in 0..5000 {
        let now = dice(&mut state) & dice(&mut state) & 0b11;
        history.push(now);
        rig.block.connect(now as u8);
        let ticks = rig.block.cycle();
        // The pins in the cycle that ended two cycles ago, and in the one before it.
        let [before, after] = [history[history.len() - 4], history[history.len() - 3]];
        for timer in 0..2 {
            let (was, is) = (before >> timer & 1, after >> timer & 1);
            assert_eq!(
                (ticks.of(timer, 6), ticks.of(timer, 7)),
                (was > is, was < is),
                "{}",
                history.len()
            );
            edges += u32::from(was != is);
        }
    }
    assert!(edges > 1000, "{edges}");
}

/// After a reset only the pins are left.
#[test]
fn a_reset() {
    let mut rig = Rig::default();
    rig.block.connect(0b10);
    rig.run(3);
    let mut fresh = rig.block.clone();
    fresh.count = 0;
    rig.block.set_timer2_apart(true);
    rig.store(0x82);
    rig.run(9);
    rig.block.write(GTCCR, 0x81, ALL).unwrap();
    rig.block.reset();
    assert_eq!(rig.block, fresh);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Prescaler::new);
}
