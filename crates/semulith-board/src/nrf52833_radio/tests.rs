//! The radio against the dossier's expected reads, against its table of registers, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use crate::nrf52_bus::SHORTS;
use semulith_core::env::AccessWidth::W;
use std::collections::BTreeMap;

macro_rules! dossier {
    ($file:literal) => {
        include_str!(concat!(
            "../../../../profiles/nrf52833-radio-lab-v0/",
            $file
        ))
    };
}
const TRANSMIT: &str = dossier!("expectations/transmit.expected.sexp");
const RECEIVE: &str = dossier!("expectations/receive.expected.sexp");
const SPACING: &str = dossier!("expectations/spacing.expected.sexp");
const REGISTERS: &str = dossier!("registers.sexp");

pub(crate) const BASE: u32 = 0x2000_0000;
const SIZE: usize = 1024;

/// A kilobyte of data RAM.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Small(pub(crate) [u8; SIZE]);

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

pub(crate) type Registers = BTreeMap<u64, u32>;

/// A packet, made once more in another way: as a list of bits in the order in which they go through the air, before they are whitened, and
/// what is known about them.
#[derive(Debug, Default)]
pub(crate) struct Bits {
    all: Vec<bool>,
    /// Behind how many bits each of the fields ends: preamble, address, S0, LENGTH, S1, payload and CRC.
    pub(crate) ends: [usize; 7],
    /// The bytes in the memory.
    pub(crate) bytes: u32,
}

fn low_first(value: u32, count: u32) -> Vec<bool> {
    (0..count).map(|n| value >> n & 1 == 1).collect()
}

/// The remainder of a long division. What the CRC begins with is added to the first bits.
fn divided(message: &[bool], polynomial: u32, first: u32, size: usize) -> Vec<bool> {
    let mut all = message.to_vec();
    all.resize(message.len() + size, false);
    for (n, bit) in all.iter_mut().take(size).enumerate() {
        *bit ^= first >> (size - 1 - n) & 1 == 1;
    }
    for n in 0..message.len() {
        for m in 1..=size {
            let term = size - m;
            all[n + m] ^= all[n] && (term == 0 || polynomial >> term & 1 == 1);
        }
    }
    all.split_off(message.len())
}

/// The bits of the shift register in the figure, one after the other.
fn whitening(first: u32) -> impl Iterator<Item = bool> {
    let mut places: Vec<bool> = (0..7).rev().map(|n| (first | 0x40) >> n & 1 == 1).collect();
    std::iter::repeat_with(move || {
        let out = places.pop().expect("seven");
        places.insert(0, out);
        places[4] ^= out;
        out
    })
}

fn address(registers: &Registers, n: u32) -> Vec<bool> {
    let base = registers[&if n == 0 { BASE0 } else { BASE1 }];
    let prefix = [registers[&PREFIX0], registers[&PREFIX1]][n as usize / 4];
    let left_out = 4 - (registers[&PCNF1] >> 16 & 7).clamp(2, 4) as usize;
    let mut bytes = base.to_le_bytes()[left_out..].to_vec();
    bytes.push(prefix.to_le_bytes()[n as usize % 4]);
    let bits = bytes.iter().map(|byte| low_first((*byte).into(), 8));
    bits.collect::<Vec<_>>().concat()
}

impl Bits {
    /// What a radio with these registers puts into the air, given the bytes in its memory.
    pub(crate) fn new(registers: &Registers, memory: &[u8]) -> Self {
        let (sizes, more) = (registers[&PCNF0], registers[&PCNF1]);
        let check = registers[&CRCCNF];
        let mut new = Self::default();
        let address = address(registers, registers[&TXADDRESS]);
        let preamble = if sizes >> 24 & 3 == 1 { 16 } else { 8 };
        new.all = (0..preamble).map(|n| address[0] == (n % 2 == 0)).collect();
        new.ends[0] = new.all.len();
        new.all.extend(address);
        new.ends[1] = new.all.len();

        let field = |new: &mut Self, count: u32| {
            let bytes = count.div_ceil(8);
            let from = &memory[new.bytes as usize..][..bytes as usize];
            new.bytes += bytes;
            let value = from
                .iter()
                .rev()
                .fold(0, |value, byte| value << 8 | u32::from(*byte));
            let mut bits = low_first(value, count);
            if more >> 24 & 1 == 1 {
                bits.reverse();
            }
            new.all.extend(bits);
            value & ((1 << count) - 1)
        };
        field(&mut new, 8 * (sizes >> 8 & 1));
        new.ends[2] = new.all.len();
        let mut size = field(&mut new, sizes & 0xF);
        new.ends[3] = new.all.len();
        field(&mut new, sizes >> 16 & 0xF);
        new.ends[4] = new.all.len();
        if sizes >> 20 & 1 == 1 && sizes >> 16 & 0xF == 0 {
            new.bytes += 1;
        }
        if sizes >> 26 & 1 == 1 {
            size = size.saturating_sub(check & 3);
        }
        size += more >> 8 & 0xFF;
        for _ in 0..size.min(more & 0xFF) {
            field(&mut new, 8);
        }
        new.ends[5] = new.all.len();

        let from = [new.ends[0], new.ends[1], new.ends[3], new.ends[1]][(check >> 8) as usize];
        let message = &new.all[from..];
        let crc = divided(
            message,
            registers[&CRCPOLY],
            registers[&CRCINIT],
            8 * (check & 3) as usize,
        );
        new.all.extend(crc);
        new.ends[6] = new.all.len();
        new
    }

    /// The levels in the air.
    pub(crate) fn levels(&self, registers: &Registers) -> Vec<bool> {
        let is_white = registers[&PCNF1] >> 25 & 1 == 1;
        let mut mask = whitening(registers[&DATAWHITEIV]);
        let turned = self.all.iter().enumerate().map(|(n, bit)| {
            let is_turned = n >= self.ends[1] && mask.next().expect("no end") && is_white;
            *bit != is_turned
        });
        turned.collect()
    }
}

pub(crate) fn number(bits: &[bool]) -> u32 {
    bits.iter()
        .fold(0, |value, bit| value << 1 | u32::from(*bit))
}

