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
    include_str!("../../../../profiles/rp2040-sys-lab-v0/expectations/identity.expected.sexp");
const SETTINGS: &str =
    include_str!("../../../../profiles/rp2040-sys-lab-v0/expectations/settings.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-sys-lab-v0/registers.sexp");

/// Where `SYSCFG` and `TBMAN` begin after `SYSINFO`.
const PLACES: [u64; 3] = [0, 0x4000, 0x6_C000];

/// The three blocks where they stand in the chip, and the interrupts that are active.
#[derive(Default)]
struct Chip {
    identity: Identity,
    settings: Settings,
    platform: Platform,
    lines: u32,
}

impl Chip {
    fn load(&mut self, offset: u64) -> u32 {
        let answer = match offset {
            0x6_C000.. => self.platform.load(offset - PLACES[2], W),
            0x4000.. => self.settings.load(offset - PLACES[1], W),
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
    let mut chip = Chip::default();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut chip);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "nmi0" => Some(chip.settings.is_nmi(0, chip.lines).into()),
                "nmi1" => Some(chip.settings.is_nmi(1, chip.lines).into()),
                "down" => Some(chip.settings.powered_down()),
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
}

#[test]
fn the_switches() {
    hold(
        SETTINGS,
        &[
            &|chip| chip.lines = 1,
            &|chip| chip.store(PROC0_NMI_MASK, 1),
            &|chip| chip.store(PROC1_NMI_MASK, 0x20),
            &|chip| chip.lines = 0x21,
            &|chip| chip.settings.set_halted(1, true),
            &|chip| chip.store(MEMPOWERDOWN, 0x41),
            &|chip| chip.store(DBGFORCE + 0x2000, 8),
        ],
    );
}

/// What each switch says to the rest of the chip, bit by bit.
#[test]
fn what_the_chip_hears() {
    let mut chip = Chip::default();
    for pin in 0..36 {
        let (at, bit) = if pin < 30 {
            (PROC_IN_SYNC_BYPASS, pin)
        } else {
            (PROC_IN_SYNC_BYPASS_HI, pin - 30)
        };
        chip.store(at, 1 << bit);
        assert_eq!(chip.settings.bypassed(), 1 << pin, "pin {pin}");
        chip.store(at, 0);
    }
    for (data, first, second) in [
        (0x66, None, None),
        (0x6A, Some((false, true)), None),
        (0xC6, None, Some((true, false))),
    ] {
        chip.store(DBGFORCE, data);
        let forced = [0, 1].map(|processor| {
            chip.settings
                .forced(processor)
                .map(|lines| (lines.clock, lines.data))
        });
        assert_eq!(forced, [first, second], "{data:#x}");
    }
    chip.store(PROC_CONFIG, 0xA5FF_FFFF);
    assert_eq!(
        [0, 1].map(|processor| chip.settings.instance(processor)),
        [5, 0xA]
    );
}

/// What the processors show is not lost with a reset, and everything else is.
#[test]
fn a_reset_of_the_settings() {
    let mut chip = Chip::default();
    for at in (0..0x1C).step_by(4) {
        chip.store(at, 0x5555_5555);
    }
    chip.store(0x1C, 1);
    chip.settings.set_halted(0, true);
    chip.settings.set_halted(1, true);
    chip.settings.set_halted(0, false);
    chip.settings.set_output(1, true);
    chip.settings.reset();
    let read = [0, 4, 8, 0xC, 0x10, 0x14, 0x18].map(|at| chip.load(PLACES[1] + at));
    assert_eq!(read, [0, 0, 0x1000_0002, 0, 0, 0x76, 0]);
    assert_eq!(chip.settings.off_map(), 1);
}

#[test]
fn single_bits_of_every_register() {
    single_bits_of_each(
        Settings::new,
        &[
            (PROC0_NMI_MASK, u32::MAX),
            (PROC1_NMI_MASK, u32::MAX),
            (PROC_CONFIG, 0xFF00_0000),
            (PROC_IN_SYNC_BYPASS, 0x3FFF_FFFF),
            (PROC_IN_SYNC_BYPASS_HI, 0x3F),
            (DBGFORCE, 0xEE),
            (MEMPOWERDOWN, 0xFF),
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
    assert_eq!(counts, [3, 7, 1]);
    every_place(&table(0), Identity::default);
    every_place(&table(1), Settings::new);
    every_place(&table(2), Platform::default);
}

/// Nothing can be written in the two blocks that say what this is.
#[test]
fn what_can_only_be_read() {
    let mut chip = Chip::default();
    for at in [CHIP_ID, PLATFORM, GITREF_RP2040] {
        let before = chip.load(at);
        chip.identity.store(at, W, 0xFFFF_FFFF).unwrap();
        assert_eq!(chip.load(at), before);
    }
    chip.platform.store(TBMAN_PLATFORM, W, 0xFFFF_FFFF).unwrap();
    assert_eq!(chip.load(PLACES[2]), 1);
    assert_eq!((chip.identity.off_map(), chip.platform.off_map()), (3, 1));
}
