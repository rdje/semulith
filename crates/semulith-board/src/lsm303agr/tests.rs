//! The motion sensor against the dossier's expected reads, against its table of registers, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::expectations::steps;
use crate::registers::tests::of_part;
use crate::registers::Access;
use crate::two_wire::tests::{receive, send, start, stop, Listens};
use std::collections::BTreeMap;

const STILL: &str =
    include_str!("../../../../profiles/lsm303agr-lab-v0/expectations/still.expected.sexp");
const IN_A_FIELD: &str =
    include_str!("../../../../profiles/lsm303agr-lab-v0/expectations/field.expected.sexp");
const BUFFER: &str =
    include_str!("../../../../profiles/lsm303agr-lab-v0/expectations/buffer.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/lsm303agr-lab-v0/registers.sexp");

/// Picoseconds in a microsecond.
const US: u64 = 1_000_000;

/// A sensor on a table, with Z up, at 25 degrees and without a field.
pub const LIES: Surroundings = Surroundings {
    acceleration: [0, 0, 1000],
    field: [0; 3],
    temperature: 25 * 4,
};

impl Listens for Lsm303agr {
    fn sees(&mut self, scl: bool, sda: bool) {
        Lsm303agr::sees(self, scl, sda);
    }

    fn sda(&self) -> bool {
        Lsm303agr::sda(self)
    }
}

/// Bytes go to a register, or to it and those behind it if its highest bit is 1.
pub fn write(sensor: &mut impl Listens, address: u8, place: u8, bytes: &[u8]) {
    start(sensor);
    send(sensor, address << 1);
    send(sensor, place);
    for byte in bytes {
        send(sensor, *byte);
    }
    stop(sensor);
}

/// Bytes come from a register, or from it and those behind it.
pub fn read(sensor: &mut impl Listens, address: u8, place: u8, count: usize) -> Vec<u8> {
    start(sensor);
    send(sensor, address << 1);
    send(sensor, place);
    start(sensor);
    send(sensor, address << 1 | 1);
    let bytes = (1..=count).map(|n| receive(sensor, n < count)).collect();
    stop(sensor);
    bytes
}

fn address_of(place: u8) -> u8 {
    if place < 0x40 {
        ACCELERATION
    } else {
        FIELD
    }
}

/// The number of a register by its name in the dossier's table.
fn place_of(name: &str) -> u8 {
    let register = of_part(REGISTERS)
        .into_iter()
        .find(|register| register.name == name);
    register.unwrap_or_else(|| panic!("no register {name}")).at as u8
}

/// What a program and the world do.
enum Act {
    Set(&'static str, u8),
    Us(u64),
    /// Milliseconds in pieces of ten, each with the next number of 100 thousandths of g along X, up to ten of them.
    Tens(u64),
    /// Every value of a half is read.
    All(u8),
}
use Act::{All, Set, Tens, Us};

fn hold(file: &str, around: Surroundings, stimulus: &[&[Act]]) {
    let mut sensor = Lsm303agr::new(around);
    let mut number = 1;
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, acts)) in steps.iter().zip(stimulus).enumerate() {
        for act in *acts {
            match *act {
                Set(name, byte) => {
                    let place = place_of(name);
                    write(&mut sensor, address_of(place), place, &[byte]);
                }
                Us(count) => sensor.passes(count * US),
                Tens(count) => {
                    for _ in 0..count {
                        number = (number + 1).min(10);
                        sensor.feels(Surroundings {
                            acceleration: [100 * number, 0, 0],
                            ..*sensor.surroundings()
                        });
                        sensor.passes(10_000 * US);
                    }
                }
                All(place) => drop(read(&mut sensor, address_of(place), 0x80 | place, 6)),
            }
        }
        assert!(!step.is_empty());
        for (name, value) in step {
            let place = place_of(name.trim_end_matches("_after"));
            let found = read(&mut sensor, address_of(place), place, 1)[0];
            let wanted = u8::from_str_radix(value.trim_start_matches("0x"), 16).unwrap();
            assert_eq!(found, wanted, "step {}: {name} is {found:#04x}", index + 1);
        }
    }
}

