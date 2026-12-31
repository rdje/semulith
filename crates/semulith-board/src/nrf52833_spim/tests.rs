//! An SPI master against the dossier's expected reads, against its table of registers, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::{BTreeMap, VecDeque};

macro_rules! dossier {
    ($file:literal) => {
        include_str!(concat!("../../../../profiles/nrf52833-spim-lab-v0/", $file))
    };
}
const TRANSACTION: &str = dossier!("expectations/transaction.expected.sexp");
const PHASES: &str = dossier!("expectations/phases.expected.sexp");
const STOPS: &str = dossier!("expectations/stop.expected.sexp");
const REGISTERS: &str = dossier!("registers.sexp");

const BASE: u32 = 0x2000_0000;
const SIZE: usize = 64;

/// 64 bytes of data RAM.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Small([u8; SIZE]);

impl Ram for Small {
    fn get(&mut self, address: u32) -> Option<u8> {
        self.0.get(address.wrapping_sub(BASE) as usize).copied()
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let place = self.0.get_mut(address.wrapping_sub(BASE) as usize)?;
        *place = byte;
        Some(())
    }
}

/// A device at the other end of the wires, in the mode in which the clock rests at 0 and both sides read at its first edge.
pub(crate) struct Other {
    /// What it answers, the highest bit first.
    answers: Vec<u8>,
    /// Bits that have gone by, and those that it has heard.
    bit: usize,
    heard: Vec<u8>,
    sck: bool,
}

impl Other {
    pub(crate) fn new(answers: &[u8]) -> Self {
        Self {
            answers: answers.to_vec(),
            bit: 0,
            heard: Vec::new(),
            sck: false,
        }
    }

    pub(crate) fn heard(&self) -> &[u8] {
        &self.heard
    }

    /// The level that it gives.
    pub(crate) fn miso(&self) -> bool {
        let byte = self.answers.get(self.bit / 8).copied().unwrap_or(0);
        byte >> (7 - self.bit % 8) & 1 == 1
    }

    /// It sees the lines.
    pub(crate) fn sees(&mut self, sck: bool, mosi: bool) {
        if sck && !self.sck {
            if self.bit.is_multiple_of(8) {
                self.heard.push(0);
            }
            let byte = self.heard.last_mut().expect("it has just begun");
            *byte = *byte << 1 | u8::from(mosi);
        }
        self.bit += usize::from(self.sck && !sck);
        self.sck = sck;
    }
}

/// A master with its memory and the other device.
struct Table {
    master: Master,
    memory: Small,
    other: Other,
}

impl Block for Table {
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

impl Table {
    fn new() -> Self {
        let mut memory = Small([0; SIZE]);
        memory.0[..8].copy_from_slice(&[0xA5, 0x0F, 0x81, 0x06, 1, 2, 3, 4]);
        Self {
            master: Master::new(Can::All),
            memory,
            other: Other::new(&[0x3C, 0xC1, 0x99]),
        }
    }

