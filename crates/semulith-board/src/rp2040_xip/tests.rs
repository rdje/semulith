//! The cache against its dossier's expected reads, against its table of registers, against a second account of its
//! rules, and before the interface and the model of a flash memory.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::flash::Flash;
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use crate::rp2040_ssi::{self, Ssi};
use semulith_core::env::AccessWidth::W;

const COUNTERS: &str =
    include_str!("../../../../profiles/rp2040-xip-lab-v0/expectations/counters.expected.sexp");
const WINDOWS: &str =
    include_str!("../../../../profiles/rp2040-xip-lab-v0/expectations/windows.expected.sexp");
const STREAM: &str =
    include_str!("../../../../profiles/rp2040-xip-lab-v0/expectations/stream.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-xip-lab-v0/registers.sexp");

/// A memory with a word that tells its address. It remembers what it was asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slow {
    /// Cycles for a word.
    pub cycles: u64,
    pub asked: Vec<u32>,
    /// It is silent from here on, if this is not 0.
    pub end: u32,
}

impl Slow {
    pub const fn new(cycles: u64) -> Self {
        Self {
            cycles,
            asked: Vec::new(),
            end: 0,
        }
    }

    /// What it holds.
    pub const fn holds(address: u32) -> u32 {
        if address == 0x100 {
            0x4433_2211
        } else {
            address.wrapping_mul(0x9E37_79B1) ^ 0x5A5A_0000
        }
    }
}

impl Memory for Slow {
    fn word(&mut self, address: u32) -> Option<(u32, u64)> {
        self.asked.push(address);
        let is_there = self.end == 0 || address < self.end;
        is_there.then(|| (Self::holds(address), self.cycles))
    }
}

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

fn load(cache: &mut Cache, offset: u64) -> u32 {
    cache.load(offset, W).unwrap() as u32
}

fn store(cache: &mut Cache, offset: u64, data: u32) {
    cache.store(offset, W, data.into()).unwrap();
}

/// A cache whose first flush is over.
pub fn ready(memory: &mut Slow) -> Cache {
    let mut cache = Cache::new();
    cache.advance(FLUSHING, memory);
    cache
}

type Act<'a> = &'a dyn Fn(&mut Cache, &mut Slow) -> Option<u32>;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut cache: Cache, stimulus: &[Act<'_>]) {
    let mut memory = Slow::new(20);
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        memory.asked.clear();
        let word = act(&mut cache, &mut memory);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "memory" => Some(memory.asked.len()),
                "asks" => Some(cache.is_requested().into()),
                _ => None,
            };
            if let Some(number) = number {
                assert_eq!(value.parse(), Ok(number), "step {}: {name}", index + 1);
                continue;
            }
            let found = match *name {
                "word" => word.unwrap(),
                _ => load(&mut cache, at(name)),
            };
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

/// A read that is over before the next step.
fn reads(address: u32) -> impl Fn(&mut Cache, &mut Slow) -> Option<u32> {
    move |cache, memory| {
        let (word, waits) = cache.fetch(address, memory).unwrap();
        cache.advance(waits, memory);
        Some(word)
    }
}

fn passes(cycles: u64) -> impl Fn(&mut Cache, &mut Slow) -> Option<u32> {
    move |cache, memory| {
        cache.advance(cycles, memory);
        None
    }
}

#[test]
fn the_example_of_the_data_sheet() {
    let again = reads(0x1000_0100);
    hold(
        COUNTERS,
        Cache::default(),
        &[
            &|cache, memory| {
                store(cache, FLUSH, 1);
                cache.advance(2_000, memory);
                store(cache, CTR_ACC, 1);
                store(cache, CTR_HIT, 1);
                None
            },
            &again,
            &again,
            &|cache, memory| {
                assert_eq!(cache.put(0x1000_0100, &[0; 4]), Ok(0));
                again(cache, memory)
            },
            &again,
        ],
    );
}

#[test]
fn one_address_in_four_windows() {
    hold(
        WINDOWS,
        ready(&mut Slow::new(0)),
        &[
            &reads(0x1100_0100),
            &reads(0x1200_0100),
            &reads(0x1100_0104),
            &reads(0x1300_0100),
            &|cache, memory| {
                store(cache, CTRL, 0);
                reads(0x1000_0100)(cache, memory)
            },
            &|cache, _| {
                store(cache, CTRL, 0xB);
                None
            },
        ],
    );
}

