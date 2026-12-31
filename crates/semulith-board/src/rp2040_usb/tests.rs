//! The USB controller against its dossier's expected reads, against its table of registers, and against a second
//! account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::{B, D, H, W};
use std::collections::VecDeque;

const REQUEST: &str =
    include_str!("../../../../profiles/rp2040-usb-lab-v0/expectations/request.expected.sexp");
const TWO_BUFFERS: &str =
    include_str!("../../../../profiles/rp2040-usb-lab-v0/expectations/two-buffers.expected.sexp");
const REFUSAL: &str =
    include_str!("../../../../profiles/rp2040-usb-lab-v0/expectations/refusal.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-usb-lab-v0/registers.sexp");

/// A host that does what a list says, and keeps what it hears.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script {
    pub does: VecDeque<Drive>,
    pub heard: Vec<Option<Packet>>,
    /// What the device did with the wires, each time that it was another thing.
    pub pulls: Vec<Pull>,
    /// It was asked, and the list was empty.
    pub is_idle: bool,
}

impl Host for Script {
    fn next(&mut self, pull: Pull) -> Drive {
        if self.pulls.last() != Some(&pull) {
            self.pulls.push(pull);
        }
        self.is_idle |= self.does.is_empty();
        self.does.pop_front().unwrap_or(Drive::Rest(1))
    }

    fn hears(&mut self, answer: Option<Packet>) {
        self.heard.push(answer);
    }
}

fn load(usb: &mut Usb, offset: u64) -> u32 {
    usb.load(offset, W).unwrap() as u32
}

fn store(usb: &mut Usb, offset: u64, data: u32) {
    usb.store(offset, W, data.into()).unwrap();
}

fn put(usb: &mut Usb, at: usize, word: u32) {
    usb.store_memory(at as u64, W, word.into()).unwrap();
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

/// Let the host do all this, and nothing more. What it hears.
fn does(usb: &mut Usb, host: &mut Script, drives: Vec<Drive>) -> Vec<Option<Packet>> {
    host.does.extend(drives);
    host.is_idle = false;
    while !host.is_idle {
        usb.advance(1, host);
    }
    std::mem::take(&mut host.heard)
}

/// An answer as the expectation files write it.
fn written(answer: &Option<Packet>) -> String {
    match answer {
        None => "none".to_owned(),
        Some(Packet::Ack) => "ack".to_owned(),
        Some(Packet::Nak) => "nak".to_owned(),
        Some(Packet::Stall) => "stall".to_owned(),
        Some(Packet::Data(is_odd, bytes)) => {
            let bytes: Vec<_> = bytes.iter().map(|byte| format!(" {byte:02x}")).collect();
            format!("data{}{}", u8::from(*is_odd), bytes.concat())
        }
        other => panic!("a device does not say {other:?}"),
    }
}

/// What a step does: registers, words of the memory, and the host.
#[derive(Default)]
struct Step<'a> {
    registers: &'a [(u64, u32)],
    memory: &'a [(usize, u32)],
    host: Vec<Drive>,
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: Vec<Step<'_>>) {
    let (mut usb, mut host) = (Usb::default(), Script::default());
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let number = index + 1;
        act.registers
            .iter()
            .for_each(|(at, data)| store(&mut usb, *at, *data));
        act.memory
            .iter()
            .for_each(|(at, word)| put(&mut usb, *at, *word));
        let heard = does(&mut usb, &mut host, act.host);
        assert!(!step.is_empty(), "step {number} pins nothing");
        for (name, value) in step {
            if *name == "answer" {
                assert_eq!(
                    written(heard.last().expect("an answer")),
                    *value,
                    "step {number}"
                );
                continue;
            }
            let found = match name.strip_prefix("memory_") {
                Some(place) => usb.word(usize::from_str_radix(place, 16).unwrap()),
                None if *name == "interrupt" => usb.is_requested().into(),
                None => load(&mut usb, at(name)),
            };
            if *name == "interrupt" {
                assert_eq!(value.parse(), Ok(found), "step {number}: {name}");
                continue;
            }
            let (mask, bits) = pins(value);
            assert_eq!(found & mask, bits, "step {number}: {name} is {found:#x}");
        }
    }
}

const fn to(address: u8, endpoint: u8) -> To {
    To { address, endpoint }
}

const STARTS: [(u64, u32); 5] = [
    (USB_MUXING, 9),
    (USB_PWR, 0xC),
    (MAIN_CTRL, 1),
    (SIE_CTRL, 0x2001_0000),
    (INTE, 0x1_1010),
];

#[test]
fn a_host_asks_what_the_device_is() {
    let asks = || Drive::Send(Packet::In(to(0, 0)));
    hold(
        REQUEST,
        vec![
            Step {
                registers: &STARTS,
                host: vec![Drive::Rest(100)],
                ..Step::default()
            },
            Step {
                host: vec![Drive::Reset(120_000), Drive::Rest(100)],
                ..Step::default()
            },
            Step {
                registers: &[(SIE_STATUS, 0x8_0000)],
                ..Step::default()
            },
            Step {
                host: vec![
                    Drive::Send(Packet::Setup(to(0, 0))),
                    Drive::Send(Packet::Data(false, vec![0x80, 6, 0, 1, 0, 0, 0x40, 0])),
                ],
                ..Step::default()
            },
            Step {
                registers: &[(SIE_STATUS, 0x2_0000)],
                memory: &[(0x80, 0)],
                host: vec![asks()],
            },
            Step {
                memory: &[(0x100, 0x0110_0112), (0x80, 0xE004), (0x80, 0xE404)],
                host: vec![asks()],
                ..Step::default()
            },
            Step {
                host: vec![Drive::Send(Packet::Ack)],
                ..Step::default()
            },
            Step {
                registers: &[(BUFF_STATUS, 1), (SIE_STATUS, 0x4_0000)],
                ..Step::default()
            },
            Step {
                memory: &[(0x84, 0x2040), (0x84, 0x2440)],
                host: vec![
                    Drive::Send(Packet::Out(to(0, 0))),
                    Drive::Send(Packet::Data(true, vec![])),
                ],
                ..Step::default()
            },
        ],
    );
}

fn bring(endpoint: u8, is_odd: bool, bytes: &[u8]) -> Vec<Drive> {
    let data = Packet::Data(is_odd, bytes.to_vec());
    vec![Drive::Send(Packet::Out(to(0, endpoint))), Drive::Send(data)]
}

