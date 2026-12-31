//! A pulse unit against the dossier's expected reads, against its table of registers, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::BTreeMap;

macro_rules! dossier {
    ($file:literal) => {
        include_str!(concat!("../../../../profiles/nrf52833-pwm-lab-v0/", $file))
    };
}
const SINGLE: &str = dossier!("expectations/single.expected.sexp");
const BOTH_WAYS: &str = dossier!("expectations/both-ways.expected.sexp");
const LOOPS: &str = dossier!("expectations/loop.expected.sexp");
const WAVE: &str = dossier!("expectations/wave.expected.sexp");
const REGISTERS: &str = dossier!("registers.sexp");

const BASE: u32 = 0x2000_0000;

/// 64 bytes of data RAM.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Small([u8; 64]);

impl Ram for Small {
    fn get(&mut self, address: u32) -> Option<u8> {
        let at = address.checked_sub(BASE)?;
        self.0.get(at as usize).copied()
    }

    fn put(&mut self, _: u32, _: u8) -> Option<()> {
        unreachable!("the unit only reads")
    }
}

/// The values of the four expectation files, each at the place that the file names.
fn memory() -> Small {
    let mut memory = Small([0; 64]);
    for (at, values) in [
        (0x00, &[25, 50, 0][..]),
        (0x10, &[10, 10 | 1 << 15, 0, 0]),
        (0x20, &[1, 2, 3, 4, 5]),
        (0x30, &[2, 0, 0, 4 | 1 << 15, 3, 0, 0, 8 | 1 << 15]),
    ] {
        for (n, value) in values.iter().enumerate() {
            let value: u16 = value ^ 1 << 15;
            memory.0[at + 2 * n..][..2].copy_from_slice(&value.to_le_bytes());
        }
    }
    memory
}

enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// The levels of the first two channels.
    Outs,
    /// The first one alone.
    Out,
    Line,
}
use Act::{Cycles, Line, Out, Outs, Set};

const fn seen(output: Option<(u32, bool)>) -> u32 {
    match output {
        Some((_, level)) => level as u32,
        None => 2,
    }
}

fn hold(file: &str, stimulus: &[&[Act]]) {
    let memory = memory();
    // Two channels can be asked for in a step, and an act has one answer.
    let split: Vec<Vec<(&Act, usize)>> = stimulus
        .iter()
        .map(|step| {
            step.iter()
                .flat_map(|act| (0..=usize::from(matches!(act, Outs))).map(move |n| (act, n)))
                .collect()
        })
        .collect();
    let steps: Vec<&[(&Act, usize)]> = split.iter().map(Vec::as_slice).collect();
    replay(
        REGISTERS,
        file,
        &mut Pulses::new(),
        &steps,
        |pulses, (act, n)| {
            match act {
                Set(name, data) => {
                    pulses
                        .store(offset_of(REGISTERS, name), W, (*data).into())
                        .unwrap();
                }
                Cycles(count) => pulses.advance(*count, &mut memory.clone()),
                Out | Outs => return Some((["out0", "out1"][*n], seen(pulses.outputs()[*n]))),
                Line => return Some(("line", pulses.signals.is_requested().into())),
            }
            None
        },
    );
}

#[test]
fn three_values_are_played() {
    hold(
        SINGLE,
        &[
            &[Out],
            &[
                Set("psel0", 2),
                Set("enable", 1),
                Set("countertop", 100),
                Set("ptr0", BASE),
                Set("cnt0", 3),
                Set("refresh0", 0),
                Set("seqstart0", 1),
                Cycles(1),
                Outs,
            ],
            &[Cycles(23), Out],
            &[Cycles(1), Out],
            &[Cycles(75), Out],
            &[Cycles(50), Out],
            &[Cycles(50), Out],
            &[Set("pwmperiodend", 0), Cycles(1000), Out],
            &[Set("stop", 1), Cycles(99), Out],
            &[Cycles(1), Out],
        ],
    );
}