#[test]
fn a_board_that_does_not_move() {
    let around = Surroundings {
        acceleration: [335, -250, 1000],
        ..LIES
    };
    hold(
        STILL,
        around,
        &[
            &[],
            &[Set("ctrl_reg1_a", 0x57), Us(1599)],
            &[Us(1)],
            &[Us(10_000)],
            &[Us(10_000)],
            &[],
            &[Set("ctrl_reg1_a", 0x5F), Us(10_000)],
            &[
                Set("ctrl_reg1_a", 0x57),
                Set("ctrl_reg4_a", 0x08),
                All(0x28),
                Us(69_999),
            ],
            &[Us(1)],
            &[Set("ctrl_reg4_a", 0x18), Us(10_000)],
        ],
    );
}

#[test]
fn a_board_in_a_magnetic_field() {
    let around = Surroundings {
        field: [200, -300, 450],
        ..LIES
    };
    hold(
        IN_A_FIELD,
        around,
        &[
            &[Set("cfg_reg_a_m", 0), Us(9399)],
            &[Us(1)],
            &[
                Set("offset_x_reg_l_m", 0),
                Set("offset_x_reg_h_m", 1),
                Us(100_000),
            ],
            &[
                Set("cfg_reg_a_m", 3),
                Set("cfg_reg_a_m", 0x11),
                All(0x68),
                Us(6399),
            ],
            &[Us(1)],
            &[Us(1_000_000)],
            &[
                Set("int_ths_l_reg_m", 200),
                Set("int_ctrl_reg_m", 0xE7),
                Set("cfg_reg_a_m", 0x11),
                Us(6400),
            ],
            &[],
        ],
    );
}

#[test]
fn sets_that_wait() {
    let around = Surroundings {
        acceleration: [100, 0, 0],
        ..LIES
    };
    hold(
        BUFFER,
        around,
        &[
            &[
                Set("ctrl_reg5_a", 0x40),
                Set("fifo_ctrl_reg_a", 0x45),
                Set("ctrl_reg1_a", 0x57),
            ],
            &[Us(1600), Tens(4)],
            &[Tens(1)],
            &[],
            &[],
            &[Tens(40)],
            &[Set("fifo_ctrl_reg_a", 0)],
            &[Set("fifo_ctrl_reg_a", 0x80), Tens(33)],
        ],
    );
}

/// Each number of a register at each address: a write counts as a stray unless the table has a register there that can be written, and a
/// read gives 0 unless there is one.
#[test]
fn every_register_at_both_addresses() {
    let table = of_part(REGISTERS);
    assert_eq!(table.len(), 59);
    for place in 0..0x80 {
        let register = table
            .iter()
            .find(|register| register.at == u64::from(place));
        // Every bit is written, but for those that make the field's half forget its settings or fall silent.
        if let Some((_, mask)) = WRITABLE.iter().find(|(at, _)| *at == place) {
            let mut sensor = Lsm303agr::new(LIES);
            write(&mut sensor, address_of(place), place, &[0xDF]);
            let byte = read(&mut sensor, address_of(place), place, 1)[0];
            assert_eq!(byte, mask & 0xDF, "{place:#x}");
            write(&mut sensor, address_of(place), place, &[0x20]);
            let byte = read(&mut sensor, address_of(place), place, 1)[0];
            let is_apart = [0x60, 0x62].contains(&place);
            assert!(is_apart || byte == mask & 0x20, "{place:#x}: {byte:#x}");
        }
        for address in [ACCELERATION, FIELD] {
            let is_own = address == address_of(place) && register.is_some();
            let is_writable =
                is_own && register.is_some_and(|register| register.access == Access::ReadWrite);
            let mut sensor = Lsm303agr::new(LIES);
            write(&mut sensor, address, place, &[0]);
            assert_eq!(
                sensor.strays() == 0,
                is_writable,
                "{address:#x}, {place:#x}"
            );
            // Every place has been written before this read.
            let mut sensor = Lsm303agr::new(LIES);
            for other in 0..0x80 {
                write(&mut sensor, address_of(other), other, &[0x11]);
            }
            let strays = sensor.strays();
            let byte = read(&mut sensor, address, place, 1)[0];
            assert!(is_own || byte == 0, "{address:#x}, {place:#x}: {byte:#x}");
            assert_eq!(sensor.strays(), strays);
        }
    }
}