/// A radio with its memory, and the packet that arrives.
struct Table {
    radio: Radio,
    memory: Small,
    levels: Vec<bool>,
}

impl Block for Table {
    fn kind(&self) -> &'static Kind {
        self.radio.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.radio.signals()
    }

    fn start(&mut self, task: u32) {
        self.radio.start(task);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.radio.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.radio.write(offset, data)
    }
}

enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// So many bits arrive.
    Bits(usize),
    Level,
    /// A byte in the memory.
    Byte(usize),
}
use Act::{Bits as Arrive, Byte, Cycles, Level, Set};

/// The packet that arrives has these bytes behind its address, and the format that the radio waits for.
fn hold(file: &str, bytes: &[u8], stimulus: &[&[Act]]) {
    let mut memory = Small([0; SIZE]);
    memory.0[..3].copy_from_slice(&[0x02, 0x01, 0x80]);
    let mut table = Table {
        radio: Radio::new(),
        memory,
        levels: Vec::new(),
    };
    replay(REGISTERS, file, &mut table, stimulus, |table, act| {
        match act {
            Set(name, data) => {
                let place = offset_of(REGISTERS, name);
                table.store(place, W, (*data).into()).unwrap();
            }
            Cycles(count) => table.radio.advance(*count, &mut table.memory),
            Arrive(count) => {
                let radio = &mut table.radio;
                let mut signal = radio.tuned.mode.map(|(way, bit)| Signal {
                    megahertz: radio.tuned.megahertz,
                    way,
                    bit,
                    dbm: -50,
                    level: None,
                    begins: true,
                });
                if table.levels.is_empty() {
                    let registers = KEPT.iter().map(|(at, ..)| *at).zip(radio.kept).collect();
                    table.levels = Bits::new(&registers, bytes).levels(&registers);
                }
                for level in table.levels.drain(..*count) {
                    signal.as_mut().unwrap().level = Some(level);
                    radio.hears(signal);
                    radio.advance(16, &mut table.memory);
                }
                radio.hears(None);
            }
            Level => {
                let signal = table.radio.sends();
                let level = signal.map(|signal| signal.level.map_or(3, u32::from));
                return Some(("level", level.unwrap_or(2)));
            }
            Byte(n) => {
                let names = [
                    "byte0", "byte1", "byte2", "byte3", "byte4", "byte5", "byte6", "byte7",
                    "byte8", "byte9", "byte10",
                ];
                return Some((names[*n], table.memory.0[*n].into()));
            }
        }
        None
    });
}

#[test]
fn a_packet_goes_out() {
    hold(
        TRANSMIT,
        &[],
        &[
            &[],
            &[
                Set("pcnf0", 0x108),
                Set("pcnf1", 0x2_0008),
                Set("base0", 0xC1A5_0000),
                Set("prefix0", 0x37),
                Set("crccnf", 0x101),
                Set("crcpoly", 7),
                Set("packetptr", BASE),
                Set("txen", 1),
                Level,
            ],
            &[Cycles(2_239)],
            &[Cycles(1), Level],
            &[Set("start", 1), Level],
            &[Cycles(16), Level],
            &[Cycles(112), Level],
            &[Cycles(383)],
            &[Cycles(1), Level],
            &[Cycles(16), Level],
            &[Cycles(368), Level],
            &[Cycles(127), Level],
            &[Cycles(1), Level],
            &[Set("disable", 1), Cycles(95), Level],
            &[Cycles(1), Level],
        ],
    );
}

#[test]
fn an_advertisement_arrives() {
    hold(
        RECEIVE,
        &[0x40, 9, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 2, 1, 6],
        &[
            &[
                Set("mode", 3),
                Set("pcnf0", 0x108),
                Set("pcnf1", 0x0203_0025),
                Set("base0", 0x89BE_D600),
                Set("prefix0", 0x8E),
                Set("rxaddresses", 1),
                Set("crccnf", 0x103),
                Set("crcpoly", 0x65B),
                Set("crcinit", 0x55_5555),
                Set("datawhiteiv", 0x25),
                Set("dab2", 0x4433_2211),
                Set("dap2", 0x6655),
                Set("dacnf", 0x404),
                Set("packetptr", BASE),
                Set("shorts", 1),
                Set("modecnf0", 1),
                Set("rxen", 1),
                Cycles(640),
            ],
            &[Arrive(39)],
            &[Arrive(1)],
            &[Arrive(16), Byte(0), Byte(1)],
            &[Arrive(47)],
            &[Arrive(1), Byte(7)],
            &[Arrive(24), Byte(8), Byte(9), Byte(10)],
            &[Arrive(24)],
        ],
    );
}

