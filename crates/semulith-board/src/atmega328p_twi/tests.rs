//! The two-wire interface against its dossier's expected steps, against its table of registers, and on a bus with a
//! memory, with another master, and with more interfaces of its own kind.
//!
//! The memory and the other master know nothing of the model: they have only the two wires. What the program must find
//! in `TWSR` follows from Tables 22-2 to 22-5.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};
use std::collections::VecDeque;

const WRITE: &str =
    include_str!("../../../../profiles/atmega328p-twi-lab-v0/expectations/write.expected.sexp");
const READ: &str =
    include_str!("../../../../profiles/atmega328p-twi-lab-v0/expectations/read.expected.sexp");
const SLAVE: &str =
    include_str!("../../../../profiles/atmega328p-twi-lab-v0/expectations/slave.expected.sexp");
const LOST_FILE: &str =
    include_str!("../../../../profiles/atmega328p-twi-lab-v0/expectations/lost.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-twi-lab-v0/registers.sexp");

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }

    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
}

/// What a memory expects next.
#[derive(Clone, Copy, PartialEq)]
enum Expects {
    Nothing,
    Address,
    Place,
    Data,
    Reader,
}

/// A memory of 256 bytes. The first byte that it gets is a place, and the others are stored from there on. The last
/// quarter cannot be written, and it says no to such a byte.
struct Memory {
    address: u8,
    bytes: [u8; 256],
    place: u8,
    expects: Expects,
    bits: Vec<bool>,
    before: Lines,
    pulls: Pulls,
    /// How long it may hold SCL after each bit, and for how long it still does.
    slowness: u32,
    holds: u32,
}

impl Memory {
    fn new(address: u8) -> Self {
        Self {
            address,
            bytes: [0; 256],
            place: 0,
            expects: Expects::Nothing,
            bits: Vec::new(),
            before: Lines {
                clock: true,
                data: true,
            },
            pulls: Pulls::default(),
            slowness: 0,
            holds: 0,
        }
    }

    fn cycle(&mut self, now: Lines, random: &mut Random) {
        let before = std::mem::replace(&mut self.before, now);
        self.holds = self.holds.saturating_sub(1);
        match (before.clock, now.clock) {
            (true, true) if before.data != now.data => {
                self.bits.clear();
                self.expects = if now.data {
                    Expects::Nothing
                } else {
                    Expects::Address
                };
            }
            (false, true) => self.bits.push(now.data),
            (true, false) => {
                self.low();
                if self.slowness > 0 && random.below(3) == 0 {
                    self.holds = 1 + random.below(self.slowness);
                }
            }
            _ => {}
        }
        self.pulls.clock = self.holds > 0;
    }

    /// SCL is low now.
    fn low(&mut self) {
        let byte = self
            .bits
            .iter()
            .take(8)
            .fold(0, |byte, bit| byte << 1 | u8::from(*bit));
        self.pulls.data = false;
        if self.bits.len() == 8 {
            self.pulls.data = match self.expects {
                Expects::Address => byte >> 1 == self.address,
                Expects::Place => true,
                Expects::Data => self.place < 0xC0,
                _ => false,
            };
        }
        if self.bits.len() == 9 {
            let is_yes = !self.bits[8];
            let is_own = byte >> 1 == self.address;
            self.bits.clear();
            self.expects = match self.expects {
                Expects::Address if is_own && byte & 1 == 0 => Expects::Place,
                Expects::Address if is_own => Expects::Reader,
                Expects::Place => {
                    self.place = byte;
                    Expects::Data
                }
                Expects::Data if is_yes => {
                    self.bytes[usize::from(self.place)] = byte;
                    self.place = self.place.wrapping_add(1);
                    Expects::Data
                }
                Expects::Reader => {
                    self.place = self.place.wrapping_add(1);
                    if is_yes {
                        Expects::Reader
                    } else {
                        Expects::Nothing
                    }
                }
                _ => Expects::Nothing,
            };
        }
        if self.expects == Expects::Reader && self.bits.len() < 8 {
            self.pulls.data = self.bytes[usize::from(self.place)] << self.bits.len() & 0x80 == 0;
        }
    }
}

/// What another master does with the wires, one after the other.
#[derive(Clone, Copy)]
enum Act {
    PullClock(bool),
    PullData(bool),
    Wait(u32),
    UntilHigh,
    Read,
}

