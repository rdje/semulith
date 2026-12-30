//! `uno-r3-lab-v0`: the Arduino UNO R3, with the ATmega328P (`MCU-AVR.4`).
//!
//! The board's circuit diagram gives what is around the chip: a resonator of 16 MHz, a supply of 5 V, a yellow light behind an amplifier at
//! the pin 13 of the board, a button at the pin RESET, and a second chip that makes a USB port of the pins 0 and 1. The laboratory puts a
//! terminal in the place of that second chip, and says how the first one was set up when the board was made ([`FUSES`], [`LOCK`]).
//!
//! The maker's boot loader is not held here. In its place is an own program of one instruction, a jump to the address 0. So a program begins
//! as on the real board, but nobody can send a new one over the serial line, unless the owner brings a boot loader.

use crate::atmega328p::pins::{Levels, B, D, RESET};
use crate::atmega328p::{Analog, Around, Atmega328p, Made};
use crate::atmega328p_clock::Fuses;
use crate::light::Light;
use crate::serial_line::{Line, Time};
use semulith_avr::Step;

/// The chip's memories for a program and for what it keeps, in bytes.
pub const PROGRAM: usize = 0x8000;
/// Its EEPROM.
pub const EEPROM: usize = 0x400;
/// Where the boot loader's section begins: the last 512 bytes.
pub const BOOT: usize = 0x7E00;

/// As the maker's tools set up a chip for this board: a crystal with the longest start, a boot loader of 512 bytes that begins first, and a
/// reset when the supply is under 2.7 V.
pub const FUSES: Fuses = Fuses {
    low: 0xFF,
    high: 0xDE,
    extended: 0xFD,
};
/// No program can write the boot loader's section, and one outside cannot read it.
pub const LOCK: u8 = 0xCF;

/// `jmp 0`
const TO_THE_PROGRAM: [u8; 4] = [0x0C, 0x94, 0x00, 0x00];

const RESONATOR: u64 = 16_000_000;
const SUPPLY: u32 = 5_000;
/// The terminal is at the pins 0 and 1 of the board, and the light at 13.
const FROM_TERMINAL: u32 = D;
const TO_TERMINAL: u32 = D + 1;
const LIGHT: u32 = B + 5;

/// What is around the chip on this board.
#[derive(Clone, Debug)]
struct Outside {
    terminal: Line,
    /// The chip reads what the terminal sends.
    listens: bool,
    light: Light,
    is_pressed: bool,
    /// The voltages at A0 to A5, in microvolts, if somebody gives one.
    analog: [Option<u32>; 6],
    time: Time,
}

impl Around for Outside {
    fn pins(&mut self, ours: Levels) -> Levels {
        let now = self.time.now();
        let is_high = |pin: u32| ours.high >> pin & 1 != 0;
        let drives = |pin: u32| ours.driven >> pin & 1 != 0;
        // While the chip does not drive the line, the terminal keeps it high.
        self.terminal
            .has(now, is_high(TO_TERMINAL) || !drives(TO_TERMINAL));
        // The amplifier follows the pin, also if only the chip's resistor pulls it up.
        self.light.shows(now, is_high(LIGHT));
        let mut levels = Levels::default();
        // Between the two chips is a resistor: whatever the first one drives is stronger.
        let gives = self.terminal.gives(now, self.listens);
        if !drives(FROM_TERMINAL) {
            levels.driven |= 1 << FROM_TERMINAL;
            levels.high |= u32::from(gives) << FROM_TERMINAL;
        }
        if self.is_pressed {
            levels.driven |= RESET;
        }
        levels
    }

    fn volts(&mut self, pin: Analog) -> Option<u32> {
        match pin {
            Analog::Channel(channel) => self.analog.get(channel).copied().flatten(),
            // Only a capacitor hangs at AREF.
            _ => None,
        }
    }

    fn passes(&mut self, cycles: u64, hz: u64) {
        self.time.passes(cycles, hz);
    }
}

/// The board, with the chip on it.
#[derive(Clone, Debug)]
pub struct Uno {
    chip: Atmega328p,
    outside: Outside,
    has_boot_loader: bool,
}

impl Uno {
    /// The board when power is applied. `program` is the program memory from address 0 on, `eeprom` what the EEPROM holds, and what is not given
    /// is erased. The terminal has this rate in bits a second, and sends `serial_input` from when the chip listens.
    ///
    /// # Panics
    /// If one of the two is too long for its memory.
    #[must_use]
    pub fn new(mut program: Vec<u8>, eeprom: Vec<u8>, rate: u64, serial_input: &[u8]) -> Self {
        program.resize(PROGRAM.max(program.len()), 0xFF);
        let has_boot_loader = program[BOOT..].iter().any(|byte| *byte != 0xFF);
        if !has_boot_loader {
            program[BOOT..BOOT + TO_THE_PROGRAM.len()].copy_from_slice(&TO_THE_PROGRAM);
        }
        let mut chip = Atmega328p::new(&Made {
            program,
            eeprom,
            fuses: FUSES,
            lock: LOCK,
            calibration: 0x80,
            clock: Some(RESONATOR),
            watch_crystal: None,
        });
        chip.set_supply(SUPPLY);
        let mut terminal = Line::new(rate);
        terminal.sends(serial_input);
        Self {
            chip,
            outside: Outside {
                terminal,
                listens: false,
                light: Light::default(),
                is_pressed: false,
                analog: [None; 6],
                time: Time::default(),
            },
            has_boot_loader,
        }
    }

    /// The owner's program came with something in the place of the boot loader, and the chip begins there.
    #[must_use]
    pub fn has_boot_loader(&self) -> bool {
        self.has_boot_loader
    }

    /// One step of the chip: [`Atmega328p::step`].
    pub fn step(&mut self) -> Option<Step> {
        self.outside.listens = self.chip.hears();
        self.chip.step(&mut self.outside)
    }

    /// Nothing but the button can make the board do anything again.
    #[must_use]
    pub fn rests(&self) -> bool {
        self.chip.rests() && !self.outside.terminal.is_busy()
    }

    /// The chip, to look at.
    #[must_use]
    pub fn chip(&self) -> &Atmega328p {
        &self.chip
    }

    /// Hold the button down, or let it go. While it is down, the chip is in its reset.
    pub fn press_button(&mut self, is_down: bool) {
        self.outside.is_pressed = is_down;
    }

    /// The voltage at one of the pins A0 to A5 from now on, in microvolts, or nothing there.
    ///
    /// # Panics
    /// If there is no such pin.
    pub fn give_volts(&mut self, pin: usize, microvolts: Option<u32>) {
        self.outside.analog[pin] = microvolts;
    }

    /// The terminal, for what it has read and what it has not sent.
    #[must_use]
    pub fn terminal(&self) -> &Line {
        &self.outside.terminal
    }

    /// The terminal sends `characters` too, after what it still has to send.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.outside.terminal.sends(characters);
    }

    /// The light.
    #[must_use]
    pub fn light(&self) -> Light {
        self.outside.light
    }

    /// The picoseconds since power was applied.
    #[must_use]
    pub fn time(&self) -> u64 {
        self.outside.time.now()
    }
}

#[cfg(test)]
mod tests;
