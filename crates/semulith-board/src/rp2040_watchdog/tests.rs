//! The watchdog against its dossier's expected reads, against its table of registers, and against a second
//! account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use crate::rp2040_bus::PLACE;
use semulith_core::env::AccessWidth::W;

const TICK_FILE: &str =
    include_str!("../../../../profiles/rp2040-watchdog-lab-v0/expectations/tick.expected.sexp");
const REBOOT: &str =
    include_str!("../../../../profiles/rp2040-watchdog-lab-v0/expectations/reboot.expected.sexp");
const LONGEST: &str =
    include_str!("../../../../profiles/rp2040-watchdog-lab-v0/expectations/longest.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-watchdog-lab-v0/registers.sexp");

fn at(name: &str) -> u64 {
    let row = REGISTERS
        .lines()
        .find(|row| row.contains(&format!("(id \"{name}\")")));
    let digits = row
        .unwrap()
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

/// Replay `file`: each step first does its own thing and tells its ticks, and then everything that it names is
/// looked at.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Watchdog) -> u32]) {
    let mut watchdog = Watchdog::default();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let ticks = act(&mut watchdog);
        let is_reset = watchdog.takes_reset();
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "ticks" => Some(ticks),
                "reset" => Some(is_reset.into()),
                _ => None,
            };
            if let Some(number) = number {
                assert_eq!(number.to_string(), *value, "step {}: {name}", index + 1);
                continue;
            }
            let (mask, bits) = pins(value);
            let found = watchdog.load(at(name), W).unwrap() as u32;
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

fn cycles(count: u32) -> impl Fn(&mut Watchdog) -> u32 {
    move |watchdog| (0..count).map(|_| u32::from(watchdog.cycle())).sum()
}

fn stores(list: &'static [(u64, u32)]) -> impl Fn(&mut Watchdog) -> u32 {
    move |watchdog| {
        for (offset, data) in list {
            watchdog.store(*offset, W, u64::from(*data)).unwrap();
        }
        0
    }
}

#[test]
fn a_microsecond_from_the_crystal() {
    let start = stores(&[(TICK, 0x20C)]);
    hold(
        TICK_FILE,
        &[
            &cycles(1_000),
            &start,
            &cycles(5),
            &cycles(7),
            &cycles(12_000),
        ],
    );
}

#[test]
fn a_program_that_does_not_come_back() {
    const SET: u64 = 2 * PLACE;
    let start = stores(&[
        (SCRATCH0, 0x5EED),
        (TICK, 0x20C),
        (LOAD, 200),
        (CTRL + SET, 0x4000_0000),
    ]);
    let (again, ask) = (stores(&[(LOAD, 200)]), stores(&[(CTRL + SET, 0x8000_0000)]));
    let most = cycles(12 * 99);
    hold(REBOOT, &[&start, &most, &again, &most, &cycles(12), &ask]);
}

#[test]
fn the_longest_time() {
    let start = stores(&[(TICK, 0x201), (LOAD, 0xFF_FFFF), (CTRL, 0x4000_0000)]);
    let until = |watchdog: &mut Watchdog| {
        start(watchdog);
        let mut ticks = 0;
        while !watchdog.fires {
            ticks += u32::from(watchdog.cycle());
        }
        ticks
    };
    hold(LONGEST, &[&until]);
}

/// The rules once more in another way: ticks come at the multiples of an interval, and a counter loses one at a
/// time, twice.
#[derive(Default)]
struct Second {
    interval: u64,
    passed: u64,
    counter: u32,
    is_enabled: bool,
    reason: u32,
}

