//! The serial port against its dossier's expected reads, against its table of registers, against a far end that
//! knows only the wire, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet and Arm's manual by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use crate::rp2040_bus::PLACE;
use semulith_core::env::AccessWidth::W;

const HELLO: &str =
    include_str!("../../../../profiles/rp2040-uart-lab-v0/expectations/hello.expected.sexp");
const ERRORS: &str =
    include_str!("../../../../profiles/rp2040-uart-lab-v0/expectations/errors.expected.sexp");
const QUEUES: &str =
    include_str!("../../../../profiles/rp2040-uart-lab-v0/expectations/queues.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-uart-lab-v0/registers.sexp");

const SET: u64 = 2 * PLACE;

/// A bit on the wire takes so many cycles in most of these tests: a divisor of 2.
const LONG: u64 = 32;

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

fn load(uart: &mut Uart, offset: u64) -> u32 {
    uart.load(offset, W).unwrap() as u32
}

fn store(uart: &mut Uart, offset: u64, data: u32) {
    uart.store(offset, W, data.into()).unwrap();
}

/// A port with a divisor of 2, that sends and receives characters of the format `line`.
fn started(line: u32) -> Uart {
    let mut uart = Uart::new();
    store(&mut uart, UARTIBRD, 2);
    store(&mut uart, UARTLCR_H, line);
    store(&mut uart, UARTCR, RXE | TXE | UARTEN);
    uart.advance(LONG);
    uart
}

/// The bits of a character as they stand in the definition of the line: the start, the data from the lowest bit,
/// the parity and the stops.
pub fn frame(line: u32, data: u32) -> Vec<bool> {
    let width = [5, 6, 7, 8][(line >> 5 & 3) as usize];
    let mut bits = vec![false];
    bits.extend((0..width).map(|bit| data >> bit & 1 != 0));
    let ones = bits.iter().filter(|bit| **bit).count();
    match (line >> 1 & 1, line >> 2 & 1, line >> 7 & 1) {
        (0, _, _) => {}
        (_, even, 0) => bits.push(ones % 2 == if even == 1 { 1 } else { 0 }),
        (_, even, _) => bits.push(even == 0),
    }
    bits.push(true);
    if line >> 3 & 1 != 0 {
        bits.push(true);
    }
    bits
}

/// Give the port a line that has `bits`, each for `long` cycles.
fn hears(uart: &mut Uart, bits: &[bool], long: u64) {
    for bit in bits {
        uart.set_rx(*bit);
        uart.advance(long);
    }
}

/// Every format that a character can have: `UARTLCR_H` without the queues.
fn every_format() -> impl Iterator<Item = u32> {
    (0..=0xFF).filter(|line| line & (FEN | BRK) == 0)
}

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Uart)]) {
    let mut uart = Uart::default();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut uart);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let pin = match *name {
                "tx" => Some(uart.tx()),
                "rts" => Some(uart.rts()),
                "interrupt" => Some(uart.is_requested()),
                _ => None,
            };
            if let Some(level) = pin {
                assert_eq!(
                    u8::from(level).to_string(),
                    *value,
                    "step {}: {name}",
                    index + 1
                );
                continue;
            }
            let (mask, bits) = pins(value);
            let found = load(&mut uart, at(name));
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

fn stores(list: &'static [(u64, u32)]) -> impl Fn(&mut Uart) {
    move |uart| {
        list.iter()
            .for_each(|(offset, data)| store(uart, *offset, *data))
    }
}

fn cycles(count: u64) -> impl Fn(&mut Uart) {
    move |uart| uart.advance(count)
}

/// The character `data` comes in, 8 bits and one stop bit, at 1,085 cycles for each bit.
fn comes(data: u32) -> impl Fn(&mut Uart) {
    move |uart| hears(uart, &frame(0x60, data), 1_085)
}

#[test]
fn a_letter_at_115200_baud() {
    hold(
        HELLO,
        &[
            &|_| {},
            &stores(&[
                (UARTIBRD, 67),
                (UARTFBRD, 52),
                (UARTLCR_H, 0x70),
                (UARTCR, 0x301),
            ]),
            &stores(&[(UARTDR, 0x55)]),
            &cycles(68),
            &cycles(1_085),
            &cycles(1_085),
            &cycles(7 * 1_085),
            &cycles(1_085),
        ],
    );
}

