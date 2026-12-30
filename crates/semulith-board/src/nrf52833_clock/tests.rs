//! The clock control against its dossier's expected reads, against its table of registers, and against a second account
//! of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52833_power::Waker;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::{BTreeMap, BTreeSet};

const RADIO: &str =
    include_str!("../../../../profiles/nrf52833-clock-lab-v0/expectations/radio.expected.sexp");
const SLOW: &str =
    include_str!("../../../../profiles/nrf52833-clock-lab-v0/expectations/slow.expected.sexp");
const CALIBRATES: &str = include_str!(
    "../../../../profiles/nrf52833-clock-lab-v0/expectations/calibration.expected.sexp"
);
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-clock-lab-v0/registers.sexp");

/// What a program does, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Microseconds(u32),
}
use Act::{Microseconds, Store};

fn hold(file: &str, before: &[Act], stimulus: &[&[Act]]) {
    let act = |clock: &mut Clock, act: &Act| match *act {
        Store(name, data) => {
            let offset = offset_of(REGISTERS, name);
            clock.store(offset, W, data.into()).unwrap();
            None
        }
        Microseconds(count) => {
            let edges = (0..16 * count).filter_map(|_| clock.tick());
            Some(("rises", edges.map(u32::from).sum()))
        }
    };
    let mut clock = Clock::new(60);
    for one in before {
        act(&mut clock, one);
    }
    replay(REGISTERS, file, &mut clock, stimulus, act);
}

#[test]
fn the_crystal_for_the_radio() {
    hold(
        RADIO,
        &[],
        &[
            &[],
            &[
                Store("intenset", 1),
                Store("hfclkstart", 1),
                Microseconds(315),
            ],
            &[Microseconds(1)],
            &[Store("hfclkstarted", 0), Store("hfclkstop", 1)],
            &[
                Store("hfxodebounce", 0x40),
                Store("hfclkstart", 1),
                Microseconds(1083),
            ],
            &[Microseconds(1)],
        ],
    );
}

#[test]
fn the_slow_clock() {
    hold(
        SLOW,
        &[],
        &[
            &[
                Store("intenset", 2),
                Store("lfclkstart", 1),
                Microseconds(999),
            ],
            &[Microseconds(1)],
            &[Microseconds(15_625)],
            &[
                Store("lfclkstarted", 0),
                Store("lfclkstop", 1),
                Microseconds(15_625),
            ],
            &[
                Store("lfclksrc", 1),
                Store("lfclkstart", 1),
                Microseconds(1000),
            ],
            &[Microseconds(248_999)],
            &[Microseconds(1)],
        ],
    );
}

