//! The half of the sensor that feels the magnetic field.

use super::accelerometer::SECOND;
use super::axes::Axes;
use super::Surroundings;

/// The first register of this half's own.
pub const FIRST: u8 = 0x40;
pub const OFFSET: u8 = 0x45;
pub const WHO: u8 = 0x4F;
pub const CONFIG_A: u8 = 0x60;
pub const CONFIG_B: u8 = 0x61;
pub const CONFIG_C: u8 = 0x62;
pub const INTERRUPT_CONTROL: u8 = 0x63;
pub const INTERRUPT_SOURCE: u8 = 0x64;
pub const THRESHOLD: u8 = 0x65;
pub const STATUS: u8 = 0x67;
pub const OUT: u8 = 0x68;
pub const OUT_LAST: u8 = 0x6D;

/// The bits of CFG_REG_A that go back to 0 by themselves: the settings are forgotten, and the memory is read again.
const FORGETS: u8 = 1 << 5;
const REBOOTS: u8 = 1 << 6;

/// The half for the magnetic field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Magnetometer {
    /// What a program has written, from [`FIRST`] on.
    pub(super) registers: [u8; 0x40],
    pub(super) axes: Axes,
    /// How long until the next set, in picoseconds. None: it is idle.
    pub(super) left: Option<u64>,
    /// The directions in which the field is beyond the threshold: bits 7 to 5 above it, and bits 4 to 2 below.
    source: u8,
    /// A field was beyond the range.
    has_overflown: bool,
    /// The wires for I2C are switched off for this half.
    is_deaf: bool,
}

impl Magnetometer {
    /// With power, and nothing written.
    #[must_use]
    pub fn new() -> Self {
        Self {
            registers: made(),
            axes: Axes::default(),
            left: None,
            source: 0,
            has_overflown: false,
            is_deaf: false,
        }
    }

    const fn register(&self, place: u8) -> u8 {
        self.registers[(place - FIRST) as usize]
    }

    const fn has(&self, place: u8, bit: u8) -> bool {
        self.register(place) >> bit & 1 != 0
    }

    /// Whether this half answers to its address.
    #[must_use]
    pub const fn answers(&self) -> bool {
        !self.is_deaf
    }

    /// Between two sets, in picoseconds.
    fn period(&self) -> u64 {
        SECOND / [10, 20, 50, 100][usize::from(self.register(CONFIG_A) >> 2 & 3)]
    }

    /// Time goes on.
    pub fn passes(&mut self, picoseconds: u64, around: &Surroundings) {
        let Some(mut left) = self.left else { return };
        let mut done = picoseconds;
        while done >= left {
            done -= left;
            left = self.period();
            self.measures(around);
            if self.has(CONFIG_A, 0) {
                // One set was asked for, and the sensor is idle again.
                self.registers[(CONFIG_A - FIRST) as usize] |= 2;
                self.left = None;
                return;
            }
        }
        self.left = Some(left - done);
    }

    fn measures(&mut self, around: &Surroundings) {
        let own = if self.has(CONFIG_C, 1) { 200 } else { 0 };
        let raw = around.field.map(|field| {
            // A step is one and a half thousandths of a gauss.
            ((i64::from(field) + own) * 2).div_euclid(3)
        });
        let corrected: [i64; 3] = std::array::from_fn(|axis| {
            let place = OFFSET + 2 * axis as u8;
            let offset = i16::from_le_bytes([self.register(place), self.register(place + 1)]);
            raw[axis] - i64::from(offset)
        });
        let values = corrected.map(|value| Some(value.clamp(-0x8000, 0x7FFF) as i16));
        self.axes.put(values, self.has(CONFIG_C, 4));
        let is_corrected = self.has(CONFIG_B, 3);
        self.compares(if is_corrected { corrected } else { raw });
        if raw.iter().any(|value| i16::try_from(*value).is_err()) {
            self.has_overflown = true;
        }
    }