#[test]
fn an_answer_comes_after_its_time() {
    hold(
        SPACING,
        &[],
        &[
            &[
                Set("pcnf1", 0x2_0000),
                Set("base0", 0xC1A5_0000),
                Set("prefix0", 0x37),
                Set("rxaddresses", 1),
                Set("crccnf", 0x101),
                Set("crcpoly", 7),
                Set("shorts", 7),
                Set("tifs", 150),
                Set("rxen", 1),
                Cycles(2_240),
            ],
            &[Arrive(32)],
            &[Arrive(7)],
            &[Set("ready", 0), Arrive(1)],
            &[Cycles(2_399), Level],
            &[Cycles(1), Level],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Radio::new);
}

/// Everything that belongs to a mode without a model is counted, and nothing else.
#[test]
fn what_has_no_model_is_counted() {
    let mut memory = Small([0; SIZE]);
    for mode in 0..16 {
        let mut radio = Radio::new();
        radio.write(MODE, mode).expect("a register");
        for (task, cycles) in [
            (TXEN, 3_000),
            (START, 10),
            (DISABLE, 3_000),
            (RXEN, 3_000),
            (START, 10),
        ] {
            radio.start(task);
            radio.advance(cycles, &mut memory);
        }
        let missed = if [0, 1, 3, 4].contains(&mode) { 0 } else { 2 };
        assert_eq!(radio.missed(), missed, "mode {mode}");
        assert_eq!(radio.is_in_the_air(), missed == 0, "mode {mode}");
        for (n, task) in (9..13).enumerate() {
            radio.start(task);
            assert_eq!(radio.missed(), missed + n as u64 + 1, "task {task}");
        }
        radio.write(POWER, 0).expect("a register");
        assert_eq!(radio.missed(), missed + 4, "it has no power");
    }
}

/// Bytes that are not there are counted, on both sides. What was counted stays while the radio has no power.
#[test]
fn packets_outside_the_memory() {
    let mut memory = Small([0; SIZE]);
    let end = BASE + SIZE as u32;
    let registers: Registers = [
        (PCNF0, 0x9_0109),
        (PCNF1, 0x4_0008),
        (BASE0, 0x1234_5678),
        (PACKETPTR, end - 3),
        (RXADDRESSES, 1),
        (MODECNF0, 1),
        (CRCCNF, 1),
    ]
    .into();
    memory.0[SIZE - 2] = 4;
    let mut sender = with(&registers);
    let mut receiver = with(&registers);
    sender.start(TXEN);
    receiver.start(RXEN);
    sender.advance(640, &mut memory);
    receiver.advance(640, &mut Small([0; SIZE]));
    sender.start(START);
    receiver.start(START);
    let mut other = Small([0; SIZE]);
    while sender.is_working() {
        receiver.hears(sender.sends());
        sender.advance(1, &mut memory);
        receiver.advance(1, &mut other);
    }
    // Two bytes of S1, and four of the payload.
    assert_eq!((sender.strays(), receiver.strays()), (6, 6));
    assert!(receiver.found.is_right);
    assert_eq!(other.0[SIZE - 3..], [0, 4, 0]);
    receiver.write(POWER, 0).expect("a register");
    assert_eq!(receiver.strays(), 6);
}

/// The second account against values that others have published: the whitening of Bluetooth Low Energy on channel 37, and the CRC of the
/// digits 1 to 9 that is known as CRC-16/CCITT-FALSE.
#[test]
fn the_second_account_knows_what_others_say() {
    let white: Vec<bool> = whitening(37).take(64).collect();
    let bytes: Vec<u32> = white
        .chunks(8)
        .map(|byte| number(&byte.iter().rev().copied().collect::<Vec<_>>()))
        .collect();
    assert_eq!(bytes, [0x8D, 0xD2, 0x57, 0xA1, 0x3D, 0xA7, 0x66, 0xB0]);
    let digits: Vec<bool> = b"123456789"
        .iter()
        .flat_map(|byte| low_first(u32::from(byte.reverse_bits()), 8))
        .collect();
    assert_eq!(number(&divided(&digits, 0x1021, 0xFFFF, 16)), 0x29B1);
}

/// What a radio with these registers puts into the air: the levels, one for each bit.
fn sent(radio: &mut Radio, memory: &mut Small) -> Vec<bool> {
    let mut levels = Vec::new();
    for _ in 0..100_000 {
        if let (State::Works(Transmitter), Some(signal)) = (radio.state, radio.sends()) {
            if signal.begins {
                levels.push(signal.level.expect("a packet has no level in the middle"));
            }
        }
        radio.advance(1, memory);
        if radio.signals.kept() >> END & 1 == 1 {
            return levels;
        }
    }
    panic!("the packet has no end");
}

/// A source of numbers.
struct Dice(u64);

impl Dice {
    fn next(&mut self, below: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (self.0 >> 32) as u32 % below
    }

    fn one_of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.next(list.len() as u32) as usize]
    }

    fn word(&mut self) -> u32 {
        self.next(1 << 16) << 16 | self.next(1 << 16)
    }
}

/// Registers for a packet of any sort.
fn any(dice: &mut Dice) -> Registers {
    let mut registers: Registers = KEPT.iter().map(|(at, _, value)| (*at, *value)).collect();
    let length = dice.one_of(&[0, 3, 5, 6, 8, 8, 8, 9]);
    let sizes = length | dice.next(2) << 8 | dice.one_of(&[0, 0, 2, 4, 8, 11]) << 16;
    let sizes = sizes | dice.next(2) << 20 | dice.next(4) << 24 | dice.next(2) << 26;
    let more = dice.one_of(&[0, 1, 5, 8, 20, 40, 255]) | dice.one_of(&[0, 0, 0, 1, 3, 12]) << 8;
    let more = more | dice.next(6) << 16 | dice.next(4) << 24;
    let words = [
        (PCNF0, sizes),
        (PCNF1, more),
        (BASE0, dice.word()),
        (BASE1, dice.word()),
        (PREFIX0, dice.word()),
        (PREFIX1, dice.word()),
        (TXADDRESS, dice.next(8)),
        (CRCCNF, dice.next(4) | dice.next(4) << 8),
        (CRCPOLY, dice.word() & 0xFF_FFFF),
        (CRCINIT, dice.word() & 0xFF_FFFF),
        (DATAWHITEIV, dice.next(128)),
        (BCC, dice.next(40)),
        (MODE, dice.one_of(&[0, 1, 3, 4])),
        (PACKETPTR, BASE + dice.next(64)),
        (MODECNF0, 1),
    ];
    registers.extend(words);
    registers
}

/// A radio with these registers.
fn with(registers: &Registers) -> Radio {
    let mut radio = Radio::new();
    for (offset, data) in registers {
        radio.write(*offset, *data).expect("a register");
    }
    radio
}

#[test]
fn a_thousand_packets_are_what_the_second_account_says() {
    let mut dice = Dice(0x5283_3018);
    for n in 0..1_000 {
        let registers = any(&mut dice);
        let mut memory = Small([0; SIZE]);
        memory.0.fill_with(|| dice.next(256) as u8);
        let place = (registers[&PACKETPTR] - BASE) as usize;
        let bits = Bits::new(&registers, &memory.0[place..]);
        let wanted = bits.levels(&registers);

        let mut radio = with(&registers);
        radio.signals.clear();
        radio.store(SHORTS, W, 1).unwrap();
        radio.start(TXEN);
        let found = sent(&mut radio, &mut memory);
        assert_eq!(found, wanted, "packet {n}: {registers:#x?}, {bits:?}");
        assert_eq!(radio.strays, 0);
    }
}