#[derive(Default)]
struct Master {
    acts: VecDeque<Act>,
    waits: u32,
    pulls: Pulls,
    /// The levels of SDA that it has read.
    heard: Vec<bool>,
}

impl Master {
    fn cycle(&mut self, now: Lines) {
        if self.waits > 0 {
            self.waits -= 1;
            return;
        }
        while let Some(act) = self.acts.pop_front() {
            match act {
                Act::PullClock(pull) => self.pulls.clock = pull,
                Act::PullData(pull) => self.pulls.data = pull,
                Act::Read => self.heard.push(now.data),
                Act::UntilHigh if now.clock => {}
                Act::UntilHigh => {
                    self.acts.push_front(act);
                    return;
                }
                Act::Wait(cycles) => {
                    self.waits = cycles - 1;
                    return;
                }
            }
        }
    }

    /// SDA has this level before SCL goes high, and another one while it is.
    fn mark(&mut self, half: u32, is_start: bool) {
        let up = [
            Act::PullData(!is_start),
            Act::Wait(half),
            Act::PullClock(false),
            Act::UntilHigh,
            Act::Wait(half),
        ];
        self.acts.extend(up);
        self.acts.extend([
            Act::PullData(is_start),
            Act::Wait(half),
            Act::PullClock(is_start),
            Act::Wait(3),
        ]);
    }

    fn bit(&mut self, half: u32, bit: bool) {
        self.acts.extend([
            Act::PullData(!bit),
            Act::Wait(half),
            Act::PullClock(false),
            Act::UntilHigh,
        ]);
        self.acts
            .extend([Act::Wait(half / 2), Act::Read, Act::Wait(half - half / 2)]);
        self.acts.extend([
            Act::PullClock(true),
            Act::Wait(2),
            Act::PullData(false),
            Act::Wait(1),
        ]);
    }

    /// Eight bits and the answer.
    fn byte(&mut self, half: u32, byte: u8, is_yes: bool) {
        (0..8)
            .rev()
            .for_each(|bit| self.bit(half, byte >> bit & 1 != 0));
        self.bit(half, !is_yes);
    }

    /// The last nine levels, as a byte and an answer.
    fn last(&self) -> (u8, bool) {
        let bits = &self.heard[self.heard.len() - 9..];
        (
            bits[..8]
                .iter()
                .fold(0, |byte, bit| byte << 1 | u8::from(*bit)),
            !bits[8],
        )
    }
}

/// Two wires, and who is connected to them.
struct Wires {
    chips: Vec<Twi>,
    memory: Memory,
    master: Master,
    random: Random,
}

impl Wires {
    fn new(chips: usize) -> Self {
        Self {
            chips: vec![Twi::new(); chips],
            memory: Memory::new(0x50),
            master: Master::default(),
            random: Random(0x7EA_CAFE),
        }
    }

    fn lines(&self) -> Lines {
        let all = || {
            self.chips
                .iter()
                .map(Twi::pulls)
                .chain([self.memory.pulls, self.master.pulls])
        };
        Lines {
            clock: !all().any(|pulls| pulls.clock),
            data: !all().any(|pulls| pulls.data),
        }
    }

    fn cycles(&mut self, count: u32) {
        for _ in 0..count {
            let now = self.lines();
            self.chips.iter_mut().for_each(|chip| chip.cycle(now));
            self.memory.cycle(now, &mut self.random);
            self.master.cycle(now);
        }
    }

    /// The first chip's program writes a register.
    fn store(&mut self, at: u16, data: u8) {
        self.chips[0].write(at, data, ALL).unwrap();
        self.cycles(1);
    }

    fn load(&mut self, at: u16) -> u8 {
        self.chips[0].read(at).unwrap()
    }

    /// Until TWINT is 1, and `TWSR` has its number.
    fn until_told(&mut self) -> u8 {
        for _ in 0..200_000 {
            if self.load(TWCR) & 0x80 != 0 {
                self.cycles(1);
                return self.load(TWSR) & 0xF8;
            }
            self.cycles(1);
        }
        panic!("TWINT stays 0");
    }

    fn act(&mut self, control: u8) -> u8 {
        self.store(TWCR, control);
        self.until_told()
    }