#[test]
fn characters_with_errors() {
    let start = stores(&[
        (UARTIBRD, 67),
        (UARTFBRD, 52),
        (UARTLCR_H, 0x60),
        (UARTIMSC, 0x780),
        (UARTCR, 0x301),
    ]);
    let (first, second) = (comes(0x41), comes(0x42));
    let low = |uart: &mut Uart| {
        hears(uart, &[false; 12], 1_085);
        hears(uart, &[true; 2], 1_085);
    };
    let clear = stores(&[(UARTRSR, 0)]);
    let all = stores(&[(UARTICR, 0x7FF)]);
    hold(
        ERRORS,
        &[
            &start,
            &first,
            &second,
            &|_| {},
            &clear,
            &all,
            &low,
            &|_| {},
        ],
    );
}

#[test]
fn queues_and_their_levels() {
    let start = stores(&[
        (UARTIBRD, 1),
        (UARTLCR_H, 0x70),
        (UARTIFLS, 0),
        (UARTIMSC, 0x30),
        (UARTCR, 0x381),
    ]);
    let give =
        |count: u32| move |uart: &mut Uart| (0..count).for_each(|data| store(uart, UARTDR, data));
    let take = |uart: &mut Uart| {
        load(uart, UARTDR);
    };
    hold(
        QUEUES,
        &[
            &start,
            &give(5),
            &cycles(1),
            &cycles(4 * 160),
            &take,
            &cycles(2 * 160),
            &|_| {},
            &|_| {},
            &|_| {},
            &stores(&[(UARTICR, 0x20)]),
        ],
    );
}

/// What a far end that knows the format reads from the pin: it looks at the middle of each bit.
fn reads_the_pin(uart: &mut Uart, line: u32, count: usize) -> Vec<Vec<bool>> {
    let mut seen = Vec::new();
    for _ in 0..count {
        let begins = (0..1_000).any(|_| {
            uart.advance(1);
            !uart.tx()
        });
        assert!(begins, "no character begins");
        uart.advance(LONG / 2);
        let bits = frame(line, 0).len();
        let character = (0..bits).map(|_| {
            let bit = uart.tx();
            uart.advance(LONG);
            bit
        });
        seen.push(character.collect());
    }
    seen
}

#[test]
fn a_far_end_reads_every_format() {
    for line in every_format() {
        let mut uart = started(line);
        for data in [0x00, 0xFF, 0xA5, 0x13] {
            store(&mut uart, UARTDR, data);
            let seen = reads_the_pin(&mut uart, line, 1);
            assert_eq!(seen, [frame(line, data)], "format {line:#x}, {data:#x}");
        }
    }
}

#[test]
fn a_character_takes_its_bits_and_no_more() {
    for line in every_format() {
        let mut uart = started(line | FEN);
        for _ in 0..3 {
            store(&mut uart, UARTDR, 0);
        }
        let long = frame(line, 0).len() as u64 * LONG;
        uart.advance(2);
        let mut falls = Vec::new();
        for cycle in 0..3 * long {
            let before = uart.tx();
            assert!(
                load(&mut uart, UARTFR) & BUSY != 0,
                "format {line:#x}, cycle {cycle}"
            );
            uart.advance(1);
            if before && !uart.tx() {
                falls.push(cycle + 1);
            }
        }
        assert!(
            uart.tx() && load(&mut uart, UARTFR) & BUSY == 0,
            "format {line:#x}"
        );
        // an odd or a stuck parity bit makes a fall of its own
        assert!(
            falls.contains(&long) && falls.contains(&(2 * long)),
            "format {line:#x}: {falls:?}"
        );
    }
}

#[test]
fn a_far_end_sends_every_format_a_little_too_fast_or_slow() {
    for line in every_format() {
        for long in [LONG - 1, LONG, LONG + 1] {
            let mut uart = started(line | FEN);
            let mask = (1 << (5 + (line >> WLEN & 3))) - 1;
            for data in [0x00, 0xFF, 0xA5, 0x13, 0xEC] {
                hears(&mut uart, &frame(line, data), long);
            }
            uart.advance(LONG);
            for data in [0x00, 0xFF, 0xA5, 0x13, 0xEC] {
                let found = load(&mut uart, UARTDR);
                assert_eq!(found, data & mask, "format {line:#x}, {long} cycles a bit");
            }
            assert_eq!(load(&mut uart, UARTFR), 0x90, "format {line:#x}");
        }
    }
}

