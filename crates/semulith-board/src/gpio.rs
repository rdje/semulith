//! The pins of the FE310-G002 (manual v1p7, §17), unit `sifive-gpio-lab-v0`: 32 pins that a program drives,
//! reads and is interrupted by, or gives to a device of the chip.
//!
//! A pin has two sides. Whoever composes the chip says what comes from outside ([`Gpio::outside`]) and what the
//! chip's devices want at the pins that they are given ([`Gpio::function`]), and asks what the pins carry
//! ([`Gpio::pins`]), what the devices see there ([`Gpio::value`]) and which pins interrupt
//! ([`Gpio::interrupts`]).
//!
//! The manual leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `RESERVED`, `INPUT-VAL-WRITE`: such a place reads 0, and a write to it or to `input_val` is ignored.
//!   [`Gpio::off_map`] counts these accesses.
//! - `FLOATING`: a pin that nothing drives and nothing pulls up is 0.
//! - `CONFLICT`: where the chip and something outside drive a pin to different levels, the chip's level counts.
//!   [`Gpio::fights`] names such pins.
//! - `SYNC`: a level is seen as soon as it is there, and there is no pulse too short to be seen.
//! - `IOF-SIGNALS`: a [`Function`] says itself what it controls.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the pins' values.
pub const INPUT_VAL: u64 = 0x00;
/// Offset of the bits that let a pin's level in.
pub const INPUT_EN: u64 = 0x04;
/// Offset of the bits that make a pin an output.
pub const OUTPUT_EN: u64 = 0x08;
/// Offset of the levels that a program drives.
pub const OUTPUT_VAL: u64 = 0x0C;
/// Offset of the bits that switch the pull-ups on.
pub const PUE: u64 = 0x10;
/// Offset of the drive strengths.
pub const DS: u64 = 0x14;
/// Offset of the first of four pairs, for a rise, a fall, a high and a low level: enabled, then pending.
pub const RISE_IE: u64 = 0x18;
/// Offset of the last register of the four pairs.
pub const LOW_IP: u64 = 0x34;
/// Offset of the bits that give a pin to a device of the chip.
pub const IOF_EN: u64 = 0x38;
/// Offset of the choice between a pin's two devices.
pub const IOF_SEL: u64 = 0x3C;
/// Offset of the bits that invert an output.
pub const OUT_XOR: u64 = 0x40;

/// The pins that have a first and those that have a second function (Table 53).
pub const HAS_FUNCTION: [u32; 2] = [0xFC87_37FC, 0x0078_3C0F];

/// One signal of all pins, as far as a function controls it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Control {
    /// The pins at which the function controls this signal. The registers have it at all others.
    pub pins: u32,
    /// Its value there.
    pub value: u32,
}

carried!(Control { pins, value });

impl Control {
    fn over(self, software: u32) -> u32 {
        software & !self.pins | self.value & self.pins
    }
}

/// What the devices behind the first or the second function want at the pins that are given to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Function {
    /// The level that a pin is driven to.
    pub output: Control,
    /// Whether it is driven.
    pub output_en: Control,
    /// Whether its level is let in.
    pub input_en: Control,
    /// Whether it is pulled up.
    pub pue: Control,
}

carried!(Function {
    output,
    output_en,
    input_en,
    pue
});

/// The block: its registers and what is at its pins from both sides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gpio {
    /// The registers in the order of their offsets. The first, `input_val`, stays 0: [`Gpio::value`] has it.
    registers: [u32; 17],
    /// The pins' values behind the input gate, which `input_val` reads.
    value: u32,
    functions: [Function; 2],
    outside: Control,
    off_map: u64,
}

carried!(Gpio {
    registers,
    value,
    functions,
    outside,
    off_map
});

impl Gpio {
    /// A block after a reset, with nothing connected.
    #[must_use]
    pub fn new() -> Self {
        let mut gpio = Self::default();
        gpio.settle();
        gpio
    }

