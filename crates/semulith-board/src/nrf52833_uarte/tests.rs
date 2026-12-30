//! A serial port against the dossier's expected reads, against its table of registers, and against a second account of its
//! rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use crate::nrf52_line::tests::{form, letter, noise, row, Form, Listener};
use semulith_core::env::AccessWidth::W;
use std::collections::{BTreeMap, VecDeque};

const SEND: &str =
    include_str!("../../../../profiles/nrf52833-uarte-lab-v0/expectations/send.expected.sexp");
const RECEIVE: &str =
    include_str!("../../../../profiles/nrf52833-uarte-lab-v0/expectations/receive.expected.sexp");
const ERRORS: &str =
    include_str!("../../../../profiles/nrf52833-uarte-lab-v0/expectations/errors.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-uarte-lab-v0/registers.sexp");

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

/// What a program and the line do, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// RXD has the levels of so many bits, the first one lowest.
    Line(u32, u32),
    /// A look at the level of TXD.
    Tx,
    /// A look at a word of the memory.
    Word(&'static str, usize),
}
use Act::{Cycles, Line as Bits, Set, Tx, Word};

/// A port with its memory.
struct Wired {
    port: Port,
    ram: Small,
}

impl Block for Wired {
    fn kind(&self) -> &'static Kind {
        self.port.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.port.signals()
    }

    fn start(&mut self, task: u32) {
        self.port.start(task);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.port.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.port.write(offset, data)
    }
}

fn hold(file: &str, stimulus: &[&[Act]]) {
    let mut ram = Small([0; 64]);
    ram.0[..2].copy_from_slice(&[0x55, 0x0F]);
    let mut wired = Wired {
        port: Port::new(),
        ram,
    };
    replay(REGISTERS, file, &mut wired, stimulus, |wired, act| {
        let Wired { port, ram } = wired;
        match *act {
            Set(name, data) => {
                port.store(offset_of(REGISTERS, name), W, data.into())
                    .unwrap();
            }
            Cycles(count) => port.advance(count, ram),
            Bits(line, count) => {
                for n in 0..count {
                    port.set_rx(line >> n & 1 != 0);
                    port.advance(64, ram);
                }
            }
            Tx => return Some(("tx", port.tx().into())),
            Word(name, at) => {
                let bytes = ram.0[at..at + 4].try_into().unwrap();
                return Some((name, u32::from_le_bytes(bytes)));
            }
        }
        None
    });
}

#[test]
fn two_bytes_are_sent() {
    hold(
        SEND,
        &[
            &[Tx],
            &[
                Set("baudrate", 0x01D6_0000),
                Set("txdptr", BASE),
                Set("txdmaxcnt", 2),
                Set("enable", 8),
                Set("starttx", 1),
                Cycles(15),
                Tx,
            ],
            &[Cycles(1), Tx],
            &[Cycles(139), Tx],
            &[Cycles(1250), Tx],
            &[Cycles(1), Tx],
            &[Cycles(1390), Tx],
            &[Set("stoptx", 1)],
        ],
    );
}

#[test]
fn three_bytes_arrive() {
    let byte = |byte: u32| Bits(1 << 9 | byte << 1, 10);
    let word = || Word("word", 0x10);
    let next = || Word("next", 0x20);
    hold(
        RECEIVE,
        &[
            &[
                Set("rxdptr", BASE + 0x10),
                Set("rxdmaxcnt", 2),
                Set("pselrxd", 0),
                Set("enable", 8),
                Set("startrx", 1),
                Cycles(16),
            ],
            &[byte(0xA5), word()],
            &[byte(0x3C), word()],
            &[Set("rxdptr", BASE + 0x20), byte(0x77), word(), next()],
            &[Set("startrx", 1), Cycles(16), next()],
            &[Set("endrx", 0), Set("stoprx", 1), Cycles(2559)],
            &[Cycles(1)],
        ],
    );
}

