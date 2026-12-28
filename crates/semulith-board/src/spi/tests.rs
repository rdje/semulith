//! The serial interface against its dossier's expected reads, then against an account that keeps a calendar.
//!
//! The values come from the expectation files, which were derived from the manual by hand.
//! Only the stimulus, prose there, is written here.
use super::checks::{FLASH, PLAIN};
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use AccessWidth::{B, H, W};

const ONE_FRAME: &str =
    include_str!("../../../../profiles/sifive-spi-lab-v0/expectations/one-frame.expected.sexp");
const HELD_PIN: &str =
    include_str!("../../../../profiles/sifive-spi-lab-v0/expectations/held-pin.expected.sexp");
const FLASH_FILE: &str =
    include_str!("../../../../profiles/sifive-spi-lab-v0/expectations/flash.expected.sexp");
const FOUR_LINES: &str =
    include_str!("../../../../profiles/sifive-spi-lab-v0/expectations/four-lines.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/sifive-spi-lab-v0/registers.sexp");

/// What is on the lines in the expectation files.
#[derive(Default)]
struct Device {
    levels: u32,
    sent: Option<u8>,
    /// The answer to a frame. `None`: the device is a flash memory.
    answers: Option<fn(u8) -> u8>,
    /// The bytes since the pin was asserted, without those that the flash has sent.
    heard: Vec<u8>,
    address: u32,
    commands: u32,
    periods: u32,
}

impl Wires for Device {
    fn select(&mut self, levels: u32) {
        self.levels = levels;
        self.heard.clear();
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        self.periods += frame.bits.div_ceil(frame.lanes);
        self.sent = frame.sent;
        if let Some(answers) = self.answers {
            return answers(frame.sent.unwrap());
        }
        // 0x03 sends data after three bytes of address, and 0xEB after three more that say nothing.
        let before_data = match self.heard.first() {
            Some(0x03) => 4,
            Some(0xEB) => 7,
            None => {
                self.commands += 1;
                1
            }
            Some(other) => panic!("no such command: {other:#x}"),
        };
        if self.heard.len() < before_data {
            self.heard.push(frame.sent.unwrap_or(0));
            if self.heard.len() == 4 {
                self.address = self.heard[1..]
                    .iter()
                    .fold(0, |all, byte| all << 8 | u32::from(*byte));
            }
            return 0;
        }
        self.address += 1;
        (self.address - 1) as u8
    }
}

/// What a step does before its reads.
enum Act {
    Store(u64, u32),
    Cycles(u64),
    Read(u64, AccessWidth),
}
use Act::{Cycles, Read, Store};

fn hold(file: &str, shape: Shape, answers: Option<fn(u8) -> u8>, stimulus: &[&[Act]]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut spi = Spi::new(shape);
    let levels = spi.levels;
    let mut device = Device {
        levels,
        answers,
        ..Device::default()
    };
    let mut value = 0;
    for (index, acts) in stimulus.iter().enumerate() {
        for act in *acts {
            match *act {
                Store(offset, data) => spi.store(offset, W, data.into()).unwrap(),
                Cycles(count) => spi.advance(count, &mut device),
                Read(offset, width) => value = spi.read(offset, width, &mut device).unwrap(),
            }
        }
        observe(&mut spi, &device, value, index + 1, &steps[index]);
    }
}

