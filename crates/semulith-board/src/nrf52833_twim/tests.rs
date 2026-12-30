//! The two-wire master against the dossier's expected reads, against its table of registers, and against a second account of
//! its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::{BTreeMap, VecDeque};

pub mod other;

const WRITE: &str =
    include_str!("../../../../profiles/nrf52833-twim-lab-v0/expectations/write.expected.sexp");
const READ: &str =
    include_str!("../../../../profiles/nrf52833-twim-lab-v0/expectations/read.expected.sexp");
const ERRORS: &str =
    include_str!("../../../../profiles/nrf52833-twim-lab-v0/expectations/errors.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-twim-lab-v0/registers.sexp");

const BASE: u32 = 0x2000_0000;

/// 64 bytes of data RAM.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Small([u8; 64]);

impl Ram for Small {
    fn get(&mut self, address: u32) -> Option<u8> {
        let at = address.checked_sub(BASE)?;
        self.0.get(at as usize).copied()
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let at = address.checked_sub(BASE)?;
        self.0.get_mut(at as usize).map(|place| *place = byte)
    }
}

/// What a program and the lines do, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// The other device lets SDA go or makes it 0.
    Sda(bool),
    /// It sends a byte, with 64 cycles for a bit, and lets SDA go.
    Byte(u8),
    /// A look at what the master does with a line.
    Scl,
    Data,
    /// A look at two bytes of the memory.
    Memory(usize),
}
use Act::{Byte, Cycles, Data, Memory, Scl, Sda, Set};

/// A master with its memory.
struct Wired {
    master: Master,
    ram: Small,
}

impl Block for Wired {
    fn kind(&self) -> &'static Kind {
        self.master.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.master.signals()
    }

    fn start(&mut self, task: u32) {
        self.master.start(task);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.master.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.master.write(offset, data)
    }
}

fn hold(file: &str, stimulus: &[&[Act]]) {
    let mut ram = Small([0; 64]);
    ram.0[..2].copy_from_slice(&[0xA5, 0x0F]);
    let master = Master::new();
    let mut wired = Wired { master, ram };
    replay(REGISTERS, file, &mut wired, stimulus, |wired, act| {
        match *act {
            Set(name, data) => {
                wired
                    .store(offset_of(REGISTERS, name), W, data.into())
                    .unwrap();
            }
            Cycles(count) => wired.master.advance(count, &mut wired.ram),
            Sda(level) => wired.master.set_sda(level),
            Byte(byte) => {
                for n in 0..8 {
                    wired.master.set_sda(byte << n & 0x80 != 0);
                    wired.master.advance(64, &mut wired.ram);
                }
                wired.master.set_sda(true);
            }
            Scl => return Some(("scl", wired.master.scl().into())),
            Data => return Some(("sda", wired.master.sda().into())),
            Memory(at) => {
                let bytes = [wired.ram.0[at], wired.ram.0[at + 1]];
                return Some(("the bytes in the memory", u16::from_le_bytes(bytes).into()));
            }
        }
        None
    });
}

#[test]
fn two_bytes_are_written() {
    hold(
        WRITE,
        &[
            &[Scl, Data],
            &[
                Set("frequency", 0x0640_0000),
                Set("shorts", 0x200),
                Set("address", 0x29),
                Set("txdptr", BASE),
                Set("txdmaxcnt", 2),
                Set("pselscl", 0),
                Set("pselsda", 1),
                Set("enable", 6),
                Set("starttx", 1),
                Sda(false),
                Cycles(23),
                Scl,
                Data,
            ],
            &[Cycles(1), Scl, Data],
            &[Cycles(39), Scl, Data],
            &[Cycles(1), Scl, Data],
            &[Cycles(20), Scl, Data],
            &[Cycles(40), Scl, Data],
            &[Cycles(299), Scl],
            &[Cycles(1), Scl],
            &[Cycles(28), Scl, Data],
            &[Cycles(332), Scl],
            &[Cycles(360), Scl],
            &[Cycles(39), Scl, Data],
            &[Cycles(1), Scl, Data],
        ],
    );
}

#[test]
fn two_bytes_are_read() {
    hold(
        READ,
        &[
            &[
                Set("shorts", 0x1000),
                Set("address", 0x29),
                Set("rxdptr", BASE + 0x10),
                Set("rxdmaxcnt", 2),
                Set("pselscl", 0),
                Set("pselsda", 1),
                Set("enable", 6),
                Set("startrx", 1),
                Cycles(24),
                Data,
            ],
            &[Cycles(544), Scl, Data],
            &[Sda(false), Cycles(96), Scl],
            &[Byte(0x3C), Cycles(32), Scl, Data],
            &[Cycles(32), Scl],
            &[Byte(0xC1), Cycles(32), Scl, Data],
            &[Cycles(32), Scl, Memory(0x10)],
            &[Cycles(64), Scl, Data],
        ],
    );
}

