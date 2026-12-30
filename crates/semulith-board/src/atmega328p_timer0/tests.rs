//! Timer 0 against its dossier's expected counts, against its table of registers, and against whole rounds that are
//! drawn here from the sentences of the data sheet about each mode.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const NORMAL: &str =
    include_str!("../../../../profiles/atmega328p-timer0-lab-v0/expectations/normal.expected.sexp");
const CTC: &str =
    include_str!("../../../../profiles/atmega328p-timer0-lab-v0/expectations/ctc.expected.sexp");
const FAST: &str =
    include_str!("../../../../profiles/atmega328p-timer0-lab-v0/expectations/fast.expected.sexp");
const PHASE: &str =
    include_str!("../../../../profiles/atmega328p-timer0-lab-v0/expectations/phase.expected.sexp");
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-timer0-lab-v0/registers.sexp");

const TIFR: u16 = 0x35;
const TCCRA: u16 = 0x44;
const TCCRB: u16 = 0x45;
const TCNT: u16 = 0x46;
const OCRA: u16 = 0x47;
const OCRB: u16 = 0x48;

/// A store and its cycle, in which the timer has no clock.
fn store(block: &mut Timer, at: u16, data: u8) {
    block.write(at, data, ALL).unwrap();
    block.cycle(false);
}

fn clocks(block: &mut Timer, count: u32) {
    (0..count).for_each(|_| block.cycle(true));
}

/// Replay `file`: `begin` are the stores before the first step. Each step does its own thing, and then everything that
/// it names is looked at.
fn hold(file: &str, begin: &[(u16, u8)], stimulus: &[&dyn Fn(&mut Timer)]) {
    let mut block = Timer::new(TIMER_0);
    begin
        .iter()
        .for_each(|(at, data)| store(&mut block, *at, *data));
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut block);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "tcnt0" => block.read(TCNT).unwrap(),
                "tifr0" => block.read(TIFR).unwrap(),
                "tccr0b" => block.read(TCCRB).unwrap(),
                "ocr0b" => block.read(OCRB).unwrap(),
                "oc0a" => block.outputs().to & 1,
                "oc0b" => block.outputs().to >> 1,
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
fn the_counter_goes_round() {
    hold(
        NORMAL,
        &[],
        &[
            &|block| store(block, TCNT, 0xFE),
            &|block| clocks(block, 1),
            &|block| clocks(block, 1),
            &|block| clocks(block, 1),
            &|block| store(block, TIFR, 0x07),
            &|block| {
                store(block, OCRA, 0x10);
                store(block, TCNT, 0x10);
                clocks(block, 1);
            },
        ],
    );
}

#[test]
fn a_square_wave() {
    hold(
        CTC,
        &[(OCRA, 0x03), (OCRB, 0xFF), (TCCRA, 0x42)],
        &[
            &|block| clocks(block, 3),
            &|block| clocks(block, 1),
            &|block| clocks(block, 4),
            &|block| {
                store(block, TIFR, 0x02);
                store(block, TCCRB, 0x80);
            },
            &|block| {
                store(block, TCNT, 0x0A);
                clocks(block, 246);
            },
        ],
    );
}

#[test]
fn pulses_with_one_slope() {
    hold(
        FAST,
        &[(OCRA, 0x04), (OCRB, 0x01), (TCCRA, 0x23), (TCCRB, 0x08)],
        &[
            &|block| clocks(block, 1),
            &|block| clocks(block, 1),
            &|block| clocks(block, 3),
            &|block| clocks(block, 2),
            &|block| {
                store(block, OCRB, 0x03);
                clocks(block, 3);
            },
            &|block| clocks(block, 3),
            &|block| clocks(block, 1),
        ],
    );
}

#[test]
fn pulses_with_two_slopes() {
    hold(
        PHASE,
        &[(OCRA, 0x03), (OCRB, 0x01), (TCCRA, 0x21), (TCCRB, 0x08)],
        &[
            &|block| clocks(block, 3),
            &|block| clocks(block, 1),
            &|block| clocks(block, 2),
            &|block| clocks(block, 2),
            &|block| clocks(block, 4),
        ],
    );
}

