//! `pico-lab-v0`: the Raspberry Pi Pico, with the RP2040 (`MCU-RP2040.4`).
//!
//! The board's data sheet gives what is around the chip: a crystal of 12 MHz, a flash memory of 2 MiB (a Winbond W25Q16JV), a light at
//! pin 25, a button at the line that selects the flash memory, the supply's mode at pin 23, and at pin 24 whether USB gives power.
//! The laboratory puts one thing beside it: a terminal at pins 0 and 1, where the maker's programs have their first serial port.
//!
//! There is no USB and no converter, so what the board does with them is not here.

pub mod line;

use crate::flash::{self, Flash};
use crate::rp2040::pins::Levels;
use crate::rp2040::{rom, Around, Made, Rp2040};
use crate::rp2040_pads::Outside as Hangs;
use crate::spi::Wires;
use line::{Line, Time};
use semulith_armv6m::Step;
use semulith_core::env::ContractViolation;

/// Where the flash memory begins for a program, and where its program begins behind the second stage.
pub const FLASH: u32 = 0x1000_0000;
/// The size of the flash memory.
pub const FLASH_SIZE: usize = 2 << 20;
/// How many bytes the boot program reads as the second stage.
pub const SECOND_STAGE: usize = 256;

/// The terminal's rate in bits a second, and the pins of the chip that it is wired to.
const RATE: u64 = 115_200;
const TO_TERMINAL: u32 = 0;
const FROM_TERMINAL: u32 = 1;
/// The light. It is on while its pin is high.
const LIGHT: u32 = 25;
/// The interrupts of the chip that a character at that pin can raise.
const PINS_CHANGE: u32 = 13;
const PORT_HAS_ONE: u32 = 20;
/// The mode of the supply, which a resistor pulls low, and whether USB gives power, which it does here.
const SUPPLY_MODE: u32 = 23;
const HAS_USB_POWER: u32 = 24;

/// The ring oscillator of this laboratory's chip with eight stages of the lowest drive: 6.5 MHz for the chip after its divider, as the data
/// sheet has it for a usual one.
const RING: u64 = 104_000_000;
const CRYSTAL: u64 = 12_000_000;

/// What the outside does all the time.
const FIXED: Levels = Levels {
    driven: 1 << FROM_TERMINAL | 1 << HAS_USB_POWER,
    // The terminal's input is high while nobody drives it.
    pulled: 1 << TO_TERMINAL | 1 << SUPPLY_MODE,
    high: 1 << TO_TERMINAL | 1 << HAS_USB_POWER,
};

/// The light, as a run leaves it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Light {
    /// It is on.
    pub is_on: bool,
    /// How often it has gone on.
    pub times: u64,
    /// For how many picoseconds it has been on.
    pub lasted: u64,
    since: u64,
}

/// What is around the chip on this board.
#[derive(Clone, Debug)]
struct Outside {
    flash: Flash,
    is_pressed: bool,
    terminal: Line,
    /// The chip reads what the terminal sends.
    listens: bool,
    light: Light,
    time: Time,
}

impl Around for Outside {
    fn flash(&mut self) -> &mut dyn Wires {
        &mut self.flash
    }

    fn on_select(&mut self) -> Hangs {
        if self.is_pressed {
            Hangs::Pulled(false)
        } else {
            Hangs::Open
        }
    }

    fn pins(&mut self, ours: Levels) -> Levels {
        let now = self.time.now();
        // While the chip does not drive the line, the terminal keeps it high.
        let is_high = (ours.high | !ours.driven) >> TO_TERMINAL & 1 != 0;
        self.terminal.has(now, is_high);
        let light = &mut self.light;
        let is_on = (ours.driven & ours.high) >> LIGHT & 1 != 0;
        if light.is_on {
            light.lasted += now - light.since;
        }
        light.times += u64::from(is_on && !light.is_on);
        (light.is_on, light.since) = (is_on, now);
        let gives = self.terminal.gives(now, self.listens);
        Levels {
            high: FIXED.high | u32::from(gives) << FROM_TERMINAL,
            ..FIXED
        }
    }

    fn passes(&mut self, cycles: u64, hz: u64) {
        self.time.passes(cycles, hz);
        for _ in 0..cycles {
            self.flash.passes(hz);
        }
    }
}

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
        let mut terminal = Line::new(RATE);
        terminal.sends(serial_input);
        Self {
            chip: Rp2040::new(Made {
                rom: boot.unwrap_or_else(|| rom::own().bytes),
                ring: RING,
                crystal: Some(CRYSTAL),
                clocks_in: [None; 2],
            }),
            outside: Outside {
                flash: Flash::of(flash::Part {
                    size: FLASH_SIZE,
                    goes_on: true,
                    has_second_status: true,
                }),
                is_pressed: false,
                terminal,
                listens: false,
                light: Light::default(),
                time: Time::default(),
            },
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
        let terminal = &self.outside.terminal;
        let is_silent = !terminal.is_busy() && (terminal.left() == 0 || !self.outside.listens);
        is_silent && self.chip.rests()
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
