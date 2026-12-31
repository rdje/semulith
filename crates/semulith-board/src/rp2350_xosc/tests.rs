//! The crystal oscillator against its dossier's expected reads, and against its table of registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const START_UP: &str =
    include_str!("../../../../profiles/rp2350-xosc-lab-v0/expectations/start.expected.sexp");
const PAUSED: &str =
    include_str!("../../../../profiles/rp2350-xosc-lab-v0/expectations/pause.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-xosc-lab-v0/registers.sexp");

/// Replay `file`: each step first does its own thing, and then every register that it names is loaded.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Xosc)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut xosc = Xosc::new();
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut xosc);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let offset = match *name {
                "ctrl" => CTRL,
                "status" => STATUS,
                "dormant" => DORMANT,
                "startup" => STARTUP,
                "count" => COUNT,
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            let found = xosc.load(offset, W).unwrap() as u32;
            assert_eq!(found & mask, bits, "step {}: {name}", index + 1);
        }
    }
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Xosc) {
    move |xosc| xosc.store(offset, W, data).unwrap()
}

fn swing(cycles: u64) -> impl Fn(&mut Xosc) {
    move |xosc| xosc.advance(cycles)
}

#[test]
fn the_start_as_the_makers_library_does_it() {
    hold(
        START_UP,
        &[
            &|_| {},
            &store(0x0, 0xAA0),
            &store(0xC, 47),
            &store(0x2000, 0x00FA_B000),
            &swing(12_031),
            &swing(1),
            &store(0x10, 1_000),
            &swing(999),
            &swing(1),
            &store(0x10, 2),
            &swing(3),
            &swing(1),
            &store(0x3004, 0x0100_0000),
        ],
    );
}

#[test]
fn a_pause_and_a_reset() {
    hold(
        PAUSED,
        &[
            &|xosc| {
                store(0xC, 0x0010_0001)(xosc);
                store(0x0, 0x00FA_BAA1)(xosc);
                xosc.advance(1_024);
            },
            &store(0x8, 0x636F_6D61),
            &swing(5_000),
            &Xosc::wake,
            &swing(1_023),
            &swing(1),
            &store(0x0, 0xAA1),
            &store(0x0, 0x00D1_E000),
            &Xosc::reset,
        ],
    );
}

/// The count of stray accesses is the laboratory's, not the block's, so a reset leaves it.
#[test]
fn a_reset_leaves_the_count_of_stray_accesses() {
    let mut xosc = Xosc::default();
    xosc.load(0x14, W).unwrap();
    xosc.store(0x18, W, 0).unwrap();
    xosc.reset();
    assert_eq!(xosc.off_map(), 2);
}

#[test]
fn single_bits_of_the_delay() {
    single_bits_of_each(Xosc::new, &[(STARTUP, DELAY | X4)]);
}

/// However the swings are given, what they do is the same.
#[test]
fn one_swing_at_a_time_and_many_at_once() {
    let (mut single, mut many) = (Xosc::new(), Xosc::new());
    for xosc in [&mut single, &mut many] {
        store(0xC, 1)(xosc);
        store(0x0, 0x00FA_BAA0)(xosc);
        store(0x10, 200)(xosc);
    }
    for part in [1, 5, 100, 149, 1, 0, 3] {
        many.advance(part);
        (0..part).for_each(|_| single.advance(1));
        assert_eq!(single, many);
    }
    assert!(many.is_stable());
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place(REGISTERS, Xosc::new);
}
