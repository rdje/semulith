//! A port of the ATmega328P (data sheet, §14), unit `atmega328p-port-lab-v0`: up to eight pins, each of which a program
//! drives or reads.
//!
//! A pin has three bits. `DDR` says whether the chip drives it, `PORT` what it drives or whether an input has its
//! pull-up, and `PIN` how the pin stands. A one that is written to `PIN` toggles the bit in `PORT`.
//!
//! The devices of the chip share these pins. What they decide in place of the registers comes as [`Overrides`], and
//! what is connected outside as [`Outside`]. [`Port::levels`] says how the pins stand, and [`Port::inputs`] what the
//! devices see of them.
//!
//! Time matters in one place. A store shows at the pins when its cycle ends, and `PIN` follows a cycle later. So the
//! owner lets the cycles of an instruction pass with [`Port::advance`] after its store.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `FLOATING`: a pin that nothing drives and nothing pulls reads 0. [`Port::floating`] names them.
//! - `AGAINST`: where the chip and something outside drive a pin to different levels, the chip's level is there.
//!   [`Port::fights`] names them.
//! - `PIN-RESET`: `PIN` reads 0 until the first cycle after a reset.
//! - `TAKEN-KEEPS`: the registers of a pin that the chip needs for itself take stores all the same, and read 0 until
//!   the port has the pin back.
use crate::atmega328p_bus::{kept, Registers};

/// Distance of `PINx` from the first register of a port.
pub const PIN: u16 = 0;
/// Of `DDRx`.
pub const DDR: u16 = 1;
/// Of `PORTx`.
pub const PORT: u16 = 2;

/// What a device of the chip decides for some pins. A bit for each pin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Override {
    /// The pins for which it decides.
    pub pins: u8,
    /// And what.
    pub to: u8,
}

impl Override {
    /// What holds where the port alone would have `own`.
    const fn of(self, own: u8) -> u8 {
        own & !self.pins | self.to & self.pins
    }
}

/// What the devices of the chip decide in place of the registers (§14.3, Table 14-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Overrides {
    /// PUOE and PUOV: whether a pull-up is on.
    pub pull_ups: Override,
    /// DDOE and DDOV: whether the chip drives the pin.
    pub directions: Override,
    /// PVOE and PVOV: the level that it drives.
    pub values: Override,
    /// DIEOE and DIEOV: whether the digital input is on.
    pub inputs: Override,
}

/// What is connected to the pins outside the chip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outside {
    /// The pins that something outside drives.
    pub driven: u8,
    /// Those of them that it drives high.
    pub high: u8,
}

/// The port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Port {
    /// The pins that it has.
    pins: u8,
    /// Those that the chip needs for its clock or its reset.
    taken: u8,
    directions: u8,
    values: u8,
    /// `DDR` and `PORT` as the pins have them.
    shown: (u8, u8),
    /// `PIN`, behind the synchronizer.
    seen: u8,
    /// PUD.
    is_without_pull_ups: bool,
    /// The chip sleeps deeply enough to switch its inputs off.
    is_clamped: bool,
    overrides: Overrides,
    outside: Outside,
}

impl Port {
    /// A port with these pins, after a reset.
    #[must_use]
    pub fn new(pins: u8) -> Self {
        Self {
            pins,
            ..Self::default()
        }
    }

    /// A reset of the chip: no pin is driven or pulled from now on, even without a clock. What the owner has said of the
    /// pins stays.
    pub fn reset(&mut self) {
        (self.directions, self.values) = (0, 0);
        (self.shown, self.seen) = ((0, 0), 0);
    }

    /// Let `cycles` cycles of the clock for the devices pass. A store before that belongs to the first of them.
    pub fn advance(&mut self, cycles: u64) {
        if cycles > 0 {
            self.seen = self.inputs();
            self.shown = (self.directions, self.values);
        }
        if cycles > 1 {
            self.seen = self.inputs();
        }
    }

    /// PUD in `MCUCR`: whether every pull-up is off.
    pub fn switch_pull_ups_off(&mut self, is_off: bool) {
        self.is_without_pull_ups = is_off;
    }

    /// Whether the chip sleeps in power-down, power-save or standby, which switches the inputs off.
    pub fn clamp(&mut self, is_clamped: bool) {
        self.is_clamped = is_clamped;
    }

    /// The pins that the chip needs for its clock or its reset. The port does not have them.
    pub fn take(&mut self, pins: u8) {
        self.taken = pins;
    }

    /// What the devices of the chip decide for the pins from now on.
    pub fn set_overrides(&mut self, overrides: Overrides) {
        self.overrides = overrides;
    }

    /// What is connected outside from now on.
    pub fn connect(&mut self, outside: Outside) {
        self.outside = outside;
    }

    /// `PORTx` as it is written. Some overrides depend on it.
    #[must_use]
    pub const fn values(&self) -> u8 {
        self.values
    }

    /// The pins that the chip drives.
    #[must_use]
    pub const fn driven(&self) -> u8 {
        self.overrides.directions.of(self.shown.0) & self.own()
    }

    /// The pins with a pull-up that is on.
    #[must_use]
    pub const fn pulled(&self) -> u8 {
        let (directions, values) = self.shown;
        let asked = if self.is_without_pull_ups {
            0
        } else {
            !directions & values
        };
        self.overrides.pull_ups.of(asked) & self.own()
    }

    /// How the pins stand.
    #[must_use]
    pub const fn levels(&self) -> u8 {
        let (driven, outside) = (self.driven(), self.outside.driven);
        let chip = driven & self.overrides.values.of(self.shown.1);
        let others = !driven & outside & self.outside.high;
        chip | others | self.pulled() & !driven & !outside
    }

    /// What the devices of the chip see of the pins, before the synchronizer.
    #[must_use]
    pub const fn inputs(&self) -> u8 {
        let on = if self.is_clamped { 0 } else { u8::MAX };
        self.levels() & self.overrides.inputs.of(on) & self.own()
    }

    /// The pins of the port that nothing drives and nothing pulls.
    #[must_use]
    pub const fn floating(&self) -> u8 {
        self.own() & !(self.driven() | self.outside.driven | self.pulled())
    }

    /// The pins that something outside drives against the chip.
    #[must_use]
    pub const fn fights(&self) -> u8 {
        self.driven() & self.outside.driven & (self.levels() ^ self.outside.high)
    }

    /// The pins that the port has now.
    const fn own(&self) -> u8 {
        self.pins & !self.taken
    }
}

impl Registers for Port {
    fn read(&mut self, at: u16) -> Option<u8> {
        let register = match at {
            PIN => self.seen,
            DDR => self.directions,
            PORT => self.values,
            _ => return None,
        };
        Some(register & self.own())
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        match at {
            PIN => self.values ^= data & bits & self.pins,
            DDR => self.directions = kept(self.directions, data, bits) & self.pins,
            PORT => self.values = kept(self.values, data, bits) & self.pins,
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
