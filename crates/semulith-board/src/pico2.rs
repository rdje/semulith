//! `pico-2-lab-v0`: the Raspberry Pi Pico 2, with the RP2350 and its two RISC-V processors (`MCU-RP2350.4`).
//!
//! The board's data sheet gives what is around the chip: a crystal of 12 MHz, a flash memory of 4 MiB (a Winbond W25Q32RV), a light at pin 25,
//! a button at the line that selects the flash memory, the supply's mode at pin 23, and at pin 24 whether USB gives power. All but the size of
//! the memory is as on the first Pico, so both have it from one place. The laboratory puts the same thing beside it: a terminal at pins 0
//! and 1, where the maker's programs have their first serial port.
//!
//! The project does not have the data sheet of that memory. The model has the commands of its family, as for the first Pico.
//!
//! The chip can also begin with two Arm processors. They have no model here, so this board has only the two for RISC-V, as if the chip had been
//! told to begin with them. There is no USB and no converter.

use crate::flash::Flash;
use crate::light::Light;
use crate::pico::outside::{Outside, FROM_TERMINAL};
pub use crate::pico::{NoMemory, FLASH};
use crate::rp2350::{rom, Made, Rp2350};
use crate::rp2350_sys::Package;
use crate::serial_line::Line;
use semulith_core::exec_rv64gc::HartObserver;
use semulith_core::outcome::ModelError;

/// The size of the flash memory.
pub const FLASH_SIZE: usize = 4 << 20;

/// The interrupts of the chip that a character at the terminal's pin can raise.
const PINS_CHANGE: u32 = 21;
const PORT_HAS_ONE: u32 = 33;

/// The ring oscillator of this laboratory's chip with eight stages of the lowest drive. With the drives and the divider of a reset that is
/// 11 MHz for the chip, as the data sheet has it for a usual one (§8.3).
const RING: u64 = 76_312_500;
const CRYSTAL: u64 = 12_000_000;

/// Where the boot program stays if there is no program that it can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays {
    /// The flash memory has nothing to run, or the button is down. A real chip shows itself as a drive on USB there.
    ForUsb,
    /// The program is for the Arm processors. A real chip begins again with those there.
    ForArm,
}

/// The board, with the chip on it.
#[derive(Clone, Debug)]
pub struct Pico2 {
    chip: Rp2350,
    outside: Outside,
    /// Where the boot program stays, for each reason.
    places: [(u64, Stays); 2],
}

impl Pico2 {
    /// The board when power is applied, with an empty flash memory and the project's own boot program. The terminal sends `serial_input`,
    /// from when the chip listens at pin 1.
    ///
    /// # Panics
    /// Never: the boot program has both places.
    #[must_use]
    pub fn new(serial_input: &[u8]) -> Self {
        let boot = rom::own();
        let place = |name: &str, why| {
            let at = boot.value(name).expect("the boot program has it");
            (u64::from(at), why)
        };
        Self {
            places: [place("usb", Stays::ForUsb), place("arm", Stays::ForArm)],
            chip: Rp2350::new(Made {
                rom: boot.bytes,
                package: Package::Qfn60,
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

    /// One step of the chip: [`Rp2350::step`].
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step(&mut self, seen: &mut dyn HartObserver) -> Result<Option<usize>, ModelError> {
        self.outside.listens = self.chip.hears(FROM_TERMINAL as usize);
        self.chip.step(&mut self.outside, seen)
    }

    /// Nothing but a button can make the board do anything again.
    #[must_use]
    pub fn rests(&self) -> bool {
        self.outside.is_silent() && self.chip.rests()
    }

    /// Why the boot program stays where it is, if it does.
    #[must_use]
    pub fn stays(&self) -> Option<Stays> {
        let pc = self.chip.hart(0).pc();
        let place = self.places.iter().find(|(place, _)| *place == pc);
        place.map(|(_, why)| *why)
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

    /// The chip, to look at.
    #[must_use]
    pub fn chip(&self) -> &Rp2350 {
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