#[test]
fn three_words_in_the_background() {
    hold(
        STREAM,
        ready(&mut Slow::new(0)),
        &[
            &|cache, _| {
                store(cache, STREAM_ADDR, 0x1000_0100);
                store(cache, STREAM_CTR, 3);
                None
            },
            &passes(20),
            &passes(20),
            &passes(100),
            &|cache, _| Some(load(cache, STREAM_FIFO)),
            &passes(20),
        ],
    );
}

/// The interface of the flash memory, with a flash memory on its lines.
struct Behind {
    ssi: Ssi,
    flash: Flash,
}

impl Memory for Behind {
    fn word(&mut self, address: u32) -> Option<(u32, u64)> {
        self.ssi.fetch(address, &mut self.flash)
    }
}

#[test]
fn a_program_reads_through_all_three() {
    let bytes: Vec<u8> = (0..0x8000_u32).map(|at| (at ^ at >> 7) as u8).collect();
    let mut flash = Flash::new();
    assert!(flash.put(0, &bytes));
    let mut ssi = Ssi::new();
    // EBh: the instruction over one line, 24 bits of an address and 8 of the mode over four, 4 clocks, 32 bits
    for (register, data) in [
        (rp2040_ssi::CTRLR0, 0x5F_0300),
        (rp2040_ssi::BAUDR, 4),
        (rp2040_ssi::SPI_CTRLR0, 0xEB00_3219),
        (rp2040_ssi::SER, 1),
        (rp2040_ssi::SSIENR, 1),
    ] {
        ssi.store(register, W, data).unwrap();
    }
    let mut behind = Behind { ssi, flash };
    let mut cache = Cache::new();
    cache.advance(FLUSHING, &mut behind);
    let mut dice = Dice(0x5EED_0CAC_4E01);
    for _ in 0..20_000 {
        let place = dice.below(0x2000) * 4;
        let window = [0x10, 0x10, 0x11, 0x12, 0x13][dice.below(5) as usize];
        let (word, waits) = cache.fetch(window << 24 | place, &mut behind).unwrap();
        let from = place as usize;
        assert_eq!(word.to_le_bytes(), bytes[from..from + 4], "at {place:#x}");
        // one clock, and those of instruction, address, pause and data, each of 4 cycles
        let clocks = 1 + 8 + 6 + 6 + 8;
        assert!([0, 4 * clocks, 8 * clocks].contains(&waits), "{waits}");
        cache.advance(waits + 1, &mut behind);
    }
    let (hits, all) = (load(&mut cache, CTR_HIT), load(&mut cache, CTR_ACC));
    assert!(
        all == 20_000 && (4_000..9_000).contains(&hits),
        "{hits} of {all}"
    );
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % u64::from(end)) as u32
    }
}

/// The rules told another way: with the time of day, a list of lines in the order of their last use, and a memory of
/// single bytes.
struct Account {
    now: u64,
    is_on: bool,
    is_down: bool,
    is_strict: bool,
    /// The address of a line, and which half of the memory has it. The one that was used last is the last one.
    lines: Vec<(u32, u32)>,
    bytes: Vec<u8>,
    /// Until when a flush, the last access, and the pause of the stream last.
    flushes: u64,
    waits: u64,
    pauses: u64,
    /// Until when a read of the memory of the cache comes too early.
    early: u64,
    hits: u32,
    all: u32,
    address: u32,
    length: u32,
    /// When the word of the stream comes.
    comes: Option<u64>,
    queue: Vec<u32>,
    memory: Slow,
}

impl Account {
    fn new(cycles: u64) -> Self {
        Self {
            now: 0,
            is_on: true,
            is_down: false,
            is_strict: true,
            lines: Vec::new(),
            bytes: vec![0; 0x4000],
            flushes: 1025,
            waits: 0,
            pauses: 0,
            early: 0,
            hits: 0,
            all: 0,
            address: 0,
            length: 0,
            comes: None,
            queue: Vec::new(),
            memory: Slow::new(cycles),
        }
    }

    fn passes(&mut self, cycles: u64) {
        let end = self.now + cycles;
        loop {
            if let Some(comes) = self.comes {
                if comes > end {
                    break;
                }
                self.now = comes;
                self.comes = None;
                self.queue.push(Slow::holds(self.address & 0xFF_FFFC));
                self.address = self.address.wrapping_add(4);
                self.length -= 1;
            }
            let begins = self.now.max(self.pauses).max(self.flushes);
            if self.length == 0 || self.queue.len() > 1 || begins >= end {
                break;
            }
            self.memory.word(self.address & 0xFF_FFFF);
            self.comes = Some(begins + self.memory.cycles);
        }
        self.now = end;
    }

