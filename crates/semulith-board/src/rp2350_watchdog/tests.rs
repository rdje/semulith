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

const REBOOT: &str =
    include_str!("../../../../profiles/rp2350-watchdog-lab-v0/expectations/reboot.expected.sexp");
const LONGEST: &str =
    include_str!("../../../../profiles/rp2350-watchdog-lab-v0/expectations/longest.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-watchdog-lab-v0/registers.sexp");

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

fn ticks(count: u32) -> impl Fn(&mut Watchdog) -> u32 {
    move |watchdog| {
        watchdog.advance(count.into());
        count
    }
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
fn a_program_that_does_not_come_back() {
    const SET: u64 = 2 * PLACE;
    let start = stores(&[(SCRATCH0, 0x5EED), (LOAD, 100), (CTRL + SET, 0x4000_0000)]);
    let (again, ask) = (stores(&[(LOAD, 100)]), stores(&[(CTRL + SET, 0x8000_0000)]));
    let most = ticks(99);
    let debugger = |watchdog: &mut Watchdog| {
        watchdog.reset_by_debugger();
        0
    };
    let chip = |watchdog: &mut Watchdog| {
        watchdog.reset();
        0
    };
    hold(
        REBOOT,
        &[
            &start,
            &most,
            &again,
            &most,
            &ticks(1),
            &debugger,
            &ask,
            &chip,
        ],
    );
}

#[test]
fn the_longest_time() {
    let start = stores(&[(LOAD, 0xFF_FFFF), (CTRL, 0x4000_0000)]);
    let until = |watchdog: &mut Watchdog| {
        start(watchdog);
        let mut ticks = 0;
        while !watchdog.fires {
            watchdog.advance(1);
            ticks += 1;
        }
        ticks
    };
    hold(LONGEST, &[&until]);
}

/// The rules once more in another way: the time of the reset is fixed when a number is loaded, and moves on while
/// the counter stands.
#[derive(Default)]
struct Second {
    now: u64,
    due: u64,
    is_enabled: bool,
    reason: u64,
}

impl Second {
    /// Whether a reset is asked for in these ticks.
    fn advance(&mut self, ticks: u64, is_held: bool) -> bool {
        self.now += ticks;
        if !self.is_enabled || is_held {
            self.due += ticks;
            return false;
        }
        let is_due = ticks > 0 && self.now >= self.due;
        if is_due {
            (self.due, self.is_enabled, self.reason) = (self.now, false, 1);
        }
        is_due
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let (mut watchdog, mut second) = (Watchdog::new(), Second::default());
    let (mut seed, mut resets, mut held) = (0x2350_u64, 0, [false; 3]);
    for step in 0..20_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (what, small) = (seed >> 58, seed >> 50 & 15);
        match what {
            0..=6 => {
                watchdog.store(LOAD, W, small).unwrap();
                second.due = second.now + small;
            }
            7..=20 => {
                let is_enabled = small > 3;
                watchdog
                    .store(CTRL, W, 0x0700_0000 | u64::from(is_enabled) << 30)
                    .unwrap();
                second.is_enabled = is_enabled;
            }
            21 => {
                watchdog.store(CTRL + 2 * PLACE, W, 1 << 31).unwrap();
                assert!(watchdog.takes_reset(), "step {step}");
                (second.due, second.is_enabled, second.reason) = (second.now, false, 2);
            }
            22 => {
                watchdog.reset_by_debugger();
                second.reason = 0;
            }
            23..=25 => {
                let which = small as usize % 3;
                held[which] = small > 11;
                match which {
                    2 => watchdog.set_jtag(held[2]),
                    _ => watchdog.set_debugged(which, held[which]),
                }
            }
            _ => {
                let ticks = small / 4;
                let wanted = second.advance(ticks, held.contains(&true));
                watchdog.advance(ticks);
                assert_eq!(watchdog.takes_reset(), wanted, "step {step}");
                resets += u32::from(wanted);
            }
        }
        let control = 0x0700_0000 | u64::from(second.is_enabled) << 30 | (second.due - second.now);
        let found = [CTRL, REASON].map(|offset| watchdog.load(offset, W).unwrap());
        assert_eq!(found, [control, second.reason], "step {step}: {found:x?}");
    }
    assert!(resets > 500, "only {resets} resets");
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
        stores(&[(LOAD, 9), (CTRL + 2 * PLACE, 0x4000_0000)])(&mut watchdog);
        ticks(3)(&mut watchdog);
        assert_eq!(watchdog.load(CTRL, W), Ok(0x4700_0009));
        watchdog.set_debugged(0, false);
        ticks(3)(&mut watchdog);
        assert_eq!(watchdog.load(CTRL, W), Ok(0x4700_0006));
        assert_eq!(watchdog.off_map(), 1);
    }
}

#[test]
fn single_bits_of_every_register() {
    let words = [0, 1, 2, 3, 4, 5, 6, 7].map(|word| (SCRATCH0 + 4 * word, u32::MAX));
    single_bits_of_each(Watchdog::new, &words);
    for bit in 0..32 {
        let mut watchdog = Watchdog::new();
        watchdog.store(CTRL, W, 1 << bit).unwrap();
        let wanted = match bit {
            24..=26 | 30 => 1 << bit,
            31 => 0x0700_0000,
            _ => 0,
        };
        assert_eq!(watchdog.load(CTRL, W), Ok(wanted), "bit {bit} of CTRL");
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
