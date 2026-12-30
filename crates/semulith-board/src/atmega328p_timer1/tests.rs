//! Timer 1 against its dossier's expected counts, against its table of registers, against whole rounds that are drawn
//! here from the sentences of the data sheet about each mode, and against the edges in a list of all samples.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const BYTES: &str =
    include_str!("../../../../profiles/atmega328p-timer1-lab-v0/expectations/bytes.expected.sexp");
const FAST: &str =
    include_str!("../../../../profiles/atmega328p-timer1-lab-v0/expectations/fast.expected.sexp");
const PHASE: &str =
    include_str!("../../../../profiles/atmega328p-timer1-lab-v0/expectations/phase.expected.sexp");
const CAPTURE: &str = include_str!(
    "../../../../profiles/atmega328p-timer1-lab-v0/expectations/capture.expected.sexp"
);
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-timer1-lab-v0/registers.sexp");

/// A timer, what was read last, and the cycles that have passed.
#[derive(Default)]
struct Bench {
    block: Timer,
    data: u8,
    cycles: u32,
}

impl Bench {
    /// A store and its cycle, in which the timer has no clock.
    fn store(&mut self, at: u16, data: u8) {
        self.block.write(at, data, ALL).unwrap();
        self.block.cycle(false);
    }

    fn word(&mut self, at: u16, value: u16) {
        self.store(at + 1, (value >> 8) as u8);
        self.store(at, value as u8);
    }

    fn mode(&mut self, mode: u8, actions: u8) {
        self.store(TCCR1B, mode >> 2 << 3);
        self.store(TCCR1A, actions | mode & 0b11);
    }

    fn clocks(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle(true));
    }

    /// Cycles of the chip. The timer counts with the end of every eighth.
    fn pass(&mut self, count: u32) {
        for _ in 0..count {
            self.cycles += 1;
            self.block.cycle(self.cycles.is_multiple_of(8));
        }
    }
}

