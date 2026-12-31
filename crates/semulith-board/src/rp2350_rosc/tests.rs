//! The ring oscillator against its dossier's expected reads and frequencies, and against its table of registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::checks::RING;
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const SPEED: &str =
    include_str!("../../../../profiles/rp2350-rosc-lab-v0/expectations/speed.expected.sexp");
const PAUSED: &str =
    include_str!("../../../../profiles/rp2350-rosc-lab-v0/expectations/pause.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-rosc-lab-v0/registers.sexp");

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Rosc)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut rosc = Rosc::new(RING);
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut rosc);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            if *name == "output" {
                let wanted: u64 = value.parse().unwrap();
                assert_eq!(rosc.output().unwrap_or(0), wanted, "step {}", index + 1);
                continue;
            }
            let offset = match *name {
                "ctrl" => CTRL,
                "freqa" => FREQA,
                "freqb" => FREQB,
                "random" => RANDOM,
                "dormant" => DORMANT,
                "div" => DIV,
                "phase" => PHASE,
                "status" => STATUS,
                "count" => COUNT,
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            let found = rosc.load(offset, W).unwrap() as u32;
            assert_eq!(found & mask, bits, "step {}: {name}", index + 1);
        }
    }
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Rosc) {
    move |rosc| rosc.store(offset, W, data).unwrap()
}

#[test]
fn from_the_first_clock_to_a_fast_one() {
    hold(
        SPEED,
        &[
            &|_| {},
            &store(0x4, 0x9696_0000),
            &store(0x14, 0xAA02),
            &store(0x0, 0x00FA_BFA5),
            &store(0x4, 0x9696_3300),
            &store(0x8, 0x9696_0077),
            &store(0x8, 0x0000_0077),
            &store(0x301C, 0x0100_0000),
            &store(0x14, 0),
        ],
    );
}

#[test]
fn a_pause_and_a_reset() {
    hold(
        PAUSED,
        &[
            &store(0x24, 0x1_01C8),
            &|rosc| rosc.advance(100),
            &store(0x10, 0x636F_6D61),
            &|rosc| rosc.advance(100),
            &Rosc::wake,
            &store(0x0, 0x00D1_EFA4),
            &Rosc::reset,
        ],
    );
}

/// The first 64 bits of the sequence, reckoned by a program of its own.
#[test]
fn the_sequence_of_random_bits() {
    let mut rosc = Rosc::new(RING);
    let bits = (0..64).fold(0, |bits, _| bits << 1 | rosc.load(RANDOMBIT, W).unwrap());
    assert_eq!(bits, 0xA7E8_0E57_F187_B14B);
}

/// A program that switches one bit of drive on after the other makes the clock faster each time.
#[test]
fn each_bit_of_drive_in_each_range() {
    for (range, stages) in [(LOW, 8), (MEDIUM, 6), (HIGH, 4), (TOO_HIGH, 2)] {
        let mut rosc = Rosc::new(RING);
        store(CTRL, u64::from(START << 12 | range))(&mut rosc);
        for stage in 0..8_u32 {
            let offset = if stage < 4 { FREQA } else { FREQB };
            store(offset, 0x9696_0000)(&mut rosc);
            for bits in [0b010, 0b110, 0b111] {
                let before = rosc.output();
                let drives = u64::from(PASS << 16 | bits << (4 * (stage % 4)));
                store(offset, drives)(&mut rosc);
                let is_in_the_ring = stage < stages;
                assert_eq!(rosc.output() > before, is_in_the_ring, "{range:#x} {stage}");
            }
        }
    }
}

/// The count of stray accesses is the laboratory's, and the random bits go on, so a reset leaves both.
#[test]
fn what_a_reset_leaves() {
    let mut rosc = Rosc::new(RING);
    rosc.load(0x28, W).unwrap();
    rosc.store(RANDOMBIT, W, 0).unwrap();
    let second = {
        let mut other = rosc.clone();
        other.random_bit();
        other.random
    };
    rosc.load(RANDOMBIT, W).unwrap();
    rosc.reset();
    assert_eq!((rosc.off_map(), rosc.random), (2, second));
}

#[test]
fn single_bits_of_the_registers_that_hold_what_is_written() {
    let registers = [
        (CTRL, 0xFF_FFFF),
        (FREQA, 0xFFFF_77FF),
        (FREQB, 0xFFFF_7777),
        (RANDOM, u32::MAX),
        (DIV, 0xFFFF),
        (PHASE, 0xFFF),
        (COUNT, 0xFFFF),
    ];
    single_bits_of_each(|| Rosc::new(RING), &registers);
}

/// The two words differ in the bits of 0x140E_0604: to toggle them pauses the oscillator, and wakes it again.
#[test]
fn the_word_of_the_pause_at_the_other_places() {
    let mut rosc = Rosc::new(RING);
    for is_running in [false, true, false] {
        store(0x1010, 0x140E_0604)(&mut rosc);
        assert_eq!((rosc.is_running(), rosc.bad_write), (is_running, false));
    }
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place(REGISTERS, || Rosc::new(RING));
}