    /// The bytes of a line are here.
    fn place(line: u32, half: u32) -> usize {
        (half * 0x2000 + line % 0x2000) as usize
    }

    fn word_at(&self, from: usize) -> u32 {
        u32::from_le_bytes(self.bytes[from..from + 4].try_into().unwrap())
    }

    fn fetch(&mut self, address: u32) -> Result<(u32, u64), Refusal> {
        let (window, place) = (address >> 24, address & 0xFF_FFFC);
        if window == 0x15 {
            if self.is_on || self.is_down {
                return Err(Refusal::Fault);
            }
            let ends = self.waits.max(self.now) + u64::from(self.now < self.early);
            self.early = 0;
            self.waits = ends;
            return Ok((self.word_at(place as usize % 0x4000), ends - self.now));
        }
        self.all += 1;
        let line = place - place % 8;
        let mut ends = self.now.max(self.waits).max(self.flushes);
        let known = self.lines.iter().position(|(have, _)| *have == line);
        let asks = self.is_on && window < 0x12;
        if let (true, Some(n)) = (asks, known) {
            self.hits += 1;
            let line = self.lines.remove(n);
            self.lines.push(line);
            self.waits = ends;
            let from = Self::place(line.0, line.1) + (place % 8) as usize;
            return Ok((self.word_at(from), ends - self.now));
        }
        ends = ends.max(self.comes.unwrap_or(0));
        if self.is_on && window % 2 == 0 {
            let half = if let Some(n) = known {
                self.lines.remove(n).1
            } else {
                let same: Vec<_> = self
                    .lines
                    .iter()
                    .filter(|(have, _)| (have ^ line) % 0x2000 == 0)
                    .copied()
                    .collect();
                match same[..] {
                    [] => 0,
                    [(_, half)] => 1 - half,
                    [oldest, ..] => {
                        self.lines.retain(|have| *have != oldest);
                        oldest.1
                    }
                }
            };
            self.lines.push((line, half));
            for part in [line, line + 4] {
                let word = self.memory.word(part).unwrap().0;
                let from = Self::place(part, half);
                self.bytes[from..from + 4].copy_from_slice(&word.to_le_bytes());
                ends += self.memory.cycles;
            }
        } else {
            self.memory.word(place);
            ends += self.memory.cycles;
        }
        self.waits = ends;
        self.pauses = ends + 7;
        Ok((Slow::holds(place), ends - self.now))
    }

    fn put(&mut self, address: u32, data: &[u8]) -> Result<u64, Refusal> {
        let window = address >> 24;
        if window == 0x15 {
            if self.is_on || self.is_down {
                return Err(Refusal::Fault);
            }
            for (n, byte) in data.iter().enumerate() {
                self.bytes[(address as usize + n) % 0x4000] = *byte;
            }
            let ends = self.waits.max(self.now);
            self.early = ends + 2;
            return Ok(ends - self.now);
        }
        if window != 0x10 && self.is_strict {
            return Err(Refusal::Fault);
        }
        if window == 0x10 && self.is_on {
            let line = address & 0xFF_FFF8;
            self.lines.retain(|(have, _)| *have != line);
        }
        self.waits = self.waits.max(self.now).max(self.flushes);
        Ok(self.waits - self.now)
    }

    fn status(&self) -> u32 {
        [
            self.now >= self.flushes,
            self.queue.is_empty(),
            self.queue.len() == 2,
        ]
        .iter()
        .enumerate()
        .map(|(bit, is_set)| u32::from(*is_set) << bit)
        .sum()
    }
}

/// An address that often meets another one in the cache.
fn near(dice: &mut Dice) -> u32 {
    dice.below(5) * 0x2000 + dice.below(4) * 0x7F8 + dice.below(8)
}