#[test]
fn an_endpoint_with_two_buffers() {
    hold(
        TWO_BUFFERS,
        vec![
            Step {
                registers: &STARTS,
                memory: &[
                    (0x14, 0xE800_0180),
                    (0x94, 0x2040_1040),
                    (0x94, 0x2440_1440),
                ],
                host: vec![Drive::Reset(120_000), Drive::Rest(100)],
            },
            Step {
                registers: &[(SIE_STATUS, 0x8_0000)],
                host: bring(2, false, &[0x11, 0x22, 0x33, 0x44]),
                ..Step::default()
            },
            Step {
                host: bring(2, true, &[0x55, 0x66]),
                ..Step::default()
            },
            Step {
                host: bring(2, false, &[0x77]),
                ..Step::default()
            },
            Step {
                registers: &[(BUFF_STATUS, 0x20)],
                ..Step::default()
            },
            Step {
                registers: &[(BUFF_STATUS, 0x20)],
                ..Step::default()
            },
        ],
    );
}

#[test]
fn an_endpoint_that_refuses() {
    let asks = || vec![Drive::Send(Packet::In(to(0, 0)))];
    let resets = vec![Drive::Reset(120_000), Drive::Rest(100)];
    hold(
        REFUSAL,
        vec![
            Step {
                registers: &STARTS,
                memory: &[(0x80, 0x800)],
                host: resets,
            },
            Step {
                host: asks(),
                ..Step::default()
            },
            Step {
                registers: &[(EP_STALL_ARM, 1)],
                host: asks(),
                ..Step::default()
            },
            Step {
                registers: &[(SIE_CTRL, 0xA001_0000)],
                host: asks(),
                ..Step::default()
            },
            Step {
                host: vec![
                    Drive::Send(Packet::Setup(to(0, 0))),
                    Drive::Send(Packet::Data(false, vec![0; 8])),
                ],
                ..Step::default()
            },
            Step {
                host: asks(),
                ..Step::default()
            },
            Step {
                registers: &[(EP_ABORT, 1)],
                memory: &[(0x80, 0x8000), (0x80, 0x8400)],
                host: asks(),
            },
            Step {
                registers: &[(EP_ABORT, 0)],
                host: asks(),
                ..Step::default()
            },
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Usb::new);
}

#[test]
fn single_bits() {
    let registers = [
        (ADDR_ENDP, 0x000F_007F),
        (MAIN_CTRL, 0x8000_0003),
        (INT_EP_CTRL, 0xFFFE),
        (EP_ABORT, u32::MAX),
        (EP_STALL_ARM, 3),
        (NAK_POLL, 0x03FF_03FF),
        (USB_MUXING, 0xF),
        (USB_PWR, 0x3F),
        (USBPHY_DIRECT_OVERRIDE, 0x9FFF),
        (USBPHY_TRIM, 0x1F1F),
        (INTE, 0xF_FFFF),
        (INTF, 0xF_FFFF),
    ];
    single_bits_of_each(Usb::new, &registers);
    let polled: Vec<_> = (1..16).map(|n| (4 * n, 0x060F_007F)).collect();
    single_bits_of_each(Usb::new, &polled);
}

/// The memory takes all three widths and no other, and there are no other places that set or clear bits of it.
#[test]
fn accesses_to_the_memory() {
    let mut usb = Usb::new();
    for (at, width, failure) in [
        (1, H, Failure::Misaligned),
        (2, W, Failure::Misaligned),
        (4, D, Failure::Misaligned),
        (8, D, Failure::AccessFault),
    ] {
        assert_eq!(usb.load_memory(at, width), Err(failure));
        assert_eq!(usb.store_memory(at, width, 0), Err(failure));
    }
    assert!(
        usb.memory().iter().all(|byte| *byte == 0xFF),
        "a refused store changes nothing"
    );
    for at in 0..MEMORY as u64 {
        usb.store_memory(at, B, at * 7).unwrap();
    }
    assert_eq!(usb.load_memory(0x102, H), Ok(0x150E));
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

    /// Whether one of `n` times comes up.
    fn is_one_of(&mut self, n: u32) -> bool {
        self.below(n) == 0
    }
}

/// What the word of an endpoint says, or what `SIE_CTRL` says for endpoint 0.
struct Kind {
    works: bool,
    is_double: bool,
    tells_each: bool,
    tells_two: bool,
    is_timely: bool,
    tells_stall: bool,
    tells_nak: bool,
    base: usize,
}

/// A second account of the controller: the steps that the data sheet lists for each packet (§4.1.2.8), one after the other, with a word of
/// 16 bits for each buffer and a queue of those that are done.
struct Told {
    memory: Vec<u8>,
    sie: u32,
    arms: [bool; 2],
    stops: u32,
    second_comes: [bool; 32],
    finished: Vec<VecDeque<bool>>,
    status: u32,
    refused: u32,
}

/// What becomes of the data that a device sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    Arrives,
    IsLost,
}

impl Told {
    fn kind(&self, line: usize) -> Kind {
        let bit = |word: u32, n: u32| word & 1 << n != 0;
        if line < 2 {
            let sie = self.sie;
            return Kind {
                works: true,
                is_double: bit(sie, 30),
                tells_each: bit(sie, 29),
                tells_two: bit(sie, 28),
                is_timely: false,
                tells_stall: bit(sie, 31),
                tells_nak: bit(sie, 27),
                base: 0x100,
            };
        }
        let bytes = [0, 1, 2, 3].map(|n| self.memory[4 * line + n]);
        let word = u32::from_le_bytes(bytes);
        Kind {
            works: bit(word, 31),
            is_double: bit(word, 30),
            tells_each: bit(word, 29),
            tells_two: bit(word, 28),
            is_timely: !bit(word, 27) && bit(word, 26),
            tells_stall: bit(word, 17),
            tells_nak: bit(word, 16),
            base: (word % 0x1_0000 / 64 * 64) as usize,
        }
    }

    fn half(&self, line: usize, is_second: bool) -> u16 {
        let at = 0x80 + 4 * line + 2 * usize::from(is_second);
        u16::from_le_bytes([self.memory[at], self.memory[at + 1]])
    }