#[test]
fn every_parity_bit_that_is_wrong() {
    for line in every_format().filter(|line| line & PEN != 0) {
        for data in 0..32 {
            let mut uart = started(line);
            let mut bits = frame(line, data);
            let parity = 1 + 5 + (line >> WLEN & 3) as usize;
            bits[parity] ^= true;
            hears(&mut uart, &bits, LONG);
            let found = load(&mut uart, UARTDR);
            // a word whose bits are all 0 with a stop bit of 1 is no break
            assert_eq!(
                found,
                data | PE << ERRORS_IN_DR,
                "format {line:#x}, {data:#x}"
            );
        }
    }
}

/// The number of the cycle with which each change of the transmit pin comes, up to `cycles`.
fn edges(uart: &mut Uart, cycles: u64) -> Vec<u64> {
    let mut found = Vec::new();
    for cycle in 1..=cycles {
        let before = uart.tx();
        uart.advance(1);
        if uart.tx() != before {
            found.push(cycle);
        }
    }
    found
}

/// A character of ones has one change after its start bit, and the start bit has 16 pulses.
#[test]
fn a_new_divisor_begins_with_a_whole_cycle() {
    // from the middle of a pulse of four cycles
    let mut uart = Uart::new();
    store(&mut uart, UARTIBRD, 4);
    store(&mut uart, UARTLCR_H, 0x60);
    store(&mut uart, UARTCR, UARTEN | TXE);
    uart.advance(4 * 7 + 3);
    store(&mut uart, UARTLCR_H, 0x60);
    store(&mut uart, UARTDR, 0xFF);
    assert_eq!(edges(&mut uart, 100), [4, 4 + 64]);
    // not while a character is on its way
    store(&mut uart, UARTLCR_H, 0x60);
    uart.advance(4 * 160);
    store(&mut uart, UARTDR, 0);
    uart.advance(4 * 20 + 1);
    store(&mut uart, UARTLCR_H, 0x60);
    let until = edges(&mut uart, 700);
    let mut other = Uart::new();
    store(&mut other, UARTIBRD, 4);
    store(&mut other, UARTLCR_H, 0x60);
    store(&mut other, UARTCR, UARTEN | TXE);
    store(&mut other, UARTDR, 0);
    let whole = edges(&mut other, 700);
    assert_eq!(
        (until.len(), whole.len()),
        (1, 2),
        "{until:?} and {whole:?}"
    );
    // and what is left of a pulse of 1.5 cycles does not shorten the first one of 97/64
    let mut uart = Uart::new();
    store(&mut uart, UARTIBRD, 1);
    store(&mut uart, UARTFBRD, 32);
    store(&mut uart, UARTLCR_H, 0x70);
    store(&mut uart, UARTCR, UARTEN | TXE);
    store(&mut uart, UARTDR, 0xFF);
    store(&mut uart, UARTDR, 0xFF);
    uart.advance(100);
    store(&mut uart, UARTFBRD, 33);
    store(&mut uart, UARTLCR_H, 0x70);
    // pulse 161 comes with cycle 242, and 16 pulses of the new divisor take 24.25 cycles
    assert_eq!(edges(&mut uart, 200), [142, 142 + 25]);
}

#[test]
fn a_new_divisor_waits_for_a_character_that_comes_in() {
    let mut uart = started(0x70);
    hears(&mut uart, &frame(0x70, 0x5A)[..5], LONG);
    store(&mut uart, UARTIBRD, 3);
    store(&mut uart, UARTLCR_H, 0x70);
    hears(&mut uart, &frame(0x70, 0x5A)[5..], LONG);
    hears(&mut uart, &frame(0x70, 0xC3), 48);
    assert_eq!([0, 1].map(|_| load(&mut uart, UARTDR)), [0x5A, 0xC3]);
    // or for a start that was none
    uart.set_rx(false);
    uart.advance(6);
    uart.set_rx(true);
    store(&mut uart, UARTIBRD, 1);
    store(&mut uart, UARTLCR_H, 0x70);
    assert_eq!(uart.divisor, 3 * ONE);
    uart.advance(48);
    assert_eq!(uart.divisor, ONE);
}