/// Registers of a kind that the table has eight times begin like the first one.
#[test]
fn every_address_begins_with_zeros() {
    let mut radio = Radio::new();
    for n in 0..8 {
        for at in [DAB + 4 * n, DAP + 4 * n] {
            assert_eq!(radio.read(at), Some(0), "{at:#x}");
        }
    }
}

/// The names of the shortcuts say which event begins which task (product specification, §6.18.15.27 and the lists of tasks and events).
#[test]
fn every_shortcut_is_what_its_name_says() {
    const EVENTS: [(&str, u32); 14] = [
        ("READY", 0x100),
        ("ADDRESS", 0x104),
        ("END", 0x10C),
        ("DISABLED", 0x110),
        ("FRAMESTART", 0x138),
        ("EDEND", 0x13C),
        ("CCAIDLE", 0x144),
        ("CCABUSY", 0x148),
        ("TXREADY", 0x154),
        ("RXREADY", 0x158),
        ("PHYEND", 0x16C),
        ("PAYLOAD", 0x108),
        ("BCMATCH", 0x128),
        ("SYNC", 0x168),
    ];
    const TASKS: [&str; 13] = [
        "TXEN",
        "RXEN",
        "START",
        "STOP",
        "DISABLE",
        "RSSISTART",
        "RSSISTOP",
        "BCSTART",
        "BCSTOP",
        "EDSTART",
        "EDSTOP",
        "CCASTART",
        "CCASTOP",
    ];
    const NAMES: [(u32, &str); 19] = [
        (0, "READY_START"),
        (1, "END_DISABLE"),
        (2, "DISABLED_TXEN"),
        (3, "DISABLED_RXEN"),
        (4, "ADDRESS_RSSISTART"),
        (5, "END_START"),
        (6, "ADDRESS_BCSTART"),
        (8, "DISABLED_RSSISTOP"),
        (11, "RXREADY_CCASTART"),
        (12, "CCAIDLE_TXEN"),
        (13, "CCABUSY_DISABLE"),
        (14, "FRAMESTART_BCSTART"),
        (15, "READY_EDSTART"),
        (16, "EDEND_DISABLE"),
        (17, "CCAIDLE_STOP"),
        (18, "TXREADY_START"),
        (19, "RXREADY_START"),
        (20, "PHYEND_DISABLE"),
        (21, "PHYEND_START"),
    ];
    assert_eq!(KIND.shortcuts.len(), NAMES.len());
    for (shortcut, (bit, name)) in KIND.shortcuts.iter().zip(NAMES) {
        let (event, task) = name.split_once('_').expect("both");
        let event = EVENTS.iter().find(|(name, _)| *name == event);
        let event = (event.expect("an event").1 - 0x100) / 4;
        let task = TASKS.iter().position(|name| *name == task);
        let wanted = (bit, event, task.expect("a task") as u32);
        assert_eq!(
            (shortcut.bit, shortcut.event, shortcut.task),
            wanted,
            "{name}"
        );
    }
}

/// A radio that listens at 1 Mbps for two bytes and a CRC of one behind an address of three.
fn listens() -> (Radio, Radio) {
    let registers: Registers = [
        (PCNF1, 0x2_0202),
        (BASE0, 0x1234_0000),
        (PREFIX0, 0x56),
        (RXADDRESSES, 1),
        (MODECNF0, 1),
        (CRCCNF, 1),
        (CRCINIT, 0xFF),
        (CRCPOLY, 0x107),
    ]
    .into();
    let mut radios = (with(&registers), with(&registers));
    let mut memory = Small([0; SIZE]);
    radios.0.start(TXEN);
    radios.1.start(RXEN);
    for radio in [&mut radios.0, &mut radios.1] {
        radio.advance(640, &mut memory);
        radio.start(START);
    }
    radios
}

/// A cycle in silence, after which a radio that says that it needs no clock is as before, and no other one.
fn is_silent(radio: &mut Radio, memory: &mut Small) {
    let (before, is_working) = (radio.clone(), radio.is_working());
    radio.advance(1, memory);
    assert_eq!(*radio != before, is_working, "{before:?}");
}

/// Whoever says that it does not need the clock does not, and a receiver that hears nothing says so.
#[test]
fn a_receiver_that_waits_needs_no_clock() {
    let mut memory = Small([0; SIZE]);
    let (sender, mut radio) = listens();
    assert!(!radio.is_working());
    let bit = sender.sends();
    assert!(bit.is_some_and(|bit| bit.begins));
    for what in ["a bit", "a stop in a bit", "a measurement", "a pause"] {
        match what {
            "a measurement" => radio.start(RSSISTART),
            "a pause" => radio.pause = 5,
            _ => {
                radio.hears(bit);
                assert!(radio.is_working());
                radio.advance(1, &mut memory);
                radio.hears(None);
            }
        }
        assert!(radio.is_working(), "{what}");
        if what == "a stop in a bit" {
            radio.start(STOP);
            radio.start(START);
            assert!(!radio.is_working(), "{what}: the bit is forgotten");
        }
        for _ in 0..20 {
            is_silent(&mut radio, &mut memory);
        }
        assert!(!radio.is_working(), "{what}");
    }
}

/// The sender is gone behind the address. The receiver goes on to the end of the packet, whose CRC is wrong, and then it listens again.
#[test]
fn a_packet_that_stops_behind_its_address() {
    let mut memory = Small([0; SIZE]);
    let (mut sender, mut radio) = listens();
    radio.store(SHORTS, W, 1 << 5).expect("a register");
    let happened = |radio: &Radio, event: u32| radio.signals.kept() >> event & 1 == 1;
    while !happened(&radio, ADDRESS) {
        assert!(sender.is_working(), "the address has not come");
        radio.hears(sender.sends());
        sender.advance(1, &mut memory);
        radio.advance(1, &mut memory);
    }
    radio.hears(None);
    for cycle in 0..3 * 8 * 16 {
        assert!(!happened(&radio, END), "cycle {cycle}");
        is_silent(&mut radio, &mut memory);
    }
    assert!(happened(&radio, END) && happened(&radio, CRCERROR));
    assert_eq!(radio.state, State::Works(Receiver));
    assert!(!radio.is_working());
}