impl Second {
    /// Whether a tick came, and whether the chip is reset.
    fn cycle(&mut self, is_held: bool) -> (bool, bool) {
        self.passed += 1;
        if self.interval == 0 || !self.passed.is_multiple_of(self.interval) {
            return (false, false);
        }
        if self.is_enabled && !is_held {
            for _ in 0..2 {
                if self.counter <= 1 {
                    *self = Self {
                        reason: 1,
                        ..Self::default()
                    };
                    return (true, true);
                }
                self.counter -= 1;
            }
        }
        (true, false)
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let (mut watchdog, mut second) = (Watchdog::new(), Second::default());
    let (mut seed, mut resets, mut ticks, mut held) = (0x2040_u64, 0, 0, [false; 3]);
    for step in 0..20_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (what, small) = (seed >> 58, seed >> 50 & 15);
        match what {
            0 | 1 => {
                watchdog.store(TICK, W, 0x200 | small).unwrap();
                (second.interval, second.passed) = (small, 0);
            }
            2..=4 => {
                watchdog.store(LOAD, W, small).unwrap();
                second.counter = small as u32;
            }
            5..=8 => {
                let is_enabled = small > 3;
                watchdog
                    .store(CTRL, W, 0x0700_0000 | u64::from(is_enabled) << 30)
                    .unwrap();
                second.is_enabled = is_enabled;
            }
            9 => {
                watchdog.store(CTRL + 2 * PLACE, W, 1 << 31).unwrap();
                assert!(watchdog.takes_reset(), "step {step}");
                second = Second {
                    reason: 2,
                    ..Second::default()
                };
            }
            10 | 11 => {
                let which = small as usize % 3;
                held[which] = small > 11;
                match which {
                    2 => watchdog.set_jtag(held[2]),
                    _ => watchdog.set_debugged(which, held[which]),
                }
            }
            _ => {
                let wanted = second.cycle(held.contains(&true));
                let found = (watchdog.cycle(), watchdog.takes_reset());
                assert_eq!(found, wanted, "step {step}");
                ticks += u32::from(found.0);
                resets += u32::from(found.1);
            }
        }
        let left = match second.interval {
            0 => 0,
            interval => interval - second.passed % interval,
        };
        let wanted = [
            0x0700_0000 | u64::from(second.is_enabled) << 30 | u64::from(second.counter),
            second.reason.into(),
            left << 11 | u64::from(left > 0) << 10 | 0x200 | second.interval,
        ];
        let found = [CTRL, REASON, TICK].map(|offset| watchdog.load(offset, W).unwrap());
        assert_eq!(found, wanted, "step {step}: {found:x?}, not {wanted:x?}");
    }
    assert!(
        resets > 50 && ticks > 1_000,
        "only {resets} resets and {ticks} ticks"
    );
}

#[test]
fn a_reset_leaves_the_debug_ports() {
    for by_run in [false, true] {
        let mut watchdog = Watchdog::new();
        watchdog.set_debugged(0, true);
        watchdog.set_debugged(1, true);
        watchdog.set_debugged(1, false);
        watchdog.load(LOAD, W).unwrap();
        if by_run {
            watchdog.reset();
        } else {
            watchdog.store(CTRL, W, 1 << 31).unwrap();
        }
        assert_eq!(watchdog.takes_reset(), !by_run);
        stores(&[(TICK, 0x201), (LOAD, 9), (CTRL + 2 * PLACE, 0x4000_0000)])(&mut watchdog);
        cycles(3)(&mut watchdog);
        assert_eq!(watchdog.load(CTRL, W), Ok(0x4700_0009));
        watchdog.set_debugged(0, false);
        cycles(3)(&mut watchdog);
        assert_eq!(watchdog.load(CTRL, W), Ok(0x4700_0003));
        assert_eq!(watchdog.off_map(), 1);
    }
}

#[test]
fn single_bits_of_every_register() {
    let words = [0, 1, 2, 3, 4, 5, 6, 7].map(|word| (SCRATCH0 + 4 * word, u32::MAX));
    single_bits_of_each(Watchdog::new, &words);
    for bit in (0..31).chain([31]) {
        let mut watchdog = Watchdog::new();
        watchdog.store(CTRL, W, 1 << bit).unwrap();
        let wanted = match bit {
            24..=26 | 30 => 1 << bit,
            31 => 0x0700_0000,
            _ => 0,
        };
        assert_eq!(watchdog.load(CTRL, W), Ok(wanted), "bit {bit} of CTRL");
        watchdog.store(TICK, W, 1 << bit).unwrap();
        let wanted = if bit < 10 { 1 << bit } else { 0 };
        assert_eq!(watchdog.load(TICK, W), Ok(wanted), "bit {bit} of TICK");
    }
}

/// The counter has 24 bits, and nothing of a larger number reaches the rest of CTRL.
#[test]
fn a_number_that_is_too_large() {
    let mut watchdog = Watchdog::new();
    for (number, wanted) in [(0xFFFF_FFFF, 0x07FF_FFFF), (0x4000_0005, 0x0700_0005)] {
        watchdog.store(LOAD, W, number).unwrap();
        assert_eq!(watchdog.load(CTRL, W), Ok(wanted), "{number:#x}");
    }
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Watchdog::new);
}
