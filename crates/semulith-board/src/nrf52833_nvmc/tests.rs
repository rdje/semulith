//! The flash and its controller against the dossier's expected reads, against its table of registers, and against a
//! second account of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::{B, W};
use std::collections::{BTreeMap, BTreeSet};

const PAGE_FILE: &str =
    include_str!("../../../../profiles/nrf52833-nvmc-lab-v0/expectations/page.expected.sexp");
const PARTS: &str =
    include_str!("../../../../profiles/nrf52833-nvmc-lab-v0/expectations/parts.expected.sexp");
const CACHE: &str =
    include_str!("../../../../profiles/nrf52833-nvmc-lab-v0/expectations/cache.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-nvmc-lab-v0/registers.sexp");

/// The first word of the last page.
const PLACE: usize = 0x7_F000;

/// What a program does, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    /// A store to [`PLACE`].
    Program(u32),
    Cycles(u64),
    Fetches(u32),
    /// A look at [`PLACE`].
    Look,
}
use Act::{Cycles, Fetches, Look, Program, Set};

fn number(stored: Stored) -> u32 {
    match stored {
        Stored::Taken => 0,
        Stored::Ignored => 1,
        Stored::Waits => 2,
        Stored::Faults => 3,
    }
}

fn word(bytes: &[u8], at: usize) -> u32 {
    bytes[at..at + 4]
        .iter()
        .rev()
        .fold(0, |word, byte| word << 8 | u32::from(*byte))
}

fn hold(file: &str, stimulus: &[&[Act]]) {
    let mut flash = Flash::new();
    flash.code_mut()[PLACE..PLACE + 4].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
    replay(REGISTERS, file, &mut flash, stimulus, |flash, act| {
        match *act {
            Set(name, data) => {
                let offset = offset_of(REGISTERS, name);
                flash.store(offset, W, data.into()).unwrap();
            }
            Program(data) => {
                let answer = flash.program(Area::Code, PLACE, W, data);
                return Some(("store", number(answer)));
            }
            Cycles(count) => flash.advance(count),
            Fetches(address) => {
                flash.fetch(address);
            }
            Look => return Some(("word", word(flash.code(), PLACE))),
        }
        None
    });
}

#[test]
fn a_page_is_erased_and_written() {
    hold(
        PAGE_FILE,
        &[
            &[Look],
            &[
                Set("config", 2),
                Set("erasepage", 0x7_F000),
                Cycles(1_399_999),
            ],
            &[Cycles(1), Look],
            &[Set("config", 1), Program(0xFFFF_00FF), Cycles(679)],
            &[Program(0x0FFF_FFF0), Cycles(1), Look],
            &[Cycles(680), Look],
            &[Set("config", 0), Program(0), Cycles(680), Look],
        ],
    );
}

#[test]
fn an_erase_in_parts() {
    hold(
        PARTS,
        &[
            &[
                Set("config", 2),
                Set("erasepagepartialcfg", 0x2C),
                Set("erasepagepartial", 0x7_F000),
                Cycles(47 * 16_000),
            ],
            &[Cycles(16_000)],
            &[Set("erasepagepartial", 0x7_F000), Cycles(48 * 16_000), Look],
        ],
    );
}