    fn advance(&mut self, cycles: u32) {
        for _ in 0..cycles {
            self.master.set_miso(self.other.miso());
            self.master.advance(1, &mut self.memory);
            let [sck, mosi, ..] = self.master.outputs();
            let level = |line: Option<(u32, bool)>| line.is_some_and(|(_, level)| level);
            self.other.sees(level(sck), level(mosi));
        }
    }
}

enum Act {
    Set(&'static str, u32),
    Cycles(u32),
    Sck,
    Mosi,
    Csn,
    /// A byte that has come in.
    In(usize),
}
use Act::{Csn, Cycles, In, Mosi, Sck, Set};

fn hold(file: &str, stimulus: &[&[Act]]) {
    replay(
        REGISTERS,
        file,
        &mut Table::new(),
        stimulus,
        |table, act| {
            let line = |which: usize| {
                let (_, level) = table.master.outputs()[which].expect("the line has a pin");
                u32::from(level)
            };
            match act {
                Set(name, data) => {
                    table
                        .store(offset_of(REGISTERS, name), W, (*data).into())
                        .unwrap();
                    None
                }
                Cycles(count) => {
                    table.advance(*count);
                    None
                }
                Sck => Some(("sck", line(0))),
                Mosi => Some(("mosi", line(1))),
                Csn => Some(("csn", line(2))),
                In(n) => Some((["in0", "in1", "in2"][*n], table.memory.0[16 + n].into())),
            }
        },
    );
}

#[test]
fn two_bytes_go_out_and_three_come_in() {
    hold(
        TRANSACTION,
        &[
            &[],
            &[
                Set("frequency", 0x1000_0000),
                Set("orc", 0xFF),
                Set("txdptr", BASE),
                Set("txdmaxcnt", 2),
                Set("rxdptr", BASE + 0x10),
                Set("rxdmaxcnt", 3),
                Set("pselsck", 1),
                Set("pselmosi", 2),
                Set("pselmiso", 3),
                Set("pselcsn", 4),
                Set("enable", 7),
                Sck,
                Csn,
            ],
            &[Set("start", 1), Sck, Csn],
            &[Cycles(63), Sck],
            &[Cycles(1), Sck, Mosi],
            &[Cycles(32), Sck, Mosi],
            &[Cycles(32), Sck, Mosi],
            &[Cycles(447), Sck],
            &[Cycles(1), Sck, Mosi],
            &[Cycles(512), Mosi],
            &[Cycles(512), Sck, Csn],
            &[Cycles(2), Csn, In(0), In(1), In(2)],
        ],
    );
}

#[test]
fn the_clock_has_four_ways() {
    hold(
        PHASES,
        &[
            &[
                Set("frequency", 0x4000_0000),
                Set("txdptr", BASE + 2),
                Set("txdmaxcnt", 1),
                Set("pselsck", 1),
                Set("pselmosi", 2),
                Set("config", 2),
                Set("enable", 7),
                Set("start", 1),
                Cycles(64),
                Sck,
                Mosi,
            ],
            &[Cycles(8), Sck, Mosi],
            &[Cycles(8), Sck, Mosi],
            &[Cycles(112), Sck],
            &[
                Set("end", 0),
                Set("config", 4),
                Set("start", 1),
                Cycles(64),
                Sck,
                Mosi,
            ],
            &[Cycles(8), Sck, Mosi],
            &[Cycles(8), Sck, Mosi],
            &[Cycles(112), Sck],
            &[
                Set("end", 0),
                Set("txdptr", BASE + 3),
                Set("config", 7),
                Set("start", 1),
                Cycles(64),
                Sck,
                Mosi,
            ],
            &[Cycles(16), Sck, Mosi],
        ],
    );
}

#[test]
fn a_transaction_is_held_back_and_stopped() {
    hold(
        STOPS,
        &[
            &[
                Set("frequency", 0x8000_0000),
                Set("txdptr", BASE + 4),
                Set("txdmaxcnt", 4),
                Set("rxdptr", BASE + 0x14),
                Set("rxdmaxcnt", 4),
                Set("pselsck", 1),
                Set("enable", 7),
                Set("start", 1),
                Cycles(70),
                Set("suspend", 1),
                Cycles(58),
                Sck,
            ],
            &[Cycles(1000), Sck],
            &[Set("resume", 1), Cycles(5), Sck],
            &[Set("stop", 1), Cycles(59)],
            &[Cycles(1)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Master::new(Can::All));
    every_place(REGISTERS, || Master::new(Can::Less));
}

/// When SCK changes while a byte goes out, counted from its first bit.
fn edges(mut master: Master, rate: u32) -> Vec<u32> {
    let mut memory = Small([0; SIZE]);
    for (offset, data) in [
        (FREQUENCY, rate),
        (TXD_PTR + 4, 1),
        (PSEL, 1),
        (RXDELAY, 0),
        (ENABLE, 7),
    ] {
        master.write(offset, data).expect("a register");
    }
    master.start(START);
    master.advance(64, &mut memory);
    let mut edges = Vec::new();
    for time in 1..=8 * 512 {
        let before = master.outputs()[0];
        master.advance(1, &mut memory);
        if master.outputs()[0] != before {
            edges.push(time);
        }
    }
    edges
}

/// Every rate of the table, and others: how many cycles of 64 MHz a bit has.
#[test]
fn nine_rates() {
    for (rate, less, all) in [
        (0x0200_0000, 512, 512),
        (0x0400_0000, 256, 256),
        (0x0800_0000, 128, 128),
        (0x1000_0000, 64, 64),
        (0x2000_0000, 32, 32),
        (0x4000_0000, 16, 16),
        (0x8000_0000, 8, 8),
        // The first three masters take these two for others.
        (0x0A00_0000, 102, 4),
        (0x1400_0000, 50, 2),
        (0xFFFF_FFFF, 8, 8),
    ] {
        for (can, bit) in [(Can::Less, less), (Can::All, all)] {
            let wanted = |bit: u32| (1..=16).map(|half| half * bit / 2).collect::<Vec<_>>();
            let found = edges(Master::new(can), rate);
            assert_eq!(found, wanted(bit), "{rate:#x} {can:?}");
            // Pins that change only every fourth cycle, also after a reset.
            let mut master = Master::new(can).for_pins_every(4);
            assert_eq!(
                edges(master.clone(), rate),
                wanted(bit.max(8)),
                "{rate:#x} {can:?}"
            );
            master.write(CONFIG, 7).expect("a register");
            master.reset();
            assert_eq!(master, Master::new(can).for_pins_every(4));
        }
    }
}

/// The slowest speed that `FREQUENCY` can say, and 0, which would be slower still.
#[test]
fn half_a_bit_has_an_end() {
    for (rate, half) in [(4, 1 << 31), (5, 0x6666_6666), (3, 1 << 31), (0, 1 << 31)] {
        let mut master = Master::new(Can::All);
        for (offset, data) in [(FREQUENCY, rate), (TXD_PTR + 4, 1), (ENABLE, 7)] {
            master.write(offset, data).expect("a register");
        }
        master.start(START);
        master.advance(64, &mut Small([0; SIZE]));
        assert_eq!(master.phase, Phase::Half(0, half), "{rate}");
    }
}

#[test]
fn the_highest_bit_disconnects_a_pin() {
    let mut master = Master::new(Can::All);
    master.write(ENABLE, 7).expect("a register");
    for (data, wanted) in [
        (5, true),
        (1 << 30 | 5, true),
        (1 << 6 | 5, true),
        (1 << 31 | 5, false),
    ] {
        master.write(PSEL, data).expect("a register");
        let pin = master.outputs()[0].map(|(pin, _)| pin);
        assert_eq!(pin, wanted.then_some(5), "{data:#x}");
    }
}

/// The rules once more in another way. When a byte begins, its levels are written into a list, one entry for each cycle, together with the
/// times at which the input will be read. Then the list is played.
struct Second {
    can: Can,
    registers: BTreeMap<&'static str, u32>,
    events: u32,
    time: u64,
    now: Now,
    /// The levels of the cycles to come: whether the clock is active, the data, and whether it is a command.
    list: VecDeque<(bool, bool, bool)>,
    reads: VecDeque<u64>,
    came: Vec<bool>,
    /// For what comes in and for what goes out: the address, the size and how much is done.
    buffers: [Option<[u32; 3]>; 2],
    bytes: u32,
    rests_until: u64,
    start: bool,
    stop: bool,
    suspend: bool,
    strays: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Now {
    Rests,
    Prepares,
    Sends,
    Waits,
    Leaves,
}

const RESET: [(&str, u32); 25] = [
    ("shorts", 0),
    ("intenset", 0),
    ("stallstat", 0),
    ("enable", 0),
    ("pselsck", u32::MAX),
    ("pselmosi", u32::MAX),
    ("pselmiso", u32::MAX),
    ("pselcsn", u32::MAX),
    ("frequency", 0x0400_0000),
    ("rxdptr", 0),
    ("rxdmaxcnt", 0),
    ("rxdamount", 0),
    ("rxdlist", 0),
    ("txdptr", 0),
    ("txdmaxcnt", 0),
    ("txdamount", 0),
    ("txdlist", 0),
    ("config", 0),
    ("rxdelay", 2),
    ("csndur", 2),
    ("csnpol", 0),
    ("pseldcx", u32::MAX),
    ("dcxcnt", 0),
    ("orc", 0),
    ("intenclr", 0),
];
/// The clock rests, no data, and no command.
const QUIET: (bool, bool, bool) = (false, false, false);

impl Second {
    fn new(can: Can) -> Self {
        Self {
            can,
            registers: RESET.into_iter().collect(),
            events: 0,
            time: 0,
            now: Now::Rests,
            list: VecDeque::new(),
            reads: VecDeque::new(),
            came: Vec::new(),
            buffers: [None; 2],
            bytes: 0,
            rests_until: 0,
            start: false,
            stop: false,
            suspend: false,
            strays: 0,
        }
    }

    fn is_on(&self) -> bool {
        self.registers["enable"] == 7
    }

    fn pin(&self, name: &str) -> Option<u32> {
        let pin = self.registers[name];
        let is_missing = self.can == Can::Less && matches!(name, "pselcsn" | "pseldcx");
        (self.is_on() && !is_missing && pin < 1 << 31).then_some(pin % 64)
    }

    fn happens(&mut self, event: u32) {
        self.events |= 1 << event;
    }

    fn task(&mut self, task: u32) {
        if !self.is_on() {
            return;
        }
        let is_waiting = self.now == Now::Waits;
        match task {
            START => {
                self.start = true;
                self.tries();
            }
            STOP => {
                self.start = false;
                if self.now == Now::Rests {
                    self.happens(STOPPED);
                } else {
                    self.stop = true;
                    self.goes_on(is_waiting);
                }
            }
            SUSPEND => self.suspend = !is_waiting && self.now != Now::Rests,
            _ => {
                self.suspend = false;
                self.goes_on(is_waiting);
            }
        }
    }

    /// One that waits looks again in the next cycle.
    fn goes_on(&mut self, is_waiting: bool) {
        if is_waiting {
            (self.now, self.list) = (Now::Prepares, [QUIET].into());
        }
    }

    /// The next transaction, if there is one and its time has come.
    fn tries(&mut self) {
        if !self.start || self.now != Now::Rests || self.time < self.rests_until {
            return;
        }
        for (which, names) in [
            ["rxdptr", "rxdmaxcnt", "rxdlist"],
            ["txdptr", "txdmaxcnt", "txdlist"],
        ]
        .into_iter()
        .enumerate()
        {
            let [address, size, list] = names.map(|name| self.registers[name]);
            self.buffers[which] = Some([address, size, 0]);
            if list == 1 {
                self.registers.insert(names[0], address.wrapping_add(size));
            }
        }
        (self.start, self.suspend, self.bytes) = (false, false, 0);
        self.happens(STARTED);
        let least = if self.can == Can::All {
            self.registers["csndur"]
        } else {
            0
        };
        self.now = Now::Prepares;
        self.list = vec![QUIET; least.max(64) as usize].into();
    }

    fn passes(&mut self, miso: bool, memory: &mut Small) {
        self.time += 1;
        while self.reads.front() == Some(&self.time) {
            self.reads.pop_front();
            self.reads_a_bit(miso, memory);
        }
        if self.now == Now::Rests {
            self.tries();
            return;
        }
        let Some(last) = self.list.pop_front() else {
            return;
        };
        if self.list.is_empty() {
            if self.reads.is_empty() {
                self.decides(memory);
            } else {
                self.list.push_back(last);
            }
        }
    }

    fn reads_a_bit(&mut self, miso: bool, memory: &mut Small) {
        self.came.push(miso && self.pin("pselmiso").is_some());
        if self.came.len() < 8 {
            return;
        }
        if self.registers["config"] & 1 == 0 {
            self.came.reverse();
        }
        let byte = (0..8).map(|n| u8::from(self.came[n]) << n).sum();
        self.came.clear();
        if let Some([address, size, done]) = &mut self.buffers[0] {
            if done < size {
                let place = address.wrapping_add(*done);
                self.strays += u64::from(memory.put(place, byte).is_none());
                *done += 1;
            }
        }
    }

    /// A stretch is over, and all its bits have been read.
    fn decides(&mut self, memory: &mut Small) {
        if self.now == Now::Leaves {
            self.ends();
            return;
        }
        for (which, event, amount) in [(1, ENDTX, "txdamount"), (0, ENDRX, "rxdamount")] {
            if let Some([_, size, done]) = self.buffers[which] {
                if done == size || self.stop {
                    self.buffers[which] = None;
                    self.registers.insert(amount, done);
                    self.happens(event);
                }
            }
        }
        if self.buffers == [None; 2] {
            let stays = self.registers["csndur"];
            if self.pin("pselcsn").is_some() && stays > 0 {
                self.now = Now::Leaves;
                self.list = vec![QUIET; stays as usize].into();
            } else {
                self.ends();
            }
        } else if self.suspend {
            (self.now, self.suspend) = (Now::Waits, false);
        } else {
            self.sends(memory);
        }
    }

    fn ends(&mut self) {
        self.now = Now::Rests;
        if self.pin("pselcsn").is_some() {
            self.rests_until = self.time + u64::from(self.registers["csndur"]);
        }
        self.suspend = false;
        self.happens(END);
        if self.stop {
            self.stop = false;
            self.happens(STOPPED);
        } else if self.registers["shorts"] != 0 {
            self.start = true;
            self.tries();
        }
    }

    /// A byte is written into the list.
    fn sends(&mut self, memory: &mut Small) {
        let byte = match &mut self.buffers[1] {
            Some([address, _, done]) => {
                let byte = memory.get(address.wrapping_add(*done));
                *done += 1;
                self.strays += u64::from(byte.is_none());
                byte.unwrap_or(0)
            }
            None => self.registers["orc"] as u8,
        };
        let commands = self.registers["dcxcnt"];
        let is_command = self.bytes < commands || commands == 15;
        self.bytes += 1;
        let config = self.registers["config"];
        let half = match (self.registers["frequency"], self.can) {
            (0x0A00_0000, Can::All) => 2,
            (0x1400_0000, Can::All) => 1,
            (rate, _) => ((1_u64 << 33) / u64::from(rate)).max(4),
        };
        let byte = if config & 1 == 0 {
            byte.reverse_bits()
        } else {
            byte
        };
        self.now = Now::Sends;
        self.list.clear();
        let delay = if self.can == Can::All {
            self.registers["rxdelay"].into()
        } else {
            0
        };
        for bit in 0..8 {
            let is_one = byte >> bit & 1 == 1;
            let is_late = config & 2 != 0;
            for is_active in [is_late, !is_late] {
                self.list
                    .extend((0..half).map(|_| (is_active, is_one, is_command)));
            }
            self.reads
                .push_back(self.time + half * (2 * bit + 1) + delay);
        }
    }

    fn outputs(&self) -> [Option<(u32, bool)>; 4] {
        let quiet = VecDeque::from([QUIET]);
        let list = if self.now == Now::Sends {
            &self.list
        } else {
            &quiet
        };
        let (is_active, data, is_command) = list[0];
        let rests_high = self.registers["csnpol"] == 0;
        [
            ("pselsck", is_active != (self.registers["config"] >= 4)),
            ("pselmosi", data),
            ("pselcsn", rests_high == (self.now == Now::Rests)),
            ("pseldcx", !is_command),
        ]
        .map(|(name, level)| Some((self.pin(name)?, level)))
    }

    fn sets(&mut self, name: &'static str, data: u32) {
        self.registers.insert(name, data);
        if !self.is_on() {
            self.now = Now::Rests;
            self.list.clear();
            self.reads.clear();
            self.came.clear();
            self.buffers = [None; 2];
            (self.start, self.stop, self.suspend) = (false, false, false);
            self.rests_until = 0;
        }
    }
}

#[test]
fn thirty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3023_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let mut memory = Small([0; SIZE]);
    let mut others = memory.clone();
    let mut can = Can::All;
    let (mut master, mut second) = (Master::new(can), Second::new(can));
    let places: BTreeMap<&str, u64> = RESET
        .iter()
        .map(|(name, _)| (*name, offset_of(REGISTERS, name)))
        .collect();
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    let mut went = 0;
    for step in 0..30_000 {
        let act = next(32);
        let place = format!("step {step}, act {act}");
        match act {
            0..=4 => {
                let task = [START, START, START, STOP, SUSPEND, RESUME, RESUME][next(7) as usize];
                master.store(4 * u64::from(task), W, 1).unwrap();
                second.task(task);
            }
            5..=12 => {
                let which = next(2) as usize;
                let (name, data) = match next(20) {
                    0..=5 => ("enable", if next(12) == 0 { next(8) } else { 7 }),
                    6 => ("shorts", next(2) << 17),
                    7 => (["rxdptr", "txdptr"][which], BASE + next(70)),
                    8..=9 => (["rxdmaxcnt", "txdmaxcnt"][which], next(6)),
                    10 => (["rxdlist", "txdlist"][which], next(4)),
                    11 => {
                        let name = ["pselsck", "pselmosi", "pselmiso", "pselcsn", "pseldcx"];
                        let pin = [next(48), next(48), u32::MAX][next(3) as usize];
                        (name[next(5) as usize], pin)
                    }
                    12 => ("orc", next(256)),
                    13 => ("dcxcnt", [0, 1, 2, 3, 15][next(5) as usize]),
                    14 => ("csndur", [0, 1, 2, 9, 70][next(5) as usize]),
                    15 => ("csnpol", next(2)),
                    16 => ("stallstat", next(4)),
                    // The list of a byte has these in it already.
                    _ if second.now == Now::Sends => continue,
                    17 => ("config", next(8)),
                    18 => ("rxdelay", next(8)),
                    _ => {
                        let rates = [
                            0x8000_0000,
                            0x4000_0000,
                            0x0A00_0000,
                            0x1400_0000,
                            0x3000_0000,
                        ];
                        ("frequency", rates[next(5) as usize])
                    }
                };
                master.store(places[name], W, data.into()).unwrap();
                second.sets(name, data);
            }
            13..=15 => {
                let (at, byte) = (next(64) as usize, next(256) as u8);
                (memory.0[at], others.0[at]) = (byte, byte);
            }
            16 if next(30) == 0 => {
                can = if next(3) == 0 { Can::Less } else { Can::All };
                (master, second) = (Master::new(can), Second::new(can));
            }
            _ => {
                let cycles = if next(4) == 0 { next(400) } else { next(12) };
                for _ in 0..cycles {
                    let miso = next(2) == 1;
                    master.set_miso(miso);
                    master.advance(1, &mut memory);
                    second.passes(miso, &mut others);
                    assert_eq!(master.outputs(), second.outputs(), "{place}: lines");
                }
                went += u64::from(second.now == Now::Sends) * u64::from(cycles);
            }
        }
        for (name, wanted) in &second.registers {
            if name.starts_with("inten") {
                continue;
            }
            let found = master.load(places[name], W);
            assert_eq!(found, Ok((*wanted).into()), "{place}: {name}");
        }
        assert_eq!(master.signals.kept(), second.events, "{place}: events");
        assert_eq!(master.outputs(), second.outputs(), "{place}: lines");
        assert_eq!(master.strays(), second.strays, "{place}: strays");
        assert_eq!(memory, others, "{place}: memory");
        let is_working = second.now != Now::Rests || second.start;
        assert_eq!(master.is_working(), is_working, "{place}");
        for event in 0..20 {
            if second.events >> event & 1 != 0 && next(3) == 0 {
                master.store(0x100 + 4 * u64::from(event), W, 0).unwrap();
                second.events &= !(1 << event);
                *seen.entry(event).or_default() += 1;
            }
        }
    }
    assert!(
        seen.len() == 5 && seen.values().all(|count| *count > 300) && went > 100_000,
        "how often each thing happened: {seen:?}, {went}"
    );
}
