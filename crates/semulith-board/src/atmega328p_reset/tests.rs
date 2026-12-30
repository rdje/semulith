//! The resets and the watchdog against their dossier's expected steps, against its table of registers, and against
//! Table 11-1 and the levels of the supply, told a second time.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const SOURCES: &str =
    include_str!("../../../../profiles/atmega328p-reset-lab-v0/expectations/sources.expected.sexp");
const HANGS: &str = include_str!(
    "../../../../profiles/atmega328p-reset-lab-v0/expectations/watchdog.expected.sexp"
);
const WARNING: &str =
    include_str!("../../../../profiles/atmega328p-reset-lab-v0/expectations/warning.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-reset-lab-v0/registers.sexp");

/// A store and its cycle.
fn store(reset: &mut Reset, at: u16, data: u8) {
    reset.write(at, data, ALL).unwrap();
    reset.cycle();
}

/// Whether one of these cycles of the oscillator resets the chip.
fn ticks(reset: &mut Reset, count: u32) -> bool {
    (0..count).fold(false, |resets, _| resets | reset.tick())
}

/// A step: what it does, and whether the watchdog resets the chip in it.
type Act<'a> = &'a dyn Fn(&mut Reset) -> bool;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut reset: Reset, stimulus: &[Act]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let resets = act(&mut reset);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "mcusr" => reset.read(MCUSR).unwrap(),
                "wdtcsr" => reset.read(WDTCSR).unwrap(),
                "held" => reset.is_held().into(),
                "asks" => reset.requests().into(),
                "resets" => resets.into(),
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

/// A shipped chip at 5 V.
fn shipped() -> Reset {
    let mut reset = Reset::new(Fuses::SHIPPED);
    reset.set_supply(5000);
    reset
}

#[test]
fn four_ways_to_begin_anew() {
    let fuses = Fuses {
        extended: 0xFD,
        ..Fuses::SHIPPED
    };
    hold(
        SOURCES,
        Reset::new(fuses),
        &[
            &|reset| reset.set_supply(5000),
            &|reset| reset.set_pin(false),
            &|reset| reset.set_pin(true),
            &|reset| {
                store(reset, MCUSR, 0);
                false
            },
            &|reset| reset.set_supply(2680),
            &|reset| reset.set_supply(2670),
            &|reset| reset.set_supply(2720),
            &|reset| reset.set_supply(2730),
            &|reset| reset.set_supply(0) & reset.set_supply(5000),
        ],
    );
}

#[test]
fn a_program_that_hangs() {
    let stores = |stores: &'static [(u16, u8)]| {
        move |reset: &mut Reset| {
            stores
                .iter()
                .for_each(|(at, data)| store(reset, *at, *data));
            false
        }
    };
    hold(
        HANGS,
        shipped(),
        &[
            &stores(&[(MCUSR, 0), (WDTCSR, 0x18), (WDTCSR, 0x09)]),
            &|reset| ticks(reset, 4095),
            &|reset| {
                reset.restart_the_watchdog();
                ticks(reset, 4095)
            },
            &|reset| ticks(reset, 1),
            &stores(&[(WDTCSR, 0x18), (WDTCSR, 0)]),
            &stores(&[(MCUSR, 0)]),
            &stores(&[(WDTCSR, 0)]),
            &stores(&[(WDTCSR, 0x18), (WDTCSR, 0)]),
            &|reset| ticks(reset, 3_000_000),
        ],
    );
}

#[test]
fn first_an_interrupt_and_then_a_reset() {
    hold(
        WARNING,
        shipped(),
        &[
            &|reset| {
                store(reset, WDTCSR, 0x48);
                ticks(reset, 2048)
            },
            &|reset| {
                reset.taken();
                false
            },
            &|reset| ticks(reset, 2048),
        ],
    );
}

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }

    fn is(&mut self) -> bool {
        self.below(2) != 0
    }
}