/// Behind a packet the radio turns itself off, and on again to send or to listen. The time between the two packets is kept both ways, unless
/// it hurries.
#[test]
fn a_radio_that_turns_round_keeps_the_time_between() {
    let mut memory = Small([0; SIZE]);
    for (shorts, ready) in [(0b0110, TXREADY), (0b1010, RXREADY)] {
        for hurries in [false, true] {
            let (mut radio, _) = listens();
            // The shortcuts too are cleared by it.
            radio.signals.clear();
            radio.store(SHORTS, W, shorts).expect("a register");
            radio.write(TIFS, 200).expect("a register");
            radio.write(MODECNF0, hurries.into()).expect("a register");
            let mut comes = |event: u32| {
                let begin = (0..20_000).find(|_| {
                    radio.advance(1, &mut memory);
                    radio.signals.kept() >> event & 1 == 1
                });
                begin.expect("the event") + 1
            };
            comes(END);
            let cycles = comes(ready);
            assert_eq!(cycles == 200 * 16, !hurries, "{shorts:#b}: {cycles}");
            assert!(cycles <= 200 * 16, "{shorts:#b}: {cycles}");
        }
    }
}

/// What the second account's radio does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    Nothing,
    RampsUp(Role),
    Waits(Role),
    Sends,
    Listens,
    TurnsOff,
}

/// The rules once more: with points in time where the model counts down, and with lists of whole packets where it has single bits.
struct Second {
    registers: Registers,
    shorts: u32,
    events: u32,
    time: u64,
    does: Does,
    until: u64,
    megahertz: u32,
    mode: Option<(Way, u64)>,
    dbm: i8,
    /// The packet that goes out, its levels, and when it has begun.
    packet: Bits,
    levels: Vec<bool>,
    since: u64,
    /// A receiver's registers at the start, the bits that have come before an address, and those behind it.
    fixed: Registers,
    listens: Vec<(u32, Vec<bool>)>,
    heard: Vec<bool>,
    found: Option<Vec<bool>>,
    body: Vec<bool>,
    mask: Vec<bool>,
    /// The bit that is on its way, and when it is over.
    bit: Option<(bool, u64)>,
    counted: Option<u32>,
    pause: u64,
    sample: Option<u64>,
    missed: u64,
}

impl Second {
    fn new() -> Self {
        let mut registers: Registers = KEPT.iter().map(|(at, _, value)| (*at, *value)).collect();
        for at in [CRCSTATUS, RXMATCH, RXCRC, DAI, PDUSTAT, RSSISAMPLE] {
            registers.insert(at, 0);
        }
        Self {
            registers,
            shorts: 0,
            events: 0,
            time: 0,
            does: Does::Nothing,
            until: 0,
            megahertz: 0,
            mode: None,
            dbm: 0,
            packet: Bits::default(),
            levels: Vec::new(),
            since: 0,
            fixed: Registers::new(),
            listens: Vec::new(),
            heard: Vec::new(),
            found: None,
            body: Vec::new(),
            mask: Vec::new(),
            bit: None,
            counted: None,
            pause: 0,
            sample: None,
            missed: 0,
        }
    }

    fn state(&self) -> u32 {
        match self.does {
            Does::Nothing => 0,
            Does::RampsUp(Receiver) => 1,
            Does::Waits(Receiver) => 2,
            Does::Listens => 3,
            Does::RampsUp(Transmitter) => 9,
            Does::Waits(Transmitter) => 10,
            Does::Sends => 11,
            Does::TurnsOff => 12,
        }
    }

    fn happens(&mut self, event: u32, memory: &Small) {
        self.events |= 1 << event;
        for shortcut in KIND.shortcuts {
            if shortcut.event == event && self.shorts >> shortcut.bit & 1 == 1 {
                self.task(shortcut.task, memory);
            }
        }
    }

    fn task(&mut self, task: u32, memory: &Small) {
        if self.registers[&POWER] == 0 {
            return;
        }
        match (task, self.does) {
            (TXEN, Does::Nothing | Does::Waits(Receiver)) => self.turns_on(Transmitter),
            (RXEN, Does::Nothing) => self.turns_on(Receiver),
            (START, Does::Waits(_)) if self.mode.is_none() => self.missed += 1,
            (START, Does::Waits(Transmitter)) => {
                let place = (self.registers[&PACKETPTR] - BASE) as usize;
                self.packet = Bits::new(&self.registers, &memory.0[place..]);
                self.levels = self.packet.levels(&self.registers);
                (self.does, self.since) = (Does::Sends, self.time);
            }
            (START, Does::Waits(Receiver)) => {
                let wanted = self.registers[&RXADDRESSES];
                self.listens = (0..8)
                    .filter(|n| wanted >> n & 1 == 1)
                    .map(|n| (n, address(&self.registers, n)))
                    .collect();
                self.fixed = self.registers.clone();
                self.mask = whitening(self.registers[&DATAWHITEIV])
                    .take(2_200)
                    .collect();
                (self.heard, self.found, self.bit) = (Vec::new(), None, None);
                self.does = Does::Listens;
            }
            (STOP, Does::Sends) => (self.does, self.counted) = (Does::Waits(Transmitter), None),
            (STOP, Does::Listens) => (self.does, self.counted) = (Does::Waits(Receiver), None),
            (DISABLE, Does::TurnsOff) => {}
            (DISABLE, Does::RampsUp(Transmitter) | Does::Waits(Transmitter) | Does::Sends) => {
                let is_fast = matches!(self.mode, Some((_, 8)));
                self.until = self.time + if is_fast { 64 } else { 96 };
                (self.does, self.counted) = (Does::TurnsOff, None);
            }
            (DISABLE, _) => {
                (self.does, self.counted) = (Does::Nothing, None);
                self.happens(DISABLED, memory);
            }
            (RSSISTART, _) => self.sample = Some(self.time + 4),
            (RSSISTOP, _) => self.sample = None,
            (BCSTART, Does::Sends | Does::Listens) => self.counted = Some(0),
            (BCSTOP, _) => self.counted = None,
            (9..=12, _) => self.missed += 1,
            _ => {}
        }
    }