#[test]
fn random_accesses_beside_a_second_account() {
    let mut dice = Dice(0x0CAC_4E5E_ED11);
    for round in 0..60 {
        let latency = [1, 9, 70][round % 3];
        let (mut cache, mut memory, mut told) =
            (Cache::new(), Slow::new(latency), Account::new(latency));
        for step in 0..2_000 {
            let why = format!("round {round}, step {step}");
            match dice.below(32) {
                0..=15 => {
                    let address = (0x10 + dice.below(4)) << 24 | near(&mut dice);
                    assert_eq!(
                        cache.fetch(address, &mut memory),
                        told.fetch(address),
                        "{why}"
                    );
                }
                16..=18 => {
                    let address = 0x1500_0000 | dice.below(16) << 20 | near(&mut dice);
                    assert_eq!(
                        cache.fetch(address, &mut memory),
                        told.fetch(address),
                        "{why}"
                    );
                }
                19..=21 => {
                    let width = 1 << dice.below(3);
                    let address = 0x1500_0000 | near(&mut dice) & !(width - 1);
                    let data = &dice.0.to_le_bytes()[..width as usize];
                    assert_eq!(cache.put(address, data), told.put(address, data), "{why}");
                }
                22..=24 => {
                    let address = (0x10 + dice.below(4)) << 24 | near(&mut dice);
                    assert_eq!(cache.put(address, &[1]), told.put(address, &[1]), "{why}");
                }
                25 => {
                    let word = [3, 3, 1, 0, 2, 8, 11][dice.below(7) as usize];
                    store(&mut cache, CTRL, word);
                    told.is_down = word & 8 != 0;
                    told.is_on = word & 1 != 0 && !told.is_down;
                    told.is_strict = word & 2 != 0;
                }
                26 if dice.below(4) == 0 => {
                    store(&mut cache, FLUSH, 1);
                    told.lines.clear();
                    told.flushes = told.now + 1025;
                }
                27 => {
                    let address = 0x10_0000 + dice.below(0x1000);
                    store(&mut cache, STREAM_ADDR, address);
                    told.address = address & !3;
                    told.comes = None;
                }
                28 => {
                    let length = dice.below(6);
                    store(&mut cache, STREAM_CTR, length);
                    told.length = length;
                    told.comes = None;
                }
                29 | 30 => {
                    let word = if told.queue.is_empty() {
                        0
                    } else {
                        told.queue.remove(0)
                    };
                    let found = if dice.below(2) == 0 {
                        cache.take()
                    } else {
                        load(&mut cache, STREAM_FIFO)
                    };
                    assert_eq!(found, word, "{why}");
                }
                _ if dice.below(4) == 0 => {
                    store(&mut cache, CTR_HIT, step);
                    store(&mut cache, CTR_ACC, step);
                    (told.hits, told.all) = (0, 0);
                }
                _ => {}
            }
            let cycles =
                u64::from([0, 1, 2, dice.below(12), dice.below(90), 400][dice.below(6) as usize]);
            cache.advance(cycles, &mut memory);
            told.passes(cycles);
            let found =
                [STAT, CTR_HIT, CTR_ACC, STREAM_ADDR, STREAM_CTR].map(|at| load(&mut cache, at));
            let wanted = [
                told.status(),
                told.hits,
                told.all,
                told.address,
                told.length,
            ];
            assert_eq!(found, wanted, "{why}");
            let waits =
                [told.waits.max(told.flushes), told.waits].map(|end| end.saturating_sub(told.now));
            let found = [cache.waits(FLUSH, false), cache.waits(FLUSH, true)];
            assert_eq!(found, waits, "{why}");
            assert_eq!(cache.is_requested(), !told.queue.is_empty(), "{why}");
            assert_eq!(memory.asked, told.memory.asked, "{why}");
        }
        assert!(told.all > 0 && *cache.data == *told.bytes, "round {round}");
    }
}

/// Many cycles at once are the same as one after another.
#[test]
fn many_cycles_at_once() {
    let mut memory = Slow::new(9);
    let mut one = Cache::new();
    store(&mut one, STREAM_ADDR, 0x1000_0100);
    store(&mut one, STREAM_CTR, 40);
    let (mut other, mut same) = (one.clone(), memory.clone());
    for round in 0..200 {
        let cycles = [1100, 5, 23, 61][round % 4];
        one.advance(cycles, &mut memory);
        (0..cycles).for_each(|_| other.advance(1, &mut same));
        assert_eq!((&one, &memory), (&other, &same));
        assert_eq!(one.take(), other.take());
        let word = one.fetch(0x1000_0200, &mut memory);
        assert_eq!(word, other.fetch(0x1000_0200, &mut same));
    }
    assert_eq!(load(&mut one, STREAM_CTR), 0);
}