    /// Each value is compared with the threshold.
    fn compares(&mut self, values: [i64; 3]) {
        if !self.has(INTERRUPT_CONTROL, 0) {
            return;
        }
        let threshold = [self.register(THRESHOLD), self.register(THRESHOLD + 1)];
        let threshold = i64::from(u16::from_le_bytes(threshold));
        let mut found = 0;
        for (axis, value) in values.into_iter().enumerate() {
            if self.has(INTERRUPT_CONTROL, 7 - axis as u8) {
                found |= u8::from(value > threshold) << (7 - axis);
                found |= u8::from(value < -threshold) << (4 - axis);
            }
        }
        if !self.has(INTERRUPT_CONTROL, 1) || self.source == 0 {
            self.source = found;
        }
    }

    /// The bit INT, whose sense a program can choose.
    fn interrupt(&self) -> bool {
        (self.source != 0) == self.has(INTERRUPT_CONTROL, 2)
    }

    /// The level of the pin INT_MAG, if a program lets the sensor drive it.
    #[must_use]
    pub fn pin(&self) -> Option<bool> {
        match (self.has(CONFIG_C, 6), self.has(CONFIG_C, 0)) {
            (true, _) => Some(self.interrupt()),
            (false, true) => Some(self.axes.is_ready()),
            (false, false) => None,
        }
    }

    /// A program reads a register.
    pub fn read(&mut self, place: u8) -> u8 {
        match place {
            INTERRUPT_SOURCE => {
                let overflow = std::mem::take(&mut self.has_overflown);
                let byte = self.source | u8::from(overflow) << 1 | u8::from(self.interrupt());
                if self.has(INTERRUPT_CONTROL, 1) {
                    self.source = 0;
                }
                byte
            }
            STATUS => self.axes.status(),
            OUT..=OUT_LAST => {
                let is_turned = self.has(CONFIG_C, 3);
                self.axes.read((place - OUT).into(), is_turned)
            }
            _ => self.register(place),
        }
    }

    /// A program writes a register. The answer is whether a program may write there.
    pub fn write(&mut self, place: u8, byte: u8) -> bool {
        let bits = match place {
            OFFSET..=0x4A | CONFIG_A | THRESHOLD | 0x66 => 0xFF,
            CONFIG_B => 0x1F,
            CONFIG_C => 0x7B,
            INTERRUPT_CONTROL => 0xE7,
            _ => return false,
        };
        let before = self.register(CONFIG_A);
        self.registers[(place - FIRST) as usize] = byte & bits;
        match place {
            CONFIG_A if byte & FORGETS != 0 => {
                self.registers = made();
                (self.left, self.source, self.has_overflown) = (None, 0, false);
            }
            CONFIG_A => {
                self.registers[(place - FIRST) as usize] &= !(FORGETS | REBOOTS);
                self.starts(before);
            }
            CONFIG_C => self.is_deaf = byte >> 5 & 1 != 0,
            INTERRUPT_CONTROL if byte & 1 == 0 => self.source = 0,
            _ => {}
        }
        true
    }

    /// CFG_REG_A was written: the sensor may begin, stop, or have another rate.
    fn starts(&mut self, before: u8) {
        let now = self.register(CONFIG_A);
        if now & 2 != 0 {
            self.left = None;
        } else if self.left.is_none() || now & 1 != 0 {
            let start = if now >> 4 & 1 != 0 { 6400 } else { 9400 };
            let first = if self.has(CONFIG_B, 1) {
                self.period()
            } else {
                0
            };
            self.left = Some(SECOND / 1_000_000 * start + first);
        } else if (before ^ now) & 0b1_1100 != 0 {
            self.left = Some(self.period());
        }
    }
}

/// The registers as they are with power, and after they were told to forget.
const fn made() -> [u8; 0x40] {
    let mut registers = [0; 0x40];
    registers[(WHO - FIRST) as usize] = 0x40;
    registers[(CONFIG_A - FIRST) as usize] = 3;
    registers[(INTERRUPT_CONTROL - FIRST) as usize] = 0xE0;
    registers
}

impl Default for Magnetometer {
    fn default() -> Self {
        Self::new()
    }
}