    /// The buffer that comes now, and where it is.
    fn comes(&mut self, line: usize, kind: &Kind) -> (bool, usize) {
        if self.half(line, false) & 0x1000 != 0 {
            self.second_comes[line] = false;
        }
        if !(kind.is_double && self.second_comes[line]) {
            return (false, kind.base);
        }
        let steps = self.half(line, true) / 0x800 % 4;
        (
            true,
            kind.base
                + if kind.is_timely {
                    [128, 256, 512, 1024][steps as usize]
                } else {
                    64
                },
        )
    }

    /// The end of each transaction that has worked.
    fn ends(&mut self, line: usize, kind: &Kind, is_second: bool, half: u16) {
        let at = 0x80 + 4 * line + 2 * usize::from(is_second);
        let was_last = self.half(line, is_second) & 0x4000;
        self.memory[at..at + 2].copy_from_slice(&(half | was_last).to_le_bytes());
        if was_last != 0 {
            self.status |= 1 << 18;
        }
        if kind.is_double {
            self.second_comes[line] = !self.second_comes[line];
        }
        let is_told = kind.tells_each || kind.tells_two && kind.is_double && is_second;
        if is_told && !self.finished[line].contains(&is_second) {
            self.finished[line].push_back(is_second);
        }
    }

    fn puts_off(&mut self, line: usize, kind: &Kind) -> Option<Packet> {
        if kind.is_timely {
            return None;
        }
        self.refused |= u32::from(kind.tells_nak) << line;
        Some(Packet::Nak)
    }

    /// Whether the endpoint refuses, with its permission if it is endpoint 0.
    fn refuses(&mut self, line: usize, kind: &Kind) -> bool {
        let is_told = self.half(line, false) & 0x800 != 0 && (line > 1 || self.arms[line]);
        self.refused |= u32::from(is_told && kind.tells_stall) << line;
        is_told
    }

    fn is_asked(&mut self, bytes: &[u8; 8]) -> Option<Packet> {
        self.memory[..8].copy_from_slice(bytes);
        self.arms = [false; 2];
        self.status |= 1 << 17;
        Some(Packet::Ack)
    }

    fn gives(&mut self, endpoint: usize, then: Then) -> Option<Packet> {
        let line = 2 * endpoint;
        let kind = self.kind(line);
        if !kind.works {
            return None;
        }
        let is_stopped = self.stops >> line & 1 != 0;
        if !is_stopped && self.refuses(line, &kind) {
            return Some(Packet::Stall);
        }
        let (is_second, from) = self.comes(line, &kind);
        let half = self.half(line, is_second);
        if is_stopped || half & 0x8400 != 0x8400 {
            return self.puts_off(line, &kind);
        }
        let length = half % 0x400;
        let bytes = (0..usize::from(length))
            .map(|n| self.memory[(from + n) % 4096])
            .collect();
        let is_odd = !kind.is_timely && half & 0x2000 != 0;
        if kind.is_timely || then == Then::Arrives {
            self.status |= u32::from(!kind.is_timely) << 30;
            self.ends(
                line,
                &kind,
                is_second,
                length | if is_odd { 0x2000 } else { 0 },
            );
        } else {
            self.status |= 1 << 27;
        }
        Some(Packet::Data(is_odd, bytes))
    }

    fn takes(&mut self, endpoint: usize, is_odd: bool, bytes: &[u8]) -> Option<Packet> {
        let line = 2 * endpoint + 1;
        let kind = self.kind(line);
        if !kind.works {
            return None;
        }
        let is_stopped = self.stops >> line & 1 != 0;
        if !is_stopped && self.refuses(line, &kind) {
            return Some(Packet::Stall);
        }
        let (is_second, from) = self.comes(line, &kind);
        let half = self.half(line, is_second);
        if is_stopped || half & 0x8400 != 0x400 {
            return self.puts_off(line, &kind);
        }
        if !kind.is_timely && is_odd != (half & 0x2000 != 0) {
            self.status |= 1 << 31;
            return Some(Packet::Ack);
        }
        for (n, byte) in bytes.iter().enumerate() {
            self.memory[(from + n) % 4096] = *byte;
        }
        let kept = 0x8000 | bytes.len() as u16 | if is_odd { 0x2000 } else { 0 };
        self.ends(line, &kind, is_second, kept);
        (!kind.is_timely).then_some(Packet::Ack)
    }
}

/// A word that hands over a buffer or two. Most of them are such that something happens.
fn a_word(dice: &mut Dice, to_host: bool, is_timely: bool) -> u32 {
    let mut half = || {
        let full = if to_host != dice.is_one_of(12) {
            FULL
        } else {
            0
        };
        let there = if dice.is_one_of(5) { 0 } else { AVAILABLE };
        let length = if is_timely && dice.is_one_of(3) {
            dice.below(1024)
        } else {
            dice.below(65)
        };
        let last = if dice.is_one_of(3) { LAST } else { 0 };
        full | there | length | last | if dice.is_one_of(2) { IS_ODD } else { 0 }
    };
    let (first, second) = (half(), half());
    let stall = if dice.is_one_of(15) { STALL } else { 0 };
    let select = if dice.is_one_of(4) { RESET_SELECT } else { 0 };
    first | second << 16 | stall | select | dice.below(4) << OFFSET
}