/// The port notices at once that its own nUARTRTS has changed, without a pulse between.
#[test]
fn a_loopback_of_the_flow_control() {
    let mut uart = Uart::new();
    store(&mut uart, UARTCR, LBE | RTS);
    assert_eq!(load(&mut uart, UARTRIS), CTSM);
    store(&mut uart, UARTICR, CTSM);
    store(&mut uart, UARTIFLS, 0);
    store(&mut uart, UARTIBRD, 1);
    store(&mut uart, UARTLCR_H, 0x70);
    store(&mut uart, UARTCR, LBE | RTSEN | UARTEN | TXE | RXE);
    (0..4).for_each(|data| store(&mut uart, UARTDR, data));
    uart.advance(700);
    assert_eq!(
        load(&mut uart, UARTRIS) & CTSM,
        CTSM,
        "the level was reached"
    );
    store(&mut uart, UARTICR, CTSM);
    load(&mut uart, UARTDR);
    assert_eq!(load(&mut uart, UARTRIS) & CTSM, CTSM, "and is no more");
}

/// Of the three samples in the middle of a bit any one may be wrong, and nothing else of the bit counts.
#[test]
fn one_wrong_sample_in_a_bit() {
    for wrong in 0..16 {
        for other in 0..16 {
            let mut uart = started(0x60);
            for bit in frame(0x60, 0x5A) {
                for pulse in 0..16 {
                    let is_wrong = [wrong, other].contains(&pulse);
                    // the first pulse of the start bit has to be seen
                    uart.set_rx(if is_wrong && (bit || pulse > 0) {
                        !bit
                    } else {
                        bit
                    });
                    uart.advance(2);
                }
            }
            uart.set_rx(true);
            uart.advance(20 * LONG);
            let found = load(&mut uart, UARTDR);
            let samples = [7, 8, 9]
                .iter()
                .filter(|at| [wrong, other].contains(at))
                .count();
            assert_eq!(
                found == 0x5A,
                samples < 2,
                "{wrong} and {other} are wrong: {found:#x}"
            );
        }
    }
}

/// Cycles may pass one by one or together.
#[test]
fn many_cycles_at_once() {
    let (mut whole, mut single, mut seed) = (Uart::new(), Uart::new(), 0x0115_2000_u64);
    let mut heard = 0;
    for step in 0..30_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (what, data, count) = (seed >> 58, (seed >> 40) as u32 & 0xFFFF, seed >> 52 & 63);
        let act = |uart: &mut Uart| match what {
            0 => store(uart, UARTIBRD, data & 3),
            1 => store(uart, UARTFBRD, data),
            2 => store(uart, UARTLCR_H, data & 0xFE | u32::from(data >> 12 == 0)),
            3 => store(uart, UARTCR, 0x381 & !(data & data >> 8) | data & 0xC000),
            4 => uart.set_cts(data & 1 != 0),
            5..=12 => uart.set_rx(data & 1 != 0),
            13..=20 => store(uart, UARTDR, data),
            21..=24 => {
                load(uart, UARTDR);
            }
            _ => {}
        };
        act(&mut whole);
        act(&mut single);
        whole.advance(count);
        (0..count).for_each(|_| single.advance(1));
        assert_eq!(whole, single, "step {step}");
        heard += u32::from(!whole.taken.is_empty());
    }
    assert!(heard > 1_000, "only {heard} steps had a character");
}

/// The rules once more in another way: the levels of a whole character stand in a list from which each pulse takes
/// one, what comes in is kept as it was heard and is read at the end, and the interrupts follow from how many
/// characters there were before and after. A pulse comes with each cycle.
struct Second {
    line: u32,
    control: u32,
    levels: usize,
    enabled: u32,
    raised: u32,
    dma: u32,
    status: u32,
    /// The levels of the character on the wire, and those of one that waits in the shift register.
    wire: Vec<bool>,
    waits: Vec<bool>,
    given: Vec<u32>,
    /// All that was heard since the line fell, and in which format.
    heard: Vec<bool>,
    format: u32,
    is_deaf: bool,
    taken: Vec<u32>,
    is_lost: bool,
    silence: u32,
    rx: bool,
    cts: bool,
    last_cts: bool,
}

const FILL: [usize; 8] = [4, 8, 16, 24, 28, 28, 28, 28];

