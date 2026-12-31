//! The pads against their dossier's expected levels and reads, and against its table of registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const BUTTON: &str =
    include_str!("../../../../profiles/rp2350-pads-lab-v0/expectations/button.expected.sexp");
const FLASH: &str =
    include_str!("../../../../profiles/rp2350-pads-lab-v0/expectations/flash.expected.sexp");
const ISOLATION: &str =
    include_str!("../../../../profiles/rp2350-pads-lab-v0/expectations/isolation.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-pads-lab-v0/registers.sexp");

const fn drives(level: bool) -> Drive {
    Drive {
        level,
        is_enabled: true,
    }
}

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
    let mine = rows.filter(|row| (at(row) >= 0x8000) == is_flash);
    let rows = mine.map(|row| {
        let (before, after) = row.split_once("(at 0x").unwrap();
        let after = after.split_once(')').unwrap().1;
        format!("{before}(at {:#x}){after}\n", at(row) % 0x8000)
    });
    rows.collect()
}

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at. `level` and
/// `seen` are those of the pad `pad`.
fn hold(file: &str, pads: &mut Pads, pad: usize, stimulus: &[&dyn Fn(&mut Pads)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(pads);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let level = match *name {
                "level" => Some(pads.level(pad)),
                "seen" => Some(pads.input(pad)),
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
            let found = pads.load(at(row.unwrap()) % 0x8000, W).unwrap() as u32;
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
        14,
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
            &|pads| pads.drive(14, drives(true)),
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
    hold(FLASH, &mut Pads::flash(), 0, &[&|_| {}, &store(0x0, 1)]);
}

#[test]
fn an_output_behind_its_latch() {
    const GPIO25: u64 = 0x68;
    hold(
        ISOLATION,
        &mut Pads::user(),
        25,
        &[
            &|pads| pads.drive(25, drives(true)),
            &store(GPIO25 + 0x3000, 0x100),
            &store(GPIO25 + 0x2000, 0x100),
            &|pads| pads.drive(25, drives(false)),
            &store(GPIO25, 0x1DA),
            &Pads::reset,
            &store(GPIO25 + 0x3000, 0x100),
            &Pads::reset,
            &|pads| {
                store(GPIO25, 0x4A)(pads);
                pads.power_up();
            },
        ],
    );
}

/// Whatever a pad does when its latch shuts, it goes on doing: beside one that is open and gets no new setting.
#[test]
fn a_shut_latch_holds_everything() {
    let ways = [(false, false), (true, false), (false, true), (true, true)]
        .map(|(level, is_enabled)| Drive { level, is_enabled });
    let wires = [
        Outside::Open,
        Outside::Driven(false),
        Outside::Driven(true),
        Outside::Pulled(false),
        Outside::Pulled(true),
    ];
    for control in 0..=0xFF_u32 {
        for (drive, before) in ways.iter().flat_map(|way| [(*way, false), (*way, true)]) {
            let mut shut = Pads::user();
            shut.connect(8, Outside::Driven(before));
            shut.store(0x24, W, control.into()).unwrap();
            shut.drive(8, drive);
            shut.connect(8, Outside::Open);
            // Where both pulls keep the level, the latch has the one that keeps it now.
            let kept = match control >> 2 & 3 {
                3 if shut.level(8) => control & !4,
                3 => control & !8,
                _ => control,
            };
            let mut open = shut.clone();
            open.store(0x24, W, kept.into()).unwrap();
            shut.store(0x2024, W, 0x100).unwrap();
            assert!(shut.is_isolated(8) && !open.is_isolated(8));
            for other in [!control & 0xFF, 0, 0xFF, control ^ 0xC] {
                shut.store(0x24, W, (other | 0x100).into()).unwrap();
                shut.drive(8, drives(!drive.level));
                assert_eq!(shut.load(0x24, W), Ok((other | 0x100).into()));
                for wire in wires {
                    shut.connect(8, wire);
                    open.connect(8, wire);
                    let all = |pads: &Pads| {
                        let told = (
                            pads.is_floating(8),
                            pads.is_fought_over(8),
                            pads.is_fast(8),
                            pads.has_hysteresis(8),
                        );
                        (pads.level(8), pads.input(8), pads.strength(8), told)
                    };
                    assert_eq!(
                        all(&shut),
                        all(&open),
                        "{control:#x}, {drive:?}, {before}, then {other:#x} and {wire:?}"
                    );
                }
            }
            shut.store(0x3024, W, 0x100).unwrap();
            shut.connect(8, Outside::Open);
            if control & 0x80 == 0 {
                assert_ne!(shut.level(8), drive.level, "{control:#x}: it is open again");
            }
        }
    }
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
                    let others = (0..50).filter(|pad| *pad != 8);
                    assert!(
                        others.into_iter().all(|pad| pads.level(pad) == (pad > 47)),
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
    pads.drive(2, drives(true));
    pads.store(0x0C, W, u64::from(OD)).unwrap();
    pads.store(0x18, W, u64::from(PDE)).unwrap();
    assert_eq!([1, 2, 5].map(|pad| pads.level(pad)), [true, false, false]);
    pads.reset();
    assert_eq!([1, 2, 5].map(|pad| pads.level(pad)), [true, true, true]);
    pads.power_up();
    assert_eq!([1, 2, 5].map(|pad| pads.level(pad)), [true, false, true]);
    pads.store(0x3008, W, 0x100).unwrap();
    assert!(pads.level(1) && !pads.is_fought_over(1));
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
    for bit in 9..32 {
        pads.store(0x24, W, 1 << bit).unwrap();
        assert_eq!(pads.load(0x24, W), Ok(0), "bit {bit}");
    }
}

/// A pad that keeps its level needs one to keep: a power-up is low where nothing pulls.
#[test]
fn a_power_up_is_low_where_nothing_pulls_up() {
    for (pads, up) in [(Pads::user(), 48..50), (Pads::flash(), 3..6)] {
        for pad in 0..up.end {
            assert_eq!(pads.level(pad), up.contains(&pad), "{pad}");
        }
    }
}

#[test]
fn single_bits_of_every_register() {
    for (new, pads) in [(Pads::user as fn() -> Pads, 50), (Pads::flash, 6)] {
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