/// Table 11-1: WDTON as it reads, WDE and WDIE, and what the end of the time does.
const TABLE: [(bool, u8, u8, &str); 8] = [
    (true, 0, 0, "nothing"),
    (true, 0, 1, "interrupt"),
    (true, 1, 0, "reset"),
    (true, 1, 1, "interrupt, then reset"),
    (false, 0, 0, "reset"),
    (false, 0, 1, "reset"),
    (false, 1, 0, "reset"),
    (false, 1, 1, "reset"),
];

/// Random programs that restart the watchdog, change it and take its interrupt or not, for both values of the fuse. The
/// moment of the last start is kept here, and the table says what has to happen.
#[test]
fn any_program_and_its_watchdog() {
    let mut random = Random(0x1122_3344);
    let mut ends = [0; 3];
    for round in 0..400 {
        let is_free = round % 4 != 0;
        let mut reset = Reset::new(Fuses {
            high: if is_free { 0xD9 } else { 0xC9 },
            ..Fuses::SHIPPED
        });
        reset.set_supply(5000);
        let (mut wde, mut wdie, mut time, mut has_flag, mut causes) = (0, 0, 2048, false, 1);
        let mut passed = 0;
        for _ in 0..40 {
            match random.below(5) {
                0 => {
                    reset.restart_the_watchdog();
                    passed = 0;
                }
                1 => {
                    // Three times out of four with the sequence.
                    let (e, i, select) = (
                        random.below(2) as u8,
                        random.below(2) as u8,
                        random.below(3) as u8,
                    );
                    let has_key = random.below(4) != 0;
                    if has_key {
                        store(&mut reset, WDTCSR, 0x18 | wdie << 6);
                        (0..random.below(4)).for_each(|_| reset.cycle());
                    }
                    store(&mut reset, WDTCSR, e << 3 | i << 6 | select);
                    (wde, wdie) = (if has_key { e } else { e | wde }, i);
                    if has_key {
                        time = [2048, 4096, 8192][usize::from(select)];
                    }
                    wde |= u8::from(causes & 8 != 0);
                }
                2 if has_flag && wdie == 1 && is_free => {
                    assert!(reset.requests());
                    reset.taken();
                    has_flag = false;
                    wdie &= 1 - wde;
                }
                3 if random.below(4) == 0 => {
                    store(&mut reset, MCUSR, 0);
                    causes = 0;
                }
                _ => {}
            }
            let action = TABLE
                .iter()
                .find(|row| (row.0, row.1, row.2) == (is_free, wde, wdie))
                .unwrap()
                .3;
            for _ in 0..random.below(6000) {
                passed += u32::from(action != "nothing");
                let is_over = action != "nothing" && passed >= time;
                let is_reset =
                    is_over && (action == "reset" || action == "interrupt, then reset" && has_flag);
                assert_eq!(reset.tick(), is_reset, "{action} after {passed}");
                if is_over {
                    passed = 0;
                    ends[usize::from(is_reset)] += 1;
                    has_flag = !is_reset;
                }
                if is_reset {
                    causes |= 8;
                    (wde, wdie, time) = (1, 0, 2048);
                    break;
                }
            }
            let control = reset.read(WDTCSR).unwrap();
            let bits = if is_free { wde << 3 | wdie << 6 } else { 8 };
            assert_eq!(control & 0x48, bits, "{action}");
            assert_eq!(
                (control & 0x80 != 0, reset.read(MCUSR)),
                (has_flag, Some(causes))
            );
            assert_eq!(reset.is_watchdog_running(), bits != 0);
            ends[2] += u32::from(has_flag);
        }
    }
    assert!(ends.iter().all(|count| *count > 100), "{ends:?}");
}

