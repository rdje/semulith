//! The reset controller against its dossier's expected reads, and against its table of registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::checks::EVERY;
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::{B, W};

const START: &str =
    include_str!("../../../../profiles/rp2040-resets-lab-v0/expectations/start.expected.sexp");
const WATCHDOG: &str =
    include_str!("../../../../profiles/rp2040-resets-lab-v0/expectations/watchdog.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-resets-lab-v0/registers.sexp");

/// Replay `file`: each step first does its own thing, and then every register that it names is loaded.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Resets)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut resets = Resets::new();
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut resets);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let offset = match *name {
                "reset" => RESET,
                "wdsel" => WDSEL,
                "reset_done" => RESET_DONE,
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            let found = resets.load(offset, W).unwrap() as u32;
            assert_eq!(found & mask, bits, "step {}: {name}", index + 1);
        }
    }
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Resets) {
    move |resets| resets.store(offset, W, data).unwrap()
}

#[test]
fn from_the_power_up_to_the_first_program() {
    hold(
        START,
        &[
            &|_| {},
            &store(0x3000, 0x0000_0020),
            &store(0x3000, 0x0040_0100),
            &store(0x2000, 0x0040_0000),
            &store(0x1000, 0x0040_0001),
            &|resets| resets.store(0x0, B, 0xF0).unwrap(),
            &Resets::reset,
        ],
    );
}

#[test]
fn what_the_watchdog_puts_back() {
    hold(
        WATCHDOG,
        &[
            &store(0x0, 0),
            &store(0x4, 0xFFFF_FFFF),
            &store(0x4, 0x0020_0020),
            &Resets::watchdog_fires,
            &store(0x3000, 0x0020_0000),
            &Resets::watchdog_fires,
        ],
    );
}

#[test]
fn the_parts_have_the_bits_of_the_table() {
    for (bit, part) in EVERY.into_iter().enumerate() {
        assert_eq!(part as usize, bit);
    }
    assert_eq!(PARTS.count_ones() as usize, EVERY.len());
}

/// The count of stray accesses is the laboratory's, not the block's, so a reset leaves it.
#[test]
fn a_reset_leaves_the_count_of_stray_accesses() {
    let mut resets = Resets::default();
    resets.load(0xC, W).unwrap();
    resets.store(0xC, W, 0).unwrap();
    resets.reset();
    assert_eq!(resets.off_map(), 2);
}

#[test]
fn single_bits_of_both_registers() {
    single_bits_of_each(Resets::new, &[(RESET, PARTS), (WDSEL, PARTS)]);
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place(REGISTERS, Resets::new);
}
