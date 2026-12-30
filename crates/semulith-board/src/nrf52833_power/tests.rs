//! The power control against its dossier's expected reads, against its table of registers, and against a second account
//! of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::{BTreeMap, BTreeSet};

const BATTERY: &str =
    include_str!("../../../../profiles/nrf52833-power-lab-v0/expectations/battery.expected.sexp");
const RESETS: &str =
    include_str!("../../../../profiles/nrf52833-power-lab-v0/expectations/resets.expected.sexp");
const CABLE: &str =
    include_str!("../../../../profiles/nrf52833-power-lab-v0/expectations/cable.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-power-lab-v0/registers.sexp");

/// What a program or the world outside does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Volts(u32),
    /// A look at the lock of the flash.
    Flash,
    Resets(Reset),
    Usb(bool),
    Device(bool),
    Waits(u32),
}
use Act::{Device, Flash, Resets, Store, Usb, Volts, Waits};

/// A chip with a supply at VDD, in millivolts.
fn at(vdd: u32) -> Supply {
    Supply { vdd, vddh: None }
}

fn hold(file: &str, stimulus: &[&[Act]]) {
    let mut power = Power::new(at(3000));
    replay(REGISTERS, file, &mut power, stimulus, |power, act| {
        match *act {
            Store(name, data) => power
                .store(offset_of(REGISTERS, name), W, data.into())
                .unwrap(),
            Volts(vdd) => return Some(("reset", power.supply(at(vdd)).is_some().into())),
            Flash => return Some(("flash", power.locks_the_flash().into())),
            Resets(why) => power.reset(why),
            Usb(is_there) => {
                let answer = power.usb_supply(is_there);
                if let Some(why) = answer {
                    power.reset(why);
                }
                return Some(("wakes", answer.is_some().into()));
            }
            Device(is_enabled) => power.usb_device(is_enabled),
            Waits(count) => (0..count).for_each(|_| power.step()),
        }
        None
    });
}

#[test]
fn a_battery_that_runs_down() {
    hold(
        BATTERY,
        &[
            &[],
            &[Store("intenset", 4), Store("pofcon", 0x17), Flash],
            &[Volts(2350), Flash],
            &[Store("pofwarn", 0), Volts(2420), Flash],
            &[Volts(2450), Flash],
            &[Volts(2390), Flash],
            &[Store("pofwarn", 0), Store("pofcon", 9), Volts(1650)],
            &[Volts(1550)],
        ],
    );
}

#[test]
fn why_the_chip_was_reset() {
    hold(
        RESETS,
        &[
            &[
                Store("gpregret", 0xA5),
                Store("gpregret2", 0x5A),
                Resets(Reset::Soft),
            ],
            &[Resets(Reset::Lockup)],
            &[Store("resetreas", 4)],
            &[
                Store("powerclr8", 2),
                Store("powerset0", 0x1_0000),
                Store("systemoff", 1),
                Resets(Reset::WakeUp(Waker::Pin)),
            ],
            &[Resets(Reset::Watchdog)],
            &[Resets(Reset::PowerOn)],
        ],
    );
}