    fn turns_on(&mut self, role: Role) {
        let frequency = self.registers[&FREQUENCY];
        self.megahertz = frequency % 128 + [2400, 2360][(frequency / 256) as usize];
        self.mode = [
            Some((Way::Nordic, 16)),
            Some((Way::Nordic, 8)),
            None,
            Some((Way::Bluetooth, 16)),
            Some((Way::Bluetooth, 8)),
        ]
        .get(self.registers[&MODE] as usize)
        .copied()
        .flatten();
        self.dbm = self.registers[&TXPOWER].to_le_bytes()[0] as i8;
        let ramp = [2240, 640][(self.registers[&MODECNF0] % 2) as usize];
        (self.does, self.until) = (Does::RampsUp(role), self.pause.max(self.time + ramp));
    }

    fn sends(&self) -> Option<Signal> {
        let (way, bit) = self.mode?;
        let between =
            [Some(true), Some(false), None, None][(self.registers[&MODECNF0] / 256) as usize];
        let past = self.time - self.since.min(self.time);
        let (level, begins) = match self.does {
            Does::Sends => (
                Some(self.levels[(past / bit) as usize]),
                past.is_multiple_of(bit),
            ),
            Does::Waits(Transmitter) | Does::TurnsOff => (between, false),
            _ => return None,
        };
        Some(Signal {
            megahertz: self.megahertz,
            way,
            bit: bit as u32,
            dbm: self.dbm,
            level,
            begins,
        })
    }

