//! The temperature sensor of the nRF52833 (product specification, §6.26), unit `nrf52833-temp-lab-v0`: one measurement
//! of the chip's own temperature for each start.
//!
//! The board says how warm the chip is, in quarters of a degree Celsius. That is also the unit of the result.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `TIME`: a measurement always takes the typical time, 36 µs.
//! - `EXACT`: the result is the temperature that the board gives, without an error.
//! - `RANGE`: also outside of −40 °C to 105 °C.
//! - `MOMENT`: the temperature at the end of the measurement counts.
//! - `CURVE`: the registers of the correction keep what is written, and the result does not depend on them.
//! - `START-AGAIN`: a second `START` does nothing.
//! - `RESULT-KEPT`: the last result stays until the next one, also after a `STOP`.
use crate::nrf52_bus::{Block, Kind, Signals};

/// The task that starts a measurement.
pub const START: u32 = 0;
/// That stops it.
pub const STOP: u32 = 1;
/// The event of a result.
pub const DATARDY: u32 = 0;

/// Offset of the register of the result.
pub const TEMP: u64 = 0x508;
/// Of the first slope of the correction. Five more follow.
pub const A: u64 = 0x520;
/// Of its first offset. Five more follow.
pub const B: u64 = 0x540;
/// Of the first border between two of its six parts. Four more follow.
pub const T: u64 = 0x560;

/// Microseconds for a measurement.
const TIME: u32 = 36;

/// The temperature sensor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thermometer {
    signals: Signals,
    /// How warm the chip is, in quarters of a degree.
    quarters: i32,
    result: i32,
    /// Microseconds until the result, during a measurement.
    left: Option<u32>,
    slopes: [u16; 6],
    offsets: [u16; 6],
    borders: [u8; 5],
}

impl Thermometer {
    /// The sensor after a reset, in a chip that has `quarters` quarters of a degree Celsius.
    #[must_use]
    pub const fn new(quarters: i32) -> Self {
        Self {
            signals: Signals::new(),
            quarters,
            result: 0,
            left: None,
            slopes: [0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3],
            offsets: [0x3FEF, 0x3FBE, 0x3FBE, 0x012, 0x124, 0x27C],
            borders: [0xE2, 0x00, 0x19, 0x3C, 0x50],
        }
    }

    /// The chip has another temperature now, in quarters of a degree Celsius.
    pub fn warm_to(&mut self, quarters: i32) {
        self.quarters = quarters;
    }

    /// How warm the chip is, in quarters of a degree Celsius.
    #[must_use]
    pub const fn quarters(&self) -> i32 {
        self.quarters
    }

    /// A microsecond.
    pub fn step(&mut self) {
        let Some(left) = self.left else { return };
        self.left = (left > 1).then(|| left - 1);
        if left == 1 {
            self.result = self.quarters;
            self.happen(DATARDY);
        }
    }

    /// Whether it is measuring.
    #[must_use]
    pub const fn is_measuring(&self) -> bool {
        self.left.is_some()
    }
}

/// The register of an array that begins at `first`.
const fn index(offset: u64, first: u64) -> usize {
    ((offset - first) / 4) as usize
}

static KIND: Kind = Kind {
    tasks: 1 << START | 1 << STOP,
    events: 1 << DATARDY,
    shortcuts: &[],
    has_inten: false,
};

impl Block for Thermometer {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        match task {
            STOP => self.left = None,
            _ if self.is_measuring() => {}
            _ => self.left = Some(TIME),
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            TEMP => self.result as u32,
            A..=0x534 => self.slopes[index(offset, A)].into(),
            B..=0x554 => self.offsets[index(offset, B)].into(),
            T..=0x570 => self.borders[index(offset, T)].into(),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            A..=0x534 => self.slopes[index(offset, A)] = data as u16 & 0xFFF,
            B..=0x554 => self.offsets[index(offset, B)] = data as u16 & 0x3FFF,
            T..=0x570 => self.borders[index(offset, T)] = data as u8,
            // The result can only be read.
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