#[test]
fn the_cache_counts() {
    let twice = || [Fetches(0x100), Fetches(0x100)];
    let [a, b] = twice();
    let [c, d] = twice();
    let [e, f] = twice();
    hold(
        CACHE,
        &[
            &[Set("icachecnf", 0x101), Fetches(0x100)],
            &[a, b],
            &[Set("config", 1), c, d],
            &[Set("config", 0), Set("imiss", 0), e, f],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Flash::new);
}

/// An operation by what it changes, and when it is over.
#[derive(Clone)]
enum Change {
    /// A word gets zeros.
    Zeros(usize, u32),
    /// These words get ones, and these pages have no parts any more.
    Ones(std::ops::Range<usize>),
    /// A page has been erased for so many milliseconds more.
    Longer(usize, u32),
}

/// The rules once more in another way: all words in one row, first the pages and then the user's settings, and each
/// operation with the time at which it is over.
struct Second {
    now: u64,
    words: Vec<u32>,
    settings: Vec<u32>,
    /// What will change, the next one first.
    changes: Vec<(u64, Change)>,
    is_erase: bool,
    parts: BTreeMap<usize, u32>,
    registers: BTreeMap<&'static str, u32>,
    /// The addresses of the lines in the cache, by their place there.
    cached: BTreeMap<u32, u32>,
    is_low: bool,
    is_protected: bool,
}

/// Words of the pages, and of all.
const CODE_WORDS: usize = 0x2_0000;
const ALL_WORDS: usize = CODE_WORDS + 194;

impl Second {
    fn new() -> Self {
        Self {
            now: 0,
            words: vec![u32::MAX; ALL_WORDS],
            settings: vec![u32::MAX; 194],
            changes: Vec::new(),
            is_erase: false,
            parts: BTreeMap::new(),
            registers: [
                ("config", 0),
                ("erasepagepartialcfg", 10),
                ("icachecnf", 0),
                ("ihit", 0),
                ("imiss", 0),
            ]
            .into(),
            cached: BTreeMap::new(),
            is_low: false,
            is_protected: false,
        }
    }

    fn passes(&mut self, cycles: u64) {
        self.now += cycles;
        while self.changes.first().is_some_and(|(at, _)| *at <= self.now) {
            match self.changes.remove(0).1 {
                Change::Zeros(at, data) => self.words[at] &= data,
                Change::Ones(range) => {
                    self.parts.retain(|page, _| !range.contains(&(1024 * page)));
                    self.words[range].fill(u32::MAX);
                }
                Change::Longer(page, part) => {
                    let sum = self.parts.entry(page).or_default();
                    *sum += part;
                    // 87.5 ms, in halves of a millisecond.
                    if 2 * *sum >= 175 {
                        self.parts.remove(&page);
                        self.words[1024 * page..1024 * (page + 1)].fill(u32::MAX);
                    }
                }
            }
        }
    }

    fn program(&mut self, at: usize, width: AccessWidth, is_whole: bool, data: u32) -> Stored {
        if width != W || !is_whole {
            Stored::Faults
        } else if self.registers["config"] != 1 {
            Stored::Ignored
        } else if self.is_low {
            Stored::Faults
        } else if self.room() == 0 {
            Stored::Waits
        } else {
            let begin = self.changes.last().map_or(self.now, |(at, _)| *at);
            self.changes.push((begin + 680, Change::Zeros(at, data)));
            self.is_erase = false;
            Stored::Taken
        }
    }

    /// `READYNEXT`.
    fn room(&self) -> u32 {
        let is_erase = self.is_erase && !self.changes.is_empty();
        u32::from(self.changes.len() < 2 && !is_erase)
    }

    /// A register is written.
    fn sets(&mut self, name: &'static str, data: u32) {
        let page = data as usize / 4096;
        let part = self.registers["erasepagepartialcfg"];
        let change = match name {
            "config" => {
                self.registers.insert(name, data & 3);
                if matches!(data & 3, 1 | 2) {
                    self.cached.clear();
                }
                return;
            }
            "erasepagepartialcfg" => {
                self.registers.insert(name, data & 0x7F);
                return;
            }
            "icachecnf" => {
                self.registers.insert(name, data & 0x101);
                if data & 1 == 0 {
                    self.cached.clear();
                }
                return;
            }
            "ihit" | "imiss" => {
                if data == 0 {
                    self.registers.insert(name, 0);
                }
                return;
            }
            "eraseall" if data & 1 == 1 => (173 * 16_000, Change::Ones(0..ALL_WORDS)),
            "eraseuicr" if data & 1 == 1 && !self.is_protected => {
                (87_500 * 16, Change::Ones(CODE_WORDS..ALL_WORDS))
            }
            "erasepage" | "erasepcr0" if page < 128 => {
                (87_500 * 16, Change::Ones(1024 * page..1024 * (page + 1)))
            }
            "erasepagepartial" if page < 128 && part != 0 => {
                (u64::from(part) * 1090 * 16, Change::Longer(page, part))
            }
            _ => return,
        };
        if self.registers["config"] == 2 && !self.is_low && self.changes.is_empty() {
            self.changes.push((self.now + change.0, change.1));
            self.is_erase = true;
        }
    }

    fn fetches(&mut self, address: u32) -> bool {
        let settings = self.registers["icachecnf"];
        if settings & 1 == 0 {
            return false;
        }
        let (place, line) = (address % 2048 / 16, address & !15);
        let is_hit = self.cached.get(&place) == Some(&line);
        if matches!(self.registers["config"], 0 | 3) {
            self.cached.insert(place, line);
        }
        if settings & 0x100 != 0 {
            *self
                .registers
                .get_mut(if is_hit { "ihit" } else { "imiss" })
                .unwrap() += 1;
        }
        is_hit
    }

    fn resets(&mut self) {
        let fresh = Self::new();
        self.registers = fresh.registers;
        self.changes.clear();
        self.cached.clear();
        self.settings = self.words[CODE_WORDS..].to_vec();
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3055_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut flash, mut second) = (Flash::new(), Second::new());
    let names = [
        "erasepage",
        "erasepcr0",
        "erasepagepartial",
        "erasepagepartial",
        "erasepagepartial",
        "eraseuicr",
        "eraseall",
        "erasepagepartialcfg",
        "icachecnf",
        "ihit",
        "imiss",
        "config",
        "config",
        "config",
        "config",
        "config",
    ];
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    // Every word that has been written since everything was erased.
    let mut touched = BTreeSet::new();
    for step in 0..20_000 {
        let what = next(20);
        let place = format!("step {step}, act {what}");
        match what {
            0..=6 => {
                // A few words of the first two pages and of the last one, and some of the user's settings.
                let at = [
                    next(4) as usize,
                    1024 + next(4) as usize,
                    CODE_WORDS - 1 - next(4) as usize,
                    CODE_WORDS + next(194) as usize,
                ][next(4) as usize];
                let data = next(1 << 16) << 16 | next(1 << 16) | next(1 << 31);
                let (width, extra) = [(W, 0), (W, 0), (W, 0), (B, 0), (W, 2)][next(5) as usize];
                let (area, offset) = match at.checked_sub(CODE_WORDS) {
                    None => (Area::Code, 4 * at),
                    Some(at) => (Area::User, 4 * at),
                };
                let answer = flash.program(area, offset + extra, width, data);
                let wanted = second.program(at, width, extra == 0, data);
                assert_eq!(answer, wanted, "{place}");
                touched.insert(at);
                *seen
                    .entry(["taken", "ignored", "waits", "faults"][number(answer) as usize])
                    .or_default() += 1;
            }
            7..=11 => {
                let name = names[next(16) as usize];
                let data = match name {
                    "config" => [0, 1, 1, 2, 2, 2, 3][next(7) as usize],
                    "erasepagepartialcfg" => [0, 30 + next(50), next(256)][next(3) as usize],
                    "icachecnf" => u32::from(next(3) != 0) | next(4) << 8,
                    "ihit" | "imiss" | "eraseall" | "eraseuicr" => next(3),
                    _ => [0, 0x1000, 0x7_F000, 0x7_FFFC, 0x8_0000][next(5) as usize] + next(4),
                };
                let offset = offset_of(REGISTERS, name);
                flash.store(offset, W, data.into()).unwrap();
                second.sets(name, data);
            }
            12..=14 => {
                let count = [next(700), next(3000), next(3_000_000)][next(3) as usize];
                let before = second.parts.len();
                flash.advance(count.into());
                second.passes(count.into());
                *seen.entry("a part").or_default() += u32::from(second.parts.len() > before);
                *seen.entry("the last part").or_default() += u32::from(second.parts.len() < before);
            }
            15..=17 => {
                let address =
                    [next(64), next(64), 0x800 + next(64), next(0x8_0000)][next(4) as usize];
                let is_hit = flash.fetch(address);
                assert_eq!(is_hit, second.fetches(address), "{place}: {address:#x}");
                *seen.entry("found").or_default() += u32::from(is_hit);
            }
            18 => {
                (second.is_low, second.is_protected) = (next(8) == 0, next(2) == 0);
                flash.supply_is_low(second.is_low);
                flash.protect(second.is_protected);
            }
            _ if next(12) == 0 => {
                flash.reset();
                second.resets();
            }
            _ => {}
        }
        for (name, wanted) in [
            ("ready", second.changes.is_empty().into()),
            ("readynext", second.room()),
        ]
        .into_iter()
        .chain(second.registers.iter().map(|(name, value)| (*name, *value)))
        {
            let found = flash.load(offset_of(REGISTERS, name), W);
            assert_eq!(found, Ok(wanted.into()), "{place}: {name}");
        }
        let halts = !second.changes.is_empty();
        assert_eq!(
            [0, 0x7_FFFE].map(|at| flash.halts(at)),
            [halts; 2],
            "{place}"
        );
        assert!(!flash.halts(0x8_0000), "{place}: a program in the RAM");
        for at in &touched {
            let found = match at.checked_sub(CODE_WORDS) {
                None => word(flash.code(), 4 * at),
                Some(at) => {
                    let setting = word(flash.settings(), 4 * at);
                    assert_eq!(setting, second.settings[at], "{place}: setting {at}");
                    word(flash.user(), 4 * at)
                }
            };
            assert_eq!(found, second.words[*at], "{place}: word {at:#x}");
        }
    }
    assert!(
        seen.len() == 7 && seen.values().all(|count| *count > 30),
        "how often each thing happened: {seen:?}"
    );
}