/// Replay `file`: `begin` comes before the first step. Each step does its own thing, and then everything that it names
/// is looked at.
fn hold(file: &str, begin: impl Fn(&mut Bench), stimulus: &[&dyn Fn(&mut Bench)]) {
    let mut bench = Bench::default();
    begin(&mut bench);
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut bench);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        let block = &bench.block;
        for (name, value) in step {
            let found = match *name {
                "tcnt1" => block.counter.count(),
                "icr1" => block.captured,
                "ocr1a" => block.counter.compare(0),
                "ocr1b" => block.counter.compare(1),
                "temp" => block.shared.into(),
                "data" => bench.data.into(),
                "tifr1" => block.flags.into(),
                "oc1b" => (block.outputs().to >> 1).into(),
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
fn sixteen_bits_over_eight() {
    hold(
        BYTES,
        |_| {},
        &[
            &|bench| bench.store(0x85, 0x12),
            &|bench| bench.store(0x84, 0x34),
            &|bench| bench.store(0x88, 0x56),
            &|bench| {
                bench.store(0x8B, 0xAB);
                bench.data = bench.block.read(0x84).unwrap();
            },
            &|bench| {
                bench.store(0x80, 0x01);
                bench.store(0x81, 0x08);
                bench.store(0x8B, 0x07);
                bench.store(0x8A, 0x77);
            },
        ],
    );
}

#[test]
fn pulses_with_one_slope() {
    hold(
        FAST,
        |bench| {
            bench.word(OCR1B, 1);
            bench.store(TCCR1A, 0x22);
            bench.store(TCCR1B, 0x18);
            bench.word(ICR1, 4);
        },
        &[
            &|bench| bench.clocks(1),
            &|bench| bench.clocks(1),
            &|bench| bench.clocks(3),
            &|bench| bench.clocks(2),
            &|bench| {
                bench.word(ICR1, 3);
                bench.clocks(2);
            },
        ],
    );
}

#[test]
fn pulses_with_two_slopes() {
    hold(
        PHASE,
        |bench| {
            bench.word(OCR1B, 1);
            bench.store(TCCR1A, 0x20);
            bench.store(TCCR1B, 0x10);
            bench.word(ICR1, 3);
        },
        &[
            &|bench| bench.clocks(3),
            &|bench| {
                bench.word(OCR1B, 2);
                bench.clocks(1);
            },
            &|bench| bench.clocks(1),
            &|bench| bench.clocks(1),
            &|bench| bench.clocks(2),
            &|bench| bench.clocks(1),
        ],
    );
}

#[test]
fn an_input_captures() {
    hold(
        CAPTURE,
        |bench| {
            bench.block.write(TCCR1B, 0x42, ALL).unwrap();
        },
        &[
            &|bench| bench.pass(16),
            &|bench| {
                bench.block.connect(true);
                bench.pass(2);
            },
            &|bench| bench.pass(2),
            &|bench| {
                bench.block.write(TIFR1, 0x20, ALL).unwrap();
                bench.block.connect(false);
                bench.pass(12);
            },
            &|bench| {
                bench.block.write(TCCR1B, 0xC2, ALL).unwrap();
                bench.block.connect(true);
                bench.pass(3);
                bench.block.connect(false);
                bench.pass(5);
            },
            &|bench| {
                bench.block.connect(true);
                bench.pass(6);
            },
            &|bench| bench.pass(2),
        ],
    );
}

/// The modes with two slopes, and those where TOP is OCR1A or ICR1.
const DUAL: [u8; 7] = [1, 2, 3, 8, 9, 10, 11];
const OF_FIRST: [u8; 4] = [4, 9, 11, 15];
const OF_CAPTURE: [u8; 4] = [8, 10, 12, 14];

/// Whether an output with 2 in its bits is high at place `at` of a round, by what the data sheet says of the width of
/// a pulse: one clock more than the compare value, or twice the compare value around 0.
fn is_high(mode: u8, compare: u16, at: usize, length: usize) -> bool {
    let (compare, before) = (usize::from(compare), length - at);
    if DUAL.contains(&mode) {
        compare != 0 && (at <= compare || before < compare)
    } else {
        at <= compare
    }
}

/// Every mode, with every small TOP where a register has it: the counter, both outputs and the flags, clock by clock
/// through two rounds.
#[test]
fn whole_rounds() {
    let mut seen = 0;
    for (mode, top) in [
        (1, 0xFF),
        (2, 0x1FF),
        (3, 0x3FF),
        (5, 0xFF),
        (6, 0x1FF),
        (7, 0x3FF),
        (0, 0xFFFF),
    ] {
        for compare in [[0, top], [1, top - 1], [100, 2], [top, 100]] {
            seen += (0..4)
                .map(|action| one_program(mode, top, compare, action))
                .sum::<u32>();
        }
    }
    for top in [1, 2, 3, 6] {
        for second in 0..=top {
            for action in 0..4 {
                seen += OF_FIRST
                    .map(|mode| one_program(mode, top, [top, second], action))
                    .iter()
                    .sum::<u32>();
                for first in 0..=top {
                    seen += OF_CAPTURE
                        .map(|mode| one_program(mode, top, [first, second], action))
                        .iter()
                        .sum::<u32>();
                }
            }
        }
    }
    assert_eq!(
        seen,
        4 * (7 * 4 + 4 * (2 + 3 + 4 + 7) + 4 * (4 + 9 + 16 + 49))
    );
}

fn one_program(mode: u8, top: u16, compare: [u16; 2], action: u8) -> u32 {
    let what = format!("mode {mode} to {top}, {compare:?}, action {action}");
    let mut bench = Bench::default();
    bench.word(OCR1A, compare[0]);
    bench.word(OCR1B, compare[1]);
    if OF_CAPTURE.contains(&mode) {
        bench.mode(12, 0);
        bench.word(ICR1, top);
    }
    bench.mode(mode, action << 6 | action << 4);
    let is_dual = DUAL.contains(&mode);
    let down = if is_dual { 1..top } else { 0..0 };
    let round: Vec<u16> = (0..=top).chain(down.rev()).collect();
    // The values to compare with take effect in the first round.
    bench.clocks(round.len() as u32);
    let has_pulses = !matches!(mode, 0 | 4 | 12);
    let toggles = matches!(mode, 9 | 11 | 14 | 15);
    let mut levels = bench.block.outputs().to;
    for at in 0..2 * round.len() {
        let place = at % round.len();
        let count = round[place];
        assert_eq!(bench.block.counter.count(), count, "{what}, at {at}");
        let connects = |which| action != 0 && (!has_pulses || action > 1 || which == 0 && toggles);
        for (which, compare) in compare.into_iter().enumerate() {
            if has_pulses && action > 1 {
                let high = is_high(mode, compare, place, round.len());
                levels = levels & !(1 << which) | u8::from(high == (action == 2)) << which;
            }
        }
        let wanted = Override {
            pins: u8::from(connects(0)) | u8::from(connects(1)) << 1,
            to: levels,
        };
        assert_eq!(bench.block.outputs(), wanted, "{what}, at {at}");
        bench.block.write(TIFR1, ALL, ALL).unwrap();
        bench.block.cycle(true);
        let matches = [0, 1].map(|which| count == compare[which]);
        let overflows = match mode {
            _ if is_dual => count == 0,
            0 | 4 | 12 => count == 0xFFFF,
            _ => count == top,
        };
        let captures = count == top && OF_CAPTURE.contains(&mode);
        let flags = [overflows, matches[0], matches[1], false, false, captures];
        let flags = flags
            .into_iter()
            .rev()
            .fold(0, |all, is| all << 1 | u8::from(is));
        assert_eq!(bench.block.read(TIFR1), Some(flags), "{what}, after {at}");
        for (which, is_match) in matches.into_iter().enumerate() {
            if is_match && connects(which) && (!has_pulses || action == 1) {
                let bit = 1 << which;
                levels = [levels, levels ^ bit, levels & !bit, levels | bit][usize::from(action)];
            }
        }
    }
    1
}

/// Random inputs. What the edge detector sees is the sample of two cycles ago, or with the noise canceler what the last
/// four equal samples were that ended three cycles ago.
#[test]
fn edges_in_a_list_of_samples() {
    let mut random = 0x2545_F491_u32;
    let mut captures = 0;
    for control in [0, RISING, NOISE, NOISE | RISING] {
        let mut bench = Bench::default();
        bench.store(TCCR1B, control);
        let (mut samples, mut count, mut captured, mut level) = (vec![false; 9], 0_u16, 0, false);
        let sees = |samples: &[bool]| {
            if control & NOISE == 0 {
                return samples[samples.len() - 3];
            }
            let calm = samples[..samples.len() - 3].windows(4).rev();
            calm.filter(|four| four.iter().all(|sample| *sample == four[0]))
                .map(|four| four[0])
                .next()
                .unwrap()
        };
        for _ in 0..4000 {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            // A level stays for four cycles on the average.
            level ^= random >> 8 & 0b11 == 0;
            let counts = random >> 16 & 1 != 0;
            let before = sees(&samples);
            samples.push(level);
            let now = sees(&samples);
            bench.block.connect(level);
            bench.block.write(TIFR1, CAPTURED, ALL).unwrap();
            bench.block.cycle(counts);
            let is_edge = now != before && now == (control & RISING != 0);
            if is_edge {
                captured = count;
                captures += 1;
            }
            count += u16::from(counts);
            assert_eq!(
                (bench.block.captured, bench.block.flags & CAPTURED != 0),
                (captured, is_edge),
                "{control:#x}"
            );
            assert_eq!(bench.block.counter.count(), count);
        }
    }
    assert!(captures > 500, "{captures}");
}

/// A store that names some bits of a register leaves the others alone. In mode 12 all of them can be written.
#[test]
fn some_bits_of_a_register() {
    let there = [
        (TIFR1, 0),
        (TIMSK1, 0b10_0111),
        (TCCR1A, 0xF3),
        (TCCR1B, 0xDF),
        (TCCR1C, 0),
    ];
    for (at, all) in there.into_iter().chain((0x84..=0x8B).map(|at| (at, 0xFF))) {
        for bit in 0..8 {
            let mut bench = Bench::default();
            bench.mode(12, 0);
            bench.store(at, 0xFF);
            // The upper bytes of the compare registers can be seen only after the lower ones are written.
            if at >= 0x84 && at % 2 == 1 {
                bench.store(at - 1, 0);
            }
            bench.block.write(at, 0, 1 << bit).unwrap();
            bench.block.cycle(false);
            if at >= 0x84 && at % 2 == 1 {
                bench.store(at - 1, 0);
            }
            assert_eq!(
                bench.block.look(at),
                Some(all & !(1 << bit)),
                "bit {bit} of {at:#x}"
            );
        }
    }
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Timer::new);
}