/// One half in the second account: the sets are counted from a time on, and what is new follows from the sets that were read.
#[derive(Clone, Default)]
struct Half {
    /// From when on sets come, by their number: the first one at `begins`, in picoseconds, and `rate` in a second.
    begins: Option<u64>,
    rate: u64,
    count: u64,
    shown: [i16; 3],
    waits: [Option<i16>; 3],
    /// How many sets each direction has had since its upper byte was read, and since all of them were.
    unread: [u32; 4],
    halves: [[bool; 2]; 3],
}

impl Half {
    fn come(&mut self, values: [Option<i16>; 3], whole: bool) {
        for (axis, value) in values.into_iter().enumerate() {
            let Some(value) = value else { continue };
            self.unread[axis] += 1;
            if whole && self.halves[axis] != [false; 2] {
                self.waits[axis] = Some(value);
            } else {
                (self.shown[axis], self.waits[axis], self.halves[axis]) = (value, None, [false; 2]);
            }
        }
        self.unread[3] += 1;
    }

    fn status(&self) -> u8 {
        (0..4).fold(0, |all, n| {
            all | u8::from(self.unread[n] > 0) << n | u8::from(self.unread[n] > 1) << (n + 4)
        })
    }

    fn take(&mut self, place: usize, is_turned: bool) -> u8 {
        let axis = place / 2;
        let is_upper = place % 2 == 1;
        let word = self.shown[axis] as u16;
        let byte = if is_upper != is_turned {
            word >> 8
        } else {
            word & 0xFF
        };
        self.halves[axis][place % 2] = true;
        if is_upper {
            self.unread[axis] = 0;
            if self.unread[..3] == [0; 3] {
                self.unread[3] = 0;
            }
        }
        if self.halves[axis] == [true; 2] {
            self.halves[axis] = [false; 2];
            self.shown[axis] = self.waits[axis].take().unwrap_or(self.shown[axis]);
        }
        byte as u8
    }
}

/// The rules once more in another way: every time is a time of day, the rules of the data sheet stand in the order of its tables, and a
/// register is looked up by its number.
#[derive(Clone)]
struct Second {
    now: u64,
    bytes: BTreeMap<u8, u8>,
    around: Surroundings,
    motion: Half,
    field: Half,
    queue: Vec<[i16; 3]>,
    is_shut: bool,
    found: [u8; 2],
    runs: [u32; 2],
    zone: [u8; 2],
    warm: Option<(i8, bool)>,
    warmth: i8,
    alarm: u8,
    is_beyond: bool,
}

const WRITABLE: [(u8, u8); 34] = [
    (0x1F, 0xC0),
    (0x20, 0xFF),
    (0x21, 0xFF),
    (0x22, 0xFE),
    (0x23, 0xFF),
    (0x24, 0x4F),
    (0x25, 0xFA),
    (0x26, 0xFF),
    (0x2E, 0xFF),
    (0x30, 0xFF),
    (0x32, 0x7F),
    (0x33, 0x7F),
    (0x34, 0xFF),
    (0x36, 0x7F),
    (0x37, 0x7F),
    (0x38, 0x3F),
    (0x3A, 0x7F),
    (0x3B, 0x7F),
    (0x3C, 0xFF),
    (0x3D, 0xFF),
    (0x3E, 0x7F),
    (0x3F, 0xFF),
    (0x45, 0xFF),
    (0x46, 0xFF),
    (0x47, 0xFF),
    (0x48, 0xFF),
    (0x49, 0xFF),
    (0x4A, 0xFF),
    (0x60, 0x9F),
    (0x61, 0x1F),
    (0x62, 0x7B),
    (0x63, 0xE7),
    (0x65, 0xFF),
    (0x66, 0xFF),
];

const DAY: u64 = 1_000_000_000_000;

impl Second {
    fn new(around: Surroundings) -> Self {
        let mut bytes: BTreeMap<_, _> = WRITABLE.iter().map(|(place, _)| (*place, 0)).collect();
        bytes.extend([
            (0x0F, 0x33),
            (0x4F, 0x40),
            (0x20, 7),
            (0x60, 3),
            (0x63, 0xE0),
        ]);
        Self {
            now: 0,
            bytes,
            around,
            motion: Half::default(),
            field: Half::default(),
            queue: Vec::new(),
            is_shut: false,
            found: [0; 2],
            runs: [0; 2],
            zone: [0; 2],
            warm: None,
            warmth: 0,
            alarm: 0,
            is_beyond: false,
        }
    }