#[test]
fn a_calibration_and_the_time_until_the_next_one() {
    hold(
        CALIBRATES,
        &[
            Store("hfclkstart", 1),
            Store("lfclkstart", 1),
            Microseconds(1000),
        ],
        &[
            &[
                Store("intenset", 0x418),
                Store("cal", 1),
                Microseconds(20_000),
            ],
            &[
                Store("done", 0),
                Store("ctiv", 1),
                Store("ctstart", 1),
                Microseconds(62),
            ],
            &[Store("ctstarted", 0), Microseconds(249_900)],
            &[Microseconds(101)],
            &[Store("ctstop", 1)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Clock::new(60));
}

/// What the calibration timer waits for, by the number of the slow clock's step at which it comes.
#[derive(Clone, Copy, PartialEq)]
enum Waits {
    Nothing,
    Begin,
    End(u64),
    Stop,
}

/// The rules once more in another way: it knows at which cycle each thing happens, and how many cycles the slow clock
/// has run.
struct Second {
    now: u64,
    /// The cycles at which the three oscillators run: the fast crystal, the slow one, and the RC oscillator.
    runs: [Option<u64>; 3],
    is_started: bool,
    is_needed: bool,
    /// Cycles with the slow clock, and its steps.
    ran: u64,
    steps: u64,
    calibrated: Option<u64>,
    timer: Waits,
    registers: BTreeMap<&'static str, u32>,
    events: BTreeSet<&'static str>,
    enabled: BTreeSet<&'static str>,
}

/// The events by the names of their registers, with their bits in `INTENSET`.
const EVENTS: [(&str, u32); 6] = [
    ("hfclkstarted", 0x1),
    ("lfclkstarted", 0x2),
    ("done", 0x8),
    ("ctto", 0x10),
    ("ctstarted", 0x400),
    ("ctstopped", 0x800),
];
const SETTINGS: [(&str, u32, u32); 5] = [
    ("lfclksrc", 0, 0x3_0003),
    ("hfxodebounce", 0x10, 0xFF),
    ("lfxodebounce", 0, 1),
    ("ctiv", 0, 0x7F),
    ("traceconfig", 0, 0x3_0003),
];

impl Second {
    fn new() -> Self {
        let mut registers: BTreeMap<_, _> = SETTINGS
            .iter()
            .map(|(name, value, _)| (*name, *value))
            .collect();
        registers.insert("lfclksrccopy", 0);
        Self {
            now: 0,
            runs: [None; 3],
            is_started: false,
            is_needed: false,
            ran: 0,
            steps: 0,
            calibrated: None,
            timer: Waits::Nothing,
            registers,
            events: BTreeSet::new(),
            enabled: BTreeSet::new(),
        }
    }

    fn is_on(&self, oscillator: usize) -> bool {
        self.runs[oscillator].is_some_and(|at| at <= self.now)
    }

    fn is_synthesized(&self) -> bool {
        self.is_started && self.registers["lfclksrccopy"] == 2
    }

    /// `LFCLKSTAT`.
    fn state(&self) -> u32 {
        match (self.is_on(1), self.is_synthesized(), self.is_on(2)) {
            (true, _, _) => 0x1_0001,
            (_, true, _) => 0x1_0002,
            (_, _, true) => 0x1_0000,
            _ => 0,
        }
    }

    /// After each change: who needs the RC oscillator, and can a calibration go on?
    fn settles(&mut self) {
        let is_wanted = self.is_started || self.is_needed;
        self.runs[2] = match self.runs[2] {
            _ if !is_wanted || self.is_on(1) || self.is_synthesized() => None,
            None => Some(self.now + 16_000),
            at => at,
        };
        if !(self.is_on(0) && self.is_on(2)) {
            self.calibrated = None;
        }
    }

    /// A cycle, with the edge of the slow clock.
    fn tick(&mut self) -> Option<bool> {
        self.now += 1;
        let begins = self.runs.map(|at| at == Some(self.now));
        if begins[0] {
            self.events.insert("hfclkstarted");
        }
        self.settles();
        let is_rc_wanted = self.is_started && self.registers["lfclksrccopy"] == 0;
        if begins[1] || begins[2] && is_rc_wanted {
            self.events.insert("lfclkstarted");
        }
        if self.calibrated == Some(self.now) {
            self.events.insert("done");
            self.calibrated = None;
        }
        if self.state() == 0 {
            return None;
        }
        let halves = |cycles: u64| cycles * 64 / 15_625;
        self.ran += 1;
        if halves(self.ran) == halves(self.ran - 1) {
            return None;
        }
        let is_rising = halves(self.ran) % 2 == 1;
        if is_rising {
            self.steps += 1;
            self.times();
        }
        Some(is_rising)
    }

    fn times(&mut self) {
        if self.timer == Waits::Stop {
            self.timer = Waits::Nothing;
            self.events.insert("ctstopped");
        }
        if self.timer == Waits::Begin {
            self.events.insert("ctstarted");
            let interval = u64::from(self.registers["ctiv"]);
            self.timer = Waits::End(self.steps + interval * 8192);
        }
        if self.timer == Waits::End(self.steps) {
            self.timer = Waits::Nothing;
            self.events.insert("ctto");
        }
    }

    fn task(&mut self, name: &str) {
        match name {
            "hfclkstart" => {
                let settling = u64::from(self.registers["hfxodebounce"]);
                let at = self.now + 16 * (60 + 16 * settling);
                self.runs[0] = self.runs[0].or(Some(at));
                if self.is_on(0) {
                    self.events.insert("hfclkstarted");
                }
            }
            "hfclkstop" => self.runs[0] = None,
            "lfclkstart" => {
                let source = self.registers["lfclksrc"] & 3;
                if !self.is_started && source != 3 {
                    self.is_started = true;
                    self.registers.insert("lfclksrccopy", source);
                    if source == 1 {
                        let periods = 8192 * u64::from(self.registers["lfxodebounce"] + 1);
                        self.runs[1] = Some(self.now + periods * 15_625 / 32);
                    }
                }
                self.settles();
                let wanted = 0x1_0000 | self.registers["lfclksrccopy"];
                if self.is_started && self.state() == wanted {
                    self.events.insert("lfclkstarted");
                }
            }
            "lfclkstop" => (self.is_started, self.runs[1]) = (false, None),
            "cal" => {
                if self.is_on(0) && self.is_on(2) && self.calibrated.is_none() {
                    self.calibrated = Some(self.now + 256_000);
                }
            }
            "ctstart" => match self.timer {
                Waits::Nothing => self.timer = Waits::Begin,
                Waits::End(_) => drop(self.events.insert("ctstarted")),
                _ => {}
            },
            _ => match self.timer {
                Waits::Nothing => drop(self.events.insert("ctstopped")),
                Waits::End(_) => self.timer = Waits::Stop,
                _ => {}
            },
        }
        self.settles();
    }

    fn resets(&mut self, why: Reset) {
        let mut next = Self::new();
        (next.now, next.is_needed) = (self.now, self.is_needed);
        let kept: &[&'static str] = match why {
            Reset::Soft | Reset::Lockup => &["ctiv", "traceconfig"],
            Reset::WakeUp(_) => &["ctiv"],
            _ => &[],
        };
        for name in kept {
            next.registers.insert(name, self.registers[name]);
        }
        if self.is_needed && matches!(why, Reset::Soft | Reset::Lockup) {
            (next.runs[2], next.ran) = (self.runs[2], self.ran);
        }
        next.settles();
        *self = next;
    }

    /// The registers, by their names.
    fn all(&self) -> Vec<(&'static str, u32)> {
        let enabled = EVENTS
            .iter()
            .filter(|(name, _)| self.enabled.contains(name))
            .map(|(_, mask)| mask)
            .sum();
        let mut all: Vec<_> = self.registers.iter().map(|(n, v)| (*n, *v)).collect();
        all.extend(EVENTS.map(|(name, _)| (name, self.events.contains(name).into())));
        all.extend([
            ("intenset", enabled),
            ("intenclr", enabled),
            ("hfclkrun", self.runs[0].is_some().into()),
            ("hfclkstat", if self.is_on(0) { 0x1_0001 } else { 0 }),
            ("lfclkrun", self.is_started.into()),
            ("lfclkstat", self.state()),
        ]);
        all
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3054_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut clock, mut second) = (Clock::new(60), Second::new());
    let tasks = [
        "hfclkstart",
        "hfclkstart",
        "hfclkstop",
        "lfclkstart",
        "lfclkstart",
        "lfclkstop",
        "cal",
        "cal",
        "ctstart",
        "ctstart",
        "ctstop",
    ];
    let names = second.all().into_iter().map(|(name, _)| name).chain(tasks);
    let places: BTreeMap<&str, u64> = names
        .map(|name| (name, offset_of(REGISTERS, name)))
        .collect();
    let store = |clock: &mut Clock, name: &str, data: u32| {
        clock.store(places[name], W, data.into()).unwrap();
    };
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    for step in 0..20_000 {
        let what = next(24);
        match what {
            0..=8 => {
                let name = tasks[next(11) as usize];
                store(&mut clock, name, 1);
                second.task(name);
            }
            9..=11 => {
                let (name, _, mask) = SETTINGS[next(5) as usize];
                // Most sources are ones that the table allows, and the timer is often short.
                let data = match (name, next(4)) {
                    ("lfclksrc", 1..) => next(3),
                    ("ctiv", 1..) => next(2),
                    _ => next(1 << 18),
                };
                store(&mut clock, name, data | !mask);
                second.registers.insert(name, data & mask);
            }
            12 => {
                let is_needed = next(2) == 0;
                clock.need(is_needed);
                second.is_needed = is_needed;
                second.settles();
            }
            13 | 14 => {
                // What takes long is almost over.
                let left = 1 + next(600);
                let oscillators = [&mut clock.fast, &mut clock.crystal, &mut clock.rc];
                for (oscillator, runs) in oscillators.into_iter().zip(&mut second.runs) {
                    if let Oscillator::Starts(_) = oscillator {
                        *oscillator = Oscillator::Starts(left);
                        *runs = Some(second.now + u64::from(left));
                    }
                }
                if clock.calibrates.is_some() {
                    clock.calibrates = Some(left);
                    second.calibrated = Some(second.now + u64::from(left));
                }
                if let Timer::Counts(_) = clock.timer {
                    let left = 1 + left % 4;
                    clock.timer = Timer::Counts(left);
                    second.timer = Waits::End(second.steps + u64::from(left));
                }
            }
            15 => {
                let (name, mask) = EVENTS[next(6) as usize];
                if next(2) == 0 {
                    store(&mut clock, "intenset", mask);
                    second.enabled.insert(name);
                } else {
                    store(&mut clock, "intenclr", mask);
                    second.enabled.remove(name);
                }
            }
            16 if next(8) == 0 => {
                let why = [
                    Reset::PowerOn,
                    Reset::Pin,
                    Reset::Watchdog,
                    Reset::Soft,
                    Reset::Lockup,
                    Reset::WakeUp(Waker::Usb),
                ][next(6) as usize];
                clock.reset(why);
                second.resets(why);
            }
            17 if next(16) == 0 => {
                clock.turn_off();
                (second.runs, second.timer) = ([None; 3], Waits::Nothing);
                (second.is_started, second.is_needed) = (false, false);
                second.settles();
            }
            _ => {
                let cycles = [next(40), next(900), next(20_000)][next(3) as usize];
                for cycle in 0..cycles {
                    let edge = clock.tick();
                    assert_eq!(edge, second.tick(), "step {step}, cycle {cycle}");
                }
            }
        }
        let place = format!("step {step}, act {what}");
        for (name, wanted) in second.all() {
            let found = clock.load(places[name], W);
            assert_eq!(found, Ok(wanted.into()), "{place}: {name}");
        }
        assert_eq!(clock.has_crystal(), second.is_on(0), "{place}");
        assert_eq!(
            clock.signals.is_requested(),
            second.events.intersection(&second.enabled).next().is_some(),
            "{place}"
        );
        for (name, _) in EVENTS {
            if second.events.remove(name) {
                store(&mut clock, name, 0);
                *seen.entry(name).or_default() += 1;
            }
        }
    }
    assert!(
        seen.len() == 6 && seen.values().all(|count| *count > 30),
        "how often each event came: {seen:?}"
    );
}
