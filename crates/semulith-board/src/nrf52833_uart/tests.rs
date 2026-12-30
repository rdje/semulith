//! The older serial port against the dossier's expected reads, against its table of registers, and against a second account
//! of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use crate::nrf52_line::tests::{form, letter, noise, row, Form, Listener};
use semulith_core::env::AccessWidth::W;
use std::collections::{BTreeMap, VecDeque};

const SEND: &str =
    include_str!("../../../../profiles/nrf52833-uart-lab-v0/expectations/send.expected.sexp");
const RECEIVE: &str =
    include_str!("../../../../profiles/nrf52833-uart-lab-v0/expectations/receive.expected.sexp");
const ERRORS: &str =
    include_str!("../../../../profiles/nrf52833-uart-lab-v0/expectations/errors.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-uart-lab-v0/registers.sexp");

/// What a program and the line do, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// RXD has the levels of so many bits, the first one lowest.
    Bits(u32, u32),
    /// A look at the level of TXD.
    Tx,
}
use Act::{Bits, Cycles, Set, Tx};

fn hold(file: &str, stimulus: &[&[Act]]) {
    replay(REGISTERS, file, &mut Port::new(), stimulus, |port, act| {
        match *act {
            Set(name, data) => {
                port.store(offset_of(REGISTERS, name), W, data.into())
                    .unwrap();
            }
            Cycles(count) => port.advance(count),
            Bits(line, count) => {
                for n in 0..count {
                    port.set_rx(line >> n & 1 != 0);
                    port.advance(64);
                }
            }
            Tx => return Some(("tx", port.tx().into())),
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
                Set("baudrate", 0x01D7_E000),
                Set("enable", 4),
                Set("starttx", 1),
                Set("txd", 0x55),
                Cycles(15),
                Tx,
            ],
            &[Cycles(1), Tx],
            &[Cycles(138), Tx],
            &[Cycles(1241), Tx],
            &[Cycles(1), Tx],
            &[Set("txdrdy", 0), Set("txd", 0x0F), Cycles(1), Tx],
            &[Cycles(1379), Tx],
            &[
                Set("txdrdy", 0),
                Set("txd", 0),
                Cycles(500),
                Set("stoptx", 1),
                Cycles(2000),
                Tx,
            ],
        ],
    );
}

#[test]
fn three_bytes_arrive() {
    let byte = |byte: u32| Bits(1 << 9 | byte << 1, 10);
    hold(
        RECEIVE,
        &[
            &[
                Set("pselrxd", 0),
                Set("enable", 4),
                Set("startrx", 1),
                Cycles(16),
            ],
            &[byte(0xA5), byte(0x3C), byte(0x77)],
            &[Set("rxdrdy", 0)],
            &[],
            &[Set("rxdrdy", 0)],
            &[Set("stoprx", 1), Cycles(2559)],
            &[Cycles(1)],
        ],
    );
}