/// Sixty thousand packets to endpoints of every kind: the answers, the whole memory, and what the registers say.
#[test]
fn random_packets_beside_a_second_account() {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let mut answers = std::collections::BTreeMap::new();
    for round in 0..600 {
        let (mut usb, mut host) = (Usb::new(), Script::default());
        STARTS
            .iter()
            .for_each(|(at, data)| store(&mut usb, *at, *data));
        let sie = 0x1_0000 | dice.below(32) << 27;
        store(&mut usb, SIE_CTRL, sie);
        let address = dice.below(128) as u8;
        store(&mut usb, ADDR_ENDP, address.into());
        for at in 0..MEMORY / 4 {
            put(
                &mut usb,
                4 * at,
                if at < 64 { 0 } else { dice.below(u32::MAX) },
            );
        }
        // Endpoints 0 to 3, each with its own place, or with one that others have as well.
        for line in 2..8 {
            let kind = dice.below(4) << KIND;
            let bits = dice.below(8) << 28 | dice.below(4) << 16;
            let works = if dice.is_one_of(12) { 0 } else { ENABLE };
            let place = if dice.is_one_of(20) {
                0xF80
            } else {
                0x180 + 0x200 * line
            };
            put(
                &mut usb,
                4 * line,
                works | bits | kind | place as u32 | dice.below(64),
            );
        }
        does(&mut usb, &mut host, vec![Drive::Reset(100)]);
        store(&mut usb, SIE_STATUS, u32::MAX);
        let mut told = Told {
            memory: usb.memory().to_vec(),
            sie,
            arms: [false; 2],
            stops: 0,
            second_comes: [false; 32],
            finished: vec![VecDeque::new(); 32],
            status: 0,
            refused: 0,
        };
        for turn in 0..100 {
            let endpoint = dice.below(4) as usize;
            let line = 2 * endpoint + dice.below(2) as usize;
            // The program does something, or not.
            match dice.below(8) {
                0..=3 => {
                    let is_timely = told.kind(line).is_timely;
                    let word = a_word(&mut dice, line.is_multiple_of(2), is_timely);
                    put(&mut usb, BUFFER_CONTROL + 4 * line, word);
                    told.memory[0x80 + 4 * line..][..4].copy_from_slice(&word.to_le_bytes());
                }
                4 => {
                    store(&mut usb, BUFF_STATUS, 1 << line);
                    told.finished[line].pop_front();
                }
                5 => {
                    let arms = dice.below(4);
                    store(&mut usb, EP_STALL_ARM, arms);
                    told.arms = [arms & 1 != 0, arms & 2 != 0];
                }
                6 => {
                    let stops = if dice.is_one_of(3) {
                        1 << dice.below(8)
                    } else {
                        0
                    };
                    store(&mut usb, EP_ABORT, stops);
                    told.stops = stops;
                }
                _ => {
                    let bits = dice.below(u32::MAX);
                    store(&mut usb, SIE_STATUS, bits);
                    store(&mut usb, EP_STATUS_STALL_NAK, bits);
                    told.status &= !bits;
                    told.refused &= !bits;
                }
            }
            // The host does something.
            let to = to(address, endpoint as u8);
            let is_odd = if dice.is_one_of(4) {
                dice.is_one_of(2)
            } else {
                told.half(line, told.second_comes[line]) & 0x2000 != 0
            };
            let length = if told.kind(line).is_timely {
                dice.below(400)
            } else {
                dice.below(65)
            };
            let bytes: Vec<u8> = (0..length).map(|_| dice.below(256) as u8).collect();
            let what = format!("round {round}, packet {turn}: line {line}");
            let (heard, wanted) = if dice.is_one_of(10) {
                let bytes: [u8; 8] = std::array::from_fn(|_| dice.below(256) as u8);
                let packets = [
                    Packet::Setup(super::tests::to(address, 0)),
                    Packet::Data(false, bytes.to_vec()),
                ];
                (
                    does(&mut usb, &mut host, packets.map(Drive::Send).to_vec()),
                    told.is_asked(&bytes),
                )
            } else if line.is_multiple_of(2) {
                let then = if dice.is_one_of(5) {
                    Then::IsLost
                } else {
                    Then::Arrives
                };
                let heard = does(&mut usb, &mut host, vec![Drive::Send(Packet::In(to))]);
                let wanted = told.gives(endpoint, then);
                let is_kept =
                    matches!(heard[0], Some(Packet::Data(..))) && !told.kind(line).is_timely;
                if is_kept {
                    let next = if then == Then::Arrives {
                        Drive::Send(Packet::Ack)
                    } else {
                        Drive::Rest(20)
                    };
                    does(&mut usb, &mut host, vec![next]);
                }
                (heard, wanted)
            } else {
                let packets = [Packet::Out(to), Packet::Data(is_odd, bytes.clone())];
                (
                    does(&mut usb, &mut host, packets.map(Drive::Send).to_vec()),
                    told.takes(endpoint, is_odd, &bytes),
                )
            };
            assert_eq!(heard, [wanted], "{what}");
            let kind = if line < 2 {
                "zero"
            } else if told.kind(line).is_timely {
                "timely"
            } else {
                "bulk"
            };
            let name = written(&heard[0]).split(' ').next().unwrap().to_owned();
            *answers
                .entry(format!("{kind} {} {name}", line % 2))
                .or_insert(0) += 1;
            assert!(usb.memory() == told.memory, "{what}: the memories differ");
            assert_eq!(
                load(&mut usb, SIE_STATUS) & 0xEF0E_0000,
                told.status,
                "{what}"
            );
            assert_eq!(load(&mut usb, EP_STATUS_STALL_NAK), told.refused, "{what}");
            assert_eq!(
                load(&mut usb, EP_STALL_ARM),
                u32::from(told.arms[0]) | u32::from(told.arms[1]) << 1,
                "{what}"
            );
            let bits = |is_there: &dyn Fn(&VecDeque<bool>) -> bool| {
                let lines = told.finished.iter().enumerate();
                lines.fold(0, |all, (line, queue)| {
                    all | u32::from(is_there(queue)) << line
                })
            };
            assert_eq!(
                load(&mut usb, BUFF_STATUS),
                bits(&|queue| !queue.is_empty()),
                "{what}"
            );
            assert_eq!(
                load(&mut usb, BUFF_CPU_SHOULD_HANDLE),
                bits(&|queue| queue.front() == Some(&true)),
                "{what}"
            );
        }
    }
    for name in ["ack", "nak", "stall"] {
        for line in ["zero 1", "bulk 1"] {
            assert!(answers[&format!("{line} {name}")] > 50, "{answers:?}");
        }
    }
    for name in [
        "zero 0 data0",
        "zero 0 data1",
        "bulk 0 data0",
        "bulk 0 data1",
        "timely 0 data0",
        "bulk 0 nak",
        "bulk 0 stall",
        "timely 1 none",
    ] {
        assert!(answers[name] > 100, "{name}: {answers:?}");
    }
}

