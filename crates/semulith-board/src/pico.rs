//! `pico-lab-v0`: the Raspberry Pi Pico, with the RP2040 (`MCU-RP2040.4`).
//!
//! The board's data sheet gives what is around the chip: a crystal of 12 MHz, a flash memory of 2 MiB (a Winbond W25Q16JV), a light at
//! pin 25, a button at the line that selects the flash memory, the supply's mode at pin 23, and at pin 24 whether USB gives power.
//! The laboratory puts one thing beside it: a terminal at pins 0 and 1, where the maker's programs have their first serial port.
//!
//! A second thing can be put beside it: a computer at the USB cable ([`crate::usb_host`]), with a terminal program that opens the serial port
//! which many programs have there.
//!
//! There is no converter, so what the board does with one is not here.

pub(crate) mod outside;

use crate::flash::Flash;
use crate::light::Light;
use crate::rp2040::{rom, Made, Rp2040};
use crate::serial_line::Line;
use crate::usb_host::Computer;
use outside::{Outside, FROM_TERMINAL};
use semulith_armv6m::Step;
use semulith_core::env::ContractViolation;

/// Where the flash memory begins for a program, and where its program begins behind the second stage.
pub const FLASH: u32 = 0x1000_0000;
/// The size of the flash memory.
pub const FLASH_SIZE: usize = 2 << 20;
/// How many bytes the boot program reads as the second stage.
pub const SECOND_STAGE: usize = 256;

/// The interrupts of the chip that a character at that pin can raise.
const PINS_CHANGE: u32 = 13;
const PORT_HAS_ONE: u32 = 20;
/// The ring oscillator of this laboratory's chip with eight stages of the lowest drive: 6.5 MHz for the chip after its divider, as the data
/// sheet has it for a usual one.
const RING: u64 = 104_000_000;
const CRYSTAL: u64 = 12_000_000;

/// The checksum of a second stage (data sheet of the chip, §2.8.1.3.1).
#[must_use]
pub fn checksum(bytes: &[u8]) -> u32 {
    let bit = |sum: u32| sum << 1 ^ if sum >> 31 != 0 { 0x04C1_1DB7 } else { 0 };
    bytes.iter().fold(!0, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte) << 24, |sum, _| bit(sum))
    })
}

/// A program does not fit into the board's flash memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoMemory;

/// The board, with the chip on it.
#[derive(Clone, Debug)]
pub struct Pico {
    chip: Rp2040,
    outside: Outside,
}

impl Pico {
    /// The board when power is applied, with an empty flash memory. `boot` is what the chip's boot ROM holds, or `None` for the project's own
    /// boot program. The terminal sends `serial_input`, from when the chip listens at pin 1.
    #[must_use]
    pub fn new(boot: Option<Vec<u8>>, serial_input: &[u8]) -> Self {
        Self {
            chip: Rp2040::new(Made {
                rom: boot.unwrap_or_else(|| rom::own().bytes),
                ring: RING,
                crystal: Some(CRYSTAL),
                clocks_in: [None; 2],
            }),
            outside: Outside::new(FLASH_SIZE, serial_input),
        }
    }

    /// Write `image` into the flash memory before the run. The address is that of a program.
    ///
    /// # Errors
    /// [`NoMemory`], with nothing written.
    pub fn load_image(&mut self, addr: u32, image: &[u8]) -> Result<(), NoMemory> {
        let at = addr.checked_sub(FLASH).ok_or(NoMemory)?;
        let is_there = self.outside.flash.put(at as usize, image);
        is_there.then_some(()).ok_or(NoMemory)
    }

    /// One step of the chip: [`Rp2040::step`].
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step(&mut self) -> Result<Option<(usize, Step)>, ContractViolation> {
        self.outside.listens = self.chip.hears(FROM_TERMINAL as usize);
        self.chip.step(&mut self.outside)
    }

    /// Nothing but a button can make the board do anything again.
    #[must_use]
    pub fn rests(&self) -> bool {
        if self.outside.computer.is_some() && self.chip.answers_a_computer() {
            return false;
        }
        self.outside.is_silent() && self.chip.rests()
    }

    /// Whether a character of the terminal could make a processor go on that sleeps: the program listens to the interrupt of the serial port or
    /// of the pins.
    #[must_use]
    pub fn answers_a_key(&self) -> bool {
        self.outside.listens
            && [PINS_CHANGE, PORT_HAS_ONE]
                .iter()
                .any(|line| self.chip.listens_to(*line))
    }

    /// The word behind the first 252 bytes of the flash memory, and their checksum. The boot program starts them if the two are the same.
    #[must_use]
    pub fn second_stage(&self) -> [u32; 2] {
        let (stage, rest) = self.outside.flash.bytes().split_at(SECOND_STAGE - 4);
        let has = u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]);
        [has, checksum(stage)]
    }

    /// The chip, to look at.
    #[must_use]
    pub fn chip(&self) -> &Rp2040 {
        &self.chip
    }

    /// Hold the button down, or let it go. A chip that begins while it is down does not read its flash memory.
    pub fn press_button(&mut self, is_down: bool) {
        self.outside.is_pressed = is_down;
    }

    /// Connect the pin `RUN` to ground, or let it go. The board has no button there.
    pub fn hold(&mut self, is_held: bool) {
        self.chip.set_run(!is_held);
    }

    /// The flash memory, for what it holds and what it did not answer.
    #[must_use]
    pub fn flash(&self) -> &Flash {
        &self.outside.flash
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

    /// Put a computer at the other end of the cable, with a terminal program that waits for a serial port.
    pub fn plug_in(&mut self) {
        self.outside.computer.get_or_insert_default();
    }

    /// Pull the cable out. The board goes on: it has power from elsewhere too.
    pub fn pull_out(&mut self) {
        self.outside.computer = None;
    }

    /// The computer at the cable, if one is there.
    #[must_use]
    pub const fn computer(&self) -> Option<&Computer> {
        self.outside.computer.as_ref()
    }

    /// The user types characters on that computer.
    pub fn type_there(&mut self, characters: &[u8]) {
        if let Some(computer) = &mut self.outside.computer {
            computer.type_in(characters);
        }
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