#[test]
fn the_counter_goes_up_and_down() {
    hold(
        BOTH_WAYS,
        &[
            &[
                Set("psel0", 2),
                Set("psel1", 3),
                Set("mode", 1),
                Set("countertop", 50),
                Set("prescaler", 1),
                Set("decoder", 2),
                Set("ptr1", BASE + 0x10),
                Set("cnt1", 4),
                Set("enable", 1),
                Set("seqstart1", 1),
                Cycles(19),
                Outs,
            ],
            &[Cycles(1), Outs],
            &[Cycles(159), Outs],
            &[Cycles(1), Outs],
            &[Cycles(19)],
            &[Cycles(1), Out],
        ],
    );
}

#[test]
fn two_sequences_take_turns() {
    hold(
        LOOPS,
        &[
            &[
                Set("psel0", 2),
                Set("enable", 1),
                Set("countertop", 10),
                Set("loop", 1),
                Set("ptr0", BASE + 0x20),
                Set("cnt0", 2),
                Set("refresh0", 1),
                Set("enddelay0", 1),
                Set("ptr1", BASE + 0x24),
                Set("cnt1", 3),
                Set("refresh1", 0),
                Set("seqstart0", 1),
                Cycles(19),
            ],
            &[Cycles(1)],
            &[Cycles(29)],
            &[Cycles(1), Out],
            &[Cycles(19)],
            &[Cycles(5), Out],
            &[Cycles(1), Out],
            &[Cycles(1000), Out],
        ],
    );
}

#[test]
fn each_period_has_its_own_top() {
    hold(
        WAVE,
        &[
            &[
                Set("psel0", 2),
                Set("decoder", 3),
                Set("ptr0", BASE + 0x30),
                Set("cnt0", 8),
                Set("refresh0", 0),
                Set("shorts", 1),
                Set("intenset", 2),
                Set("enable", 1),
                Set("seqstart0", 1),
                Cycles(2),
                Out,
            ],
            &[Cycles(1), Out],
            &[Cycles(1), Out],
            &[Cycles(3), Out],
            &[Cycles(4), Line],
            &[Cycles(1), Out, Line],
        ],
    );
}

/// Bit 31 alone says whether a channel has a pin (§6.16.5.23). The bits below it that have no field change nothing.
#[test]
fn the_highest_bit_disconnects_a_pin() {
    let mut memory = Small([0; 64]);
    for (data, wanted) in [
        (5, true),
        (1 << 30 | 5, true),
        (1 << 6 | 5, true),
        (1 << 31 | 5, false),
    ] {
        let mut unit = Pulses::new();
        for (offset, data) in [
            (0x500, 1),
            (0x508, 100),
            (0x520, BASE),
            (0x524, 1),
            (0x560, data),
        ] {
            unit.write(offset, data).expect("a register");
        }
        unit.start(SEQSTART);
        unit.advance(10, &mut memory);
        let pin = unit.outputs()[0].map(|(pin, _)| pin);
        assert_eq!(pin, wanted.then_some(5), "{data:#x}");
    }
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Pulses::new);
}

/// The rules once more in another way. The counter really goes up and down, and turns the pins over when it meets their values. What a
/// sequence plays is a list, which is written when the sequence begins: a period for each entry.
struct Second {
    registers: BTreeMap<&'static str, u32>,
    events: u32,
    line: Option<Counter>,
    values: [u32; 4],
    top: u32,
    list: Vec<Entry>,
    is_over: bool,
    rounds: u32,
    asked: Option<(usize, u32, u32)>,
    stop: bool,
    step: bool,
    strays: u64,
}

struct Counter {
    cycles: u32,
    value: u32,
    is_falling: bool,
    top: u32,
    levels: [bool; 4],
}

/// A period: whether new values count in it, from this address.
#[derive(Clone, Copy)]
struct Entry {
    which: usize,
    group: Option<u32>,
    /// The first period with the last values.
    is_end: bool,
}