/// What a reset leaves: the memory of the cache, and the counts that no program sees.
#[test]
fn a_reset_leaves_the_memory() {
    let mut memory = Slow::new(3);
    let mut cache = Cache::new();
    store(&mut cache, CTRL, 0);
    cache.put(0x1500_0010, &[1, 2, 3, 4]).unwrap();
    store(&mut cache, 0x20, 1);
    store(&mut cache, CTRL, 3);
    store(&mut cache, STREAM_CTR, 5);
    cache.advance(1040, &mut memory);
    cache.fetch(0x1000_0100, &mut memory).unwrap();
    let mut wanted = Cache::new();
    wanted.data.clone_from(&cache.data);
    wanted.notes = Notes { risky: 1 };
    wanted.off_map = 1;
    cache.reset();
    assert_eq!(cache, wanted);
    assert_eq!((cache.notes(), cache.off_map()), (Notes { risky: 1 }, 1));
    store(&mut cache, CTRL, 0);
    assert_eq!(cache.fetch(0x1500_0010, &mut memory), Ok((0x0403_0201, 0)));
}

/// A memory without an answer stops nothing but the read.
#[test]
fn a_memory_that_is_silent() {
    let mut memory = Slow::new(5);
    memory.end = 0x204;
    let mut cache = ready(&mut memory);
    let before = cache.clone();
    // the first word of the line is there, and the second one is not
    assert_eq!(
        cache.fetch(0x1000_0200, &mut memory),
        Err(Refusal::Unanswered)
    );
    assert_eq!(
        cache.fetch(0x1300_0300, &mut memory),
        Err(Refusal::Unanswered)
    );
    assert_eq!(load(&mut cache, CTR_ACC), 2);
    store(&mut cache, CTR_ACC, 0);
    assert_eq!(cache, before);
    store(&mut cache, STREAM_ADDR, 0x1000_0200);
    store(&mut cache, STREAM_CTR, 2);
    cache.advance(100, &mut memory);
    assert_eq!(load(&mut cache, STREAM_CTR), 1);
    memory.end = 0;
    cache.advance(5, &mut memory);
    assert_eq!(
        [cache.take(), cache.take()],
        [0x200, 0x204].map(Slow::holds)
    );
}

/// Two lines whose addresses differ in the highest bit are two lines, and only the four windows are the memory's.
#[test]
fn the_ends_of_the_memory() {
    let mut memory = Slow::new(4);
    let mut cache = ready(&mut memory);
    for address in [0x1000_0040, 0x1080_0040, 0x10FF_FFF8] {
        let wanted = Slow::holds(address & 0xFF_FFFF);
        assert_eq!(
            cache.fetch(address, &mut memory).map(|(word, _)| word),
            Ok(wanted)
        );
    }
    assert_eq!(
        (load(&mut cache, CTR_HIT), load(&mut cache, CTR_ACC)),
        (0, 3)
    );
    for window in [0x0F, 0x14, 0x16, 0x20] {
        assert_eq!(cache.fetch(window << 24, &mut memory), Err(Refusal::Fault));
    }
    assert_eq!(load(&mut cache, CTR_ACC), 3);
}

#[test]
fn single_bits_of_every_register() {
    single_bits_of_each(
        Cache::new,
        &[(STREAM_ADDR, 0xFFFF_FFFC), (STREAM_CTR, 0x3F_FFFF)],
    );
    let mut cache = Cache::new();
    let mut change = |place: u64, data: u32| {
        store(&mut cache, place * 0x1000, data);
        load(&mut cache, CTRL)
    };
    // CTRL, whose bit 3 clears bit 0
    let found = [
        (3, 2),
        (1, 3),
        (2, 8),
        (2, 1),
        (3, 8),
        (2, 1),
        (1, 0xFFFF_FFFF),
    ]
    .map(|(place, data)| change(place, data));
    assert_eq!(found, [1, 2, 0xA, 0xA, 2, 3, 8]);
    // bit 0 alone is a flush
    let mut cache = ready(&mut Slow::new(0));
    store(&mut cache, FLUSH, 0xFFFF_FFFE);
    assert_eq!(cache.waits(FLUSH, false), 0);
    // a 1 at any place but the last one is one, and the last one clears it
    for (place, waits) in [(0, FLUSHING), (1, FLUSHING), (2, FLUSHING), (3, 0)] {
        let mut cache = ready(&mut Slow::new(0));
        store(&mut cache, FLUSH + place * 0x1000, 0xFFFF_FFFF);
        assert_eq!(cache.waits(FLUSH, false), waits, "place {place}");
    }
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Cache::new);
}
