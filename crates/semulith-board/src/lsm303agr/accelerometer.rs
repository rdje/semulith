//! The half of the sensor that feels acceleration, with its thermometer, its buffer for 32 sets and its two generators of interrupts.

use super::axes::Axes;
use super::Surroundings;
use std::collections::VecDeque;

pub const STATUS_AUX: u8 = 0x07;
/// The upper byte of the temperature. The lower one before it is always 0.
pub const TEMPERATURE: u8 = 0x0D;
pub const WHO: u8 = 0x0F;
pub const TEMPERATURE_CONTROL: u8 = 0x1F;
pub const CONTROL1: u8 = 0x20;
pub const CONTROL3: u8 = 0x22;
pub const CONTROL4: u8 = 0x23;
pub const CONTROL5: u8 = 0x24;
pub const CONTROL6: u8 = 0x25;
pub const STATUS: u8 = 0x27;
pub const OUT: u8 = 0x28;
/// The upper byte of Z, the last one of a set.
pub const OUT_LAST: u8 = 0x2D;
pub const BUFFER_CONTROL: u8 = 0x2E;
pub const BUFFER_STATE: u8 = 0x2F;
/// The configuration of the first generator. Its source, its threshold and its duration follow, and then the second one's.
pub const WATCH: u8 = 0x30;

/// How many sets the buffer has places for.
const PLACES: usize = 32;
/// The picoseconds in a second.
pub(super) const SECOND: u64 = 1_000_000_000_000;

/// The bits of each register that a program can write, from 0x1f on. The others read 0.
const WRITABLE: [u8; 0x21] = [
    0xC0, 0xFF, 0xFF, 0xFE, 0xFF, 0x4F, 0xFA, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0, 0xFF, 0, 0x7F,
    0x7F, 0xFF, 0, 0x7F, 0x7F, 0x3F, 0, 0x7F, 0x7F, 0xFF, 0xFF, 0x7F, 0xFF,
];

/// How the sensor works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Values of 8 bits.
    Low,
    /// Values of 10 bits.
    Normal,
    /// Values of 12 bits.
    High,
}

/// A generator of interrupts: it compares each set with a threshold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Watch {
    /// The register: bit 6 while the interrupt is there, and below it what has happened.
    pub(super) source: u8,
    /// For how many sets one after the other the condition has been true.
    lasts: u16,
    /// The directions of the set before.
    before: u8,
}

/// The half for acceleration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accelerometer {
    /// What a program has written, by the place of the register.
    pub(super) registers: [u8; 0x40],
    pub(super) axes: Axes,
    /// How long until the next set, in picoseconds times the rate. It stands while the sensor is off, for the rate is 0 then.
    pub(super) left: u64,
    pub(super) buffer: VecDeque<[i16; 3]>,
    /// It was full in the mode that stops then, and takes nothing more.
    has_stopped: bool,
    pub(super) watches: [Watch; 2],
    pub(super) temperature: i8,
    /// Bit 2: a new temperature, bit 6: one was lost.
    pub(super) temperature_state: u8,
}

impl Accelerometer {
    /// With power, and nothing written.
    #[must_use]
    pub fn new() -> Self {
        let mut registers = [0; 0x40];
        registers[WHO as usize] = 0x33;
        registers[CONTROL1 as usize] = 7;
        Self {
            registers,
            axes: Axes::default(),
            left: SECOND,
            buffer: VecDeque::new(),
            has_stopped: false,
            watches: [Watch::default(); 2],
            temperature: 0,
            temperature_state: 0,
        }
    }

    const fn register(&self, place: u8) -> u8 {
        self.registers[place as usize]
    }

    const fn has(&self, place: u8, bit: u8) -> bool {
        self.register(place) >> bit & 1 != 0
    }