    /// A cycle, in which this is in the air.
    fn passes(&mut self, signal: Option<Signal>, memory: &mut Small) {
        let signal = signal.filter(|signal| signal.megahertz == self.megahertz);
        let is_listening = self.does == Does::Listens;
        self.time += 1;
        if self.sample == Some(self.time) {
            self.sample = None;
            let level = signal
                .filter(|_| is_listening)
                .map_or(127, |signal| -i32::from(signal.dbm));
            self.registers
                .insert(RSSISAMPLE, level.clamp(0, 127) as u32);
            self.happens(RSSIEND, memory);
        }
        match self.does {
            Does::RampsUp(role) if self.time == self.until => {
                self.does = Does::Waits(role);
                self.happens(READY, memory);
                self.happens(if role == Receiver { RXREADY } else { TXREADY }, memory);
            }
            Does::TurnsOff if self.time == self.until => {
                self.does = Does::Nothing;
                self.happens(DISABLED, memory);
            }
            Does::Sends => {
                let (_, bit) = self.mode.expect("it sends");
                let past = self.time - self.since;
                if past.is_multiple_of(bit) {
                    let n = (past / bit) as usize;
                    self.counts(memory);
                    let ends = self.packet.ends;
                    if n == ends[1] {
                        self.happens(ADDRESS, memory);
                    }
                    if n == ends[5] {
                        self.happens(PAYLOAD, memory);
                    }
                    if n == ends[6] {
                        self.ends(None, memory);
                    }
                }
            }
            Does::Listens => {
                let (way, bit) = self.mode.expect("it listens");
                let signal = signal.filter(|signal| signal.begins && signal.way == way);
                if let Some(signal) = signal.filter(|signal| u64::from(signal.bit) == bit) {
                    self.bit = Some((signal.level.unwrap(), self.time - 1 + bit));
                }
                if let Some((level, end)) = self.bit {
                    if end == self.time {
                        self.bit = None;
                        self.takes(level, memory);
                        if self.does == Does::Listens && self.found.is_some() {
                            self.bit = Some((false, self.time + bit));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn counts(&mut self, memory: &Small) {
        if let Some(counted) = &mut self.counted {
            *counted += 1;
            if *counted == self.registers[&BCC] {
                self.happens(BCMATCH, memory);
            }
        }
    }

    fn takes(&mut self, level: bool, memory: &mut Small) {
        if self.found.is_some() {
            self.counts(memory);
            let is_white = self.fixed[&PCNF1] >> 25 & 1 == 1;
            self.body
                .push(level != (is_white && self.mask[self.body.len()]));
        } else {
            self.heard.push(level);
            let hit = self
                .listens
                .iter()
                .find(|(_, bits)| self.heard.ends_with(bits));
            let Some((n, bits)) = hit.cloned() else {
                return;
            };
            self.registers.insert(RXMATCH, n);
            (self.found, self.body) = (Some(bits), Vec::new());
            self.happens(ADDRESS, memory);
        }
        self.looks(memory);
    }

    /// So many bits have come behind the address. What is over with the last one?
    fn looks(&mut self, memory: &mut Small) {
        let (sizes, more, check) = (self.fixed[&PCNF0], self.fixed[&PCNF1], self.fixed[&CRCCNF]);
        let body = self.body.clone();
        let is_turned = more >> 24 & 1 == 1;
        let value = |from: usize, to: usize| {
            let mut bits = body[from..to].to_vec();
            if !is_turned {
                bits.reverse();
            }
            number(&bits)
        };
        let n = body.len();
        let s0 = 8 * (sizes as usize >> 8 & 1);
        let length = s0 + (sizes as usize & 0xF);
        let s1 = length + (sizes as usize >> 16 & 0xF);
        let mut place = (self.fixed[&PACKETPTR] - BASE) as usize;
        let mut part = |from: usize, to: usize, memory: &mut Small| {
            let size = (to - from).div_ceil(8);
            if n == to && size > 0 {
                let bytes = value(from, to).to_le_bytes();
                memory.0[place..place + size].copy_from_slice(&bytes[..size]);
            }
            place += size;
        };
        part(0, s0, memory);
        part(s0, length, memory);
        part(length, s1, memory);
        if s1 == length && sizes >> 20 & 1 == 1 {
            place += 1;
        }
        if n < length {
            return;
        }
        let mut size = value(s0, length);
        if sizes >> 26 & 1 == 1 {
            size = size.saturating_sub(check & 3);
        }
        size += more >> 8 & 0xFF;
        let most = more & 0xFF;
        if n == length {
            self.registers.insert(PDUSTAT, u32::from(size > most));
        }
        let payload = s1 + 8 * size.min(most) as usize;
        if n > s1 && n <= payload && (n - s1).is_multiple_of(8) {
            memory.0[place + (n - s1) / 8 - 1] = value(n - 8, n) as u8;
        }
        if n == s1 + 48 && n <= payload && !is_turned {
            self.compares(body[s1..n].to_vec(), s0 > 0 && body[6], memory);
        }
        if n == payload {
            self.happens(PAYLOAD, memory);
        }
        let bits = 8 * (check & 3) as usize;
        if n == payload + bits {
            let from = if check >> 8 == 2 { length } else { 0 };
            let mut message = body[from..payload].to_vec();
            if check >> 8 == 0 {
                message = [self.found.clone().expect("it was found"), message].concat();
            }
            let wanted = divided(&message, self.fixed[&CRCPOLY], self.fixed[&CRCINIT], bits);
            let crc = &body[payload..];
            self.registers.insert(RXCRC, number(crc));
            self.registers.insert(CRCSTATUS, u32::from(crc == wanted));
            self.ends(Some(crc == wanted), memory);
        }
    }

    fn compares(&mut self, device: Vec<bool>, sort: bool, memory: &Small) {
        let list = self.registers[&DACNF];
        if list & 0xFF == 0 {
            return;
        }
        let hit = (0..8).find(|n| {
            let at = u64::from(4 * n);
            let mut bits = low_first(self.registers[&(DAB + at)], 32);
            bits.extend(low_first(self.registers[&(DAP + at)], 16));
            list >> n & 1 == 1 && bits == device && (list >> (n + 8) & 1 == 1) == sort
        });
        if let Some(n) = hit {
            self.registers.insert(DAI, n);
            self.happens(DEVMATCH, memory);
        } else {
            self.happens(DEVMISS, memory);
        }
    }

    fn ends(&mut self, is_right: Option<bool>, memory: &Small) {
        self.does = Does::Waits(if is_right.is_some() {
            Receiver
        } else {
            Transmitter
        });
        self.counted = None;
        if self.shorts & 2 == 2 && self.shorts & 12 != 0 && self.registers[&MODECNF0] & 1 == 0 {
            self.pause = self.time + 16 * u64::from(self.registers[&TIFS]);
        }
        self.happens(PHYEND, memory);
        self.happens(END, memory);
        if let Some(is_right) = is_right {
            self.happens(if is_right { CRCOK } else { CRCERROR }, memory);
        }
    }

    fn sets(&mut self, offset: u64, data: u32) {
        self.registers.insert(offset, data);
        if offset == POWER && data == 0 {
            let missed = self.missed;
            *self = Self {
                missed,
                ..Self::new()
            };
            self.registers.insert(POWER, 0);
        }
    }
}

/// A radio, what the second account says of it, and the memories of both.
struct Pair {
    radio: Radio,
    second: Second,
    memory: Small,
    other: Small,
}

impl Pair {
    fn new() -> Self {
        Self {
            radio: Radio::new(),
            second: Second::new(),
            memory: Small([0; SIZE]),
            other: Small([0; SIZE]),
        }
    }

    fn task(&mut self, task: u32) {
        self.radio.store(4 * u64::from(task), W, 1).unwrap();
        self.second.task(task, &self.other);
    }

    fn sets(&mut self, offset: u64, data: u32) {
        self.radio.store(offset, W, data.into()).unwrap();
        self.second.sets(offset, data);
    }

    fn shorts(&mut self, shorts: u32) {
        self.radio.store(SHORTS, W, shorts.into()).unwrap();
        self.second.shorts = shorts;
    }

    /// Nothing is in the air.
    fn advance(&mut self, cycles: u64) {
        self.radio.hears(None);
        self.radio.advance(cycles, &mut self.memory);
        for _ in 0..cycles {
            self.second.passes(None, &mut self.other);
        }
    }

    fn puts(&mut self, at: usize, byte: u8) {
        (self.memory.0[at], self.other.0[at]) = (byte, byte);
    }

    fn agrees(&mut self, place: &str) {
        for (offset, wanted) in &self.second.registers {
            let wanted = if *offset == DATAWHITEIV {
                wanted | 0x40
            } else {
                *wanted
            };
            assert_eq!(
                self.radio.read(*offset),
                Some(wanted),
                "{place}: {offset:#x}"
            );
        }
        assert_eq!(
            self.radio.read(STATE),
            Some(self.second.state()),
            "{place}: state"
        );
        let kept = self.radio.signals.kept();
        assert_eq!(kept, self.second.events, "{place}: events");
        assert_eq!(self.radio.missed(), self.second.missed, "{place}: missed");
        assert_eq!(self.radio.strays(), 0, "{place}: strays");
        assert_eq!(self.memory, self.other, "{place}: memory");
        // One that does not need the clock does not notice it.
        if !self.radio.is_working() {
            let mut later = self.radio.clone();
            later.advance(1 + u64::from(kept % 7), &mut self.memory);
            assert_eq!(later, self.radio, "{place}: it rests");
        }
    }
}

/// Two radios with random programs. Each hears what the other one sends, and now and then a bit is lost or turned round between them.
#[test]
fn two_radios_beside_a_second_account() {
    let mut dice = Dice(0x5283_3001);
    let mut pairs = [Pair::new(), Pair::new()];
    let mut seen = [0_u32; 32];
    for step in 0..40_000 {
        let act = if step == 0 { 0 } else { dice.next(32) };
        let which = dice.next(2) as usize;
        let place = format!("step {step}, act {act}, radio {which}");
        match act {
            // Both are ready for packets of the same sort.
            0 => {
                let registers = any(&mut dice);
                let heard = dice.next(256);
                // Now and then nobody listens to the address of the sender.
                let ours = u32::from(dice.next(8) > 0) << registers[&TXADDRESS];
                let heard = heard & !(1 << registers[&TXADDRESS]) | ours;
                let device = dice.next(8);
                for pair in &mut pairs {
                    // The second account has read the whole packet at its start.
                    pair.task(STOP);
                    for (offset, data) in &registers {
                        pair.sets(*offset, *data);
                    }
                    pair.sets(RXADDRESSES, heard);
                    pair.sets(PACKETPTR, BASE + dice.next(256));
                    pair.sets(MODECNF0, dice.next(4) << 8 | u32::from(dice.next(3) > 0));
                    let sizes = registers[&PCNF0];
                    let start = (pair.second.registers[&PACKETPTR] - BASE) as usize;
                    for at in start..start + 300 {
                        pair.puts(at, dice.next(256) as u8);
                    }
                    let length = start + (sizes as usize >> 8 & 1);
                    pair.puts(length, dice.next(24) as u8);
                    let s1 = length + (sizes & 0xF).div_ceil(8) as usize;
                    let s1_size = (sizes >> 16 & 0xF).div_ceil(8).max(sizes >> 20 & 1);
                    let payload = s1 + s1_size as usize;
                    let bytes = &pair.memory.0[payload..payload + 6];
                    let low = u32::from_le_bytes(bytes[..4].try_into().unwrap());
                    let high = u16::from_le_bytes(bytes[4..].try_into().unwrap());
                    let list = 1 << device | dice.next(256) << 8;
                    if dice.next(3) > 0 {
                        pair.sets(
                            DAB + 4 * u64::from(device),
                            low ^ u32::from(dice.next(8) == 0),
                        );
                        pair.sets(DAP + 4 * u64::from(device), high.into());
                    }
                    pair.sets(DACNF, if dice.next(4) == 0 { 0 } else { list });
                }
                let [one, two] = &mut pairs;
                for n in 0..8 {
                    for at in [DAB + 4 * n, DAP + 4 * n] {
                        let (mine, yours) = (one.second.registers[&at], two.second.registers[&at]);
                        one.sets(at, yours);
                        two.sets(at, mine);
                    }
                }
                // Mostly one of them sends at once, and the other one listens.
                if dice.next(4) > 0 {
                    for (n, pair) in pairs.iter_mut().enumerate() {
                        for (offset, data) in [(POWER, 1), (FREQUENCY, 2)] {
                            pair.sets(offset, data);
                        }
                        let turns = [6, 10][n ^ which];
                        let shorts = 1 | dice.one_of(&[0, 0, turns, turns, 0x10, 0x20, 0x40]);
                        pair.shorts(0);
                        pair.task(DISABLE);
                        pair.advance(100);
                        pair.shorts(shorts);
                        pair.task([RXEN, TXEN][n ^ which]);
                    }
                }
            }
            1..=8 => {
                let list = [TXEN, TXEN, RXEN, RXEN, START, START, START, STOP, DISABLE];
                pairs[which].task(dice.one_of(&list));
            }
            9 => {
                let list = [
                    RSSISTART, RSSISTART, RSSISTOP, BCSTART, BCSTOP, 9, 10, 11, 12,
                ];
                pairs[which].task(dice.one_of(&list));
            }
            10..=12 => {
                let mut shorts = dice.one_of(&[0, 1, 1, 1, 1, 0x23, 0x4_0000, 0x8_0000, 0x10_0001]);
                shorts |= dice.one_of(&[0, 2, 4, 8, 6, 10, 0x110, 0x40, 0x20]);
                if dice.next(8) == 0 {
                    shorts = dice.word() & KIND.shorts();
                }
                // These two would turn the radio off and on for ever, without a cycle between.
                let turns = shorts & 0xC;
                shorts &= if turns == 0xC { !4 } else { !0 };
                pairs[which].shorts(shorts);
            }
            13..=14 => {
                let (offset, data) = match dice.next(9) {
                    0 => (FREQUENCY, dice.one_of(&[2, 2, 2, 7, 80, 0x102, 0x12A])),
                    1 => (TXPOWER, dice.one_of(&[0, 4, 8, 0xFC, 0xD8, 0x80])),
                    2 => (TIFS, dice.one_of(&[0, 100, 150, 151, 200])),
                    3 => (BCC, dice.next(40)),
                    4 => (MODE, dice.one_of(&[0, 1, 3, 4, 2, 5, 15])),
                    5 if dice.next(20) == 0 => (POWER, 0),
                    _ => (POWER, 1),
                };
                pairs[which].sets(offset, data);
                if (offset, data) == (POWER, 0) {
                    pairs[which].sets(PACKETPTR, BASE);
                }
            }
            15..=16 => {
                let event = dice.next(32);
                if KIND.events >> event & 1 == 1 {
                    let pair = &mut pairs[which];
                    pair.radio
                        .store(0x100 + 4 * u64::from(event), W, 0)
                        .unwrap();
                    pair.second.events &= !(1 << event);
                }
            }
            _ => {
                let cycles = dice.one_of(&[3, 16, 50, 300, 700, 3_000, 6_000]);
                let is_noisy = dice.next(4) == 0;
                for _ in 0..dice.next(cycles) {
                    let mut signals = [None; 2];
                    for (signal, pair) in signals.iter_mut().zip(&pairs) {
                        *signal = pair.radio.sends();
                        assert_eq!(*signal, pair.second.sends(), "{place}: signal");
                    }
                    signals.reverse();
                    for (signal, pair) in signals.iter_mut().zip(&mut pairs) {
                        if let (true, Some(signal)) = (is_noisy, signal.as_mut()) {
                            signal.level =
                                signal.level.map(|level| level != (dice.next(3_000) == 0));
                            signal.begins &= dice.next(3_000) != 0;
                        }
                        let before = std::mem::take(&mut pair.second.events);
                        pair.radio.hears(*signal);
                        pair.radio.advance(1, &mut pair.memory);
                        pair.second.passes(*signal, &mut pair.other);
                        for (event, count) in seen.iter_mut().enumerate() {
                            *count += pair.second.events >> event & 1;
                        }
                        pair.second.events |= before;
                    }
                }
            }
        }
        for pair in &mut pairs {
            pair.agrees(&place);
        }
    }
    for (event, count) in seen.iter().enumerate() {
        let is_missing = matches!(event, 14..=20 | 23 | 26 | 28);
        let wanted = KIND.events >> event & 1 == 1 && !is_missing;
        assert_eq!(
            *count >= 10,
            wanted,
            "event {event} has happened {count} times"
        );
    }
}
