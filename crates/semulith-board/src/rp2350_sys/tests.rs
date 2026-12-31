//! The identity and the settings of the chip against their dossier's expected reads and against its table of
//! registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const IDENTITY: &str =
    include_str!("../../../../profiles/rp2350-sys-lab-v0/expectations/identity.expected.sexp");
const SETTINGS: &str =
    include_str!("../../../../profiles/rp2350-sys-lab-v0/expectations/settings.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-sys-lab-v0/registers.sexp");

/// Where the three blocks begin after `SYSINFO`.
const PLACES: [u64; 3] = [0, 0x8000, 0x16_0000];

/// The three blocks where they stand in the chip.
struct Chip {
    identity: Identity,
    settings: Settings,
    platform: Platform,
}

impl Chip {
    fn new() -> Self {
        Self {
            identity: Identity::new(Package::Qfn60),
            settings: Settings::default(),
            platform: Platform::default(),
        }
    }

    fn load(&mut self, offset: u64) -> u32 {
        let answer = match offset {
            0x16_0000.. => self.platform.load(offset - PLACES[2], W),
            0x8000.. => self.settings.load(offset - PLACES[1], W),
            _ => self.identity.load(offset, W),
        };
        answer.unwrap() as u32
    }

    fn store(&mut self, offset: u64, data: u32) {
        self.settings.store(offset, W, data.into()).unwrap();
    }
}

fn offset(row: &str) -> u64 {
    let digits = row
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

type Act<'a> = &'a dyn Fn(&mut Chip);

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[Act<'_>]) {
    let mut chip = Chip::new();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut chip);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "attached" => Some(chip.settings.forced().is_some().into()),
                "down" => Some(chip.settings.powered_down()),
                "mixed" => Some(chip.settings.is_low_power_mixed().into()),
                _ => None,
            };
            if let Some(number) = number {
                assert_eq!(number.to_string(), *value, "step {}: {name}", index + 1);
                continue;
            }
            let row = REGISTERS
                .lines()
                .find(|row| row.contains(&format!("(id \"{name}\")")));
            let found = chip.load(offset(row.unwrap()));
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
fn which_chip_this_is() {
    hold(IDENTITY, &[&|_| ()]);
    assert_eq!(Identity::new(Package::Qfn80).load(PACKAGE_SEL, W), Ok(0));
}

#[test]
fn the_switches() {
    hold(
        SETTINGS,
        &[
            &|_| (),
            &|chip| chip.settings.set_halted(1, true),
            &|chip| chip.store(MEMPOWERDOWN, 0x401),
            &|chip| chip.store(DBGFORCE + 0x2000, 8),
            &|chip| chip.store(AUXCTRL, 2),
            &|chip| chip.store(PROC_IN_SYNC_BYPASS_HI, u32::MAX),
        ],
    );
}

/// What each switch says to the rest of the chip, bit by bit.
#[test]
fn what_the_chip_hears() {
    let mut chip = Chip::new();
    for pin in (0..48).chain(56..64) {
        let at = if pin < 32 {
            PROC_IN_SYNC_BYPASS
        } else {
            PROC_IN_SYNC_BYPASS_HI
        };
        chip.store(at, 1 << (pin % 32));
        assert_eq!(chip.settings.bypassed(), 1 << pin, "pin {pin}");
        chip.store(at, 0);
    }
    for (data, wanted) in [
        (0x6, None),
        (0xA, Some((false, true))),
        (0xC, Some((true, false))),
    ] {
        chip.store(DBGFORCE, data);
        let forced = chip
            .settings
            .forced()
            .map(|lines| (lines.clock, lines.data));
        assert_eq!(forced, wanted, "{data:#x}");
    }
    for data in 0..8 {
        chip.store(AUXCTRL, data);
        let settings = &chip.settings;
        let heard = [
            settings.is_low_power_forced(),
            !settings.is_low_power_mixed(),
            settings.is_supply_ignored(),
        ];
        assert_eq!(heard, [0, 1, 2].map(|bit| data >> bit & 1 == 1), "{data}");
    }
}

/// What the processors show is not lost with a reset, and everything else is.
#[test]
fn a_reset_of_the_settings() {
    let mut chip = Chip::new();
    for at in (0..0x18).step_by(4) {
        chip.store(at, 0x5555_5555);
    }
    chip.store(0x18, 1);
    chip.settings.set_halted(0, true);
    chip.settings.set_halted(1, true);
    chip.settings.set_halted(0, false);
    chip.settings.set_output(true);
    chip.settings.reset();
    let read = [0, 4, 8, 0xC, 0x10, 0x14].map(|at| chip.load(PLACES[1] + at));
    assert_eq!(read, [2, 0, 0, 7, 0, 0]);
    // the offset behind the last register, and the one that can only be read
    assert_eq!(chip.settings.off_map(), 2);
}

#[test]
fn single_bits_of_every_register() {
    single_bits_of_each(
        Settings::new,
        &[
            (PROC_IN_SYNC_BYPASS, u32::MAX),
            (PROC_IN_SYNC_BYPASS_HI, 0xFF00_FFFF),
            (DBGFORCE, 0xE),
            (MEMPOWERDOWN, 0x1FFF),
            (AUXCTRL, 0xFF),
        ],
    );
}

/// The rows of one of the three blocks, with offsets from its beginning.
fn table(place: usize) -> String {
    let rows = REGISTERS
        .lines()
        .filter(|row| row.contains("(id \"") && row.contains("(at 0x"));
    let mine =
        rows.filter(|row| PLACES.iter().rposition(|first| *first <= offset(row)) == Some(place));
    let moved = mine.map(|row| {
        let (before, rest) = row.split_once("(at 0x").unwrap();
        let after = rest.split_once(')').unwrap().1;
        format!("{before}(at {:#x}){after}\n", offset(row) - PLACES[place])
    });
    moved.collect()
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    let counts = [0, 1, 2].map(|place| table(place).lines().count());
    assert_eq!(counts, [4, 6, 1]);
    every_place(&table(0), || Identity::new(Package::Qfn60));
    every_place(&table(1), Settings::new);
    every_place(&table(2), Platform::default);
}

/// Nothing can be written in the block that says what this is.
#[test]
fn what_can_only_be_read() {
    let mut chip = Chip::new();
    for at in [CHIP_ID, PACKAGE_SEL, PLATFORM, GITREF_RP2350] {
        let before = chip.load(at);
        chip.identity.store(at, W, 0xFFFF_FFFF).unwrap();
        assert_eq!(chip.load(at), before);
    }
    assert_eq!(chip.identity.off_map(), 4);
}