    fn bit(&self, place: u8, bit: u8) -> bool {
        self.bytes[&place] & 1 << bit != 0
    }

    /// The bits of a value and the sets in a second.
    fn way(&self) -> (u32, u64) {
        let bits = match (self.bit(0x20, 3), self.bit(0x23, 3)) {
            (true, _) => 8,
            (_, true) => 12,
            _ => 10,
        };
        let rate = match (self.bytes[&0x20] / 16, bits) {
            (0, _) | (8, 10 | 12) | (10.., _) => 0,
            (8, _) => 1620,
            (9, 8) => 5376,
            (9, _) => 1344,
            (n, _) => [1, 10, 25, 50, 100, 200, 400][usize::from(n) - 1],
        };
        (bits, rate)
    }

    fn does_buffer(&self) -> bool {
        self.bit(0x24, 6) && self.bytes[&0x2E] >= 0x40
    }

    fn writes(&mut self, place: u8, byte: u8) {
        let Some((_, mask)) = WRITABLE.iter().find(|(at, _)| *at == place) else {
            return;
        };
        let (bits, rate) = self.way();
        let before = self.bytes.insert(place, byte & mask).unwrap();
        match place {
            0x20 | 0x23 => {
                let (new_bits, new) = self.way();
                let wait = if rate == 0 {
                    [DAY / 1000, DAY / 625, 7 * DAY / new.max(1)][new_bits as usize / 2 - 4]
                } else if bits != new_bits && new_bits == 12 {
                    7 * DAY / new.max(1)
                } else {
                    DAY / new.max(1)
                };
                if new == 0 {
                    self.motion.begins = None;
                } else if (bits, rate) != (new_bits, new) && (bits != new_bits || rate != new) {
                    let half = &mut self.motion;
                    (half.begins, half.rate, half.count) = (Some(self.now + wait), new, 0);
                }
            }
            0x24 | 0x2E if !self.does_buffer() => {
                self.queue.clear();
                self.is_shut = false;
            }
            0x60 if byte & 0x20 != 0 => {
                for (at, _) in WRITABLE.iter().filter(|(at, _)| *at >= 0x40) {
                    self.bytes.insert(*at, 0);
                }
                self.bytes.extend([(0x60, 3), (0x63, 0xE0)]);
                (self.field.begins, self.alarm, self.is_beyond) = (None, 0, false);
            }
            0x60 => {
                let rate = [10, 20, 50, 100][usize::from(byte / 4 % 4)];
                let wait = if byte & 0x10 != 0 { 6400 } else { 9400 } * US;
                let wait = wait + if self.bit(0x61, 1) { DAY / rate } else { 0 };
                let begins = match (byte & 3, self.field.begins) {
                    (2 | 3, _) => None,
                    (1, _) | (_, None) => Some(self.now + wait),
                    _ if (before ^ byte) & 0x1C == 0 => return,
                    _ => Some(self.now + DAY / rate),
                };
                (self.field.begins, self.field.rate, self.field.count) = (begins, rate, 0);
            }
            0x63 if byte & 1 == 0 => self.alarm = 0,
            _ => {}
        }
    }

    /// The time of the next set of a half.
    fn next(half: &Half) -> Option<u64> {
        let begins = half.begins?;
        Some(begins + (half.count * DAY).div_ceil(half.rate))
    }

    fn passes(&mut self, picoseconds: u64) {
        let end = self.now + picoseconds;
        while Self::next(&self.motion).is_some_and(|next| next <= end) {
            self.motion.count += 1;
            self.moves();
        }
        while Self::next(&self.field).is_some_and(|next| next <= end) {
            self.field.count += 1;
            self.points();
        }
        self.now = end;
    }

