//! The cache against its dossier's expected reads, against its table of registers, with the flash interface and the
//! model of a flash memory behind it, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::checks::Desk;
use super::*;
use crate::expectations::{pins, steps};
use crate::flash::Flash;
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use crate::rp2350_qmi::Qmi;
use semulith_core::env::AccessWidth::W;
use std::collections::BTreeMap;

const COUNTERS: &str =
    include_str!("../../../../profiles/rp2350-xip-lab-v0/expectations/counters.expected.sexp");
const ERRATUM: &str =
    include_str!("../../../../profiles/rp2350-xip-lab-v0/expectations/erratum.expected.sexp");
const PINNED: &str =
    include_str!("../../../../profiles/rp2350-xip-lab-v0/expectations/pinned.expected.sexp");
const STREAM: &str =
    include_str!("../../../../profiles/rp2350-xip-lab-v0/expectations/stream.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-xip-lab-v0/registers.sexp");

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

fn load(xip: &mut Xip, offset: u64) -> u32 {
    xip.load(offset, W).unwrap() as u32
}

fn store(xip: &mut Xip, offset: u64, data: u32) {
    xip.store(offset, W, data.into()).unwrap();
}

/// Two memories with zeros, but for four bytes at 0x100.
fn desk() -> Desk {
    let mut desk = Desk::default();
    desk.written
        .extend((0..0x200).map(|at| (0x100_0000 + at, 0)));
    desk.written.extend((0x100..).zip([0x11, 0x22, 0x33, 0x44]));
    desk
}

type Act<'a> = &'a dyn Fn(&mut Xip, &mut Desk) -> Option<u32>;

fn reads(address: u32) -> impl Fn(&mut Xip, &mut Desk) -> Option<u32> {
    move |xip, desk| Some(xip.fetch(address, 4, true, desk).unwrap().0 as u32)
}