impl Second {
    fn new() -> Self {
        Self {
            line: 0,
            control: 0x300,
            levels: 0x12,
            enabled: 0,
            raised: 0,
            dma: 0,
            status: 0,
            wire: Vec::new(),
            waits: Vec::new(),
            given: Vec::new(),
            heard: Vec::new(),
            format: 0,
            is_deaf: false,
            taken: Vec::new(),
            is_lost: false,
            silence: 0,
            rx: true,
            cts: true,
            last_cts: true,
        }
    }

    fn has_queues(&self) -> bool {
        self.line & 0x10 != 0
    }

    fn room(&self) -> usize {
        if self.has_queues() {
            32
        } else {
            1
        }
    }

    /// The numbers of characters at which the two queues interrupt.
    fn marks(&self) -> (usize, usize) {
        if self.has_queues() {
            (FILL[self.levels >> 3], FILL[self.levels & 7])
        } else {
            (1, 0)
        }
    }

    fn is(&self, bits: u32) -> bool {
        self.control & bits == bits
    }

    fn tx(&self) -> bool {
        self.wire.last().copied().unwrap_or(self.line & 1 == 0)
    }

    fn rts(&self) -> bool {
        if self.is(0x4000) {
            self.taken.len() >= self.marks().0
        } else {
            !self.is(0x800)
        }
    }

    fn sees_cts(&self) -> bool {
        if self.is(0x80) {
            self.rts()
        } else {
            self.cts
        }
    }

    fn sends(&self) -> bool {
        self.is(0x101) && self.line & 1 == 0 && !(self.is(0x8000) && self.sees_cts())
    }

    /// Sixteen levels for each bit of a character, the last one first.
    fn levels_of(&self, data: u32) -> Vec<bool> {
        let bits = frame(self.line, data);
        bits.iter().rev().flat_map(|bit| [*bit; 16]).collect()
    }

    fn pulse(&mut self) {
        self.wire.pop();
        if self.wire.is_empty() && self.sends() {
            if !self.waits.is_empty() {
                self.wire = std::mem::take(&mut self.waits);
            } else if !self.given.is_empty() {
                let data = self.given.remove(0);
                self.wire = self.levels_of(data);
                self.raised |= u32::from(self.given.len() == self.marks().1) << 5;
            }
        }
        self.silence += 1;
        self.raised |= u32::from(self.silence == 512 && !self.taken.is_empty()) << 6;
        let level = if self.is(0x80) { self.tx() } else { self.rx };
        if self.heard.is_empty() {
            if level {
                self.is_deaf = false;
            } else if !self.is_deaf && self.is(0x201) {
                self.heard.push(false);
                self.format = self.line & !8;
            }
        } else {
            self.heard.push(level);
            self.understands();
        }
    }

    /// Whether what was heard is a character, or none at all.
    fn understands(&mut self) {
        let bits: Vec<bool> = self
            .heard
            .chunks(16)
            .filter(|bit| bit.len() >= 10)
            .map(|bit| {
                [bit[7], bit[8], bit[9]]
                    .iter()
                    .filter(|high| **high)
                    .count()
                    > 1
            })
            .collect();
        let whole = frame(self.format, 0).len();
        if bits.first() == Some(&true) {
            self.heard.clear();
        } else if bits.len() == whole {
            self.heard.clear();
            let width = 5 + (self.format >> 5 & 3);
            let data = (0..width)
                .map(|bit| u32::from(bits[bit as usize + 1]) << bit)
                .sum();
            let right = frame(self.format, data);
            let has_stop = bits[whole - 1];
            let mut errors = u32::from(!has_stop);
            errors |= u32::from(bits[..whole - 1] != right[..whole - 1]) << 1;
            errors |= u32::from(!bits.contains(&true)) << 2;
            self.is_deaf = !has_stop;
            self.comes(data, errors);
        }
    }

    fn comes(&mut self, data: u32, errors: u32) {
        self.silence = 0;
        if self.taken.len() == self.room() {
            self.is_lost = true;
            self.status |= 8;
            self.raised |= 0x400;
        } else {
            let lost = u32::from(std::mem::take(&mut self.is_lost));
            self.taken.push(data | errors << 8 | lost << 11);
            self.raised |= errors << 7 | u32::from(self.taken.len() == self.marks().0) << 4;
        }
    }