    /// A set of acceleration.
    fn moves(&mut self) {
        let (bits, _) = self.way();
        let range = i64::from([2000, 4000, 8000, 24_000][usize::from(self.bytes[&0x23] / 16 % 4)]);
        let push = [0, 400, -400, 0][usize::from(self.bytes[&0x23] / 2 % 4)];
        let steps = 1_i64 << (bits - 1);
        let set = self.around.acceleration.map(|felt| {
            let n = (i64::from(felt) + push) * steps;
            let n = if n >= 0 {
                n / range
            } else {
                -((-n + range - 1) / range)
            };
            (n.min(steps - 1).max(-steps) << (16 - bits)) as i16
        });
        let on = [0, 1, 2].map(|axis| self.bit(0x20, axis));
        let seen: [i16; 3] = std::array::from_fn(|axis| if on[axis] { set[axis] } else { 0 });
        if self.does_buffer() {
            let stops = match self.bytes[&0x2E] / 64 {
                1 => true,
                2 => false,
                _ => self.pins()[usize::from(self.bit(0x2E, 5))] != self.bit(0x25, 1),
            };
            self.is_shut = stops && (self.is_shut || self.queue.len() == 32);
            if !self.is_shut {
                self.queue.push(seen);
                if self.queue.len() > 32 {
                    self.queue.remove(0);
                }
                self.motion.shown = self.queue[0];
                for (axis, _) in on.iter().enumerate().filter(|(_, on)| **on) {
                    self.motion.unread[axis] += 1;
                }
                self.motion.unread[3] += 1;
            }
        } else {
            let whole = self.bit(0x23, 7);
            let values = std::array::from_fn(|axis| on[axis].then_some(set[axis]));
            self.motion.come(values, whole);
        }
        if self.bytes[&0x1F] == 0xC0 {
            let degrees = (self.around.temperature - 100)
                .div_euclid(4)
                .clamp(-128, 127) as i8;
            self.warm = Some((degrees, self.warm.is_some()));
            self.warmth = degrees;
        }
        for n in 0..2 {
            self.judges(n, seen, range);
        }
    }

    /// A generator of interrupts looks at a set.
    fn judges(&mut self, n: usize, seen: [i16; 3], range: i64) {
        let at = 0x30 + 4 * n as u8;
        let (config, lasts) = (self.bytes[&at], u32::from(self.bytes[&(at + 3)]));
        let step = [16, 32, 62, 186][usize::from(self.bytes[&0x23] / 16 % 4)];
        let limit = i64::from(self.bytes[&(at + 2)]) * step * 32_768;
        let (all, six) = (config & 0x80 != 0, config & 0x40 != 0);
        let is_flat = self.bit(0x24, [2, 0][n]);
        let mut events = 0;
        for bit in (0..6).filter(|bit| config & 1 << bit != 0) {
            let value = i64::from(seen[bit / 2]) * range;
            let is_high = bit % 2 == 1;
            let happens = match (six, is_high) {
                (true, _) if is_flat && bit > 3 => false,
                (true, true) => value > limit,
                (true, false) => -value > limit,
                (false, true) => value > limit || -value > limit,
                (false, false) => value < limit && -value < limit,
            };
            events |= u8::from(happens) << bit;
        }
        let holds = match (all, six) {
            (true, false) => config & 0x3F != 0 && events == config & 0x3F,
            (false, true) => events != 0 && events != self.zone[n],
            _ => events != 0,
        };
        self.zone[n] = events;
        self.runs[n] = if holds { self.runs[n] + 1 } else { 0 };
        if !(self.bit(0x24, [3, 1][n]) && self.found[n] >= 0x40) {
            self.found[n] = events | if self.runs[n] > lasts { 0x40 } else { 0 };
        }
    }