/// Write to registers, and then to an address.
fn writes(
    registers: &'static [(u64, u32)],
    address: u32,
    data: u32,
) -> impl Fn(&mut Xip, &mut Desk) -> Option<u32> {
    move |xip, desk| {
        registers
            .iter()
            .for_each(|(at, data)| store(xip, *at, *data));
        let data = data.to_le_bytes();
        // a write to the window of maintenance has one byte
        let data = if address >> 26 == 6 {
            &data[..1]
        } else {
            &data[..]
        };
        xip.put(address, data, true, desk).unwrap();
        None
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[Act<'_>]) {
    let (mut xip, mut desk) = (Xip::default(), desk());
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        desk.log.clear();
        let word = act(&mut xip, &mut desk);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "memory" => Some(desk.log.len()),
                "asks" => Some(xip.is_requested().into()),
                _ => None,
            };
            if let Some(number) = number {
                assert_eq!(value.parse(), Ok(number), "step {}: {name}", index + 1);
                continue;
            }
            let found = match *name {
                "word" => word.unwrap(),
                _ => load(&mut xip, at(name)),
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

#[test]
fn a_line_from_its_first_read_to_the_memory() {
    hold(
        COUNTERS,
        &[
            &reads(0x1000_0100),
            &reads(0x1000_0100),
            &writes(&[], 0x1000_0100, 0x55),
            &reads(0x1000_0100),
            &writes(&[(CTRL, 0x483)], 0x1000_0100, 0x55),
            &reads(0x1400_0100),
            &writes(&[], 0x1800_0103, 0),
            &reads(0x1400_0100),
        ],
    );
}

#[test]
fn a_line_that_gets_a_wrong_address() {
    hold(
        ERRATUM,
        &[
            &writes(&[(CTRL, 0xC83)], 0x1100_0100, 0x77),
            &writes(&[], 0x1800_0101, 0),
            &reads(0x1000_0100),
            &|xip, desk| {
                writes(&[], 0x1800_0100, 0)(xip, desk);
                reads(0x1000_0100)(xip, desk)
            },
        ],
    );
}

#[test]
fn a_line_as_a_memory() {
    hold(
        PINNED,
        &[
            &|xip, desk| {
                writes(&[], 0x1BFF_C007, 0)(xip, desk);
                writes(&[], 0x13FF_C000, 0x1234_5678)(xip, desk)
            },
            &reads(0x13FF_C000),
            &|xip, desk| {
                xip.reset();
                reads(0x13FF_C000)(xip, desk)
            },
        ],
    );
}

#[test]
fn three_words_in_the_background() {
    let passes = |cycles: u64| {
        move |xip: &mut Xip, desk: &mut Desk| {
            xip.advance(cycles, desk);
            None
        }
    };
    hold(
        STREAM,
        &[
            &|xip, _| {
                store(xip, STREAM_ADDR, 0x1000_0100);
                store(xip, STREAM_CTR, 3);
                None
            },
            &passes(12),
            &passes(100),
            &|_, _| None,
            &passes(12),
        ],
    );
}

/// The flash interface with a flash memory.
struct Behind {
    qmi: Qmi,
    flash: Flash,
}

impl Memory for Behind {
    fn fetch(&mut self, address: u32, bytes: u32, is_translated: bool) -> Option<(u64, u64)> {
        self.qmi
            .fetch(address, bytes, is_translated, &mut self.flash)
            .ok()
    }

    fn put(&mut self, address: u32, data: &[u8], is_translated: bool) -> Option<u64> {
        self.qmi
            .put(address, data, is_translated, &mut self.flash)
            .ok()
    }
}

/// A program is read through all three, and a stream beside it.
#[test]
fn a_flash_memory_behind_the_cache() {
    let bytes: Vec<u8> = (0..0x8000_u32)
        .map(|at| ((at * 7) ^ (at >> 8)) as u8)
        .collect();
    let mut flash = Flash::new();
    assert!(flash.put(0, &bytes));
    let mut behind = Behind {
        qmi: Qmi::new(),
        flash,
    };
    let mut xip = Xip::new();
    store(&mut xip, STREAM_ADDR, 0x1000_4000);
    store(&mut xip, STREAM_CTR, 0x800);
    let mut streamed = Vec::new();
    let mut cycles = 0;
    for round in 0..3 {
        for place in (0..0x3000_u32).step_by(4) {
            let (word, time) = xip
                .fetch(0x1000_0000 | place, 4, true, &mut behind)
                .unwrap();
            let wanted = bytes[place as usize..][..4]
                .iter()
                .rev()
                .fold(0, |high, byte| high << 8 | u64::from(*byte));
            assert_eq!(word, wanted, "{place:#x} in round {round}");
            xip.advance(time + 1, &mut behind);
            behind.qmi.advance(1, &mut behind.flash);
            cycles += time + 1;
            if xip.is_requested() {
                streamed.extend(xip.take().to_le_bytes());
            }
        }
    }
    // the first time each line comes over one line of the flash memory, and then all of them are there
    assert_eq!(load(&mut xip, CTR_ACC), 3 * 0xC00);
    assert_eq!(load(&mut xip, CTR_HIT), 3 * 0xC00 - 0x600);
    assert!(cycles > 0x600 * 64 * 4);
    while streamed.len() < 0x2000 {
        xip.advance(300, &mut behind);
        streamed.extend(xip.take().to_le_bytes());
    }
    assert!(streamed == bytes[0x4000..0x6000], "the stream");
    assert_eq!(
        (
            behind.flash.notes().unknown,
            behind.flash.notes().out_of_form
        ),
        (0, 0)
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

    fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.below(list.len() as u32) as usize]
    }
}

/// A line, told by its whole address and a letter: `c`lean, `d`irty or `p`inned.
#[derive(Clone, Copy)]
struct Entry {
    first: u32,
    letter: char,
}

/// The rules told another way: a list of lines with their whole addresses, and a clock that never stands still.
struct Told {
    now: u64,
    free: u64,
    /// When the stream may read again.
    quiet: u64,
    control: u32,
    lines: BTreeMap<(u32, u32), Entry>,
    data: BTreeMap<(u32, u32), [u8; 8]>,
    chance: u32,
    hits: u32,
    all: u32,
    stream: (u32, u32),
    comes: Option<(u64, u32)>,
    queue: Vec<u32>,
    desk: Desk,
}

impl Told {
    fn new() -> Self {
        Self {
            now: 0,
            free: 0,
            quiet: 0,
            control: 0x83,
            lines: BTreeMap::new(),
            data: BTreeMap::new(),
            chance: 0x9E37_79B9,
            hits: 0,
            all: 0,
            stream: (0, 0),
            comes: None,
            queue: Vec::new(),
            desk: Desk::default(),
        }
    }

    const fn has(&self, bit: u32) -> bool {
        self.control >> bit & 1 == 1
    }

    fn passes(&mut self, cycles: u64) {
        let end = self.now + cycles;
        loop {
            if let Some((when, word)) = self.comes {
                if when > end {
                    break;
                }
                (self.now, self.comes) = (when, None);
                self.queue.push(word);
                self.stream = (self.stream.0.wrapping_add(4), self.stream.1 - 1);
            } else {
                let start = self.now.max(self.quiet);
                if self.stream.1 == 0 || self.queue.len() == 2 || start >= end {
                    break;
                }
                let (word, time) = self.desk.fetch(self.stream.0 % (1 << 25), 4, true).unwrap();
                self.comes = Some((start + time, word as u32));
                self.now = start;
            }
        }
        self.now = end;
    }

    /// The places of a set that a side has.
    fn places(&self, set: u32, side: u32) -> Vec<(u32, u32)> {
        if self.has(9) {
            vec![(set, side)]
        } else {
            vec![(set, 0), (set, 1)]
        }
    }

    fn found(&self, place: u32, side: u32) -> Option<(u32, u32)> {
        let places = self.places(place / 8 % 1024, side);
        places.into_iter().find(|at| {
            self.lines
                .get(at)
                .is_some_and(|line| line.first == place / 8 * 8)
        })
    }

    fn begins(&self) -> u64 {
        self.now
            .max(self.free)
            .max(self.comes.map_or(0, |(when, _)| when))
    }

    /// The memories have been busy until then.
    fn ends(&mut self, when: u64) -> u64 {
        (self.free, self.quiet) = (when, when + 9);
        when - self.now
    }

    fn writes_back(&mut self, at: (u32, u32)) -> Result<u64, Refusal> {
        let line = self.lines.get_mut(&at).unwrap();
        if line.letter != 'd' {
            return Ok(0);
        }
        if line.first >= 32 << 20 {
            return Err(Refusal);
        }
        line.letter = 'c';
        Ok(self.desk.put(line.first, &self.data[&at], true).unwrap())
    }

    fn access(
        &mut self,
        address: u32,
        bytes: u32,
        write: Option<&[u8]>,
        side: u32,
    ) -> Result<(u64, u64), Refusal> {
        let (window, place) = (address >> 26 & 3, address % (1 << 26));
        let is_shut = match window {
            1 => self.has(4 + side),
            2 => side == 1 && !self.has(8),
            3 => self.has(6 + side),
            _ => false,
        };
        if is_shut {
            return Err(Refusal);
        }
        if window == 2 {
            return Ok((
                0,
                if write.is_some() {
                    self.cares(place, side)?
                } else {
                    0
                },
            ));
        }
        let write_data = write.filter(|_| place >= 32 << 20 || self.has(10 + (place >> 24)));
        let uses = window == 0 && self.has(side);
        let mut time = 0;
        let mut there = if uses { self.found(place, side) } else { None };
        if there.is_some() {
            self.hits += 1;
        } else {
            if place >= 32 << 20 {
                return Err(Refusal);
            }
            let mut when = self.begins();
            let mut room = None;
            if uses {
                let places = self.places(place / 8 % 1024, side);
                let empty = places
                    .iter()
                    .copied()
                    .find(|at| !self.lines.contains_key(at));
                let chosen = empty.unwrap_or_else(|| {
                    // three shifts, in 64 bits
                    let mut chance = u64::from(self.chance);
                    chance = (chance ^ chance << 13) & 0xFFFF_FFFF;
                    chance ^= chance >> 17;
                    chance = (chance ^ chance << 5) & 0xFFFF_FFFF;
                    self.chance = chance as u32;
                    places[(chance >> 16) as usize % places.len()]
                });
                if self
                    .lines
                    .get(&chosen)
                    .is_none_or(|line| line.letter != 'p')
                {
                    if self.lines.contains_key(&chosen) {
                        when += self.writes_back(chosen)?;
                    }
                    room = Some(chosen);
                }
            }
            if let Some(room) = room {
                let (line, takes) = self.desk.fetch(place / 8 * 8, 8, true).unwrap();
                when += takes;
                self.lines.insert(
                    room,
                    Entry {
                        first: place / 8 * 8,
                        letter: 'c',
                    },
                );
                self.data.insert(room, line.to_le_bytes());
                there = Some(room);
                time = self.ends(when);
            } else {
                let (word, takes) = match write_data {
                    Some(data) => (0, self.desk.put(place, data, window < 3).unwrap()),
                    None => self.desk.fetch(place, bytes, window < 3).unwrap(),
                };
                self.all += 1;
                time = self.ends(when + takes);
                return Ok((if write.is_some() { 0 } else { word }, time));
            }
        }
        self.all += 1;
        let there = there.unwrap();
        let line = self.data.entry(there).or_default();
        let from = (place % 8) as usize;
        if let Some(data) = write_data {
            line[from..from + data.len()].copy_from_slice(data);
            let entry = self.lines.get_mut(&there).unwrap();
            entry.letter = if entry.letter == 'p' { 'p' } else { 'd' };
        }
        let word = (0..bytes as usize)
            .rev()
            .fold(0, |high, n| high << 8 | u64::from(line[from + n]));
        Ok((if write.is_some() { 0 } else { word }, time))
    }

    fn cares(&mut self, place: u32, side: u32) -> Result<u64, Refusal> {
        if self.has(3) {
            return Ok(0);
        }
        let named = (place / 8 % 1024, place >> 13 & 1);
        let named = self.places(named.0, side).contains(&named).then_some(named);
        let found = self.found(place, side);
        let line = if place % 8 < 2 {
            named.filter(|at| self.lines.contains_key(at))
        } else {
            found
        };
        match (place % 8, line) {
            (0 | 2, Some(at)) => {
                self.lines.remove(&at);
            }
            (1 | 3, Some(at)) if self.lines[&at].letter == 'd' => {
                let when = self.begins() + self.writes_back(at)?;
                if place % 8 == 1 {
                    // bits 13 to 25 of the access, and the set
                    self.lines.get_mut(&at).unwrap().first = (place >> 13 << 13) | (at.0 * 8);
                }
                return Ok(self.ends(when));
            }
            (7, _) => {
                if let Some(at) = named {
                    if let Some(old) = found {
                        self.lines.remove(&old);
                    }
                    self.lines.insert(
                        at,
                        Entry {
                            first: place / 8 * 8,
                            letter: 'p',
                        },
                    );
                }
            }
            _ => {}
        }
        Ok(0)
    }
}

/// Two hundred thousand steps in a few sets, with everything that a program can do.
#[test]
fn random_accesses_beside_a_second_account() {
    let mut dice = Dice(0xCAC4_E0FF_1CE5_0350);
    let mut kinds = [0; 4];
    for round in 0..200 {
        let (mut xip, mut desk, mut told) = (Xip::new(), Desk::default(), Told::new());
        for step in 0..1_000 {
            let what = format!("round {round}, step {step}");
            match dice.below(16) {
                0 => {
                    let mostly = [0x3, 0xC03, 0xC03, 0xC83, 0xD03, 0xE03];
                    let control = if dice.below(4) > 0 {
                        dice.of(&mostly)
                    } else {
                        dice.below(1 << 12)
                    };
                    xip.is_secure = dice.below(4) > 0;
                    store(&mut xip, CTRL, control);
                    if xip.is_secure {
                        let kept = control & !4;
                        told.control = if kept & 8 == 0 { kept } else { kept & !3 };
                    }
                }
                1 => match dice.below(5) {
                    0 => {
                        let address = dice.below(1 << 26) & !3;
                        store(&mut xip, STREAM_ADDR, address);
                        (told.stream.0, told.comes) = (address, None);
                    }
                    1 | 2 => {
                        let words = dice.below(5);
                        store(&mut xip, STREAM_CTR, words);
                        (told.stream.1, told.comes) = (words, None);
                    }
                    3 => {
                        store(&mut xip, CTR_HIT, 0);
                        told.hits = 0;
                    }
                    _ => {
                        store(&mut xip, CTR_ACC, 0);
                        told.all = 0;
                    }
                },
                2 | 3 => {
                    let cycles = dice.of(&[0, 1, 3, 8, 9, 10, 12, 20, 21, 40, 100]);
                    xip.advance(cycles, &mut desk);
                    told.passes(cycles);
                }
                4 => {
                    let word = if told.queue.is_empty() {
                        0
                    } else {
                        told.queue.remove(0)
                    };
                    let found = if dice.below(2) == 0 {
                        xip.take()
                    } else {
                        load(&mut xip, STREAM_FIFO)
                    };
                    assert_eq!(found, word, "{what}");
                }
                kind => {
                    let window = if kind < 8 {
                        2
                    } else {
                        dice.of(&[0, 0, 0, 0, 1, 3])
                    };
                    let line = dice.of(&[0, 1, 1023]) << 3
                        | dice.of(&[0, 1, 2, 3, 5, 0x800, 0x801, 0x1000, 0x1001, 0x1FFF]) << 13;
                    let size = dice.of(&[1, 2, 4, 8]);
                    let low = if window == 2 {
                        dice.of(&[0, 1, 1, 2, 3, 4, 5, 6, 7])
                    } else {
                        dice.below(8) & !(size - 1)
                    };
                    let address = 1 << 28 | window << 26 | line | low;
                    let is_secure = dice.below(4) > 0;
                    let data: Vec<u8> = (0..size).map(|_| dice.below(256) as u8).collect();
                    let is_write = window == 2 && dice.below(8) > 0 || dice.below(3) == 0;
                    let side = u32::from(!is_secure);
                    let (answer, wanted) = if is_write {
                        let answer = xip
                            .put(address, &data, is_secure, &mut desk)
                            .map(|time| (0, time));
                        (answer, told.access(address, size, Some(&data), side))
                    } else {
                        let answer = xip.fetch(address, size, is_secure, &mut desk);
                        (answer, told.access(address, size, None, side))
                    };
                    assert_eq!(
                        answer, wanted,
                        "{what}: {address:#x}, {size} bytes, a write: {is_write}"
                    );
                    kinds[usize::from(wanted.is_err())] += 1;
                }
            }
            assert_eq!(desk.cut(), told.desk.cut(), "{what}");
            let flags =
                u32::from(told.queue.is_empty()) << 1 | u32::from(told.queue.len() == 2) << 2;
            let wanted = [
                told.control,
                flags,
                told.hits,
                told.all,
                told.stream.0,
                told.stream.1,
            ];
            let found = [CTRL, STAT, CTR_HIT, CTR_ACC, STREAM_ADDR, STREAM_CTR]
                .map(|at| load(&mut xip, at));
            assert_eq!(found, wanted, "{what}");
        }
        assert_eq!(desk.written, told.desk.written, "round {round}");
        kinds[2] += told
            .lines
            .values()
            .filter(|line| line.letter == 'p')
            .count();
        kinds[3] += told
            .lines
            .values()
            .filter(|line| line.letter == 'd')
            .count();
    }
    assert!(
        kinds[0] > 90_000 && kinds[1] > 5_000 && kinds[2] > 50 && kinds[3] > 50,
        "{kinds:?}"
    );
}

/// The memories write the line first, and the stream waits as it does after every access.
#[test]
fn a_stream_waits_for_a_clean() {
    let (mut xip, mut desk) = (Xip::new(), Desk::default());
    store(&mut xip, CTRL, 0xC03);
    xip.put(0x1000_0040, &[7; 4], true, &mut desk).unwrap();
    xip.advance(100, &mut desk);
    store(&mut xip, STREAM_ADDR, 0x800);
    store(&mut xip, STREAM_CTR, 1);
    desk.cut();
    let waits = xip.put(0x1800_0043, &[0], true, &mut desk).unwrap();
    assert!(waits > 0);
    let written = desk.cut();
    xip.advance(waits + 9, &mut desk);
    assert_eq!(desk.cut(), "", "after {written}");
    xip.advance(1, &mut desk);
    assert_eq!(desk.cut(), "r800+4");
}

/// Memories that can be switched off.
struct Switched {
    desk: Desk,
    is_on: bool,
}

impl Memory for Switched {
    fn fetch(&mut self, address: u32, bytes: u32, is_translated: bool) -> Option<(u64, u64)> {
        self.desk
            .fetch(address, bytes, is_translated)
            .filter(|_| self.is_on)
    }

    fn put(&mut self, address: u32, data: &[u8], is_translated: bool) -> Option<u64> {
        self.desk
            .put(address, data, is_translated)
            .filter(|_| self.is_on)
    }
}

/// The place of a line that does not come is empty: the one that made room for it is gone.
#[test]
fn a_line_that_does_not_come() {
    let mut memory = Switched {
        desk: Desk::default(),
        is_on: true,
    };
    let mut xip = Xip::new();
    let mut is_there =
        |place: u32, memory: &mut Switched| xip.fetch(1 << 28 | place, 4, true, memory).is_ok();
    assert!(is_there(0x40, &mut memory) && is_there(0x2040, &mut memory));
    memory.is_on = false;
    assert!(!is_there(0x4040, &mut memory) && !is_there(0x4040, &mut memory));
    assert!(is_there(0x40, &mut memory) != is_there(0x2040, &mut memory));
}

/// After a reset the lines are left, and what no register shows.
#[test]
fn a_reset_leaves_the_lines() {
    let (mut xip, mut desk) = (Xip::new(), Desk::default());
    store(&mut xip, 0x20, 1);
    store(&mut xip, STREAM_CTR, 5);
    for n in 0..5 {
        xip.fetch(n << 13, 4, true, &mut desk).unwrap();
        xip.advance(60, &mut desk);
    }
    store(&mut xip, CTRL, 0);
    xip.is_secure = false;
    let before = xip.clone();
    xip.reset();
    assert_eq!(xip.off_map(), 1);
    let Xip {
        lines, data, dice, ..
    } = before;
    let wanted = Xip {
        lines,
        data,
        dice,
        off_map: 1,
        ..Xip::new()
    };
    assert_eq!(xip, wanted);
    assert_ne!(xip.dice, Xip::new().dice);
}

#[test]
fn single_bits_of_every_register() {
    single_bits_of_each(
        Xip::new,
        &[(STREAM_ADDR, 0xFFFF_FFFC), (STREAM_CTR, 0x3F_FFFF)],
    );
}

/// The same of the switches. A power-down takes the two enables with it.
#[test]
fn single_bits_of_the_switches() {
    let mut xip = Xip::new();
    let steps = [
        (0, !0, 0xFF8),
        (0, 0xFF3, 0xFF3),
        (3, 0x5A1, 0xA52),
        (1, 0x0F1, 0xAA3),
        (2, 0x501, 0xFA3),
        (2, 8, 0xFA8),
        (1, 3, 0xFA8),
        (3, 8, 0xFA0),
    ];
    for (place, data, wanted) in steps {
        store(&mut xip, CTRL + 0x1000 * place, data);
        assert_eq!(load(&mut xip, CTRL), wanted, "{data:#x} at place {place}");
    }
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Xip::new);
}