    /// Until the other master has done everything.
    fn until_done(&mut self) {
        let mut count = 0;
        while !self.master.acts.is_empty() || self.master.waits > 0 {
            self.cycles(1);
            count += 1;
            assert!(count < 200_000, "the other master waits");
        }
        self.cycles(2);
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut wires: Wires, stimulus: &[&dyn Fn(&mut Wires)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut wires);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "twcr" => wires.load(TWCR),
                "twsr" => wires.load(TWSR),
                "twdr" => wires.load(TWDR),
                "scl" => wires.lines().clock.into(),
                "sda" => wires.lines().data.into(),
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

#[test]
fn a_byte_for_a_memory() {
    let pass = |cycles| move |wires: &mut Wires| wires.cycles(cycles);
    hold(
        WRITE,
        Wires::new(1),
        &[
            &|wires| {
                wires.store(TWCR, 0xA4);
                wires.cycles(8);
            },
            &pass(8),
            &pass(1),
            &pass(1),
            &|wires| {
                wires.store(TWDR, 0xA0);
                wires.store(TWCR, 0x84);
            },
            &pass(8),
            &pass(16),
            &pass(120),
            &pass(2),
            &|wires| {
                wires.store(TWDR, 0x37);
                wires.store(TWCR, 0x84);
                wires.cycles(146);
            },
            &|wires| wires.store(TWCR, 0x94),
            &pass(8),
            &pass(9),
        ],
    );
}

#[test]
fn two_bytes_from_a_memory() {
    let mut wires = Wires::new(1);
    (wires.memory.bytes[0], wires.memory.bytes[1]) = (0x5A, 0xC3);
    let act = |control| {
        move |wires: &mut Wires| {
            wires.act(control);
        }
    };
    let call = |address| {
        move |wires: &mut Wires| {
            wires.store(TWDR, address);
            wires.act(0x84);
        }
    };
    hold(
        READ,
        wires,
        &[
            &act(0xA4),
            &call(0xA1),
            &act(0xC4),
            &act(0x84),
            &act(0xA4),
            &call(0xA3),
        ],
    );
}

#[test]
fn another_chip_is_the_master() {
    let mut wires = Wires::new(1);
    wires.store(TWAR, 0x31);
    wires.store(TWCR, 0x44);
    let other = |control: Option<u8>, marks: &'static [bool], byte: Option<u8>, is_yes| {
        move |wires: &mut Wires| {
            if let Some(control) = control {
                wires.store(TWCR, control);
            }
            marks
                .iter()
                .for_each(|is_start| wires.master.mark(20, *is_start));
            if let Some(byte) = byte {
                wires.master.byte(20, byte, is_yes);
            }
            wires.until_done();
        }
    };
    hold(
        SLAVE,
        wires,
        &[
            &other(None, &[true], Some(0x30), false),
            &other(Some(0xC4), &[], Some(0x99), false),
            &other(Some(0xC4), &[true], None, false),
            &other(Some(0xC4), &[], Some(0x31), false),
            &|wires| {
                wires.store(TWDR, 0x77);
                other(Some(0x84), &[], Some(0xFF), true)(wires);
            },
            &other(Some(0xC4), &[false, true], Some(0), false),
            &other(Some(0x84), &[], Some(0x12), false),
        ],
    );
}

/// The second chip is the other master.
#[test]
fn two_masters_at_once() {
    fn both(wires: &mut Wires, at: u16, first: u8, second: u8) {
        wires.chips[1].write(at, second, ALL).unwrap();
        wires.store(at, first);
    }
    let mut wires = Wires::new(2);
    both(&mut wires, TWAR, 0x30, 0x70);
    let send = |first, second| {
        move |wires: &mut Wires| {
            both(wires, TWDR, first, second);
            both(wires, TWCR, 0xC4, 0xC4);
            wires.until_told();
        }
    };
    hold(
        LOST_FILE,
        wires,
        &[
            &|wires| {
                both(wires, TWCR, 0xE4, 0xE4);
                wires.until_told();
            },
            &send(0x36, 0x34),
            &|wires| {
                assert_eq!(wires.chips[1].read(TWSR), Some(0x20));
                both(wires, TWCR, 0xE4, 0xF4);
                wires.cycles(18);
            },
            &|wires| {
                wires.until_told();
            },
            &send(0x32, 0x30),
        ],
    );
}

/// Random transfers with a memory that takes its time. A list of what it must hold runs beside it.
#[test]
fn a_program_and_a_memory() {
    let mut random = Random(0x0DD_BA11);
    let mut wires = Wires::new(1);
    wires.memory.slowness = 60;
    let (mut bytes, mut place) = ([0_u8; 256], 0_u8);
    let mut seen = [0; 9];
    // Whether this chip still has the bus from the transfer before.
    let mut control = None;
    for round in 0..400 {
        let pause = |wires: &mut Wires, random: &mut Random| {
            wires.cycles(random.below(4) * random.below(30))
        };
        let expected = match control {
            None => {
                wires.store(TWBR, random.below(12) as u8);
                wires.store(TWSR, random.below(2) as u8);
                0x08
            }
            Some(0xB4) => 0x08,
            _ => 0x10,
        };
        assert_eq!(
            wires.act(control.unwrap_or(0xA4)),
            expected,
            "round {round}"
        );
        pause(&mut wires, &mut random);
        let is_there = random.below(6) > 0;
        let reads = random.below(2) != 0;
        let address = if is_there {
            0xA0
        } else {
            0x20 + 2 * random.below(8) as u8
        } | u8::from(reads);
        wires.store(TWDR, address);
        let expected = [[0x20, 0x18], [0x48, 0x40]][usize::from(reads)][usize::from(is_there)];
        assert_eq!(wires.act(0x84), expected, "round {round}: {address:#x}");
        assert_eq!(wires.load(TWDR), address);
        seen[usize::from(reads) * 2 + usize::from(is_there)] += 1;
        if is_there && !reads {
            place = random.byte();
            wires.store(TWDR, place);
            assert_eq!(wires.act(0x84), 0x28, "round {round}: the place");
            for _ in 0..random.below(5) {
                let byte = random.byte();
                pause(&mut wires, &mut random);
                wires.store(TWDR, byte);
                let is_yes = place < 0xC0;
                assert_eq!(
                    wires.act(0x84),
                    if is_yes { 0x28 } else { 0x30 },
                    "round {round}: {place:#x}"
                );
                seen[4 + usize::from(is_yes)] += 1;
                if !is_yes {
                    break;
                }
                bytes[usize::from(place)] = byte;
                place += 1;
            }
        }
        if is_there && reads {
            let count = 1 + random.below(5);
            for left in (0..count).rev() {
                pause(&mut wires, &mut random);
                let (control, expected) = if left > 0 { (0xC4, 0x50) } else { (0x84, 0x58) };
                assert_eq!(wires.act(control), expected, "round {round}: {left} more");
                assert_eq!(
                    wires.load(TWDR),
                    bytes[usize::from(place)],
                    "round {round}: {place:#x}"
                );
                place = place.wrapping_add(1);
                seen[6 + usize::from(left > 0)] += 1;
            }
        }
        pause(&mut wires, &mut random);
        control = [None, Some(0xA4), Some(0xB4)][random.below(3) as usize];
        if control.is_none() {
            wires.store(TWCR, 0x94);
            wires.cycles(400);
            assert_eq!(
                (wires.load(TWCR), wires.load(TWSR) & 0xF8),
                (4, 0xF8),
                "round {round}"
            );
            assert_eq!(
                wires.lines(),
                Lines {
                    clock: true,
                    data: true
                }
            );
            assert!(wires.memory.expects == Expects::Nothing);
            seen[8] += 1;
        }
    }
    assert_eq!(wires.memory.bytes, bytes);
    assert!(seen.iter().all(|count| *count > 15), "{seen:?}");
}

/// Random transfers of another master with this chip as one of the slaves.
#[test]
fn a_program_and_another_master() {
    let mut random = Random(0xC0C_0A00);
    let mut wires = Wires::new(1);
    let mut seen = [0; 10];
    wires.store(TWCR, 0x44);
    for round in 0..400 {
        let (own, mask, all) = (
            random.below(4) as u8 * 2,
            [0, 0, 4, 6][random.below(4) as usize],
            random.below(2) as u8,
        );
        wires.store(TWAR, 0x60 | own | all);
        wires.store(TWAMR, mask);
        let answers = if random.below(6) == 0 { 0 } else { 0x40 };
        wires.store(TWCR, 4 | answers);
        let half = 10 + random.below(20);
        let reads = random.below(2) != 0;
        let is_general = random.below(4) == 0;
        let address = if is_general {
            0
        } else {
            0x60 + 2 * random.below(4) as u8 + u8::from(reads)
        };
        wires.master.mark(half, true);
        wires.master.byte(half, address, false);
        wires.until_done();
        let is_own = if is_general {
            all != 0
        } else {
            (address ^ own) & 6 & !mask == 0
        };
        let is_called = is_own && answers != 0;
        let mut status = match (is_called, is_general, reads) {
            (false, ..) => 0xF8,
            (true, true, _) => 0x70,
            (true, false, false) => 0x60,
            (true, false, true) => 0xA8,
        };
        assert_eq!(
            wires.load(TWSR),
            status,
            "round {round}: {address:#x} for {own:#x}"
        );
        assert_eq!(wires.master.last(), (address, is_called), "round {round}");
        // Bytes until one of the two says no, or the other one has enough.
        let mut is_slave = is_called;
        for _ in 0..random.below(6) {
            let (byte, says_yes, other_says_yes) =
                (random.byte(), random.below(4) > 0, random.below(4) > 0);
            let gives = matches!(status, 0xA8 | 0xB8);
            let control = 0x84 | if says_yes { 0x40 } else { 0 };
            if gives {
                wires.store(TWDR, byte);
            }
            if status != 0xF8 {
                wires.cycles(random.below(40));
                wires.store(TWCR, control);
            }
            let (sent, answer) = if gives || reads && !is_general {
                (0xFF, other_says_yes)
            } else {
                (byte, false)
            };
            wires.master.byte(half, sent, answer);
            wires.until_done();
            let (heard, is_yes) = wires.master.last();
            if !is_slave {
                assert_eq!(
                    (heard, is_yes, wires.load(TWSR)),
                    (sent, answer, 0xF8),
                    "round {round}: not for this chip"
                );
                status = 0xF8;
                continue;
            }
            let base = if is_general { 0x90 } else { 0x80 };
            (status, is_slave) = match (gives, says_yes, other_says_yes) {
                (false, true, _) => (base, true),
                (false, false, _) => (base + 8, false),
                (true, true, true) => (0xB8, true),
                (true, _, false) => (0xC0, false),
                (true, false, true) => (0xC8, false),
            };
            assert_eq!((wires.load(TWSR), heard), (status, byte), "round {round}");
            assert_eq!(
                is_yes,
                if gives { other_says_yes } else { says_yes },
                "round {round}"
            );
            assert_eq!(wires.load(TWDR), byte, "round {round}");
            seen[usize::from(status >> 3 & 7)] += 1;
        }
        // The end. A slave that expects a byte is told of it.
        let is_start = random.below(2) != 0;
        if status != 0xF8 {
            if matches!(status, 0xA8 | 0xB8) {
                // A zero as the first bit would keep SDA low.
                wires.store(TWDR, 0xFF);
            }
            wires.store(TWCR, 0xC4);
        }
        wires.master.mark(half, is_start);
        wires.until_done();
        let ends = if is_slave { 0xA0 } else { 0xF8 };
        assert_eq!(
            wires.load(TWSR),
            ends,
            "round {round}: the end of {address:#x}"
        );
        seen[8 + usize::from(is_slave)] += 1;
        if is_slave {
            wires.store(TWCR, 0xC4);
        }
        if is_start {
            // The next round begins with a START too, and there is an address for somebody else before it.
            wires.master.byte(half, 0x12, false);
            wires.until_done();
            assert_eq!(wires.load(TWSR), 0xF8, "round {round}");
        }
    }
    assert!(
        seen.iter()
            .enumerate()
            .all(|(index, count)| *count > 15 || matches!(index, 4..=6)),
        "{seen:?}"
    );
}

/// A message to another chip. The first byte says from whom it is.
#[derive(Clone, Debug, PartialEq)]
struct Message {
    to: usize,
    bytes: Vec<u8>,
}

/// The program of a chip that sends messages, and receives those of others in between.
#[derive(Default)]
struct Program {
    waiting: VecDeque<Message>,
    /// How many bytes of the first message are sent.
    sent: usize,
    received: Vec<Vec<u8>>,
    /// It reacts so many cycles later.
    delay: u32,
}

impl Program {
    /// What the tables have for each number.
    fn react(&mut self, chip: &mut Twi, seen: &mut [u32; 256]) {
        let status = chip.read(TWSR).unwrap() & 0xF8;
        seen[usize::from(status)] += 1;
        let mut stops = 0;
        let mut data = None;
        match status {
            0x08 => {
                self.sent = 0;
                data = Some(0x40 | (self.waiting[0].to as u8) << 1);
            }
            0x18 | 0x28 => {
                data = self.waiting[0].bytes.get(self.sent).copied();
                self.sent += 1;
                if data.is_none() {
                    self.waiting.pop_front();
                    stops = 0x10;
                }
            }
            0x38 | 0xA0 => {}
            0x60 | 0x68 => self.received.push(Vec::new()),
            0x80 => self
                .received
                .last_mut()
                .unwrap()
                .push(chip.read(TWDR).unwrap()),
            _ => panic!("{status:#x}"),
        }
        if let Some(data) = data {
            assert!(chip.write(TWDR, data, ALL).is_some());
            // The store needs a cycle of its own, in which nothing happens: TWINT holds the bus.
            let lines = chip.seen;
            chip.cycle(lines);
        }
        let wants = if data.is_none() && !self.waiting.is_empty() {
            0x20
        } else {
            0
        };
        chip.write(TWCR, 0xC5 | stops | wants, ALL).unwrap();
    }
}

/// Four chips, two and two with the same clock, send each other messages, often at the same time. Every message arrives once, whole,
/// and in the order in which its sender had it, although most have to be begun again.
#[test]
fn four_masters_on_one_bus() {
    let mut random = Random(0x4CA_5CAD);
    let mut wires = Wires::new(4);
    let mut seen = [0; 256];
    for (index, chip) in wires.chips.iter_mut().enumerate() {
        for (at, data) in [
            (TWBR, index as u8 / 2 * 3),
            (TWAR, 0x40 | (index as u8) << 1),
            (TWCR, 0x45),
        ] {
            chip.write(at, data, ALL).unwrap();
            chip.cycle(Lines {
                clock: true,
                data: true,
            });
        }
    }
    let mut programs: Vec<_> = (0..4).map(|_| Program::default()).collect();
    let mut all = Vec::new();
    for (from, program) in programs.iter_mut().enumerate() {
        for _ in 0..60 {
            let to = (from + 1 + random.below(3) as usize) % 4;
            let mut bytes = vec![from as u8];
            bytes.extend((0..random.below(4)).map(|_| random.byte()));
            program.waiting.push_back(Message {
                to,
                bytes: bytes.clone(),
            });
            all.push((from, to, bytes));
        }
    }
    for chip in &mut wires.chips {
        chip.write(TWCR, 0x65, ALL).unwrap();
    }
    let mut time = 0;
    while programs.iter().any(|program| !program.waiting.is_empty())
        || wires.chips.iter().any(|chip| chip.leads() || chip.is_set)
    {
        wires.cycles(1);
        time += 1;
        assert!(
            time < 3_000_000,
            "{:?}",
            programs
                .iter()
                .map(|program| program.waiting.len())
                .collect::<Vec<_>>()
        );
        for (chip, program) in wires.chips.iter_mut().zip(&mut programs) {
            if !chip.requests() {
                program.delay = 2 + random.below(3) * random.below(40);
            } else if program.delay > 0 {
                program.delay -= 1;
            } else {
                program.react(chip, &mut seen);
            }
        }
    }
    for (to, program) in programs.iter().enumerate() {
        for from in 0..4 {
            let sent: Vec<_> = all
                .iter()
                .filter(|one| (one.0, one.1) == (from, to))
                .map(|one| &one.2)
                .collect();
            let received: Vec<_> = program
                .received
                .iter()
                .filter(|bytes| usize::from(bytes[0]) == from)
                .collect();
            assert_eq!(received, sent, "from {from} to {to}");
        }
    }
    assert!(
        [0x08, 0x18, 0x28, 0x38, 0x60, 0x68, 0x80, 0xA0]
            .iter()
            .all(|status| seen[*status] > 30),
        "{seen:?}"
    );
}

/// A reset forgets a store that has not landed.
#[test]
fn a_reset_before_a_store_lands() {
    let mut wires = Wires::new(1);
    wires.chips[0].write(TWBR, 3, ALL).unwrap();
    wires.chips[0].reset();
    wires.cycles(2);
    assert_eq!(wires.load(TWBR), 0);
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Twi::new);
}