    /// How it works. Both bits together are not allowed, and mean the values of 8 bits here.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        match (self.has(CONTROL1, 3), self.has(CONTROL4, 3)) {
            (true, _) => Mode::Low,
            (false, true) => Mode::High,
            (false, false) => Mode::Normal,
        }
    }

    /// The sets in a second. 0: it is switched off.
    #[must_use]
    pub fn rate(&self) -> u64 {
        match (self.register(CONTROL1) >> 4, self.mode()) {
            (n @ 1..=7, _) => [1, 10, 25, 50, 100, 200, 400][n as usize - 1],
            (8, Mode::Low) => 1620,
            (9, Mode::Low) => 5376,
            (9, _) => 1344,
            _ => 0,
        }
    }

    /// The thousandths of g that the 32768 steps of a value stand for. It is not the 16 g of its name in the widest range.
    fn range(&self) -> i32 {
        [2000, 4000, 8000, 24000][usize::from(self.register(CONTROL4) >> 4 & 3)]
    }

    /// The value of a direction as it stands in the register.
    fn value(&self, thousandths: i32) -> i16 {
        let own = match self.register(CONTROL4) >> 1 & 3 {
            1 => 400,
            2 => -400,
            _ => 0,
        };
        let steps = (i64::from(thousandths) + own) * 0x8000;
        let steps = steps.div_euclid(self.range().into());
        let bits = match self.mode() {
            Mode::Low => 8,
            Mode::Normal => 10,
            Mode::High => 12,
        };
        (steps.clamp(-0x8000, 0x7FFF) as i16) & (-1_i16 << (16 - bits))
    }

    /// Time goes on.
    pub fn passes(&mut self, picoseconds: u64, around: &Surroundings) {
        let mut done = picoseconds * self.rate();
        while done >= self.left {
            done -= self.left;
            self.left = SECOND;
            self.measures(around);
        }
        self.left -= done;
    }

    fn measures(&mut self, around: &Surroundings) {
        let set: [Option<i16>; 3] = std::array::from_fn(|axis| {
            self.has(CONTROL1, axis as u8)
                .then(|| self.value(around.acceleration[axis]))
        });
        let values = set.map(Option::unwrap_or_default);
        if self.buffers() {
            self.keeps(values);
        } else {
            self.axes.put(set, self.has(CONTROL4, 7));
        }
        if self.register(TEMPERATURE_CONTROL) == 0xC0 {
            let degrees = (around.temperature - 25 * 4).div_euclid(4);
            self.temperature = degrees.clamp(-128, 127) as i8;
            self.temperature_state |= self.temperature_state << 4 | 4;
        }
        for n in 0..2 {
            self.watches(n, values);
        }
    }

    /// Whether the sets go through the buffer.
    const fn buffers(&self) -> bool {
        self.has(CONTROL5, 6) && self.register(BUFFER_CONTROL) >> 6 != 0
    }

    /// A set comes into the buffer.
    fn keeps(&mut self, values: [i16; 3]) {
        let stops = match self.register(BUFFER_CONTROL) >> 6 {
            1 => true,
            2 => false,
            _ => self.pins()[usize::from(self.has(BUFFER_CONTROL, 5))],
        };
        self.has_stopped = stops && (self.has_stopped || self.is_full());
        if self.has_stopped {
            return;
        }
        if self.is_full() {
            self.buffer.pop_front();
        }
        self.buffer.push_back(values);
        self.axes.show(self.buffer[0]);
        self.axes.tell(self.register(CONTROL1) & 7);
    }

    /// The generator looks at a set.
    fn watches(&mut self, n: usize, values: [i16; 3]) {
        let base = WATCH + 4 * n as u8;
        let (config, threshold) = (self.register(base), self.register(base + 2));
        let step = [16, 32, 62, 186][usize::from(self.register(CONTROL4) >> 4 & 3)];
        let threshold = i32::from(threshold) * step * 0x8000;
        let is_direction = config >> 6 & 1 != 0;
        let mut happens = 0;
        for (axis, value) in values.into_iter().enumerate() {
            let value = i32::from(value) * self.range();
            let (low, high) = if is_direction {
                (value < -threshold, value > threshold)
            } else {
                (value.abs() < threshold, value.abs() > threshold)
            };
            happens |= (u8::from(high) << 1 | u8::from(low)) << (2 * axis);
        }
        if is_direction && self.has(CONTROL5, 2 - 2 * n as u8) {
            happens &= 0xF;
        }
        let wanted = config & 0x3F;
        let happens = happens & wanted;
        let is_true = match config >> 6 {
            0 | 3 => happens != 0,
            1 => happens != 0 && happens != self.watches[n].before,
            _ => wanted != 0 && happens == wanted,
        };
        let is_kept = self.has(CONTROL5, 3 - 2 * n as u8);
        let duration = u16::from(self.register(base + 3));
        let watch = &mut self.watches[n];
        watch.before = happens;
        watch.lasts = if is_true {
            watch.lasts.saturating_add(1)
        } else {
            0
        };
        if is_kept && watch.source >> 6 != 0 {
            return;
        }
        watch.source = u8::from(watch.lasts > duration) << 6 | happens;
    }

    /// What the two pins for interrupts say, before the choice which level that is.
    fn pins(&self) -> [bool; 2] {
        let [first, second] = self.watches.map(|watch| watch.source >> 6 != 0);
        let (one, two) = (self.register(CONTROL3), self.register(CONTROL6));
        let has = |register: u8, bit: u8| register >> bit & 1 != 0;
        let is_ready = self.axes.is_ready();
        [
            has(one, 6) && first
                || has(one, 5) && second
                || (has(one, 4) || has(one, 3)) && is_ready
                || has(one, 2) && self.is_above()
                || has(one, 1) && self.is_full(),
            has(two, 6) && first || has(two, 5) && second,
        ]
    }

    /// The levels of the pins INT1 and INT2.
    #[must_use]
    pub fn interrupts(&self) -> [bool; 2] {
        self.pins().map(|pin| pin != self.has(CONTROL6, 1))
    }

    /// More sets wait than the watermark says.
    fn is_above(&self) -> bool {
        self.buffer.len() > usize::from(self.register(BUFFER_CONTROL) & 0x1F)
    }

    fn is_full(&self) -> bool {
        self.buffer.len() == PLACES
    }

    /// A program reads a register.
    pub fn read(&mut self, place: u8) -> u8 {
        match place {
            STATUS_AUX => self.temperature_state,
            TEMPERATURE => {
                self.temperature_state = 0;
                self.temperature as u8
            }
            STATUS => self.axes.status(),
            OUT..=OUT_LAST => {
                let is_turned = self.has(CONTROL4, 6) && self.mode() == Mode::High;
                let byte = self.axes.read((place - OUT).into(), is_turned);
                if place == OUT_LAST && self.buffers() && !self.buffer.is_empty() {
                    let old = self.buffer.pop_front();
                    self.axes
                        .show(*self.buffer.front().or(old.as_ref()).expect("one of them"));
                }
                byte
            }
            BUFFER_STATE => {
                let count = self.buffer.len();
                u8::from(self.is_above()) << 7
                    | u8::from(self.is_full()) << 6
                    | u8::from(count == 0) << 5
                    | count.min(PLACES - 1) as u8
            }
            0x31 | 0x35 => {
                let n = usize::from(place == 0x35);
                let source = self.watches[n].source;
                if self.has(CONTROL5, 3 - 2 * n as u8) {
                    self.watches[n].source = 0;
                }
                source
            }
            _ => self.register(place),
        }
    }

    /// The place after `place`, in a transfer of several bytes.
    #[must_use]
    pub const fn after(&self, place: u8) -> u8 {
        if place == OUT_LAST && self.buffers() {
            OUT
        } else {
            (place + 1) & 0x7F
        }
    }

    /// A program writes a register. The answer is whether a program may write there.
    pub fn write(&mut self, place: u8, byte: u8) -> bool {
        let at = place.wrapping_sub(TEMPERATURE_CONTROL) as usize;
        let Some(&bits) = WRITABLE.get(at).filter(|bits| **bits != 0) else {
            return false;
        };
        let (rate, mode) = (self.rate(), self.mode());
        self.registers[place as usize] = byte & bits;
        match place {
            CONTROL1 | CONTROL4 => self.starts(rate, mode),
            CONTROL5 | BUFFER_CONTROL if !self.buffers() => {
                self.buffer.clear();
                self.has_stopped = false;
            }
            _ => {}
        }
        true
    }

    /// The rate or the mode may be another one now.
    fn starts(&mut self, rate: u64, mode: Mode) {
        let (new, now) = (self.rate(), self.mode());
        if new == 0 || rate == new && mode == now {
            return;
        }
        self.left = match now {
            Mode::Low if rate == 0 => SECOND / 1000 * new,
            Mode::Normal if rate == 0 => SECOND / 10_000 * 16 * new,
            Mode::High if rate == 0 || mode != now => 7 * SECOND,
            _ => SECOND,
        };
    }
}

impl Default for Accelerometer {
    fn default() -> Self {
        Self::new()
    }
}