const RESET: [(&str, u32); 20] = [
    ("shorts", 0),
    ("inten", 0),
    ("enable", 0),
    ("mode", 0),
    ("countertop", 0x3FF),
    ("prescaler", 0),
    ("decoder", 0),
    ("loop", 0),
    ("ptr0", 0),
    ("cnt0", 0),
    ("refresh0", 1),
    ("enddelay0", 0),
    ("ptr1", 0),
    ("cnt1", 0),
    ("refresh1", 1),
    ("enddelay1", 0),
    ("psel0", u32::MAX),
    ("psel1", u32::MAX),
    ("psel2", u32::MAX),
    ("psel3", u32::MAX),
];

impl Second {
    fn new() -> Self {
        Self {
            registers: RESET.into_iter().collect(),
            events: 0,
            line: None,
            values: [1 << 15; 4],
            top: 3,
            list: Vec::new(),
            is_over: false,
            rounds: 0,
            asked: None,
            stop: false,
            step: false,
            strays: 0,
        }
    }

    fn of(&self, name: &str, which: usize) -> u32 {
        self.registers[format!("{name}{which}").as_str()]
    }

    fn size(&self) -> u32 {
        [1, 2, 4, 4][(self.registers["decoder"] % 4) as usize]
    }

    fn happens(&mut self, event: u32) {
        self.events |= 1 << event;
        for (bit, from, task) in [(0, 4, 1), (1, 5, 1), (2, 7, 2), (3, 7, 3), (4, 7, 1)] {
            if from == event && self.registers["shorts"] >> bit & 1 == 1 {
                self.starts(task);
            }
        }
    }

    fn starts(&mut self, task: u32) {
        let has_pulses = self.line.is_some();
        match (self.registers["enable"], task) {
            (0, _) => {}
            (_, 1) if has_pulses => (self.stop, self.asked) = (true, None),
            (_, 1) => {
                self.asked = None;
                self.happens(1);
            }
            (_, 4) => self.step = has_pulses,
            (_, _) => {
                let which = task as usize - 2;
                self.asked = Some((which, self.of("ptr", which), self.of("cnt", which)));
            }
        }
    }

    /// The periods of a sequence, the last one first.
    fn writes(&mut self, which: usize, from: u32, count: u32) {
        let size = self.size();
        let groups = count / size;
        let is_by_step = self.registers["decoder"] >> 8 == 1;
        let mut list = Vec::new();
        for n in 0..groups.max(1) {
            let is_end = n + 1 == groups.max(1);
            list.push(Entry {
                which,
                group: (groups > 0).then(|| from.wrapping_add(2 * size * n)),
                is_end,
            });
            let mut more = self.of("refresh", which);
            if is_end {
                more += self.of("enddelay", which);
            }
            if !is_by_step {
                let again = Entry {
                    which,
                    group: None,
                    is_end: false,
                };
                list.extend((0..more).map(|_| again));
            }
        }
        list.reverse();
        self.list = list;
    }

    fn reads(&mut self, at: u32, memory: &Small) -> u32 {
        let mut byte = |at: u32| {
            let byte = memory.0.get(at.wrapping_sub(BASE) as usize).copied();
            self.strays += u64::from(byte.is_none());
            u32::from(byte.unwrap_or(0))
        };
        byte(at) + 256 * byte(at.wrapping_add(1))
    }

    /// A period begins.
    fn turns(&mut self, memory: &Small) {
        if self.line.is_none() {
            // A stop can count from now on.
            self.line = Some(Counter {
                cycles: 0,
                value: 0,
                is_falling: false,
                top: 0,
                levels: [false; 4],
            });
        }
        let is_by_step = self.registers["decoder"] >> 8 == 1;
        let steps = std::mem::take(&mut self.step) || !is_by_step;
        if let Some((which, from, count)) = self.asked.take() {
            (self.rounds, self.is_over) = (0, false);
            self.writes(which, from, count);
            self.happens(2 + which as u32);
            self.plays(memory);
        } else if steps && !self.is_over {
            if let (true, Some(last)) = (self.list.len() == 1, self.list.last().copied()) {
                // The list of the other sequence is written when this one is over.
                self.list.clear();
                let which = 1 - last.which;
                self.writes(which, self.of("ptr", which), self.of("cnt", which));
                self.happens(2 + which as u32);
                self.plays(memory);
            } else {
                self.list.pop();
                self.plays(memory);
            }
        }
        let top = if self.registers["decoder"] % 4 == 3 {
            self.top
        } else {
            self.registers["countertop"]
        };
        self.line = Some(Counter {
            cycles: 0,
            value: 0,
            is_falling: false,
            top: top.max(3),
            levels: self
                .values
                .map(|value| (value >> 15 == 1) != (value & 0x7FFF == 0)),
        });
    }