#[test]
fn nobody_answers_and_a_transfer_is_held_back() {
    hold(
        ERRORS,
        &[
            &[
                Set("address", 0x11),
                Set("txdptr", BASE),
                Set("txdmaxcnt", 2),
                Set("pselscl", 0),
                Set("pselsda", 1),
                Set("enable", 6),
                Set("starttx", 1),
                Cycles(664),
                Scl,
            ],
            &[Cycles(1000), Scl],
            &[
                Set("error", 0),
                Set("errorsrc", 2),
                Set("stop", 1),
                Cycles(64),
                Scl,
                Data,
            ],
            &[
                Set("stopped", 0),
                Set("starttx", 1),
                Sda(false),
                Cycles(700),
                Set("suspend", 1),
            ],
            &[Cycles(562), Scl],
            &[Set("startrx", 1), Cycles(2000), Scl],
            &[Set("resume", 1), Scl],
            &[Sda(true), Cycles(576)],
            &[Cycles(64), Scl, Data],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Master::new);
}

/// What the lines do for a while, in the second account.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Piece {
    /// SCL falls, and SDA stays.
    Fall,
    /// SCL is 0, and SDA has this level.
    Low(bool),
    /// SCL is let go, and SDA has this level. It lasts from when SCL is 1.
    High(bool),
    /// Nothing changes but SDA, which falls.
    Start,
}

/// Where a transfer is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Nowhere,
    /// The START condition comes at this time.
    Soon(u64),
    Condition,
    /// A byte, which the master sends or not.
    Byte {
        is_address: bool,
        is_sent: bool,
    },
    Again,
    Stop,
    Waiting,
    Held,
}

/// The rules once more in another way: a transfer is a row of bytes, each byte is a row of pieces that are known when it begins,
/// and every time is a time of day.
struct Second {
    now: u64,
    registers: BTreeMap<&'static str, u32>,
    events: u32,
    ram: Small,
    strays: u64,

    place: Place,
    /// What is on the lines now and then, and since when.
    pieces: VecDeque<Piece>,
    since: Option<u64>,
    lines: (bool, bool),
    /// The bits that were read in this byte, with the answer.
    bits: Vec<bool>,
    is_read: bool,
    /// The buffer in use: its address, its size, and how many bytes are done.
    buffer: Option<(u32, u32, u32)>,
    wishes: Vec<u32>,
    next: Option<bool>,
    rested: u64,

    scl: bool,
    sda: bool,
}

const RESET: [(&str, u32); 14] = [
    ("errorsrc", 0),
    ("enable", 0),
    ("pselscl", u32::MAX),
    ("pselsda", u32::MAX),
    ("frequency", 0x0400_0000),
    ("rxdptr", 0),
    ("rxdmaxcnt", 0),
    ("rxdlist", 0),
    ("txdptr", 0),
    ("txdmaxcnt", 0),
    ("txdlist", 0),
    ("address", 0),
    ("shorts", 0),
    ("inten", 0),
];

impl Second {
    fn new(ram: Small, scl: bool, sda: bool) -> Self {
        let mut registers: BTreeMap<_, _> = RESET.into_iter().collect();
        registers.extend([("rxdamount", 0), ("txdamount", 0)]);
        Self {
            now: 0,
            registers,
            events: 0,
            ram,
            strays: 0,
            place: Place::Nowhere,
            pieces: VecDeque::new(),
            since: None,
            lines: (true, true),
            bits: Vec::new(),
            is_read: false,
            buffer: None,
            wishes: Vec::new(),
            next: None,
            rested: 0,
            scl,
            sda,
        }
    }

    fn is_on(&self) -> bool {
        self.registers["enable"] == 6
    }

    fn period(&self) -> u64 {
        let speed = u64::from(self.registers["frequency"]);
        (0x1_0000_0000 / speed.max(1)).max(20)
    }