/// Cycles one at a time and many at once make the same.
#[test]
fn many_cycles_at_once() {
    let mut dice = Dice(0x2545_F491_4F6C_DD1D);
    let mut one = Usb::new();
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut one, *at, *data));
    put(&mut one, 0x8, 0xA800_0180);
    let (mut other, mut host) = (one.clone(), Script::default());
    let mut hosts = host.clone();
    let mut kinds = [0; 9];
    for _ in 0..6_000 {
        let kind = dice.below(9) as usize;
        kinds[kind] += 1;
        let drive = match kind {
            0 => Drive::Rest(1 + dice.below(40_000)),
            1 => Drive::Rest(1 + dice.below(30)),
            2 => Drive::Reset(1 + dice.below(100)),
            3 => Drive::Resume(1 + dice.below(100)),
            4 => Drive::Send(Packet::Frame(dice.below(2048) as u16)),
            5 | 6 => Drive::Send(Packet::In(to(0, 1))),
            7 => Drive::Send(Packet::Setup(to(0, 0))),
            _ => Drive::Send(Packet::Data(false, vec![1; 8])),
        };
        host.does.push_back(drive.clone());
        hosts.does.push_back(drive);
        if kind == 5 {
            host.does.push_back(Drive::Send(Packet::Ack));
            hosts.does.push_back(Drive::Send(Packet::Ack));
        }
        if dice.is_one_of(3) {
            let word = FULL | AVAILABLE | dice.below(65);
            put(&mut one, 0x88, word);
            put(&mut other, 0x88, word);
        }
        if dice.is_one_of(20) {
            let bits = [RESUME, 0, 0][dice.below(3) as usize];
            store(&mut one, SIE_CTRL, 0x2001_0000 | bits);
            store(&mut other, SIE_CTRL, 0x2001_0000 | bits);
        }
        let cycles = [40, 400, 4_000, 60_000][dice.below(4) as usize];
        let cycles = 1 + dice.below(cycles);
        (0..cycles).for_each(|_| one.advance(1, &mut host));
        other.advance(cycles.into(), &mut hosts);
        assert!(
            one == other && host == hosts,
            "after {cycles} cycles of kind {kind}"
        );
    }
    assert!(
        host.heard.len() > 1_000 && host.pulls.contains(&Pull::Wakes),
        "{} answers",
        host.heard.len()
    );
    assert!(kinds.iter().all(|count| *count > 500), "{kinds:?}");
}

/// Without a cable the device goes to sleep if the program only claims that there is one (§4.1.2.8.4 says so), and nothing else happens.
#[test]
fn an_empty_connector() {
    for (power, wanted) in [(0xC, SUSPENDED), (0, 0)] {
        let mut usb = Usb::new();
        STARTS
            .iter()
            .for_each(|(at, data)| store(&mut usb, *at, *data));
        store(&mut usb, USB_PWR, power);
        usb.advance(48_000_000, &mut Unplugged);
        assert_eq!(
            load(&mut usb, SIE_STATUS) & (SUSPENDED | CONNECTED | BUS_RESET),
            wanted
        );
        assert!(!usb.is_requested());
    }
}

/// The cable is pulled out in the middle of a packet, and the program resets the block.
#[test]
fn a_cable_that_is_pulled_out() {
    let (mut usb, mut host) = (Usb::new(), Script::default());
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut usb, *at, *data));
    store(&mut usb, USB_PWR, 0);
    usb.set_supply(true, false);
    does(&mut usb, &mut host, vec![Drive::Reset(100)]);
    assert_eq!(
        load(&mut usb, SIE_STATUS) & (CONNECTED | VBUS_DETECTED),
        CONNECTED | VBUS_DETECTED
    );
    host.does.push_back(Drive::Send(Packet::In(to(0, 0))));
    usb.advance(40, &mut host);
    usb.set_supply(false, false);
    assert_eq!(load(&mut usb, SIE_STATUS) & (CONNECTED | VBUS_DETECTED), 0);
    usb.advance(4_000, &mut host);
    assert_eq!(host.heard, [None]);
    let (memory, notes) = (usb.memory().to_vec(), usb.notes());
    usb.set_supply(true, true);
    usb.reset();
    assert_eq!((usb.memory(), usb.notes()), (&memory[..], notes));
    assert_eq!(load(&mut usb, SIE_STATUS), VBUS_DETECTED | VBUS_OVER_CURR);
}

/// Nobody is there for a while, and then a computer is: it is noticed within a millisecond.
#[test]
fn a_cable_that_comes_later() {
    let (mut usb, mut host) = (Usb::new(), Script::default());
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut usb, *at, *data));
    usb.advance(1_000_000, &mut Unplugged);
    assert_eq!(load(&mut usb, SIE_STATUS) & BUS_RESET, 0);
    host.does.push_back(Drive::Reset(1_000));
    usb.advance(49_000, &mut host);
    assert_eq!(load(&mut usb, SIE_STATUS) & BUS_RESET, BUS_RESET);
}

/// A chip looks at its clocks when the host has something to do with this device, and with no other.
#[test]
fn exchanges_are_counted() {
    let mut usb = Usb::new();
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut usb, *at, *data));
    let mut host = Script::default();
    host.does.push_back(Drive::Reset(12_000));
    let mut says = |packets: &[Packet]| {
        for packet in packets {
            host.does
                .extend([Drive::Rest(100), Drive::Send(packet.clone())]);
        }
        usb.advance(60_000, &mut host);
        usb.notes().exchanges
    };
    assert_eq!(
        says(&[Packet::Frame(1), Packet::In(to(3, 0)), Packet::Ack]),
        0
    );
    let setup = [Packet::Setup(to(0, 0)), Packet::Data(false, vec![0; 8])];
    assert_eq!(says(&setup), 1);
    assert_eq!(
        says(&[Packet::Out(to(0, 1)), Packet::Data(false, vec![1])]),
        2
    );
    assert_eq!(says(&[Packet::In(to(0, 1)), Packet::In(to(0, 0))]), 4);
    assert_eq!(says(&[Packet::Setup(to(9, 0)), Packet::Out(to(9, 0))]), 4);
}