#[test]
fn a_usb_cable() {
    hold(
        CABLE,
        &[
            &[Store("intenset", 0x380), Usb(true)],
            &[Device(true), Waits(999)],
            &[Waits(1)],
            &[Usb(false)],
            &[Store("systemoff", 1), Usb(true)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Power::new(at(3000)));
}

/// The rules once more in another way: the memory as single sections, the reasons as a list, and the supply as the
/// distance from two thresholds that stand in a table.
#[derive(Clone)]
struct Second {
    why: Vec<Reset>,
    bytes: [u8; 2],
    /// Whether a section is on, and whether it keeps its content.
    sections: [[(bool, bool); 16]; PARTS],
    warning: u32,
    converter: bool,
    constant: bool,
    /// The voltages, and for each whether it has been below and not yet far enough above.
    volts: [Option<u32>; 2],
    is_below: [bool; 2],
    clocked: bool,
    sleeps: bool,
    off: bool,
    cable: bool,
    device: bool,
    /// When the regulator was turned on.
    since: Option<u64>,
    now: u64,
    events: BTreeSet<&'static str>,
    enabled: BTreeSet<&'static str>,
}

/// The events by the names of their registers, with their bits in `INTENSET`.
const EVENTS: [(&str, u32); 6] = [
    ("pofwarn", 0x4),
    ("sleepenter", 0x20),
    ("sleepexit", 0x40),
    ("usbdetected", 0x80),
    ("usbremoved", 0x100),
    ("usbpwrrdy", 0x200),
];
/// The thresholds in tenths of a volt, as the tables list them; the first four are the model's choice.
const LOW: [u32; 16] = [
    13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
];
const HIGH: [u32; 16] = [
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42,
];

impl Second {
    fn new(volts: [Option<u32>; 2]) -> Self {
        Self {
            why: Vec::new(),
            bytes: [0; 2],
            sections: [[(true, false); 16]; PARTS],
            warning: 0,
            converter: false,
            constant: false,
            volts,
            is_below: [false; 2],
            clocked: true,
            sleeps: false,
            off: false,
            cable: false,
            device: false,
            since: None,
            now: 0,
            events: BTreeSet::new(),
            enabled: BTreeSet::new(),
        }
    }

    fn resets(&mut self, why: Reset) {
        let mut next = Self::new(self.volts);
        next.cable = self.cable;
        match why {
            Reset::PowerOn | Reset::Brownout => {}
            _ => {
                next.why.clone_from(&self.why);
                next.why.push(why);
            }
        }
        if let Reset::Soft | Reset::Lockup | Reset::WakeUp(_) = why {
            next.bytes = self.bytes;
            next.sections = self.sections;
        }
        *self = next;
    }

    fn looks_at_the_supply(&mut self) {
        let was_low = self.is_low();
        let tenths = [
            LOW[(self.warning / 2 % 16) as usize],
            HIGH[(self.warning / 256 % 16) as usize],
        ];
        for ((is_below, volts), tenths) in self.is_below.iter_mut().zip(self.volts).zip(tenths) {
            let good = 100 * tenths + if *is_below { 50 } else { 0 };
            *is_below = self.warning % 2 == 1
                && self.clocked
                && !self.off
                && volts.is_some_and(|volts| volts < good);
        }
        if self.is_low() && !was_low {
            self.events.insert("pofwarn");
        }
    }

    fn is_low(&self) -> bool {
        self.is_below[0] || self.is_below[1]
    }

    fn regulates(&mut self) {
        self.since = match self.since {
            _ if !(self.cable && self.device) || self.off => None,
            None => Some(self.now),
            since => since,
        };
    }

    fn is_ready(&self) -> bool {
        self.since.is_some_and(|since| self.now - since >= 1000)
    }

    /// The registers, by their names.
    fn registers(&self) -> Vec<(String, u32)> {
        let bit = |is_one: bool, bit: u32| if is_one { bit } else { 0 };
        let enabled = EVENTS
            .iter()
            .map(|(name, mask)| bit(self.enabled.contains(name), *mask))
            .sum();
        let reasons = self.why.iter().fold(0, |bits, why| {
            bits | match why {
                Reset::Pin => 0x1,
                Reset::Watchdog => 0x2,
                Reset::Soft => 0x4,
                Reset::Lockup => 0x8,
                Reset::WakeUp(Waker::Pin) => 0x1_0000,
                Reset::WakeUp(Waker::Comparator) => 0x2_0000,
                Reset::WakeUp(Waker::Debugger) => 0x4_0000,
                Reset::WakeUp(Waker::Field) => 0x8_0000,
                Reset::WakeUp(Waker::Usb) => 0x10_0000,
                Reset::PowerOn | Reset::Brownout => unreachable!("they are never kept"),
            }
        });
        let firsts = |pair: usize| self.sections[pair][0].0 || self.sections[pair + 1][0].0;
        let old = bit(firsts(0), 1) + bit(firsts(2), 2) + bit(firsts(4), 4) + bit(firsts(6), 8);
        let usb = bit(self.cable, 1) + bit(self.is_ready(), 2);
        let mut all = vec![
            ("intenset".to_owned(), enabled),
            ("intenclr".to_owned(), enabled),
            ("resetreas".to_owned(), reasons),
            ("ramstatus".to_owned(), old),
            ("usbregstatus".to_owned(), usb),
            ("pofcon".to_owned(), self.warning),
            ("gpregret".to_owned(), self.bytes[0].into()),
            ("gpregret2".to_owned(), self.bytes[1].into()),
            ("dcdcen".to_owned(), self.converter.into()),
            ("mainregstatus".to_owned(), self.volts[1].is_some().into()),
        ];
        for (name, _) in EVENTS {
            all.push((name.to_owned(), self.events.contains(name).into()));
        }
        for (part, sections) in self.sections.iter().enumerate() {
            let word = sections.iter().rev().fold(0, |word, (on, keeps)| {
                word << 1 | u32::from(*on) | u32::from(*keeps) << 16
            });
            for name in ["power", "powerset", "powerclr"] {
                all.push((format!("{name}{part}"), word));
            }
        }
        all
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3053_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut power, mut second) = (Power::new(at(3000)), Second::new([Some(3000), None]));
    let mut seen = [0; 5];
    let named = second.registers().into_iter().map(|(name, _)| name);
    let written = ["constlat", "lowpwr", "systemoff"].map(str::to_owned);
    let places: BTreeMap<String, u64> = named
        .chain(written)
        .map(|name| (name.clone(), offset_of(REGISTERS, &name)))
        .collect();
    let store = |power: &mut Power, name: &str, data: u32| {
        power.store(places[name], W, data.into()).unwrap();
    };
    for step in 0..20_000 {
        // While the chip is off no program runs.
        let what = if second.off {
            [0, 1, 3, 3, 3][next(5) as usize]
        } else {
            next(18)
        };
        match what {
            0 => {
                let why = [
                    Reset::PowerOn,
                    Reset::Brownout,
                    Reset::Pin,
                    Reset::Watchdog,
                    Reset::Soft,
                    Reset::Lockup,
                    Reset::WakeUp(Waker::Pin),
                    Reset::WakeUp(Waker::Comparator),
                    Reset::WakeUp(Waker::Debugger),
                    Reset::WakeUp(Waker::Field),
                ][next(10) as usize];
                power.reset(why);
                second.resets(why);
                seen[0] += 1;
            }
            1 | 2 => {
                let vdd = [1500 + 10 * next(180), 1590 + next(20), 2350 + 10 * next(12)]
                    [next(3) as usize];
                let vddh = (next(3) == 0).then(|| 2600 + 10 * next(180));
                let falls = second.volts[0].is_some_and(|volts| volts >= 1600) && vdd < 1600;
                second.volts = [Some(vdd), vddh];
                second.looks_at_the_supply();
                let answer = power.supply(Supply { vdd, vddh });
                assert_eq!(answer, falls.then_some(Reset::Brownout), "step {step}");
                seen[1] += u32::from(second.is_low());
            }
            3 => {
                let is_there = next(2) == 0;
                let comes = is_there && !second.cable;
                let has_changed = is_there != second.cable;
                second.cable = is_there;
                let answer = power.usb_supply(is_there);
                if second.off {
                    let wakes = comes.then_some(Reset::WakeUp(Waker::Usb));
                    assert_eq!(answer, wakes, "step {step}");
                    if let Some(why) = wakes {
                        power.reset(why);
                        second.resets(why);
                        seen[2] += 1;
                    }
                } else {
                    assert_eq!(answer, None, "step {step}");
                    if has_changed {
                        second
                            .events
                            .insert(["usbremoved", "usbdetected"][usize::from(is_there)]);
                    }
                    second.regulates();
                }
            }
            4 => {
                second.device = next(4) != 0;
                power.usb_device(second.device);
                second.regulates();
            }
            5 | 6 => {
                for _ in 0..next(900) {
                    power.step();
                    second.now += 1;
                    if second.since.is_some_and(|since| second.now - since == 1000) {
                        second.events.insert("usbpwrrdy");
                        seen[3] += 1;
                    }
                }
            }
            7 => {
                let sleeps = next(2) == 0;
                if sleeps != second.sleeps {
                    second
                        .events
                        .insert(["sleepexit", "sleepenter"][usize::from(sleeps)]);
                }
                second.sleeps = sleeps;
                power.sleep(sleeps);
            }
            8 => {
                second.clocked = next(3) != 0;
                power.fast_clock(second.clocked);
                second.looks_at_the_supply();
            }
            9 | 10 => {
                second.warning = u32::from(next(4) != 0) + 2 * next(16) + 256 * next(16);
                store(&mut power, "pofcon", second.warning | 0xFFFF_F0E0);
                second.looks_at_the_supply();
            }
            11 | 12 => {
                let (part, section) = (next(9) as usize, next(16) as usize);
                let data = 1 << section | 1 << (16 + next(16));
                let way = next(3) as usize;
                store(
                    &mut power,
                    &format!("{}{part}", ["power", "powerset", "powerclr"][way]),
                    data,
                );
                for (n, (on, keeps)) in second.sections[part].iter_mut().enumerate() {
                    for (state, bit) in [(on, n), (keeps, n + 16)] {
                        let is_one = data >> bit & 1 == 1;
                        *state = match way {
                            0 => is_one,
                            1 => *state || is_one,
                            _ => *state && !is_one,
                        };
                    }
                }
            }
            13 => {
                let gone = next(5);
                let data = [0x1, 0x2, 0x4, 0x8, 0x1F_0000][gone as usize];
                store(&mut power, "resetreas", data);
                second.why.retain(|why| match why {
                    Reset::Pin => gone != 0,
                    Reset::Watchdog => gone != 1,
                    Reset::Soft => gone != 2,
                    Reset::Lockup => gone != 3,
                    _ => gone != 4,
                });
            }
            14 => {
                let data = next(1 << 12);
                match next(5) {
                    0 => {
                        store(&mut power, "gpregret", data);
                        second.bytes[0] = data as u8;
                    }
                    1 => {
                        store(&mut power, "gpregret2", data);
                        second.bytes[1] = data as u8;
                    }
                    2 => {
                        store(&mut power, "dcdcen", data);
                        second.converter = data % 2 == 1;
                    }
                    3 => {
                        store(&mut power, "constlat", 1);
                        second.constant = true;
                    }
                    _ => {
                        store(&mut power, "lowpwr", 1);
                        second.constant = false;
                    }
                }
            }
            15 => {
                let data = next(4);
                store(&mut power, "systemoff", data);
                if data == 1 {
                    second.off = true;
                    second.looks_at_the_supply();
                    second.regulates();
                    seen[4] += 1;
                }
            }
            _ => {
                let (name, mask) = EVENTS[next(6) as usize];
                match next(4) {
                    0 => {
                        store(&mut power, "intenset", mask);
                        second.enabled.insert(name);
                    }
                    1 => {
                        store(&mut power, "intenclr", mask);
                        second.enabled.remove(name);
                    }
                    _ => {
                        store(&mut power, name, 0);
                        second.events.remove(name);
                    }
                }
            }
        }
        let place = format!("step {step}, act {what}");
        for (name, wanted) in second.registers() {
            assert_eq!(
                power.load(places[&name], W),
                Ok(wanted.into()),
                "{place}: {name}"
            );
        }
        assert_eq!(
            [
                power.is_off(),
                power.has_constant_latency(),
                power.locks_the_flash(),
                power.signals.is_requested()
            ],
            [
                second.off,
                second.constant,
                second.is_low(),
                second.events.intersection(&second.enabled).next().is_some()
            ],
            "{place}"
        );
        let (part, section) = (next(9), next(2));
        let (is_on, keeps) = second.sections[part as usize][section as usize];
        let wanted = match (is_on && !second.off, keeps) {
            (true, _) => Section::IsOn,
            (false, true) => Section::IsKept,
            (false, false) => Section::IsOff,
        };
        assert_eq!(power.section(part as usize, section), wanted, "{place}");
    }
    assert!(
        seen.into_iter().all(|count| count > 40),
        "resets, a low supply, a cable that wakes, a regulator that is ready, off: {seen:?}"
    );
}