    /// A set of the field.
    fn points(&mut self) {
        let push = if self.bit(0x62, 1) { 200 } else { 0 };
        let raw = self
            .around
            .field
            .map(|felt| ((f64::from(felt + push)) / 1.5).floor() as i32);
        let less: [i32; 3] = std::array::from_fn(|axis| {
            let at = 0x45 + 2 * axis as u8;
            let word = u16::from(self.bytes[&at]) + 256 * u16::from(self.bytes[&(at + 1)]);
            raw[axis] - i32::from(word as i16)
        });
        let values = less.map(|value| Some(value.clamp(-32_768, 32_767) as i16));
        let whole = self.bit(0x62, 4);
        self.field.come(values, whole);
        self.is_beyond |= raw.iter().any(|value| *value > 32_767 || *value < -32_768);
        if self.bit(0x63, 0) && !(self.bit(0x63, 1) && self.alarm != 0) {
            let limit = i32::from(self.bytes[&0x65]) + 256 * i32::from(self.bytes[&0x66]);
            let judged = if self.bit(0x61, 3) { less } else { raw };
            self.alarm = 0;
            for (axis, value) in judged.into_iter().enumerate() {
                if !self.bit(0x63, 7 - axis as u8) {
                    continue;
                }
                self.alarm |= u8::from(value > limit) << (7 - axis);
                self.alarm |= u8::from(-value > limit) << (4 - axis);
            }
        }
        if self.bit(0x60, 0) {
            self.bytes.entry(0x60).and_modify(|byte| *byte |= 2);
            self.field.begins = None;
        }
    }

    fn pins(&self) -> [bool; 2] {
        let count = self.queue.len();
        let (one, two) = (self.found[0] >= 0x40, self.found[1] >= 0x40);
        let causes = [
            (6, one),
            (5, two),
            (4, self.motion.unread[3] > 0),
            (3, self.motion.unread[3] > 0),
            (2, count > usize::from(self.bytes[&0x2E] % 32)),
            (1, count == 32),
        ];
        let first = causes
            .iter()
            .any(|(bit, is_there)| *is_there && self.bit(0x22, *bit));
        let second = self.bit(0x25, 6) && one || self.bit(0x25, 5) && two;
        [first ^ self.bit(0x25, 1), second ^ self.bit(0x25, 1)]
    }

    fn third(&self) -> Option<bool> {
        if self.bit(0x62, 6) {
            Some(self.interrupt())
        } else {
            self.bit(0x62, 0).then_some(self.field.unread[3] > 0)
        }
    }

    fn interrupt(&self) -> bool {
        if self.bit(0x63, 2) {
            self.alarm != 0
        } else {
            self.alarm == 0
        }
    }

    fn reads(&mut self, place: u8) -> u8 {
        match place {
            0x07 => match self.warm {
                None => 0,
                Some((_, was_lost)) => 4 + 0x40 * u8::from(was_lost),
            },
            0x0D => {
                self.warm = None;
                self.warmth as u8
            }
            0x27 => self.motion.status(),
            0x28..=0x2D => {
                let is_turned = self.bit(0x23, 6) && self.way().0 == 12;
                let byte = self.motion.take(usize::from(place) - 0x28, is_turned);
                if place == 0x2D && self.does_buffer() && !self.queue.is_empty() {
                    let old = self.queue.remove(0);
                    self.motion.shown = self.queue.first().copied().unwrap_or(old);
                }
                byte
            }
            0x2F => {
                let count = self.queue.len();
                let is_above = count > usize::from(self.bytes[&0x2E] % 32);
                match count {
                    0 => 0x20,
                    32 => 0x5F + 0x80 * u8::from(is_above),
                    _ => count as u8 + 0x80 * u8::from(is_above),
                }
            }
            0x31 | 0x35 => {
                let n = usize::from(place / 4 % 2);
                let found = self.found[n];
                if self.bit(0x24, [3, 1][n]) {
                    self.found[n] = 0;
                }
                found
            }
            0x64 => {
                let byte = self.alarm + 2 * u8::from(self.is_beyond) + u8::from(self.interrupt());
                self.is_beyond = false;
                if self.bit(0x63, 1) {
                    self.alarm = 0;
                }
                byte
            }
            0x67 => self.field.status(),
            0x68..=0x6D => {
                let is_turned = self.bit(0x62, 3);
                self.field.take(usize::from(place) - 0x68, is_turned)
            }
            _ => self.bytes.get(&place).copied().unwrap_or(0),
        }
    }
}