/// Each bit stands where the maker's register file (`RP2040.svd`) has it. The numbers here were taken from that file.
#[test]
fn the_bits_are_those_of_the_register_file() {
    // What stays in SIE_STATUS, and the cause of an interrupt that it is.
    for (bit, cause) in [
        (17, 16),
        (11, 15),
        (19, 12),
        (29, 10),
        (24, 9),
        (25, 8),
        (26, 7),
        (27, 6),
        (31, 5),
        (18, 3),
    ] {
        let mut usb = Usb::new();
        usb.status = 1 << bit;
        assert_eq!(load(&mut usb, INTR), 1 << cause, "bit {bit}");
    }
    let mut usb = Usb::new();
    (usb.refused, usb.aborted, usb.done) = (2, 0, 0);
    assert_eq!(load(&mut usb, INTR), 1 << 19);
    (usb.refused, usb.aborted) = (0, 2);
    assert_eq!(load(&mut usb, INTR), 1 << 18);
    (usb.aborted, usb.done) = (0, 2);
    assert_eq!(load(&mut usb, INTR), 1 << 4);
    // One bit of SIE_CTRL turns the supply on, and one the transceiver off.
    let bits = |is: &dyn Fn(&mut Usb) -> bool| -> Vec<u32> {
        let with = |bit: &u32| {
            let mut usb = Usb::new();
            (usb.main, usb.muxing, usb.has_power, usb.sie) = (1, 1, true, 1 << bit);
            is(&mut usb)
        };
        (0..32).filter(with).collect()
    };
    assert_eq!(bits(&|usb| usb.gives_power()), [11]);
    assert_eq!(bits(&|usb| !usb.is_on()), [18]);
    assert_eq!(bits(&|usb| usb.pull() == Pull::Up), [16]);
    // Two bits of USB_PWR put another signal in the place of the one for too much current.
    for (power, signal, wanted) in [
        (0x30, false, 1 << 10),
        (0x20, true, 0),
        (0x10, true, 1 << 10),
    ] {
        let mut usb = Usb::new();
        usb.set_supply(false, signal);
        store(&mut usb, USB_PWR, power);
        assert_eq!(load(&mut usb, SIE_STATUS), wanted, "{power:#x}");
    }
    store(&mut usb, USBPHY_DIRECT, u32::MAX);
    assert_eq!(load(&mut usb, USBPHY_DIRECT), 0xFF77);
}

#[test]
fn what_happens_on_the_bus_is_told_in_its_bits() {
    let (mut usb, mut host) = (Usb::new(), Script::default());
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut usb, *at, *data));
    does(
        &mut usb,
        &mut host,
        vec![Drive::Reset(1_000), Drive::Rest(100)],
    );
    assert_eq!(load(&mut usb, SIE_STATUS), 1 << 19 | 1 << 16 | 1 << 2 | 1);
    assert_eq!(load(&mut usb, INTR), 1 << 13 | 1 << 12 | 1 << 11);
    assert_eq!(load(&mut usb, USBPHY_DIRECT), 1 << 17 | 1 << 16);
    store(&mut usb, SIE_STATUS, 1 << 19);
    does(&mut usb, &mut host, vec![Drive::Send(Packet::Frame(5))]);
    assert_eq!(load(&mut usb, INTR), 1 << 17 | 1 << 13 | 1 << 11);
    assert_eq!(load(&mut usb, SOF_RD), 5);
    // Three milliseconds of silence.
    does(&mut usb, &mut host, vec![Drive::Rest(36_000)]);
    assert_eq!(load(&mut usb, SIE_STATUS), 1 << 16 | 1 << 4 | 1 << 2 | 1);
    assert_eq!(load(&mut usb, INTR), 1 << 14 | 1 << 13 | 1 << 11);
    host.does.push_back(Drive::Resume(10_000));
    usb.advance(400, &mut host);
    assert_eq!(load(&mut usb, SIE_STATUS), 1 << 16 | 1 << 11 | 2 << 2 | 1);
    assert_eq!(load(&mut usb, USBPHY_DIRECT), 1 << 18);
}

/// 2.5 microseconds of two low wires are a reset, and 17 bits without an acknowledgement a silence.
#[test]
fn times_to_the_cycle() {
    let (mut usb, mut host) = (Usb::new(), Script::default());
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut usb, *at, *data));
    host.does.push_back(Drive::Reset(100));
    usb.advance(119, &mut host);
    assert_eq!(load(&mut usb, SIE_STATUS) >> 19 & 1, 0);
    usb.advance(1, &mut host);
    assert_eq!(load(&mut usb, SIE_STATUS) >> 19 & 1, 1);
    does(&mut usb, &mut host, vec![Drive::Rest(100)]);
    put(&mut usb, 0x80, 0xE004);
    put(&mut usb, 0x80, 0xE404);
    host.does
        .extend([Drive::Send(Packet::In(to(0, 0))), Drive::Rest(1_000)]);
    let mut cycles = 0;
    while host.heard.is_empty() {
        usb.advance(1, &mut host);
        cycles += 1;
        assert!(cycles < 1_000, "there is no answer");
    }
    for after in 0..18 * BIT {
        let is_silence = load(&mut usb, SIE_STATUS) >> 27 & 1 == 1;
        assert_eq!(
            is_silence,
            after >= 17 * 4,
            "{after} cycles after the answer"
        );
        usb.advance(1, &mut host);
    }
}

/// Which words of the memory hand buffers over, and what a reset leaves.
#[test]
fn a_buffer_that_is_handed_over_at_once() {
    let mut usb = Usb::new();
    for (at, wanted) in [(0x7C, 0), (0x80, 1), (0xFC, 2), (0x100, 2)] {
        put(&mut usb, at, 0);
        put(&mut usb, at, 0x0000_0440);
        assert_eq!(usb.notes().at_once, wanted, "{at:#x}");
    }
    assert_eq!((load(&mut usb, 0x88), usb.off_map()), (0, 1));
    usb.reset();
    assert_eq!((usb.notes().at_once, usb.off_map()), (2, 1));
}

/// A device that is switched on, and whose host has done nothing yet.
fn set_up() -> (Usb, Script) {
    let mut usb = Usb::new();
    STARTS
        .iter()
        .for_each(|(at, data)| store(&mut usb, *at, *data));
    (usb, Script::default())
}

/// The same behind its first reset. Endpoint 1 has a buffer of four bytes in each direction, and endpoints 2 and 9 take data as well.
fn connected() -> (Usb, Script) {
    let (mut usb, mut host) = set_up();
    does(&mut usb, &mut host, vec![Drive::Reset(100)]);
    store(&mut usb, SIE_STATUS, u32::MAX);
    for (line, word) in [
        (2, 0xA000_0180),
        (3, 0xA000_01C0),
        (5, 0xA000_0200),
        (19, 0xA000_0240),
    ] {
        put(&mut usb, 4 * line, word);
        let half = if line == 2 { 0x8004 } else { 0x40 };
        put(&mut usb, BUFFER_CONTROL + 4 * line, half);
        put(&mut usb, BUFFER_CONTROL + 4 * line, half | 0x400);
    }
    (usb, host)
}