    /// The reset that the chip gives its devices (Table 52). What is outside and what the devices want stays.
    pub fn reset(&mut self) {
        self.registers = [0; 17];
        self.value = 0;
        self.settle();
    }

    /// Say what drives the pins from outside, and to which levels.
    pub fn outside(&mut self, outside: Control) {
        self.outside = outside;
        self.settle();
    }

    /// Say what the devices behind the first (0) or the second (1) function want.
    pub fn function(&mut self, which: usize, function: Function) {
        self.functions[which] = function;
        self.settle();
    }

    /// The pins that the chip drives, with their levels.
    #[must_use]
    pub fn pins(&self) -> Control {
        let pins = self.signal(OUTPUT_EN, |function| function.output_en);
        let output = self.signal(OUTPUT_VAL, |function| function.output);
        let value = (output ^ self.at(OUT_XOR)) & pins;
        Control { pins, value }
    }

    /// The value of each pin that is let in, which the chip's devices see too.
    #[must_use]
    pub fn value(&self) -> u32 {
        self.value
    }

    /// The pins that interrupt.
    #[must_use]
    pub fn interrupts(&self) -> u32 {
        let pairs = (RISE_IE..LOW_IP).step_by(8);
        pairs.fold(0, |pins, ie| pins | self.at(ie) & self.at(ie + 4))
    }

    /// The pins that the chip and something outside drive to different levels.
    #[must_use]
    pub fn fights(&self) -> u32 {
        let ours = self.pins();
        ours.pins & self.outside.pins & (ours.value ^ self.outside.value)
    }

    /// Accesses to a place where nothing is to be read or written, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    fn at(&self, offset: u64) -> u32 {
        self.registers[offset as usize / 4]
    }

    /// Whether pin `number` is given to the devices behind the first (0) or the second (1) function.
    #[must_use]
    pub fn is_given(&self, number: u32, which: usize) -> bool {
        let chosen = self.at(IOF_SEL) >> number & 1 == which as u32;
        self.at(IOF_EN) & HAS_FUNCTION[which] & 1 << number != 0 && chosen
    }

    /// One signal of the pins: from its register, or from the function that the pin is given to.
    fn signal(&self, register: u64, of: impl Fn(&Function) -> Control) -> u32 {
        let mut signal = self.at(register);
        for (which, function) in self.functions.iter().enumerate() {
            let chosen = if which == 0 {
                !self.at(IOF_SEL)
            } else {
                self.at(IOF_SEL)
            };
            let given = self.at(IOF_EN) & chosen & HAS_FUNCTION[which];
            let mut control = of(function);
            control.pins &= given;
            signal = control.over(signal);
        }
        signal
    }

    /// Work out the values of the pins, and what becomes pending with them (Figure 9).
    fn settle(&mut self) {
        let pulled_up = self.signal(PUE, |function| function.pue);
        let level = self.pins().over(self.outside.over(pulled_up));
        let value = level & self.signal(INPUT_EN, |function| function.input_en);
        let before = std::mem::replace(&mut self.value, value);
        for (pair, happens) in [value & !before, before & !value, value, !value]
            .into_iter()
            .enumerate()
        {
            self.registers[RISE_IE as usize / 4 + 2 * pair + 1] |= happens;
        }
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        one_word(offset, width)?;
        let value = match offset {
            INPUT_VAL => self.value,
            INPUT_EN..=OUT_XOR => self.at(offset),
            _ => {
                self.off_map += 1;
                0
            }
        };
        Ok(value.into())
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Gpio::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        one_word(offset, width)?;
        let data = data as u32;
        if !(INPUT_EN..=OUT_XOR).contains(&offset) {
            self.off_map += 1;
            return Ok(());
        }
        let is_pending = (RISE_IE..=LOW_IP).contains(&offset) && offset % 8 == 4;
        let register = &mut self.registers[offset as usize / 4];
        *register = if is_pending { *register & !data } else { data };
        self.settle();
        Ok(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