#[test]
fn ten_thousand_steps_beside_a_second_account() {
    let mut seed = 0x3030_3303_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let mut sensor = Lsm303agr::new(LIES);
    let mut second = Second::new(LIES);
    // How often each of these was seen: a full buffer, the generators, the field's interrupt, lost sets, a temperature.
    let mut seen = [0; 7];
    for step in 0..10_000 {
        match next(12) {
            0..=3 => {
                let (place, byte) = match next(20) {
                    0..=2 => (
                        0x20,
                        [
                            0x57, 0x77, 0x97, 0x9F, 0x8F, 0x67, 0x47, 0x07, 0x17, 0x5F, 0x53, 0xA7,
                        ][next(12) as usize],
                    ),
                    3 | 4 => (
                        0x23,
                        next(256) as u8 & [0xBE, 0x88, 0x30, 0xC8][next(4) as usize],
                    ),
                    5 => (0x24, next(256) as u8 | 0x40),
                    6 => (0x2E, next(256) as u8 & 0xE7),
                    7 => (0x2E, 0),
                    8 => (0x22, next(256) as u8),
                    9 => (0x25, next(256) as u8),
                    10 | 11 => (0x30 + 4 * next(2) as u8, next(256) as u8),
                    12 => (0x32 + 4 * next(2) as u8, next(80) as u8),
                    13 => (0x33 + 4 * next(2) as u8, next(4) as u8),
                    14 | 15 => (
                        0x60,
                        next(256) as u8 & [0x9C, 0x9D, 0x4C, 0xFF][next(4) as usize],
                    ),
                    16 => (0x61 + next(2) as u8, next(256) as u8 & 0xDF),
                    17 => (0x63, next(256) as u8 | next(2) as u8),
                    18 => (0x45 + next(6) as u8, next(256) as u8),
                    _ => (
                        [0x1F, 0x65, 0x66, 0x26][next(4) as usize],
                        [0xC0, 0, 1, 90][next(4) as usize],
                    ),
                };
                write(&mut sensor, address_of(place), place, &[byte]);
                second.writes(place, byte);
            }
            4 | 5 => {
                let mut felt = || [next(3000), next(3000), next(3000)].map(|n| n as i32 - 1500);
                let around = Surroundings {
                    acceleration: felt().map(|n| n * 3 / 2),
                    field: felt().map(|n| if n % 16 == 0 { n * 40 } else { n }),
                    temperature: felt()[0],
                };
                sensor.feels(around);
                second.around = around;
            }
            6..=8 => {
                let time = [1, 700, 3000, 20_000, 110_000][next(5) as usize];
                let time = u64::from(1 + next(time)) * US;
                // The time comes in pieces that do not matter.
                let piece = 1 + u64::from(next(9999)) * time / 10_000;
                sensor.passes(piece);
                sensor.passes(time - piece);
                second.passes(time);
            }
            _ => {
                let place = [
                    0x07,
                    0x0D,
                    0x27,
                    0x28,
                    0x28,
                    0x29,
                    0x2C,
                    0x2F,
                    0x31,
                    0x35,
                    0x64,
                    0x67,
                    0x68,
                    0x6A,
                    0x60,
                    next(0x70) as u8,
                ][next(16) as usize];
                let count = if place == 0x28 || place == 0x68 {
                    6
                } else {
                    1 + next(2) as usize
                };
                let bytes = read(&mut sensor, address_of(place), 0x80 | place, count);
                let mut at = place;
                for (n, byte) in bytes.into_iter().enumerate() {
                    let is_own = address_of(at) == address_of(place);
                    let wanted = if is_own { second.reads(at) } else { 0 };
                    assert_eq!(byte, wanted, "step {step}: {place:#x} and {n}");
                    at = if at == 0x2D && second.does_buffer() {
                        0x28
                    } else {
                        at + 1
                    };
                }
            }
        }
        assert_eq!(sensor.interrupts(), second.pins(), "step {step}: the pins");
        assert_eq!(
            sensor.field_interrupt(),
            second.third(),
            "step {step}: the third pin"
        );
        let events = [
            second.queue.len() == 32,
            second.found[0] >= 0x40,
            second.found[1] >= 0x40,
            second.alarm != 0,
            second.is_beyond,
            second.motion.waits != [None; 3],
            second.field.waits != [None; 3],
        ];
        for (count, happens) in seen.iter_mut().zip(events) {
            *count += u32::from(happens);
        }
    }
    assert!(
        seen.iter().all(|count| *count > 40),
        "how often each was seen: {seen:?}"
    );
}