fn four_bytes() -> Drive {
    Drive::Send(Packet::Data(false, vec![7; 4]))
}

/// A buffer is handed over in two writes: what it is, and then that it is there. A refusal may come with either, and the two halves of a word are
/// two buffers.
#[test]
fn a_buffer_that_is_handed_over_in_two_writes() {
    let mut usb = Usb::new();
    for word in [0, 0x40, 0x440, 0, 0xC00, 0, 0x0040_0400] {
        put(&mut usb, 0x80, word);
        assert_eq!(usb.notes().at_once, 0, "{word:#x}");
    }
}

/// Without wires there is no resistor. When one comes or goes the host sees it at once, but for a packet that is under way.
#[test]
fn a_resistor_that_comes_and_goes() {
    let (mut usb, mut host) = set_up();
    store(&mut usb, USB_MUXING, 8);
    does(&mut usb, &mut host, vec![Drive::Rest(100)]);
    assert_eq!(host.pulls, [Pull::Nothing]);
    assert_eq!(load(&mut usb, SIE_STATUS) >> 2 & 3, 0);
    host.does.push_back(Drive::Rest(10_000));
    usb.advance(10, &mut host);
    store(&mut usb, USB_MUXING, 9);
    usb.advance(1, &mut host);
    assert_eq!(host.pulls, [Pull::Nothing, Pull::Up]);
    host.does.push_back(Drive::Send(Packet::Frame(1)));
    usb.advance(10, &mut host);
    store(&mut usb, SIE_CTRL, 0x2000_0000);
    usb.advance(1, &mut host);
    assert_eq!(host.pulls, [Pull::Nothing, Pull::Up], "during the packet");
    usb.advance(200, &mut host);
    assert_eq!(host.pulls, [Pull::Nothing, Pull::Up, Pull::Nothing]);
}

/// Three milliseconds of rest suspend a device, to the cycle. They begin when its resistor comes, and each change is told once.
#[test]
fn rest_begins_with_the_resistor() {
    let is_suspended = |usb: &mut Usb| load(usb, SIE_STATUS) >> 4 & 1;
    let is_told = |usb: &mut Usb| load(usb, INTR) >> 14 & 1;
    let (mut usb, mut host) = set_up();
    store(&mut usb, SIE_CTRL, 0x2000_0000);
    host.does
        .extend([Drive::Rest(100_000), Drive::Rest(100_000)]);
    usb.advance(200_000, &mut host);
    assert_eq!(is_suspended(&mut usb), 0, "without a resistor");
    store(&mut usb, SIE_CTRL, 0x2001_0000);
    usb.advance(143_999, &mut host);
    assert_eq!((is_suspended(&mut usb), is_told(&mut usb)), (0, 0));
    usb.advance(1, &mut host);
    assert_eq!((is_suspended(&mut usb), is_told(&mut usb)), (1, 1));
    store(&mut usb, SIE_STATUS, 1 << 16);
    assert_eq!(is_told(&mut usb), 1, "another bit was written");
    store(&mut usb, SIE_STATUS, 1 << 4);
    usb.advance(10, &mut host);
    assert_eq!((is_suspended(&mut usb), is_told(&mut usb)), (1, 0));
    let mut off = usb.clone();
    store(&mut off, MAIN_CTRL, 0);
    assert_eq!((is_suspended(&mut off), is_told(&mut off)), (0, 1));
    does(&mut usb, &mut host, vec![Drive::Resume(100)]);
    assert_eq!((is_suspended(&mut usb), is_told(&mut usb)), (0, 1));
}

/// A reset is told once, however long it is, and the device is connected when it is over. It ends a connection and a suspension.
#[test]
fn a_reset_and_what_it_ends() {
    let (mut usb, mut host) = set_up();
    host.does.extend([
        Drive::Reset(100),
        Drive::Reset(100),
        Drive::Rest(40_000),
        Drive::Reset(100),
        Drive::Rest(10),
    ]);
    // The reset, the connection, that it has changed, and the suspension.
    let mut after = |usb: &mut Usb, cycles: u64| {
        usb.advance(cycles, &mut host);
        let (status, causes) = (load(usb, SIE_STATUS), load(usb, INTR));
        [
            status >> 19 & 1,
            status >> 16 & 1,
            causes >> 13 & 1,
            status >> 4 & 1,
        ]
    };
    assert_eq!(after(&mut usb, 120), [1, 0, 0, 0]);
    store(&mut usb, SIE_STATUS, 1 << 19);
    assert_eq!(
        after(&mut usb, 400),
        [0, 0, 0, 0],
        "in the second stretch of it"
    );
    assert_eq!(after(&mut usb, 281), [0, 1, 1, 0], "a cycle behind it");
    store(&mut usb, SIE_STATUS, 1 << 16);
    assert_eq!(after(&mut usb, 159_999), [0, 1, 0, 1]);
    assert_eq!(after(&mut usb, 119), [0, 1, 0, 1]);
    assert_eq!(after(&mut usb, 1), [1, 0, 1, 0]);
    store(&mut usb, SIE_STATUS, 1 << 16);
    assert_eq!(after(&mut usb, 280), [1, 0, 0, 0]);
    assert_eq!(after(&mut usb, 1), [1, 1, 1, 0]);
}

