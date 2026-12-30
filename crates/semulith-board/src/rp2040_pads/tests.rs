//! The pads against their dossier's expected levels and reads, and against its table of registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const BUTTON: &str =
    include_str!("../../../../profiles/rp2040-pads-lab-v0/expectations/button.expected.sexp");
const FLASH: &str =
    include_str!("../../../../profiles/rp2040-pads-lab-v0/expectations/flash.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-pads-lab-v0/registers.sexp");

const HIGH: Drive = Drive {
    level: true,
    is_enabled: true,
};

fn at(row: &str) -> u64 {
    let digits = row
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

/// The table of one bank, with the offsets in its own block.
fn table(is_flash: bool) -> String {
    let rows = REGISTERS.lines().filter(|row| row.contains("(register "));
    let mine = rows.filter(|row| (at(row) >= 0x4000) == is_flash);
    let rows = mine.map(|row| {
        let (before, after) = row.split_once("(at 0x").unwrap();
        let after = after.split_once(')').unwrap().1;
        format!("{before}(at {:#x}){after}\n", at(row) % 0x4000)
    });
    rows.collect()
}

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at.
fn hold(file: &str, pads: &mut Pads, stimulus: &[&dyn Fn(&mut Pads)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(pads);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let level = match *name {
                "level" => Some(pads.level(14)),
                "seen" => Some(pads.input(14)),
                "sclk_level" => Some(pads.level(0)),
                "ss_level" => Some(pads.level(5)),
                _ => None,
            };
            if let Some(level) = level {
                assert_eq!(
                    u8::from(level).to_string(),
                    *value,
                    "step {}: {name}",
                    index + 1
                );
                continue;
            }
            let row = REGISTERS
                .lines()
                .find(|row| row.contains(&format!("(id \"{name}\")")));
            let (mask, bits) = pins(value);
            let found = pads.load(at(row.unwrap()) % 0x4000, W).unwrap() as u32;
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Pads) {
    move |pads| pads.store(offset, W, data).unwrap()
}

#[test]
fn a_button_to_ground() {
    const GPIO14: u64 = 0x3C;
    let press = |pads: &mut Pads| pads.connect(14, Outside::Driven(false));
    let release = |pads: &mut Pads| pads.connect(14, Outside::Open);
    hold(
        BUTTON,
        &mut Pads::user(),
        &[
            &|_| {},
            &store(GPIO14, 0x4A),
            &press,
            &release,
            &store(GPIO14 + 0x2000, 0x4),
            &|pads| {
                press(pads);
                release(pads);
            },
            &|pads| pads.drive(14, HIGH),
            &|pads| {
                store(GPIO14 + 0x2000, 0x80)(pads);
                press(pads);
                release(pads);
            },
            &store(GPIO14, 0x8A),
        ],
    );
}

#[test]
fn the_pads_of_the_flash_memory() {
    hold(FLASH, &mut Pads::flash(), &[&|_| {}, &store(0x0, 1)]);
}

/// Every setting of a pad, with everything that can drive it from both sides, after either level.
#[test]
fn every_way_to_drive_a_pad() {
    let sides = [false, true].map(|level| {
        [
            (Some(level), None, Outside::Driven(level)),
            (None, Some(level), Outside::Pulled(level)),
        ]
    });
    let mut outside = vec![(None, None, Outside::Open)];
    outside.extend(sides.concat());
    for control in 0..=0xFF {
        for (drives, pulls, connected) in &outside {
            for (level, is_enabled) in [(false, false), (true, false), (false, true), (true, true)]
            {
                for before in [false, true] {
                    let mut pads = Pads::user();
                    pads.connect(8, Outside::Driven(before));
                    pads.store(0x24, W, control).unwrap();
                    pads.drive(8, Drive { level, is_enabled });
                    pads.connect(8, *connected);
                    let bit = |at: u32| control >> at & 1 != 0;
                    let chip = (is_enabled && !bit(7)).then_some(level);
                    let inside = match (bit(3), bit(2)) {
                        (true, true) => Some(before),
                        (false, false) => None,
                        (is_up, _) => Some(is_up),
                    };
                    let found = pads.level(8);
                    let wanted = drives.or(chip).or(*pulls).or(inside);
                    let what = format!("{control:#x}, {connected:?}, {chip:?}, before {before}");
                    assert_eq!(found, wanted.unwrap_or(false), "{what}");
                    assert_eq!(pads.is_floating(8), wanted.is_none(), "{what}");
                    let is_fight =
                        matches!((drives, chip), (Some(one), Some(other)) if *one != other);
                    assert_eq!(pads.is_fought_over(8), is_fight, "{what}");
                    assert_eq!(pads.input(8), found && bit(6), "{what}");
                    assert_eq!(pads.is_fast(8), bit(0));
                    assert_eq!(pads.has_hysteresis(8), bit(1));
                    let strength = [2, 4, 8, 12][control as usize >> 4 & 3];
                    assert_eq!(pads.strength(8), strength);
                    let others = (0..32).filter(|pad| *pad != 8);
                    assert!(
                        others.into_iter().all(|pad| pads.level(pad) == (pad > 29)),
                        "{what}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_reset_leaves_what_drives_a_pad() {
    let mut pads = Pads::flash();
    pads.load(0x20, W).unwrap();
    pads.connect(1, Outside::Driven(true));
    pads.drive(2, HIGH);
    pads.store(0x0C, W, u64::from(OD)).unwrap();
    pads.store(0x18, W, u64::from(PDE)).unwrap();
    assert_eq!([1, 2, 5].map(|pad| pads.level(pad)), [true, false, false]);
    pads.reset();
    assert_eq!([1, 2, 5].map(|pad| pads.level(pad)), [true, true, true]);
    assert_eq!(pads.off_map(), 1);
}

/// Whether an input is set for 1.8 V says bit 0 alone, and no reserved bit of a register can be set.
#[test]
fn reserved_bits_do_nothing() {
    let mut pads = Pads::user();
    assert!(!pads.is_for_1v8());
    for (value, wanted) in [(0xFFFF_FFFE, false), (0xFFFF_FFFF, true), (0x2, false)] {
        pads.store(VOLTAGE_SELECT, W, value).unwrap();
        assert_eq!(pads.is_for_1v8(), wanted, "{value:#x}");
    }
    for bit in 8..32 {
        pads.store(0x24, W, 1 << bit).unwrap();
        assert_eq!(pads.load(0x24, W), Ok(0), "bit {bit}");
    }
}

/// A pad that keeps its level needs one to keep: a power-up is low where nothing pulls.
#[test]
fn a_power_up_is_low_where_nothing_pulls_up() {
    for (pads, up) in [(Pads::user(), 30..32), (Pads::flash(), 5..6)] {
        for pad in 0..up.end {
            assert_eq!(pads.level(pad), up.contains(&pad), "{pad}");
        }
    }
}

#[test]
fn single_bits_of_every_register() {
    for (new, pads) in [(Pads::user as fn() -> Pads, 32), (Pads::flash, 6)] {
        let mut registers = vec![(VOLTAGE_SELECT, 1)];
        registers.extend((1..=pads).map(|register| (4 * register, FIELDS)));
        single_bits_of_each(new, &registers);
    }
}

#[test]
fn both_banks_answer_where_their_registers_are() {
    every_place(&table(false), Pads::user);
    every_place(&table(true), Pads::flash);
}