    fn name(&self, what: &str) -> &'static str {
        let way = if self.is_read { "rxd" } else { "txd" };
        let name = format!("{way}{what}");
        self.registers.keys().find(|key| **key == name).unwrap()
    }

    fn register(&self, what: &str) -> u32 {
        self.registers[self.name(what)]
    }

    fn happens(&mut self, event: u32) {
        self.events |= 1 << event;
        for (bit, from, task) in [
            (7, LASTTX, STARTRX),
            (8, LASTTX, SUSPEND),
            (9, LASTTX, STOP),
            (10, LASTRX, STARTTX),
            (11, LASTRX, SUSPEND),
            (12, LASTRX, STOP),
        ] {
            if from == event && self.registers["shorts"] >> bit & 1 != 0 {
                self.starts(task);
            }
        }
    }

    fn starts(&mut self, task: u32) {
        if !self.is_on() {
            return;
        }
        match task {
            STARTRX | STARTTX => {
                self.next = Some(task == STARTRX);
                if self.place == Place::Nowhere {
                    self.place = Place::Soon(self.rested.max(self.now + 24));
                } else if self.place == Place::Waiting {
                    self.goes_to(Place::Again);
                }
            }
            STOP if self.place == Place::Nowhere => self.happens(STOPPED),
            STOP if self.place == Place::Waiting => self.goes_to(Place::Stop),
            SUSPEND if self.place == Place::Waiting => self.is_held(),
            STOP | SUSPEND => {
                if !matches!(self.place, Place::Nowhere | Place::Held) {
                    self.wishes.push(task);
                }
            }
            _ if self.place == Place::Held => self.continues(),
            _ => self.wishes.retain(|wish| *wish != SUSPEND),
        }
    }

    /// The pieces of the next place. A byte that is sent is read from the memory with its first bit, so it comes later.
    fn goes_to(&mut self, place: Place) {
        self.place = place;
        self.bits.clear();
        self.since = Some(self.now);
        self.pieces = match place {
            Place::Condition => [Piece::Start].into(),
            Place::Again => [Piece::Fall, Piece::Low(true), Piece::High(true)].into(),
            Place::Stop => [Piece::Fall, Piece::Low(false), Piece::High(false)].into(),
            _ => [Piece::Fall].into(),
        };
        self.shows();
    }

    /// The lines are as the first piece says.
    fn shows(&mut self) {
        self.lines = match self.pieces[0] {
            Piece::Fall => (false, self.lines.1),
            Piece::Low(sda) => (false, sda),
            Piece::High(sda) => (true, sda),
            Piece::Start => (true, false),
        };
    }

    fn is_held(&mut self) {
        self.wishes.retain(|wish| *wish != SUSPEND);
        self.place = Place::Held;
        self.happens(SUSPENDED);
    }

    fn begins(&mut self) {
        self.is_read = self.next.take().unwrap();
        self.goes_to(Place::Condition);
        let (at, size) = (self.register("ptr"), self.register("maxcnt"));
        self.buffer = Some((at, size, 0));
        if self.register("list") == 1 {
            let name = self.name("ptr");
            self.registers.insert(name, at.wrapping_add(size));
        }
        let address = self.registers["address"] << 1 | u32::from(self.is_read);
        self.bits = (0..8).rev().map(|n| address >> n & 1 != 0).collect();
        self.happens(if self.is_read { RXSTARTED } else { TXSTARTED });
    }

    /// The byte's bits, as soon as they are known.
    fn row(bits: impl Iterator<Item = bool>) -> VecDeque<Piece> {
        bits.flat_map(|bit| [Piece::Fall, Piece::Low(bit), Piece::High(bit)])
            .skip(1)
            .collect()
    }

    fn place_in_ram(&mut self) -> u32 {
        let (at, _, done) = self.buffer.as_mut().unwrap();
        *done += 1;
        at.wrapping_add(*done - 1)
    }

    /// A piece is over.
    fn follows(&mut self, piece: Piece) {
        self.since = Some(self.now);
        match (self.place, piece) {
            (Place::Condition, _) => {
                let bits = std::mem::take(&mut self.bits);
                self.goes_to(Place::Byte {
                    is_address: true,
                    is_sent: true,
                });
                self.pieces
                    .extend(Self::row(bits.into_iter().chain([true])));
            }
            (
                Place::Byte {
                    is_address: false,
                    is_sent,
                },
                Piece::Fall,
            ) if self.pieces.is_empty() => {
                let byte = if is_sent {
                    let at = self.place_in_ram();
                    self.ram.get(at).unwrap_or_else(|| {
                        self.strays += 1;
                        0
                    })
                } else {
                    0xFF
                };
                let bits = (0..8).rev().map(|n| byte >> n & 1 != 0);
                self.pieces = Self::row(bits.chain([true]));
            }
            (
                Place::Byte {
                    is_address,
                    is_sent,
                },
                Piece::High(_),
            ) => {
                self.bits
                    .push(self.sda || self.registers["pselsda"] >> 31 != 0);
                if self.bits.len() == 8 && !is_sent {
                    let byte = self
                        .bits
                        .iter()
                        .fold(0, |byte, bit| byte << 1 | u8::from(*bit));
                    let at = self.place_in_ram();
                    if self.ram.put(at, byte).is_none() {
                        self.strays += 1;
                    }
                }
                if self.bits.len() == 9 {
                    let was_let_go = piece == Piece::High(true);
                    self.answered(is_address, is_sent, was_let_go);
                }
            }
            (Place::Byte { is_sent: false, .. }, Piece::Fall) if self.bits.len() == 8 => {
                // The master answers itself, and says now what.
                let (_, size, done) = self.buffer.unwrap();
                let is_last = done == size || self.wishes.contains(&STOP);
                self.pieces = [Piece::Low(is_last), Piece::High(is_last)].into();
            }
            (Place::Again, Piece::High(_)) => self.begins(),
            (Place::Stop, Piece::High(_)) => {
                self.lines.1 = true;
                self.wishes.clear();
                self.rested = self.now + self.period() / 2 + 14;
                self.place = Place::Nowhere;
                if self.next.is_some() {
                    self.place = Place::Soon(self.rested);
                }
                self.happens(STOPPED);
            }
            _ => {}
        }
        if !self.pieces.is_empty() {
            self.shows();
        }
    }

    fn answered(&mut self, is_address: bool, is_sent: bool, was_let_go: bool) {
        self.lines.0 = false;
        let (_, size, done) = self.buffer.unwrap();
        let is_refused = is_sent && self.bits[8];
        let is_over = is_refused || done == size || !is_sent && was_let_go;
        let stops = self.wishes.contains(&STOP) && (is_over || !self.is_read);
        if is_over || stops {
            self.buffer = None;
            let name = self.name("amount");
            self.registers.insert(name, done);
        }
        if is_refused {
            *self.registers.get_mut("errorsrc").unwrap() |= if is_address { 2 } else { 4 };
            self.happens(ERROR);
        }
        if stops {
            self.goes_to(Place::Stop);
        } else if self.wishes.contains(&SUSPEND) {
            self.is_held();
        } else {
            self.continues();
        }
    }

    fn continues(&mut self) {
        if let Some((_, size, done)) = self.buffer {
            self.goes_to(Place::Byte {
                is_address: false,
                is_sent: !self.is_read,
            });
            if done + 1 == size {
                self.happens(if self.is_read { LASTRX } else { LASTTX });
            }
        } else if self.next.is_some() {
            self.goes_to(Place::Again);
        } else {
            self.place = Place::Waiting;
        }
    }

    /// For how long the first piece lasts. None: until another device lets SCL go.
    fn lasts(&self) -> Option<u64> {
        let period = self.period();
        match self.pieces[0] {
            Piece::Fall => Some(8),
            Piece::Low(_) => Some(period - period / 2 - 8),
            Piece::High(_) => Some(period / 2),
            Piece::Start => Some(period),
        }
    }

    fn passes(&mut self, cycles: u64, ends: &mut VecDeque<u64>) {
        for _ in 0..cycles {
            self.looks(ends);
            self.now += 1;
            match self.place {
                Place::Soon(when) if when == self.now => self.begins(),
                Place::Nowhere | Place::Soon(_) | Place::Waiting | Place::Held => {}
                _ => {
                    if ends.front() == Some(&self.now) {
                        ends.clear();
                        let piece = self.pieces.pop_front().unwrap();
                        self.follows(piece);
                    }
                }
            }
        }
        self.looks(ends);
    }

    /// The piece that begins gets its end, as the speed is now.
    fn looks(&mut self, ends: &mut VecDeque<u64>) {
        let is_moving = !matches!(
            self.place,
            Place::Nowhere | Place::Soon(_) | Place::Waiting | Place::Held
        );
        if !is_moving {
            ends.clear();
            return;
        }
        let is_high = matches!(self.pieces[0], Piece::High(_));
        let can_begin = !is_high || self.scl || self.registers["pselscl"] >> 31 != 0;
        if ends.is_empty() && can_begin {
            ends.push_back(self.now + self.lasts().unwrap());
        }
    }

    fn sets(&mut self, name: &'static str, data: u32) {
        let mask = match name {
            "errorsrc" => {
                *self.registers.get_mut(name).unwrap() &= !data;
                return;
            }
            "enable" => 0xF,
            "rxdmaxcnt" | "txdmaxcnt" => 0xFFFF,
            "rxdlist" | "txdlist" => 7,
            "address" => 0x7F,
            "shorts" => 0x1F80,
            "inten" => 0x019C_0202,
            _ => u32::MAX,
        };
        self.registers.insert(name, data & mask);
        if !self.is_on() {
            self.place = Place::Nowhere;
            self.pieces.clear();
            self.lines = (true, true);
            (self.buffer, self.next, self.rested) = (None, None, 0);
            self.wishes.clear();
        }
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3062_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let mut ram = Small([0; 64]);
    ram.0.iter_mut().for_each(|byte| *byte = next(256) as u8);
    let mut second = Second::new(ram.clone(), true, true);
    let mut ends = VecDeque::new();
    let mut master = Master::new();
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    let names: Vec<&'static str> = second.registers.keys().copied().collect();
    let places: BTreeMap<&str, u64> = names
        .iter()
        .map(|name| (*name, offset_of(REGISTERS, name)))
        .collect();
    for step in 0..20_000 {
        let act = next(32);
        let place = format!("step {step}, act {act}");
        match act {
            0..=5 => {
                let task = [
                    STARTRX, STARTRX, STARTTX, STARTTX, STOP, SUSPEND, RESUME, RESUME,
                ][next(8) as usize];
                master.store(4 * u64::from(task), W, 1).unwrap();
                second.starts(task);
            }
            6..=10 => {
                let around = BASE + 60 + next(6);
                let (name, data) = match next(16) {
                    0 => ("enable", [6, 6, 6, 6, 6, 6, 6, 5, 0][next(9) as usize]),
                    1 => ("pselscl", [u32::MAX, 3, 3, 3, 3, 3, 3, 3][next(8) as usize]),
                    2 => ("pselsda", [u32::MAX, 2, 2, 2, 2, 2, 2, 2][next(8) as usize]),
                    3 => {
                        let bit = [20, 21, 22, 27, 40_u32][next(5) as usize];
                        ("frequency", (u32::MAX / bit).saturating_sub(next(9)))
                    }
                    4 => ("rxdptr", around),
                    5 => ("txdptr", around),
                    6 | 7 => ("rxdmaxcnt", next(4)),
                    8 | 9 => ("txdmaxcnt", next(4)),
                    10 => ("rxdlist", [0, 1, 1, 2][next(4) as usize]),
                    11 => ("txdlist", [0, 1, 1, 3][next(4) as usize]),
                    12 => ("address", next(256)),
                    13 | 14 => ("shorts", next(64) << 7 & next(64) << 7),
                    _ => ("errorsrc", next(8)),
                };
                master.store(places[name], W, data.into()).unwrap();
                second.sets(name, data);
            }
            11 if next(40) == 0 => {
                *seen.entry(200).or_default() += second.strays as u32;
                master.reset();
                let ram = second.ram.clone();
                second = Second::new(ram, second.scl, second.sda);
                ends.clear();
            }
            12..=14 if !master.is_on() => {
                master.store(ENABLE, W, 6).unwrap();
                second.sets("enable", 6);
            }
            12..=15 => {
                second.sda = next(8) == 0;
                master.set_sda(second.sda);
            }
            16 => {
                second.scl = next(8) != 0;
                master.set_scl(second.scl);
            }
            _ => {
                let count = [1, 20, 60, 200, 400][next(5) as usize];
                let count = 1 + next(count);
                master.advance(count.into(), &mut ram);
                second.passes(count.into(), &mut ends);
            }
        }
        // A piece that can begin has begun.
        master.advance(0, &mut ram);
        second.looks(&mut ends);
        for (name, wanted) in &second.registers {
            let found = master.load(places[name], W);
            assert_eq!(found, Ok((*wanted).into()), "{place}: {name}");
        }
        assert_eq!(master.signals.kept(), second.events, "{place}: events");
        assert_eq!((master.scl(), master.sda()), second.lines, "{place}: lines");
        assert!(ram == second.ram, "{place}: memory");
        assert_eq!(master.strays(), second.strays, "{place}: strays");
        for event in 0..32 {
            if second.events >> event & 1 != 0 && next(3) == 0 {
                master.store(0x100 + 4 * u64::from(event), W, 0).unwrap();
                second.events &= !(1 << event);
                *seen.entry(event).or_default() += 1;
            }
        }
        for error in 1..3 {
            *seen.entry(100 + error).or_default() += second.registers["errorsrc"] >> error & 1;
        }
    }
    *seen.entry(200).or_default() += second.strays as u32;
    assert!(
        seen.len() == 10 && seen.values().all(|count| *count > 40),
        "how often each thing happened: {seen:?}"
    );
}