#[test]
fn wrong_bits_are_errors() {
    hold(
        ERRORS,
        &[
            &[
                Set("config", 0xE),
                Set("pselrxd", 0),
                Set("enable", 4),
                Set("startrx", 1),
                Cycles(16),
            ],
            &[Bits(1 << 10 | 0x07 << 1, 11)],
            &[
                Set("error", 0),
                Set("rxdrdy", 0),
                Set("errorsrc", 2),
                Bits(0x09 << 1, 11),
            ],
            &[Set("error", 0), Set("errorsrc", 4), Bits(1, 1), Bits(0, 11)],
            &[Set("error", 0), Cycles(1)],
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

    /// The levels of TXD from now on.
    wire: VecDeque<bool>,
    /// Since when the transmitter works, or from when on it will.
    sends_since: Option<u64>,
    letter: Option<u8>,
    is_last: bool,
    lost: u64,

    /// Since when the receiver works, or from when on it will, and until when.
    listens_since: Option<u64>,
    until: Option<u64>,
    queue: VecDeque<u8>,
    last: u8,
    is_crowded: bool,
    ear: Listener,

    rx: bool,
    cts: bool,
    last_cts: bool,
}

const RESET: [(&str, u32); 9] = [
    ("errorsrc", 0),
    ("enable", 0),
    ("pselrts", u32::MAX),
    ("pseltxd", u32::MAX),
    ("pselcts", u32::MAX),
    ("pselrxd", u32::MAX),
    ("baudrate", 0x0400_0000),
    ("config", 0),
    ("shorts", 0),
];

impl Second {
    fn new(rx: bool, cts: bool) -> Self {
        Self {
            now: 0,
            registers: RESET.into_iter().collect(),
            events: 0,
            wire: VecDeque::new(),
            sends_since: None,
            letter: None,
            is_last: false,
            lost: 0,
            listens_since: None,
            until: None,
            queue: VecDeque::new(),
            last: 0,
            is_crowded: false,
            ear: Listener::default(),
            rx,
            cts,
            last_cts: false,
        }
    }

    fn has(&self, name: &str, mask: u32) -> bool {
        self.registers[name] & mask != 0
    }

    fn is_on(&self) -> bool {
        self.registers["enable"] == 4
    }

    fn is_listening(&self) -> bool {
        self.listens_since.is_some_and(|since| since <= self.now)
    }

    fn happens(&mut self, event: u32) {
        self.events |= 1 << event;
        if event == CTS && self.has("shorts", 8) {
            self.starts(STARTRX);
        }
        if event == NCTS && self.has("shorts", 16) {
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
        match task {
            STARTTX => {
                self.is_last = false;
                self.sends_since = self.sends_since.or(Some(self.now + 16));
            }
            STOPTX => self.ends_sending(),
            STARTRX if self.until.take().is_none() => {
                self.listens_since = self.listens_since.or(Some(self.now + 16));
            }
            STARTRX => {}
            _ => {
                if task == SUSPEND && self.wire.is_empty() {
                    self.sends_since = None;
                } else if task == SUSPEND {
                    self.is_last = true;
                }
                if self.listens_since.is_none() {
                    self.happens(RXTO);
                } else if self.until.is_none() {
                    let (bit, _, _, bits) = self.form();
                    self.until = Some(self.now + 4 * (bit * bits) as u64);
                    self.listens_since = Some(self.now);
                }
            }
        }
    }

    fn ends_sending(&mut self) {
        (self.sends_since, self.letter, self.is_last) = (None, None, false);
        self.wire.clear();
    }

    fn ends_listening(&mut self) {
        (self.listens_since, self.until) = (None, None);
        self.ear = Listener::default();
    }

    fn writes(&mut self, byte: u8) {
        if self.sends_since.is_some() && self.wire.is_empty() && self.letter.is_none() {
            self.letter = Some(byte);
        } else {
            self.lost += 1;
        }
    }

    fn reads(&mut self) -> u8 {
        if let Some(byte) = self.queue.pop_front() {
            self.last = byte;
            self.is_crowded &= !self.queue.is_empty();
            if !self.queue.is_empty() {
                self.happens(RXDRDY);
            }
        }
        self.last
    }

    fn fails(&mut self, error: u32) {
        *self.registers.get_mut("errorsrc").unwrap() |= error;
        self.happens(ERROR);
    }

    /// The level of RXD for the receiver.
    fn level(&self) -> bool {
        self.rx || self.has("pselrxd", 1 << 31)
    }

    /// The receiver hears a cycle more.
    fn listens(&mut self) {
        match self.ear.hears(self.level()) {
            None => {}
            Some(Heard::Framing) => self.fails(4),
            Some(Heard::Break) => self.fails(8),
            Some(Heard::Byte(byte, is_wrong)) => {
                if is_wrong {
                    self.fails(2);
                }
                if self.queue.len() == 6 {
                    self.queue.pop_back();
                    self.fails(1);
                } else if self.queue.is_empty() {
                    self.happens(RXDRDY);
                }
                self.queue.push_back(byte);
                self.is_crowded |= self.queue.len() >= 2;
            }
        }
    }

    /// What is done before the next cycle.
    fn prepares(&mut self) {
        let can_send = self.sends_since.is_some_and(|since| since <= self.now);
        if can_send && self.wire.is_empty() && !self.last_cts {
            if let Some(byte) = self.letter.take() {
                self.wire.extend(row(byte, self.form()));
            }
        }
        if self.is_listening() {
            self.ear.prepares(self.level(), self.form());
        }
    }

    fn passes(&mut self, cycles: u64) {
        for _ in 0..cycles {
            self.prepares();
            if self.wire.pop_front().is_some() && self.wire.is_empty() {
                if std::mem::take(&mut self.is_last) {
                    self.sends_since = None;
                }
                self.happens(TXDRDY);
            }
            if self.is_listening() {
                self.listens();
            }
            self.now += 1;
            if self.until == Some(self.now) {
                self.ends_listening();
                self.happens(RXTO);
            }
        }
        self.prepares();
    }

    /// The port is turned off or on, or CTS changes.
    fn looks(&mut self) {
        if !self.is_on() {
            self.ends_sending();
            self.ends_listening();
            self.queue.clear();
            self.is_crowded = false;
        }
        let counts = self.is_on() && self.has("config", 1) && !self.has("pselcts", 1 << 31);
        let level = counts && self.cts;
        let has_changed = counts && level != self.last_cts;
        self.last_cts = level;
        if has_changed {
            self.happens(u32::from(level));
        }
    }

    fn sets(&mut self, name: &'static str, data: u32) {
        let mask = match name {
            "errorsrc" => {
                *self.registers.get_mut(name).unwrap() &= !data;
                return;
            }
            "enable" => 0xF,
            "config" => 0x11F,
            "shorts" => 0x18,
            _ => u32::MAX,
        };
        self.registers.insert(name, data & mask);
        self.looks();
    }

    fn asks(&self) -> bool {
        !self.has("config", 1) || self.is_listening() && self.until.is_none() && !self.is_crowded
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3031_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut port, mut second) = (Port::new(), Second::new(true, true));
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    let place = |name: &str| offset_of(REGISTERS, name);
    let places: BTreeMap<&str, u64> = RESET.iter().map(|(name, _)| (*name, place(name))).collect();
    let (rxd, txd) = (place("rxd"), place("txd"));
    // What the other end of the line is sending, for some cycles each.
    let mut line: VecDeque<(bool, u64)> = VecDeque::new();
    for step in 0..20_000 {
        let act = next(32);
        let place = format!("step {step}, act {act}");
        match act {
            0..=3 => {
                let task = [
                    STARTRX, STARTRX, STARTRX, STOPRX, STARTTX, STARTTX, STOPTX, SUSPEND,
                ][next(8) as usize];
                port.store(4 * u64::from(task), W, 1).unwrap();
                second.starts(task);
            }
            4..=6 => {
                let (name, data) = match next(8) {
                    0 => ("enable", [0, 4, 4, 4, 4, 8][next(6) as usize]),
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
                    5 => ("shorts", [0, 0, 8, 16, 24][next(5) as usize]),
                    _ => ("errorsrc", next(16)),
                };
                port.store(places[name], W, data.into()).unwrap();
                second.sets(name, data);
            }
            7..=8 => {
                let level = next(3) == 0;
                port.set_cts(level);
                second.cts = level;
                second.looks();
            }
            9 if next(40) == 0 => {
                port.reset();
                second = Second::new(second.rx, second.cts);
            }
            10..=13 => {
                let byte = next(1024);
                port.store(txd, W, byte.into()).unwrap();
                second.writes(byte as u8);
            }
            14..=16 => {
                for _ in 0..1 + next(3) {
                    let found = port.load(rxd, W);
                    assert_eq!(found, Ok(second.reads().into()), "{place}");
                }
            }
            17..=19 => {
                let count = next(120);
                port.advance(count.into());
                second.passes(count.into());
            }
            20 => line.extend(noise(&mut next)),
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
                    port.advance(cycles);
                    second.passes(cycles);
                }
            }
        }
        // What waits for the next cycle is done.
        port.advance(0);
        second.passes(0);
        for (name, wanted) in &second.registers {
            let found = port.load(places[name], W);
            assert_eq!(found, Ok((*wanted).into()), "{place}: {name}");
        }
        assert_eq!(port.signals.kept(), second.events, "{place}: events");
        assert_eq!(port.lost(), second.lost, "{place}: lost bytes");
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
        seen.len() == 10 && seen.values().all(|count| *count > 40),
        "how often each thing happened: {seen:?}"
    );
}