    fn takes(&mut self) -> u32 {
        if self.taken.is_empty() {
            return 0;
        }
        let word = self.taken.remove(0);
        self.status = self.status & 8 | word >> 8 & 7;
        if self.taken.len() < self.marks().0 {
            self.raised &= !0x10;
        }
        if self.taken.is_empty() {
            self.raised &= !0x40;
        }
        word
    }

    fn gives(&mut self, data: u32) {
        let is_free = self.wire.is_empty() && self.waits.is_empty();
        if !self.has_queues() && is_free {
            self.waits = self.levels_of(data);
            self.raised |= 0x20;
        } else if self.given.len() < self.room() {
            self.given.push(data);
            if self.given.len() > self.marks().1 {
                self.raised &= !0x20;
            }
        }
    }

    fn sets_line(&mut self, line: u32) {
        if self.has_queues() && line & 0x10 == 0 {
            self.given.clear();
            self.taken.clear();
        }
        self.line = line;
    }

    fn sets_control(&mut self, control: u32) {
        let heard = self.is(0x201);
        self.control = control;
        if !heard && self.is(0x201) {
            self.is_deaf = !(if self.is(0x80) { self.tx() } else { self.rx });
        }
    }

    fn looks_at_cts(&mut self) {
        let now = self.sees_cts();
        self.raised |= u32::from(now != self.last_cts) << 1;
        self.last_cts = now;
    }

    /// What a program and the two other wires see.
    fn seen(&self) -> [u32; 7] {
        let is_sending = !(self.wire.is_empty() && self.waits.is_empty() && self.given.is_empty());
        let flags = [
            !self.sees_cts(),
            false,
            false,
            is_sending,
            self.taken.is_empty(),
            self.given.len() == self.room(),
            self.taken.len() == self.room(),
            self.given.is_empty(),
        ];
        let flags = flags
            .iter()
            .rev()
            .fold(0, |word, flag| word << 1 | u32::from(*flag));
        let raw = if self.enabled & 0x40 != 0 {
            self.raised
        } else {
            self.raised & !0x40
        };
        let is_held = self.dma & 4 != 0 && raw & self.enabled & 0x780 != 0;
        let (high, low) = self.marks();
        let receive = self.is(1) && self.dma & 1 != 0 && !is_held;
        let transmit = self.is(1) && self.dma & 2 != 0;
        let requests = [
            receive && !self.taken.is_empty(),
            receive && self.has_queues() && self.taken.len() >= high,
            transmit && self.given.len() < self.room(),
            transmit && self.has_queues() && self.given.len() <= low,
        ];
        let requests = requests
            .iter()
            .fold(0, |word, is| word << 1 | u32::from(*is));
        let pins = u32::from(self.tx()) << 1 | u32::from(self.rts());
        let (masked, status) = (raw & self.enabled, self.status);
        [
            flags,
            raw,
            masked,
            status,
            pins,
            requests,
            u32::from(masked != 0),
        ]
    }
}

fn seen(uart: &mut Uart) -> [u32; 7] {
    let Requests {
        receive,
        receive_burst,
        transmit,
        transmit_burst,
    } = uart.requests();
    let requests = [receive, receive_burst, transmit, transmit_burst];
    let requests = requests
        .iter()
        .fold(0, |word, is| word << 1 | u32::from(*is));
    let pins = u32::from(uart.tx()) << 1 | u32::from(uart.rts());
    let is_requested = uart.is_requested().into();
    let [flags, raw, masked, status] = [UARTFR, UARTRIS, UARTMIS, UARTRSR].map(|at| load(uart, at));
    [flags, raw, masked, status, pins, requests, is_requested]
}