/// Data counts only behind the packet that announces it to this device, and a reset ends the wait for it. A silence is one only where an
/// acknowledgement was to come.
#[test]
fn data_that_nobody_announced() {
    let (mut usb, mut host) = connected();
    let words = [0x8C, 0xCC].map(|at| usb.word(at));
    let out = |address, endpoint| Drive::Send(Packet::Out(to(address, endpoint)));
    let setup = vec![
        Drive::Send(Packet::Setup(to(9, 0))),
        Drive::Send(Packet::Data(false, vec![0; 8])),
    ];
    for drives in [
        vec![four_bytes()],
        vec![out(9, 1), four_bytes()],
        vec![out(0, 1), Drive::Reset(100), four_bytes()],
        setup,
    ] {
        let what = format!("{drives:?}");
        assert_eq!(does(&mut usb, &mut host, drives), [None], "{what}");
    }
    does(&mut usb, &mut host, vec![out(0, 1), Drive::Rest(100)]);
    assert_eq!(load(&mut usb, SIE_STATUS) & (1 << 17 | 1 << 27), 0);
    assert_eq!([0x8C, 0xCC].map(|at| usb.word(at)), words);
    assert_eq!(load(&mut usb, BUFF_STATUS), 0);
    // Endpoint 9 is not endpoint 1.
    let heard = does(&mut usb, &mut host, vec![out(0, 9), four_bytes()]);
    assert_eq!(heard, [Some(Packet::Ack)]);
    assert_eq!(load(&mut usb, BUFF_STATUS), 1 << 19);
    assert_eq!((usb.word(0x8C), usb.word(0xCC)), (words[0], 0x8004));
    assert_eq!(usb.memory()[0x240..0x244], [7; 4]);
}

/// An endpoint that is told to stop does so when its packet is over, and the others at once. Each says it one time.
#[test]
fn endpoints_that_stop() {
    let (mut usb, mut host) = connected();
    let out = Drive::Send(Packet::Out(to(0, 1)));
    let stops = |usb: &mut Usb, lines: u32| {
        store(usb, EP_ABORT, lines);
        load(usb, EP_ABORT_DONE)
    };
    // Between a packet and its data.
    does(&mut usb, &mut host, vec![out.clone()]);
    assert_eq!(stops(&mut usb, 0x29), 0x21);
    assert_eq!(stops(&mut usb, 0xA9), 0xA1);
    let heard = does(&mut usb, &mut host, vec![four_bytes()]);
    assert_eq!(heard, [Some(Packet::Nak)]);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 0xA9);
    store(&mut usb, EP_ABORT_DONE, 0xA9);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 0);
    assert_eq!(
        stops(&mut usb, 0x2A9),
        0x200,
        "the others have stopped before"
    );
    store(&mut usb, EP_ABORT_DONE, u32::MAX);
    // One that is taken back.
    assert_eq!(stops(&mut usb, 0), 0);
    does(&mut usb, &mut host, vec![out.clone()]);
    assert_eq!((stops(&mut usb, 8), stops(&mut usb, 0)), (0, 0));
    let heard = does(&mut usb, &mut host, vec![four_bytes()]);
    assert_eq!(heard, [Some(Packet::Ack)]);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 0);
    // While the answer is on its way. Three cycles are left of the rest, the two packets have 35 and 67 bits, and the answer comes after 4
    // and takes 19.
    put(&mut usb, 0x8C, 0x40);
    put(&mut usb, 0x8C, 0x440);
    host.does.extend([out.clone(), four_bytes()]);
    usb.advance(3 + 4 * (35 + 67) + 1, &mut host);
    assert_eq!(stops(&mut usb, 8), 0);
    usb.advance(4 * (4 + 19) - 2, &mut host);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 0);
    usb.advance(1, &mut host);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 8);
    store(&mut usb, EP_ABORT_DONE, u32::MAX);
    // While an acknowledgement is to come, for 17 bits.
    assert_eq!(stops(&mut usb, 0), 0);
    let asks = Drive::Send(Packet::In(to(0, 1)));
    does(&mut usb, &mut host, vec![asks]);
    assert_eq!(stops(&mut usb, 4), 0);
    usb.advance(66, &mut host);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 0);
    usb.advance(1, &mut host);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 4);
    store(&mut usb, EP_ABORT_DONE, u32::MAX);
    // One whose controller is switched off.
    assert_eq!(stops(&mut usb, 0), 0);
    does(&mut usb, &mut host, vec![out]);
    assert_eq!(stops(&mut usb, 8), 0);
    store(&mut usb, MAIN_CTRL, 0);
    assert_eq!(load(&mut usb, EP_ABORT_DONE), 8);
}

/// A device wakes its host for a millisecond, if it is told to and the bus is asleep. As long as it does, no silence can be heard.
#[test]
fn a_device_that_wakes_its_host() {
    let (mut usb, mut host) = connected();
    does(&mut usb, &mut host, vec![Drive::Rest(40_000)]);
    host.pulls.clear();
    store(&mut usb, SIE_CTRL, 0x2001_0000);
    usb.advance(8, &mut host);
    assert_eq!(host.pulls, [Pull::Up], "nobody has told it to");
    store(&mut usb, SIE_CTRL, 0x2001_1000);
    host.does.push_back(Drive::Rest(100_000));
    usb.advance(1, &mut host);
    assert_eq!(load(&mut usb, SIE_STATUS) >> 2 & 3, 2);
    assert_eq!(load(&mut usb, USBPHY_DIRECT) >> 16, 1 << 2);
    usb.advance(47_999, &mut host);
    assert_eq!(host.pulls, [Pull::Up, Pull::Wakes]);
    assert_eq!(load(&mut usb, SIE_STATUS) >> 2 & 3, 1);
    usb.advance(1, &mut host);
    assert_eq!(host.pulls, [Pull::Up, Pull::Wakes, Pull::Up]);
    // A host that is in a hurry asks for data before the millisecond is over, and does not say that it has come.
    store(&mut usb, SIE_CTRL, 0x2001_1000);
    host.does.extend([
        Drive::Resume(10),
        Drive::Send(Packet::In(to(0, 1))),
        Drive::Rest(50_000),
    ]);
    let is_silence = |usb: &mut Usb| load(usb, SIE_STATUS) >> 27 & 1;
    usb.advance(10_000, &mut host);
    assert_eq!(is_silence(&mut usb), 0, "it still wakes the host");
    usb.advance(38_067, &mut host);
    assert_eq!(host.heard, [Some(Packet::Data(false, vec![0xFF; 4]))]);
    assert_eq!(is_silence(&mut usb), 0);
    usb.advance(1, &mut host);
    assert_eq!(is_silence(&mut usb), 1);
}

/// What the controller cannot do is counted when a program begins to want it.
#[test]
fn a_program_that_wants_a_host() {
    let mut usb = Usb::new();
    let counts = [3, 3, 1, 3].map(|main| {
        store(&mut usb, MAIN_CTRL, main);
        usb.notes().host
    });
    assert_eq!(counts, [1, 1, 1, 2]);
}