    /// The period at the end of the list.
    fn plays(&mut self, memory: &Small) {
        let Some(entry) = self.list.last().copied() else {
            return;
        };
        if let Some(from) = entry.group {
            let size = self.size();
            let group: Vec<u32> = (0..size)
                .map(|n| self.reads(from.wrapping_add(2 * n), memory))
                .collect();
            match self.registers["decoder"] % 4 {
                0 => self.values = [group[0]; 4],
                1 => self.values = [group[0], group[0], group[1], group[1]],
                2 => self.values.copy_from_slice(&group),
                _ => {
                    self.values[..3].copy_from_slice(&group[..3]);
                    self.top = group[3] & 0x7FFF;
                }
            }
        }
        if entry.is_end {
            self.happens(4 + entry.which as u32);
            self.rounds += entry.which as u32;
            match self.registers["loop"] {
                0 => self.is_over = true,
                loops if entry.which == 1 && self.rounds >= loops => {
                    self.is_over = true;
                    self.happens(7);
                }
                _ => {}
            }
        }
    }

    fn passes(&mut self, cycles: u32, memory: &Small) {
        for _ in 0..cycles {
            if self.line.is_none() {
                if self.asked.is_none() {
                    break;
                }
                self.turns(memory);
            }
            let is_step = {
                let line = self.line.as_mut().unwrap();
                line.cycles += 1;
                line.cycles == 1 << self.registers["prescaler"]
            };
            if is_step && self.counts() {
                self.happens(6);
                if std::mem::take(&mut self.stop) {
                    (self.line, self.step) = (None, false);
                    self.happens(1);
                }
                if self.line.is_some() || self.asked.is_some() {
                    self.turns(memory);
                }
            }
        }
    }

    /// The counter makes a step. The answer is whether the period is over.
    fn counts(&mut self) -> bool {
        let values = self.values;
        let is_both_ways = self.registers["mode"] == 1;
        let line = self.line.as_mut().unwrap();
        line.cycles = 0;
        if line.is_falling {
            line.value -= 1;
        } else {
            line.value += 1;
        }
        for (level, value) in line.levels.iter_mut().zip(values) {
            // At the top nothing changes: the pulse there has no width.
            if line.value == value & 0x7FFF && line.value != line.top {
                *level = !*level;
            }
        }
        if line.value == line.top {
            line.is_falling = is_both_ways;
            return !is_both_ways;
        }
        line.is_falling && line.value == 0
    }

    fn outputs(&self) -> [Option<(u32, bool)>; 4] {
        std::array::from_fn(|n| {
            let pin = self.of("psel", n);
            let line = self.line.as_ref()?;
            (pin < 1 << 31).then_some((pin % 64, line.levels[n]))
        })
    }

    fn sets(&mut self, name: &'static str, data: u32) {
        let mask = match name.trim_end_matches(['0', '1', '2', '3']) {
            "shorts" => 0x1F,
            "enable" | "mode" => 1,
            "countertop" | "cnt" => 0x7FFF,
            "prescaler" => 7,
            "decoder" => 0x103,
            "loop" => 0xFFFF,
            "refresh" | "enddelay" => 0xFF_FFFF,
            _ => u32::MAX,
        };
        self.registers.insert(name, data & mask);
        if self.registers["enable"] == 0 {
            (self.line, self.asked, self.stop, self.step) = (None, None, false, false);
        }
    }
}