#[test]
fn half_a_million_pulses_beside_a_second_account() {
    let (mut uart, mut second) = (Uart::new(), Second::new());
    store(&mut uart, UARTIBRD, 1);
    store(&mut uart, UARTLCR_H, 0);
    let (mut seed, mut line, mut counts) = (0x9600_u64, Vec::new(), [0_u32; 12]);
    let mut next = || {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 32) as u32
    };
    for step in 0..500_000 {
        let (what, data) = (next() % 1_200, next() >> 8);
        match what {
            0..=11 => {
                store(&mut uart, UARTDR, data & 0xFF);
                second.gives(data & 0xFF);
            }
            // a pulse in a hundred reads at first, and later one in eight hundred
            12..=23 if what < 14 || step % 100_000 < 50_000 => {
                assert_eq!(load(&mut uart, UARTDR), second.takes(), "step {step}");
            }
            24 => {
                let new = data & 0xEF | u32::from(data >> 8 & 7 != 0) << 4;
                let new = if data >> 11 & 7 == 0 { new } else { new & !BRK };
                store(&mut uart, UARTLCR_H, new);
                second.sets_line(new);
            }
            25 => {
                let mostly = [0x301, 0x301, 0x301, 0x4301, 0x8301, 0xC301, 0xCB81, 0x301];
                let new = mostly[data as usize & 7] ^ (1 << (data >> 3 & 31) & 0xCB81);
                store(&mut uart, UARTCR, new);
                second.sets_control(new);
            }
            26 => {
                store(&mut uart, UARTIFLS, data & 0x3F);
                second.levels = data as usize & 0x3F;
            }
            27 | 28 => {
                store(&mut uart, UARTIMSC, data & 0x7FF);
                second.enabled = data & 0x7FF;
            }
            29 | 30 => {
                store(&mut uart, UARTICR, data & 0x7FF);
                second.raised &= !(data & 0x7FF);
            }
            31 => {
                store(&mut uart, UARTDMACR, data & 7);
                second.dma = data & 7;
            }
            32 => {
                store(&mut uart, UARTRSR, data);
                second.status = 0;
            }
            33 | 34 => {
                uart.set_cts(data & 1 != 0);
                second.cts = data & 1 != 0;
            }
            _ => {}
        }
        second.looks_at_cts();
        if line.is_empty() {
            // a pause, or a character that is mostly right, or a break
            line = match data & 15 {
                0 => vec![false; 400],
                1..=5 => vec![true; (data >> 4 & 0x3FF) as usize],
                6 => vec![false; (data >> 4 & 15) as usize],
                _ => second.levels_of(data >> 12),
            };
            line.insert(0, true);
            if data & 15 == 7 {
                let place = (data >> 4) as usize % line.len();
                line[place] ^= true;
            }
        }
        let level = line.pop().unwrap();
        uart.set_rx(level);
        second.rx = level;
        uart.advance(1);
        second.pulse();
        second.looks_at_cts();
        let (found, wanted) = (seen(&mut uart), second.seen());
        assert_eq!(found, wanted, "step {step}: {found:x?}, not {wanted:x?}");
        for (bit, count) in counts.iter_mut().enumerate() {
            *count += second.raised >> bit & 1;
        }
    }
    // no signal of a modem has a pin
    for cause in [1, 4, 5, 6, 7, 8, 9, 10] {
        assert!(
            counts[cause] > 100,
            "cause {cause} was there in {} steps",
            counts[cause]
        );
    }
}

#[test]
fn a_reset_leaves_the_pins() {
    let mut uart = started(0x70);
    uart.set_cts(false);
    uart.set_rx(false);
    store(&mut uart, 0x100, 1);
    for data in 0..40 {
        store(&mut uart, UARTDR, data);
    }
    uart.advance(40 * LONG);
    assert_eq!((uart.lost(), uart.off_map()), (8, 1));
    uart.reset();
    let mut new = Uart::new();
    (new.rx, new.cts, new.saw_cts, new.lost, new.off_map) = (false, false, false, 8, 1);
    assert_eq!(uart, new);
    assert_eq!(load(&mut uart, UARTFR), 0x91);
    assert_eq!(load(&mut uart, UARTRIS), 0);
}

#[test]
fn single_bits_of_every_register() {
    let registers = [
        (UARTILPR, 0xFF),
        (UARTIBRD, 0xFFFF),
        (UARTFBRD, 0x3F),
        (UARTLCR_H, 0xFF),
        (UARTCR, 0xFF87),
        (UARTIFLS, 0x3F),
        (UARTIMSC, 0x7FF),
        (UARTDMACR, 7),
    ];
    single_bits_of_each(Uart::new, &registers);
}

#[test]
fn a_cause_is_cleared_alone() {
    for bit in 0..11 {
        let mut uart = Uart::new();
        uart.enabled = 0x7FF;
        uart.raised = 0x7FF;
        store(
            &mut uart,
            UARTICR + if bit % 2 == 0 { 0 } else { SET },
            1 << bit,
        );
        assert_eq!(load(&mut uart, UARTRIS), 0x7FF & !(1 << bit), "cause {bit}");
    }
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Uart::new);
}