/// The values of the counter in one round, from 0 on.
fn round(mode: u8, top: u8) -> Vec<u8> {
    let up = 0..=top;
    match mode {
        1 | 5 => up.chain((1..top).rev()).collect(),
        _ => up.collect(),
    }
}

/// Whether an output with 2 in its bits is high at place `at` of a round, by what the data sheet says of the width of
/// a pulse: one clock more than the compare value, or twice the compare value around 0.
fn is_high(mode: u8, compare: u8, at: usize, length: usize) -> bool {
    let (compare, before) = (usize::from(compare), length - at);
    match mode {
        1 | 5 => compare != 0 && (at <= compare || before < compare),
        _ => at <= compare,
    }
}

/// Every mode with every small TOP, or 255 where the mode has no other: the counter, both outputs and the flags, clock
/// by clock through four rounds.
#[test]
fn whole_rounds() {
    const MAX: &[u8] = &[0, 1, 2, 100, 254, 255];
    let mut seen = 0;
    for mode in [0, 1, 2, 3, 5, 7] {
        let of_first = matches!(mode, 2 | 5 | 7);
        let firsts: &[u8] = if of_first { &[1, 2, 3, 6, 9] } else { MAX };
        for first in firsts {
            let top = if of_first { *first } else { 255 };
            let seconds: Vec<u8> = if of_first {
                (0..=top).collect()
            } else {
                MAX.to_vec()
            };
            for second in seconds {
                for action in 0..4 {
                    seen += one_program(mode, top, [*first, second], action);
                }
            }
        }
    }
    assert_eq!(seen, 4 * (3 * 36 + 3 * (2 + 3 + 4 + 7 + 10)));
}

fn one_program(mode: u8, top: u8, compare: [u8; 2], action: u8) -> u32 {
    let what = format!("mode {mode} to {top}, {compare:?}, action {action}");
    let mut block = Timer::new(TIMER_0);
    store(&mut block, OCRA, compare[0]);
    store(&mut block, OCRB, compare[1]);
    store(&mut block, TCCRB, mode >> 2 << 3 | 0b010);
    store(&mut block, TCCRA, action << 6 | action << 4 | mode & 0b11);
    let round = round(mode, top);
    // The values to compare with take effect in the first round.
    clocks(&mut block, 2 * round.len() as u32);
    let has_pulses = !matches!(mode, 0 | 2);
    let mut levels = block.outputs().to;
    for at in 0..4 * round.len() {
        let place = at % round.len();
        let count = round[place];
        assert_eq!(block.read(TCNT), Some(count), "{what}, at {at}");
        let connects = |which| {
            action != 0 && (!has_pulses || action > 1 || which == 0 && matches!(mode, 5 | 7))
        };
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
        assert_eq!(block.outputs(), wanted, "{what}, at {at}");
        block.write(TIFR, 0b111, ALL).unwrap();
        block.cycle(true);
        let matches = [0, 1].map(|which| count == compare[which]);
        let overflows = match mode {
            1 | 5 => count == 0,
            7 => count == top,
            _ => count == 255,
        };
        let flags = u8::from(overflows) | u8::from(matches[0]) << 1 | u8::from(matches[1]) << 2;
        assert_eq!(block.read(TIFR), Some(flags), "{what}, after {at}");
        for (which, is_match) in matches.into_iter().enumerate() {
            if is_match && connects(which) && (!has_pulses || action == 1) {
                let bit = 1 << which;
                levels = [levels, levels ^ bit, levels & !bit, levels | bit][usize::from(action)];
            }
        }
    }
    1
}

/// A store that names some bits of a register leaves the others alone, in each of the seven.
#[test]
fn some_bits_of_a_register() {
    let there = [
        (TIFR, 0),
        (0x6E, 0b111),
        (TCCRA, 0xF3),
        (TCCRB, 0x0F),
        (TCNT, 0xFF),
        (OCRA, 0xFF),
        (OCRB, 0xFF),
    ];
    for (at, all) in there {
        for bit in 0..8 {
            let mut block = Timer::new(TIMER_0);
            store(&mut block, at, 0xFF);
            block.write(at, 0, 1 << bit).unwrap();
            block.cycle(false);
            assert_eq!(
                block.read(at),
                Some(all & !(1 << bit)),
                "bit {bit} of {at:#x}"
            );
        }
    }
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, || Timer::new(TIMER_0));
}