#[test]
fn forty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3016_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let mut memory = Small([0; 64]);
    let (mut pulses, mut second) = (Pulses::new(), Second::new());
    let places: BTreeMap<&str, u64> = RESET
        .iter()
        .map(|(name, _)| (*name, offset_of(REGISTERS, name)))
        .collect();
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    let mut played = [0; 2];
    for step in 0..40_000 {
        let act = next(32);
        let place = format!("step {step}, act {act}");
        match act {
            0..=5 => {
                let task = [1, 2, 3, 4, 4, 4, 2, 3][next(8) as usize];
                pulses.store(4 * u64::from(task), W, 1).unwrap();
                second.starts(task);
            }
            6..=13 => {
                let which = next(2) as usize;
                let (name, data) = match next(20) {
                    0..=3 => ("enable", u32::from(next(12) != 0)),
                    4 => ("shorts", if next(2) == 0 { 0 } else { next(32) }),
                    5 => ("loop", [0, 1, 1, 2, 3][next(5) as usize]),
                    6..=7 => ("countertop", next(9)),
                    8..=9 => (["ptr0", "ptr1"][which], BASE + next(68)),
                    10..=11 => (["cnt0", "cnt1"][which], next(10)),
                    12 => (["enddelay0", "enddelay1"][which], next(3)),
                    13 => (["refresh0", "refresh1"][which], next(3)),
                    14 => {
                        let channel = next(4) as usize;
                        let name = ["psel0", "psel1", "psel2", "psel3"][channel];
                        (name, [next(48), next(48), u32::MAX][next(3) as usize])
                    }
                    // How values are read and how the counter goes is only changed at rest: within a period the second account knows no rule.
                    _ if second.line.is_some() || second.asked.is_some() => continue,
                    15..=16 => ("decoder", next(4) | next(2) << 8),
                    17..=18 => ("mode", next(2)),
                    _ => ("prescaler", next(3)),
                };
                // The list of a sequence is written with these when it begins.
                let is_live = !second.list.is_empty() && !second.is_over && second.line.is_some();
                if is_live && (name.starts_with("refresh") || name.starts_with("enddelay")) {
                    continue;
                }
                pulses.store(places[name], W, data.into()).unwrap();
                second.sets(name, data);
            }
            14..=17 => {
                let value = next(9) as u16 | (next(2) as u16) << 15;
                let at = 2 * next(32) as usize;
                memory.0[at..at + 2].copy_from_slice(&value.to_le_bytes());
            }
            18 if next(30) == 0 => {
                pulses = Pulses::new();
                second = Second::new();
            }
            _ => {
                let cycles = if next(4) == 0 { next(120) } else { next(9) };
                pulses.advance(cycles.into(), &mut memory);
                second.passes(cycles, &memory);
            }
        }
        for (name, wanted) in &second.registers {
            let found = pulses.load(places[name], W);
            assert_eq!(found, Ok((*wanted).into()), "{place}: {name}");
        }
        assert_eq!(pulses.signals.kept(), second.events, "{place}: events");
        assert_eq!(pulses.outputs(), second.outputs(), "{place}: pins");
        assert_eq!(pulses.strays(), second.strays, "{place}: strays");
        let is_working = second.line.is_some() || second.asked.is_some();
        assert_eq!(pulses.is_working(), is_working, "{place}");
        for (_, level) in pulses.outputs().into_iter().flatten() {
            played[usize::from(level)] += 1;
        }
        for event in 0..8 {
            if second.events >> event & 1 != 0 && next(3) == 0 {
                pulses.store(0x100 + 4 * u64::from(event), W, 0).unwrap();
                second.events &= !(1 << event);
                *seen.entry(event).or_default() += 1;
            }
        }
    }
    assert!(
        seen.len() == 7
            && seen.values().all(|count| *count > 200)
            && played.iter().all(|n| *n > 9_000),
        "how often each thing happened: {seen:?}, {played:?}"
    );
}