/// Hold everything a step names to its value: a register of the dossier's table by a load.
fn observe(spi: &mut Spi, device: &Device, value: u64, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, wanted) in pinned {
        let wanted = match wanted.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => wanted.parse().unwrap(),
        };
        let found = match *name {
            "levels" => device.levels.into(),
            "sent" => device.sent.unwrap().into(),
            "commands" => device.commands.into(),
            "periods" => device.periods.into(),
            "value" => value,
            register => {
                let table = of_part(REGISTERS);
                let register = table.iter().find(|row| row.name == register).unwrap();
                spi.load(register.at, W).unwrap()
            }
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

#[test]
fn a_frame_from_edge_to_edge() {
    hold(
        ONE_FRAME,
        PLAIN,
        Some(|byte| !byte),
        &[
            &[],
            &[Store(TXDATA, 0x35), Cycles(1)],
            &[Cycles(70)],
            &[Cycles(1)],
            &[Cycles(7)],
            &[Cycles(1)],
            &[Store(TXDATA, 0x01), Cycles(7)],
            &[Cycles(1)],
        ],
    );
}

#[test]
fn two_frames_while_the_pin_is_held() {
    let settings = [
        Store(SCKDIV, 0),
        Store(CSID, 2),
        Store(CSMODE, HOLD),
        Store(FMT, 0x0008_0004),
        Store(TXDATA, 0x01),
        Store(TXDATA, 0x80),
        Cycles(18),
    ];
    let steps: [&[Act]; 4] = [
        &settings,
        &[Cycles(15)],
        &[Cycles(1)],
        &[Store(CSID, 0), Cycles(1)],
    ];
    hold(HELD_PIN, PLAIN, Some(|_| 0x01), &steps);
}

#[test]
fn a_flash_memory_in_the_window() {
    hold(
        FLASH_FILE,
        FLASH,
        None,
        &[
            &[],
            &[Read(0x1_2344, W)],
            &[Read(0x1_2348, H)],
            &[Read(0x1_2340, B)],
            &[Store(FCTRL, 0), Cycles(1), Read(0x1_2344, W)],
        ],
    );
}

#[test]
fn a_flash_memory_on_four_lines() {
    let command = 0x00EB_2867;
    let steps: [&[Act]; 2] = [&[Store(FFMT, command), Read(0x100, W)], &[Read(0x104, W)]];
    hold(FOUR_LINES, FLASH, None, &steps);
}

#[test]
fn many_cycles_at_once_are_as_many_single_ones() {
    let (mut one, mut many) = (Spi::new(PLAIN), Spi::new(PLAIN));
    let mut devices = [(); 2].map(|()| Device {
        answers: Some(|byte| byte),
        ..Device::default()
    });
    for spi in [&mut one, &mut many] {
        for data in 0..5 {
            spi.store(TXDATA, W, data).unwrap();
        }
    }
    for count in [1, 30, 71, 100, 1000] {
        (0..count).for_each(|_| one.advance(1, &mut devices[0]));
        many.advance(count, &mut devices[1]);
        assert_eq!(one, many, "after {count} more cycles");
    }
}

#[test]
#[should_panic(expected = "1, 2, 4, 8, 16 or 32 pins")]
fn there_is_no_block_with_three_pins() {
    let _ = Spi::new(Shape {
        selects: 3,
        ..PLAIN
    });
}

#[test]
#[should_panic(expected = "a queue holds at least one frame")]
fn there_is_no_block_without_a_queue() {
    let _ = Spi::new(Shape { depth: 0, ..PLAIN });
}

/// The device sees the pin go back. The count of stray accesses is the laboratory's, not the block's.
#[test]
fn a_reset_ends_a_transfer() {
    let mut device = Device {
        answers: Some(|byte| byte),
        levels: 0xF,
        ..Device::default()
    };
    let mut spi = Spi::new(PLAIN);
    for (offset, data) in [
        (SCKDIV, 1),
        (CSDEF, 0xE),
        (TXDATA, 1),
        (TXDATA, 2),
        (0x08, 3),
    ] {
        spi.store(offset, W, data).unwrap();
    }
    spi.advance(9, &mut device);
    assert_eq!(device.levels, 0xF);
    spi.advance(1000, &mut device);
    assert_eq!(device.levels, 0xE);
    spi.reset();
    spi.advance(1, &mut device);
    assert_eq!((device.levels, spi.off_map()), (0xF, 1));
    spi.off_map = 0;
    assert_eq!(spi, Spi::new(PLAIN));
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place_of(&of_part(REGISTERS), 0x1000, |access, offset, width| {
        let mut spi = Spi::new(FLASH);
        let answer = match access {
            Access::Write => spi.store(offset, width, 0),
            _ => spi.load(offset, width).map(|_| ()),
        };
        answer.map(|()| spi.off_map() == 0)
    });
}

/// What goes over the lines, and an answer that depends on all of it.
#[derive(Default)]
struct Log {
    events: Vec<Event>,
    mixed: u32,
}

#[derive(Debug, PartialEq)]
enum Event {
    Pins(u32),
    Frame(Frame),
}

impl Wires for Log {
    fn select(&mut self, levels: u32) {
        self.events.push(Event::Pins(levels));
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        self.mixed = self
            .mixed
            .wrapping_mul(0x0019_660D)
            .wrapping_add(0x3C6E_F35F);
        self.events.push(Event::Frame(frame));
        (self.mixed >> 24) as u8
    }
}

/// The name of a field: its register, its lowest bit and its width.
type Field = (u64, u32, u32);
const DIVISOR: Field = (0x00, 0, 12);
const PHASE: Field = (0x04, 0, 1);
const PIN: Field = (0x10, 0, 5);
const LEVELS: Field = (0x14, 0, 32);
const MODE: Field = (0x18, 0, 2);
const TO_CLOCK: Field = (0x28, 0, 8);
const FROM_CLOCK: Field = (0x28, 16, 8);
const PAUSE: Field = (0x2C, 0, 8);
const GAP: Field = (0x2C, 16, 8);
const LINES: Field = (0x40, 0, 2);
const LOWEST: Field = (0x40, 2, 1);
const ONLY_SENDS: Field = (0x40, 3, 1);
const LENGTH: Field = (0x40, 16, 4);
const SHOWN: Field = (0x60, 0, 1);

enum Step {
    /// A frame is over.
    Over(u8),
    /// The pin goes back.
    Back,
}

/// The block as a calendar of what will happen, with frames that are lists of bits.
struct Account {
    selects: u32,
    has_flash: bool,
    depth: usize,
    now: u64,
    written: [u64; 30],
    force: [u64; 30],
    queue: Vec<u8>,
    answers: Vec<u8>,
    calendar: VecDeque<(u64, Step)>,
    /// Before this time no frame begins.
    earliest: u64,
    pin: Option<u64>,
    levels: u64,
    next_place: Option<u64>,
}

impl Account {
    fn new(shape: Shape) -> Self {
        let mut written = [0; 30];
        for (offset, value) in [(0x00, 3), (0x28, 0x10001), (0x2C, 1), (0x40, 0x80000)] {
            written[offset / 4] = value;
        }
        written[0x14 / 4] = 2_u64.pow(shape.selects) - 1;
        if shape.flash {
            for (offset, value) in [(0x40, 0x80008), (0x50, 1), (0x60, 1), (0x64, 0x30007)] {
                written[offset / 4] = value;
            }
        }
        Self {
            selects: shape.selects,
            has_flash: shape.flash,
            depth: shape.depth,
            now: 0,
            written,
            force: written,
            queue: Vec::new(),
            answers: Vec::new(),
            calendar: VecDeque::new(),
            earliest: 0,
            pin: None,
            levels: written[0x14 / 4],
            next_place: None,
        }
    }

    fn of(&self, (offset, low, width): Field) -> u64 {
        self.force[offset as usize / 4] / 2_u64.pow(low) % 2_u64.pow(width)
    }

    fn half(&self) -> u64 {
        self.of(DIVISOR) + 1
    }

    fn show(&mut self, log: &mut Log) {
        let mut levels = self.of(LEVELS);
        if let Some(pin) = self.pin {
            let weight = 2_u64.pow(pin as u32);
            let is_high = levels / weight % 2 == 1;
            levels = if is_high {
                levels - weight
            } else {
                levels + weight
            };
        }
        if levels != self.levels {
            self.levels = levels;
            log.select(levels as u32);
        }
    }

    fn goes_back(&mut self, log: &mut Log) {
        (self.pin, self.next_place) = (None, None);
        self.earliest = self.now + 2 * self.of(PAUSE) * self.half();
        self.show(log);
    }

    /// No transfer is under way: what was written is in force.
    fn adopt(&mut self, log: &mut Log) {
        let of = |account: &Self| {
            let level = account
                .pin
                .map(|pin| account.of(LEVELS) / 2_u64.pow(pin as u32) % 2);
            (account.of(MODE), account.of(PIN), level)
        };
        let (before, all_before) = (of(self), self.force);
        self.force = self.written;
        let ends = match self.next_place {
            Some(_) => all_before != self.force,
            None => before != of(self) || self.of(SHOWN) == 1,
        };
        if self.pin.is_some() && ends {
            self.goes_back(log);
        }
        self.show(log);
    }

    fn take(&mut self, step: Step, log: &mut Log) {
        match step {
            Step::Back => self.goes_back(log),
            Step::Over(byte) => {
                let length = self.of(LENGTH).min(8) as u32;
                // The weights of the bits in the order in which they go over the lines.
                let order: Vec<u32> = if self.of(LOWEST) == 1 {
                    (0..length).collect()
                } else {
                    (8 - length..8).rev().collect()
                };
                let lanes = [1, 2, 4, 1][self.of(LINES) as usize];
                let sent = order
                    .iter()
                    .zip((0..8).rev())
                    .map(|(from, to)| (byte >> from & 1) << to)
                    .sum();
                let sent = (lanes == 1 || self.of(ONLY_SENDS) == 1).then_some(sent);
                let mode = self.force[1] as u32;
                let answer = log.transfer(Frame {
                    mode,
                    lanes,
                    bits: length,
                    sent,
                });
                if self.of(ONLY_SENDS) == 0 && self.answers.len() < self.depth {
                    let bits = order.iter().zip((0..8).rev());
                    self.answers
                        .push(bits.map(|(to, from)| (answer >> from & 1) << to).sum());
                }
                if self.of(MODE) >= 2 {
                    self.earliest = self.now + (2 * self.of(GAP) + 1) * self.half();
                }
            }
        }
    }

    fn pass(&mut self, cycles: u64, log: &mut Log) {
        let until = self.now + cycles;
        loop {
            if let Some((time, _)) = self.calendar.front() {
                if *time > until {
                    break;
                }
                let (time, step) = self.calendar.pop_front().unwrap();
                self.now = time;
                self.take(step, log);
            } else {
                self.adopt(log);
                if self.queue.is_empty() || self.of(SHOWN) == 1 || self.earliest > until {
                    break;
                }
                self.now = self.now.max(self.earliest);
                self.plan(log);
            }
        }
        self.now = until;
    }

    /// Write the next frame into the calendar.
    fn plan(&mut self, log: &mut Log) {
        let byte = self.queue.remove(0);
        let (mode, phase, half) = (self.of(MODE), self.of(PHASE), self.half());
        let mut time = self.now;
        if mode != 3 && self.pin.is_none() {
            self.pin = Some(self.of(PIN));
            self.show(log);
            time += (2 * self.of(TO_CLOCK) + 1 - phase) * half;
        }
        let lanes = [1, 2, 4, 1][self.of(LINES) as usize];
        let periods = self.of(LENGTH).min(8).div_ceil(lanes);
        if periods > 0 {
            time += (2 * periods - 1) * half;
        }
        self.calendar.push_back((time, Step::Over(byte)));
        if mode < 2 {
            time += (2 * self.of(FROM_CLOCK) + phase) * half;
            self.calendar.push_back((time, Step::Back));
        }
    }

    fn read(&mut self, place: u64, bytes: u64, log: &mut Log) -> u64 {
        if self.written[0x60 / 4] == 0 {
            return 0;
        }
        while let Some((_, step)) = self.calendar.pop_front() {
            self.take(step, log);
        }
        self.adopt(log);
        let ffmt = self.force[0x64 / 4];
        let lanes = |low: u32| [1, 2, 4, 1][(ffmt >> low & 3) as usize];
        let mode = self.force[1] as u32;
        let talk = |log: &mut Log, lanes, bits, sent| {
            log.transfer(Frame {
                mode,
                lanes,
                bits,
                sent,
            })
        };
        if self.next_place != Some(place) {
            // What the flash hears, as a list of frames.
            let mut frames = Vec::new();
            if ffmt % 2 == 1 {
                frames.push((lanes(8), 8, Some((ffmt >> 16) as u8)));
            }
            let count = (ffmt / 2 % 8).min(4) as usize;
            for byte in &(place as u32).to_be_bytes()[4 - count..] {
                frames.push((lanes(10), 8, Some(*byte)));
            }
            let mut idle = vec![8; (ffmt / 16 % 16) as usize * lanes(10) as usize / 8];
            idle.push((ffmt / 16 % 16) as u32 * lanes(10) % 8);
            for (which, bits) in idle.into_iter().filter(|bits| *bits > 0).enumerate() {
                let code = (ffmt >> 24) as u8 >> (8 - bits) << (8 - bits);
                frames.push((lanes(10), bits, (which == 0).then_some(code)));
            }
            if self.pin.is_some() {
                self.goes_back(log);
            }
            self.pin = Some(self.of(PIN));
            self.show(log);
            for (lanes, bits, sent) in frames {
                talk(log, lanes, bits, sent);
            }
        }
        self.next_place = Some(place + bytes);
        (0..bytes)
            .map(|byte| u64::from(talk(log, lanes(12), 8, None)) * 256_u64.pow(byte as u32))
            .sum()
    }

    /// The fields of each register that keeps what is written.
    fn fields(&self, offset: u64) -> Vec<(u32, u32)> {
        match offset {
            0x00 | 0x38 => vec![(0, 12)],
            0x04 | 0x18 | 0x70 => vec![(0, 2)],
            0x10 => vec![(0, self.selects.ilog2())],
            0x14 => vec![(0, self.selects)],
            0x28 | 0x2C => vec![(0, 8), (16, 8)],
            0x3C => vec![(0, 5)],
            0x40 => vec![(0, 4), (16, 4)],
            0x50 | 0x54 => vec![(0, 3)],
            0x60 if self.has_flash => vec![(0, 1)],
            0x64 if self.has_flash => vec![(0, 14), (16, 16)],
            _ => vec![],
        }
    }

    fn store(&mut self, offset: u64, data: u64) {
        if offset == 0x48 && self.queue.len() < self.depth {
            self.queue.push((data % 256) as u8);
        }
        let part =
            |(low, width): (u32, u32)| data / 2_u64.pow(low) % 2_u64.pow(width) * 2_u64.pow(low);
        let fields = self.fields(offset);
        if !fields.is_empty() {
            self.written[offset as usize / 4] = fields.into_iter().map(part).sum();
        }
    }

    fn pending(&self) -> u64 {
        let few = (self.queue.len() as u64) < self.written[0x50 / 4];
        let many = self.answers.len() as u64 > self.written[0x54 / 4];
        u64::from(few) + 2 * u64::from(many)
    }

    fn load(&mut self, offset: u64) -> u64 {
        match offset {
            0x48 => u64::from(self.queue.len() == self.depth) << 31,
            0x4C if self.answers.is_empty() => 1 << 31,
            0x4C => self.answers.remove(0).into(),
            0x74 => self.pending(),
            _ => self.written[offset as usize / 4],
        }
    }
}

#[test]
fn random_uses_agree_with_a_calendar() {
    let mut seed = 0x9E6C_63D0_876A_3F6B_u64;
    let mut next = |limit: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) % limit
    };
    let (mut frames, mut shown, mut lost) = (0, 0, 0);
    for round in 0..400 {
        let selects = [1, 2, 4][next(3) as usize];
        let shape = Shape {
            selects,
            flash: next(3) != 0,
            depth: 1 + next(8) as usize,
        };
        let (mut spi, mut account) = (Spi::new(shape), Account::new(shape));
        let mut logs = [Log::default(), Log::default()];
        let mut place = 0;
        for step in 0..250 {
            let at = format!("round {round}, step {step}");
            match next(16) {
                0..=4 => {
                    for _ in 0..=next(3) {
                        let data = next(1 << 32);
                        spi.store(TXDATA, W, data).unwrap();
                        account.store(TXDATA, data);
                    }
                }
                5 | 6 => assert_eq!(spi.load(RXDATA, W), Ok(account.load(RXDATA)), "{at}"),
                7..=10 => {
                    let cycles = [1, 3, 17, 100, 1000][next(5) as usize];
                    spi.advance(cycles, &mut logs[0]);
                    account.pass(cycles, &mut logs[1]);
                }
                11..=13 => {
                    let offset = 4 * next(30);
                    if matches!(offset, TXDATA | RXDATA) {
                        continue;
                    }
                    let junk = next(1 << 32);
                    let data = match offset {
                        SCKDIV => junk & 0xFFFF_F000 | next(5),
                        CSMODE => junk & !3 | [0, 0, 1, 2, 2, 3][next(6) as usize],
                        DELAY0 | DELAY1 => junk & 0xFF00_FF00 | next(4) << 16 | next(4),
                        FCTRL => junk & !1 | u64::from(next(3) != 0),
                        _ => junk,
                    };
                    spi.store(offset, W, data).unwrap();
                    account.store(offset, data);
                }
                14 if shape.flash => {
                    let (width, bytes) = [(B, 1), (H, 2), (W, 4)][next(3) as usize];
                    if next(3) == 0 || place % bytes != 0 {
                        place = next(1 << 29) / 4 * 4;
                    }
                    let found = spi.read(place, width, &mut logs[0]);
                    assert_eq!(found, Ok(account.read(place, bytes, &mut logs[1])), "{at}");
                    shown += u32::from(account.written[0x60 / 4] == 1);
                    place += bytes;
                }
                _ => {}
            }
            assert_eq!(logs[0].events, logs[1].events, "{at}");
            frames += logs[0].events.len();
            lost += u32::from(account.answers.len() == account.depth);
            logs.iter_mut().for_each(|log| log.events.clear());
            for offset in (0..0x78).step_by(4).filter(|offset| *offset != RXDATA) {
                let wanted = account.load(offset);
                assert_eq!(spi.load(offset, W), Ok(wanted), "{at}: {offset:#x}");
            }
            let interrupts = account.pending() & account.written[0x70 / 4] != 0;
            assert_eq!(spi.interrupt(), interrupts, "{at}");
        }
    }
    assert!(
        frames > 50_000 && shown > 2_000 && lost > 2_000,
        "{frames}, {shown}, {lost}"
    );
}
