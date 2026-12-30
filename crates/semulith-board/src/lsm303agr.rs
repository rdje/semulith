//! `lsm303agr-lab-v0`: the LSM303AGR of STMicroelectronics, a sensor for acceleration and for the magnetic field on two wires.
//!
//! The micro:bit V2 has it. It is two devices in one case: the wires, the way to address a register and the output registers are the same for
//! both, and nothing else. A program sees how the board lies and how it is moved, and where north is.
//!
//! What stands around the sensor is [`Surroundings`]: whole numbers, and the same ones give the same registers.
//!
//! What it does not do: the filter for slow changes and the search for clicks. The data sheet names their registers and does not say how they
//! work, so the registers keep what is written, and that is all. The interface SPI is not there.

use crate::two_wire::{Registers, Target};

mod accelerometer;
mod axes;
mod magnetometer;

pub use accelerometer::{Accelerometer, Mode};
pub use magnetometer::Magnetometer;

/// The address of the half for acceleration.
pub const ACCELERATION: u8 = 0b001_1001;
/// The address of the half for the magnetic field.
pub const FIELD: u8 = 0b001_1110;

/// What the sensor feels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surroundings {
    /// The acceleration along X, Y and Z in thousandths of g. A board that lies still on a table feels 1000 along the one that points up.
    pub acceleration: [i32; 3],
    /// The magnetic field along X, Y and Z in thousandths of a gauss.
    pub field: [i32; 3],
    /// The temperature in quarters of a degree Celsius.
    pub temperature: i32,
}

/// The two halves, and what the last address began.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Halves {
    accelerometer: Accelerometer,
    magnetometer: Magnetometer,
    /// The transfer is for the half with the magnetic field.
    is_field: bool,
    /// The first byte that is written names a register.
    names: bool,
    place: u8,
    /// The place goes on after each byte.
    goes_on: bool,
    strays: u64,
}

impl Halves {
    fn follow(&mut self) {
        if self.goes_on {
            self.place = if self.is_field {
                (self.place + 1) & 0x7F
            } else {
                self.accelerometer.after(self.place)
            };
        }
    }

    /// Whether the register belongs to the half that was addressed.
    const fn is_own(&self) -> bool {
        self.is_field == (self.place & 0x40 != 0)
    }
}

impl Registers for Halves {
    fn is_called(&mut self, address: u8, is_read: bool) -> bool {
        self.is_field = address == FIELD;
        self.names = !is_read;
        address == ACCELERATION || self.is_field && self.magnetometer.answers()
    }

    fn takes(&mut self, byte: u8) -> bool {
        if self.names {
            self.names = false;
            (self.place, self.goes_on) = (byte & 0x7F, byte >> 7 != 0);
            return true;
        }
        let (own, place) = (self.is_own(), self.place);
        let is_there = own
            && if self.is_field {
                self.magnetometer.write(place, byte)
            } else {
                self.accelerometer.write(place, byte)
            };
        self.strays += u64::from(!is_there);
        self.follow();
        true
    }

    fn gives(&mut self) -> u8 {
        let place = self.place;
        let byte = match (self.is_own(), self.is_field) {
            (false, _) => 0,
            (true, true) => self.magnetometer.read(place),
            (true, false) => self.accelerometer.read(place),
        };
        self.follow();
        byte
    }
}

/// The sensor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lsm303agr {
    wires: Target,
    halves: Halves,
    around: Surroundings,
}

impl Lsm303agr {
    /// The sensor when it gets its power, and what it feels then.
    #[must_use]
    pub fn new(around: Surroundings) -> Self {
        Self {
            wires: Target::default(),
            halves: Halves {
                accelerometer: Accelerometer::new(),
                magnetometer: Magnetometer::new(),
                is_field: false,
                names: false,
                place: 0,
                goes_on: false,
                strays: 0,
            },
            around,
        }
    }

    /// The wires have these levels now.
    pub fn sees(&mut self, scl: bool, sda: bool) {
        self.wires.sees(scl, sda, &mut self.halves);
    }

    /// Whether it lets SDA go. If not, SDA is 0. It never holds SCL.
    #[must_use]
    pub const fn sda(&self) -> bool {
        self.wires.sda()
    }

    /// The levels of INT_1_XL and INT_2_XL.
    #[must_use]
    pub fn interrupts(&self) -> [bool; 2] {
        self.halves.accelerometer.interrupts()
    }

    /// The level of INT_MAG/DRDY, if the sensor drives it.
    #[must_use]
    pub fn field_interrupt(&self) -> Option<bool> {
        self.halves.magnetometer.pin()
    }

    /// Time goes on.
    pub fn passes(&mut self, picoseconds: u64) {
        self.halves.accelerometer.passes(picoseconds, &self.around);
        self.halves.magnetometer.passes(picoseconds, &self.around);
    }

    /// What it feels.
    #[must_use]
    pub const fn surroundings(&self) -> &Surroundings {
        &self.around
    }

    /// It feels something else from now on.
    pub fn feels(&mut self, around: Surroundings) {
        self.around = around;
    }

    /// How many bytes were written to a place where no program may write. A real sensor can be damaged by that.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.halves.strays
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