/// Random supplies and levels at the pin. On which side of its two levels a supply is follows from the last one that
/// was beyond either of them.
#[test]
fn any_supply_and_any_pin() {
    let mut random = Random(0x0BAD_CAFE);
    let mut starts = 0;
    for _ in 0..200 {
        let extended = 0xF8 | random.below(8) as u8;
        let level = [4300, 4300, 4300, 4300, 4300, 2700, 1800, 0][usize::from(extended & 7)];
        let has_pin = random.is();
        let mut reset = Reset::new(Fuses {
            high: if has_pin { 0xD9 } else { 0x59 },
            extended,
            ..Fuses::SHIPPED
        });
        // Every supply so far, the last one first.
        let mut supplies = vec![0_u32];
        let (mut is_pin_high, mut causes, mut is_held, mut is_watched) = (true, 1, true, true);
        let mut since_watched = 1;
        for _ in 0..60 {
            let begins = match random.below(4) {
                0 => {
                    is_pin_high = random.is();
                    reset.set_pin(is_pin_high)
                }
                1 => {
                    let was_watched = std::mem::replace(&mut is_watched, random.is());
                    if !was_watched {
                        since_watched = 1;
                    }
                    reset.watch(is_watched)
                }
                _ => {
                    let around = [level, level, 1350, 5000][random.below(4) as usize];
                    supplies.insert(0, (around + random.below(120)).saturating_sub(60));
                    since_watched += 1;
                    reset.set_supply(supplies[0])
                }
            };
            let last = |up: u32, down: u32, from: &[u32]| {
                from.iter()
                    .find(|supply| **supply >= up || **supply < down)
                    .copied()
            };
            let has_power = last(1400, 1300, &supplies).is_some_and(|supply| supply >= 1400);
            // Without a supply beyond the levels since the watch began, the supply was not too low.
            let seen = &supplies[..since_watched.min(supplies.len())];
            let is_too_low = is_watched
                && level != 0
                && last(level + 25, level - 25, seen).is_some_and(|supply| supply < level - 25);
            let mut sources = 0;
            if has_power {
                sources =
                    if is_too_low { 4 } else { 0 } | if has_pin && !is_pin_high { 2 } else { 0 };
                causes |= sources;
            } else {
                causes = 1;
            }
            let was_held = std::mem::replace(&mut is_held, !has_power || sources != 0);
            assert_eq!(
                (reset.is_held(), begins),
                (is_held, is_held && !was_held),
                "{supplies:?} with {extended:#x}"
            );
            assert_eq!(
                reset.read(MCUSR),
                Some(causes),
                "{supplies:?} with {extended:#x}"
            );
            starts += u32::from(was_held && !is_held);
        }
    }
    assert!(starts > 500, "{starts}");
}

/// The fuses, all 256 values of two bytes.
#[test]
fn every_fuse() {
    for byte in 0..=255_u8 {
        let fuses = Fuses {
            low: 0x62,
            high: byte,
            extended: byte,
        };
        assert_eq!(frees_the_pin(fuses), byte & 0x80 == 0);
        assert_eq!(keeps_the_watchdog_on(fuses), byte & 0x10 == 0);
        let lowest = [
            Some(4300),
            Some(4300),
            Some(4300),
            Some(4300),
            Some(4300),
            Some(2700),
            Some(1800),
            None,
        ];
        assert_eq!(lowest_supply(fuses), lowest[usize::from(byte % 8)]);
        assert_eq!(lowest_supply(fuses).is_some(), fuses.watch_the_supply());
    }
}

/// A reset forgets a store that has not landed, and the first store of a sequence.
#[test]
fn a_reset_in_the_middle_of_a_sequence() {
    let mut reset = shipped();
    store(&mut reset, WDTCSR, 0x18);
    reset.write(WDTCSR, 0x47, ALL).unwrap();
    reset.set_pin(false);
    reset.set_pin(true);
    reset.cycle();
    assert_eq!(reset.read(WDTCSR), Some(0));
    store(&mut reset, WDTCSR, 0x07);
    assert_eq!(reset.read(WDTCSR), Some(0));
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, shipped);
}