#[test]
fn wrong_bits_are_errors() {
    let word = || Word("word", 0x10);
    hold(
        ERRORS,
        &[
            &[
                Set("rxdptr", BASE + 0x10),
                Set("rxdmaxcnt", 4),
                Set("config", 0xE),
                Set("pselrxd", 0),
                Set("enable", 8),
                Set("startrx", 1),
                Cycles(16),
            ],
            &[Bits(1 << 10 | 0x07 << 1, 11), word()],
            &[
                Set("error", 0),
                Set("errorsrc", 2),
                Bits(0x09 << 1, 11),
                word(),
            ],
            &[Set("error", 0), Set("errorsrc", 4), Bits(1, 1), Bits(0, 11)],
            &[Set("error", 0), Cycles(1), word()],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Port::new);
}

/// The rules once more in another way: the lines are rows of levels, one for each cycle, and every time is a time of day.
struct Second {
    now: u64,
    registers: BTreeMap<&'static str, u32>,
    events: u32,
    memory: Vec<u8>,
    /// The levels of TXD from now on.
    wire: VecDeque<bool>,
    /// The addresses of the bytes that are still to be sent, and how many have been.
    letter: Option<(VecDeque<u32>, u32)>,
    /// What the first of them was when the start began.
    first: Option<u8>,
    begins_to_send: Option<u64>,
    is_last: bool,

    is_listening: bool,
    until: Option<u64>,
    begins_to_receive: Option<u64>,
    /// The addresses that are still free in the buffer, and how many have been used.
    room: Option<(VecDeque<u32>, u32)>,
    queue: VecDeque<u8>,
    is_crowded: bool,
    ear: Listener,
    level: bool,
    rx: bool,
    cts: bool,
    last_cts: bool,
}

const RESET: [(&str, u32); 14] = [
    ("errorsrc", 0),
    ("enable", 0),
    ("pselrts", u32::MAX),
    ("pseltxd", u32::MAX),
    ("pselcts", u32::MAX),
    ("pselrxd", u32::MAX),
    ("baudrate", 0x0400_0000),
    ("rxdptr", 0),
    ("rxdmaxcnt", 0),
    ("rxdamount", 0),
    ("txdptr", 0),
    ("txdmaxcnt", 0),
    ("txdamount", 0),
    ("config", 0),
];

impl Second {
    fn new(memory: &Small) -> Self {
        Self {
            now: 0,
            registers: RESET.into_iter().chain([("shorts", 0)]).collect(),
            events: 0,
            memory: memory.0.to_vec(),
            wire: VecDeque::new(),
            letter: None,
            first: None,
            begins_to_send: None,
            is_last: false,
            is_listening: false,
            until: None,
            begins_to_receive: None,
            room: None,
            queue: VecDeque::new(),
            is_crowded: false,
            ear: Listener::default(),
            level: true,
            rx: true,
            cts: true,
            last_cts: false,
        }
    }

    fn has(&self, name: &str, mask: u32) -> bool {
        self.registers[name] & mask != 0
    }

    fn is_on(&self) -> bool {
        self.registers["enable"] == 8
    }

    fn happens(&mut self, event: u32) {
        self.events |= 1 << event;
        if event == ENDRX && self.has("shorts", 0x20) {
            self.starts(STARTRX);
        }
        if event == ENDRX && self.has("shorts", 0x40) {
            self.starts(STOPRX);
        }
    }

    fn form(&self) -> Form {
        form(self.registers["baudrate"], self.registers["config"])
    }

    fn starts(&mut self, task: u32) {
        if !self.is_on() {
            return;
        }
        let is_sending = self.begins_to_send.is_some() || self.letter.is_some();
        match task {
            STARTTX if !is_sending => self.begins_to_send = Some(self.now + 16),
            STOPTX if !self.wire.is_empty() => self.is_last = true,
            STOPTX => {
                self.first = None;
                if is_sending {
                    let sent = self.letter.take().map_or(0, |(_, sent)| sent);
                    self.begins_to_send = None;
                    self.registers.insert("txdamount", sent);
                    self.happens(ENDTX);
                }
                self.happens(TXSTOPPED);
            }
            STARTRX if self.begins_to_receive.is_none() && self.room.is_none() => {
                self.begins_to_receive = Some(self.now + 16);
            }
            STOPRX if !self.is_listening && self.begins_to_receive.is_none() => self.happens(RXTO),
            STOPRX if self.until.is_none() => {
                let (bit, _, _, bits) = self.form();
                self.until = Some(self.now + 4 * (bit * bits) as u64);
                self.is_listening = true;
            }
            FLUSHRX if !self.is_listening && self.begins_to_receive.is_none() => {
                // It is done before the next cycle.
                self.begins_to_receive = Some(u64::MAX);
            }
            _ => {}
        }
    }

    /// A buffer is opened by its registers.
    fn opens(&mut self) {
        let first = self.registers["rxdptr"];
        let size = self.registers["rxdmaxcnt"];
        self.room = Some(((0..size).map(|n| first.wrapping_add(n)).collect(), 0));
    }

    fn closes(&mut self) {
        if let Some((_, used)) = self.room.take() {
            self.registers.insert("rxdamount", used);
            self.happens(ENDRX);
        }
    }

    /// The queue goes where there is room.
    fn moves(&mut self) {
        while let Some((free, used)) = &mut self.room {
            if free.is_empty() {
                self.closes();
                break;
            }
            let Some(byte) = self.queue.pop_front() else {
                break;
            };
            let at = free.pop_front().unwrap().wrapping_sub(BASE) as usize;
            *used += 1;
            if let Some(place) = self.memory.get_mut(at) {
                *place = byte;
            }
        }
        self.is_crowded &= !self.queue.is_empty();
    }

    fn sends_the_next(&mut self) {
        let form = self.form();
        let Some((bytes, sent)) = &mut self.letter else {
            return;
        };
        if bytes.is_empty() {
            let sent = *sent;
            self.letter = None;
            self.registers.insert("txdamount", sent);
            self.happens(ENDTX);
        } else if !self.last_cts {
            let at = bytes.pop_front().unwrap().wrapping_sub(BASE) as usize;
            let byte = self.memory.get(at).copied().unwrap_or(0);
            let byte = self.first.take().unwrap_or(byte);
            *sent += 1;
            self.wire.extend(row(byte, form));
        }
    }

    /// The level of RXD for the receiver, until the next act.
    fn turns_to_the_line(&mut self) {
        self.level = self.rx || !self.is_on() || self.has("pselrxd", 1 << 31);
    }

    fn fails(&mut self, error: u32) {
        *self.registers.get_mut("errorsrc").unwrap() |= error;
        self.happens(ERROR);
    }

    /// The receiver hears a cycle more.
    fn listens(&mut self) {
        match self.ear.hears(self.level) {
            None => {}
            Some(Heard::Framing) => self.fails(4),
            Some(Heard::Break) => self.fails(8),
            Some(Heard::Byte(byte, is_wrong)) => {
                if is_wrong {
                    self.fails(2);
                }
                if self.queue.len() == 6 {
                    self.fails(1);
                } else {
                    self.queue.push_back(byte);
                    self.is_crowded |= self.queue.len() >= 2;
                    self.happens(RXDRDY);
                    self.moves();
                }
            }
        }
    }

    /// What is done before the next cycle.
    fn prepares(&mut self) {
        if self.begins_to_send.is_some() && self.letter.is_none() {
            let (first, size) = (self.registers["txdptr"], self.registers["txdmaxcnt"]);
            let places = (0..size).map(|n| first.wrapping_add(n)).collect();
            self.letter = Some((places, 0));
            let at = first.wrapping_sub(BASE) as usize;
            self.first = (size > 0).then(|| self.memory.get(at).copied().unwrap_or(0));
        }
        if self.wire.is_empty() && self.begins_to_send.is_none() && !self.last_cts {
            self.sends_the_next();
        }
        if self.begins_to_receive == Some(u64::MAX) {
            self.begins_to_receive = None;
            self.opens();
            self.moves();
            self.closes();
        }
        if self.is_listening {
            self.ear.prepares(self.level, self.form());
        }
    }

    fn passes(&mut self, cycles: u64) {
        self.turns_to_the_line();
        for _ in 0..cycles {
            self.prepares();
            self.now += 1;
            if self.begins_to_send == Some(self.now) {
                self.begins_to_send = None;
                self.happens(TXSTARTED);
                self.sends_the_next();
            } else if self.wire.pop_front().is_some() && self.wire.is_empty() {
                self.happens(TXDRDY);
                if std::mem::take(&mut self.is_last) {
                    self.starts(STOPTX);
                } else {
                    self.sends_the_next();
                }
            }
            let is_over = self.until == Some(self.now);
            let begins = self.begins_to_receive == Some(self.now);
            if self.is_listening {
                self.listens();
            }
            if begins {
                self.begins_to_receive = None;
                self.is_listening = true;
                self.opens();
                self.happens(RXSTARTED);
                self.moves();
            }
            if is_over {
                self.closes();
                self.silent();
                self.happens(RXTO);
            }
        }
        self.prepares();
    }

    fn silent(&mut self) {
        (self.is_listening, self.until) = (false, None);
        self.ear = Listener::default();
    }

    /// The port is turned off or on, or CTS changes.
    fn looks(&mut self) {
        if !self.is_on() {
            self.silent();
            (self.begins_to_send, self.begins_to_receive) = (None, None);
            (self.letter, self.first, self.room) = (None, None, None);
            self.wire.clear();
            self.queue.clear();
            (self.is_last, self.is_crowded) = (false, false);
        }
        let counts = self.is_on() && self.has("config", 1) && !self.has("pselcts", 1 << 31);
        let level = counts && self.cts;
        if counts && level != self.last_cts {
            self.happens(u32::from(level));
        }
        self.last_cts = level;
    }

    fn sets(&mut self, name: &'static str, data: u32) {
        let mask = match name {
            "errorsrc" => {
                *self.registers.get_mut(name).unwrap() &= !data;
                return;
            }
            "enable" => 0xF,
            "rxdmaxcnt" | "txdmaxcnt" => 0xFFFF,
            "config" => 0x11F,
            "shorts" => 0x60,
            _ => u32::MAX,
        };
        self.registers.insert(name, data & mask);
        self.looks();
    }

    fn asks(&self) -> bool {
        !self.has("config", 1) || self.is_listening && self.until.is_none() && !self.is_crowded
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3032_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let mut ram = Small(std::array::from_fn(|n| (n as u8).wrapping_mul(37)));
    let (mut port, mut second) = (Port::new(), Second::new(&ram));
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    let places: BTreeMap<&str, u64> = second
        .registers
        .keys()
        .map(|name| (*name, offset_of(REGISTERS, name)))
        .collect();
    // What the other end of the line is sending, for some cycles each.
    let mut line: VecDeque<(bool, u64)> = VecDeque::new();
    for step in 0..20_000 {
        let act = next(32);
        let place = format!("step {step}, act {act}");
        match act {
            0..=5 => {
                let task =
                    [STARTRX, STARTRX, STOPRX, STARTTX, STARTTX, STOPTX, FLUSHRX][next(7) as usize];
                port.store(4 * u64::from(task), W, 1).unwrap();
                second.starts(task);
            }
            6..=11 => {
                let (name, data) = match next(16) {
                    0 => ("enable", [0, 8, 8, 8, 4][next(5) as usize]),
                    1 => ("pselrxd", [u32::MAX, 3, 3, 3][next(4) as usize]),
                    2 => ("pselcts", [u32::MAX, 2, 2][next(3) as usize]),
                    3 => {
                        let bit = [1, 2, 5, 16, 17_u32][next(5) as usize];
                        ("baudrate", (u32::MAX / bit).saturating_sub(next(9)))
                    }
                    4 => (
                        "config",
                        [0, 0xE, 0x10E, 0x10, 1, 1, 0x11, 0xF][next(8) as usize],
                    ),
                    5..=7 => ("rxdptr", BASE + next(66)),
                    8..=9 => ("rxdmaxcnt", next(7)),
                    10 => ("txdptr", BASE + next(66)),
                    11..=12 => ("txdmaxcnt", next(5)),
                    13 => ("shorts", [0, 0x20, 0x40, 0x60][next(4) as usize]),
                    _ => ("errorsrc", next(16)),
                };
                port.store(places[name], W, data.into()).unwrap();
                second.sets(name, data);
            }
            12..=13 => {
                let level = next(2) == 0;
                port.set_cts(level);
                second.cts = level;
                second.looks();
            }
            14 if next(40) == 0 => {
                port.reset();
                let (rx, cts) = (second.rx, second.cts);
                second = Second {
                    memory: second.memory,
                    rx,
                    cts,
                    ..Second::new(&ram)
                };
            }
            15..=17 => {
                let count = next(60);
                port.advance(count.into(), &mut ram);
                second.passes(count.into());
            }
            18 => {
                line.extend(noise(&mut next));
            }
            19..=20 => {
                // The program writes into the memory, also into a buffer that is in use.
                let (at, byte) = (next(64) as usize, next(256) as u8);
                (ram.0[at], second.memory[at]) = (byte, byte);
            }
            _ => {
                if line.is_empty() {
                    line.extend(letter(&mut next, second.form()));
                }
                for _ in 0..1 + next(14) {
                    let Some((level, cycles)) = line.pop_front() else {
                        break;
                    };
                    port.set_rx(level);
                    second.rx = level;
                    port.advance(cycles, &mut ram);
                    second.passes(cycles);
                }
            }
        }
        // What waits for the next cycle is done.
        port.advance(0, &mut ram);
        second.passes(0);
        for (name, wanted) in &second.registers {
            let found = port.load(places[name], W);
            assert_eq!(found, Ok((*wanted).into()), "{place}: {name}");
        }
        assert_eq!(port.signals.kept(), second.events, "{place}: events");
        assert_eq!(ram.0[..], second.memory[..], "{place}: memory");
        let tx = second.wire.front().copied().unwrap_or(true);
        assert_eq!(
            (port.tx(), !port.rts()),
            (tx, second.asks()),
            "{place}: outputs"
        );
        for event in 0..32 {
            if second.events >> event & 1 != 0 && next(3) == 0 {
                port.store(0x100 + 4 * u64::from(event), W, 0).unwrap();
                second.events &= !(1 << event);
                *seen.entry(event).or_default() += 1;
            }
        }
        for error in 0..4 {
            *seen.entry(100 + error).or_default() += second.registers["errorsrc"] >> error & 1;
        }
    }
    assert!(
        seen.len() == 15 && seen.values().all(|count| *count > 40),
        "how often each thing happened: {seen:?}"
    );
}
