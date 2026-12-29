//! `hifive1b-lab-v0`: the HiFive1 Rev B, `SiFive`'s board for the FE310-G002 (`MCU-FE310.4`).
//!
//! The board's schematic (revision B01) gives what is around the chip: a crystal of 16 MHz, an oscillator of
//! 32.768 kHz that a grounded pin selects as the slow clock, a flash memory of 32 Mbit, three lights between the
//! supply and pins 19, 21 and 22, two buttons, and a serial port that goes to a terminal over USB. The radio module
//! is not modelled.
use crate::fe310::{map, Around, Character, Fe310, Made};
use crate::flash::{self, Flash};
use crate::gpio::Control;
use crate::spi::Wires;
use crate::{aon, bus, prci};
use semulith_core::exec_rv64gc::{HartObserver, NoHartObserver};
use semulith_core::outcome::ModelError;
use semulith_core::state_e31::ArchitecturalState;
use std::collections::VecDeque;

/// The first instruction of the board's boot program and of the user's program (getting started guide, §9.1).
pub const BOOT_PROGRAM: u64 = 0x2000_0000;
/// Where the user's program begins.
pub const PROGRAM: u64 = 0x2001_0000;

/// The terminal's rate in bits a second (getting started guide, §6.2.1).
const BAUD: u64 = 115_200;

/// The pins of the lights (schematic, sheet 3). A light is on while its pin is low.
const LIGHTS: [(&str, u32); 3] = [("green", 19), ("blue", 21), ("red", 22)];
/// The pin that the terminal's line comes to.
const TERMINAL_PIN: u32 = 16;

/// The ring oscillators of this laboratory's chip. A real chip's are its own; the manual gives the middle of the range.
fn ring(at_the_middle: u32, step: u32) -> [u32; 32] {
    std::array::from_fn(|trim| at_the_middle - 16 * step + trim as u32 * step)
}

/// The trim at which the laboratory's fast ring oscillator comes to 72 MHz, which the factory writes down.
const TRIM: u32 = 19;

/// What the factory writes into the memory that is programmed once (data sheet v1p2, Table 5.1).
fn factory() -> Vec<u8> {
    let mut words = vec![0_u32; crate::otp::SIZE / 4];
    words[0] = 0x7F50_106F;
    words[2043] = TRIM;
    words[2044] = 1;
    words[2045..].copy_from_slice(&[0x0000_000F, 0x2000_02B7, 0x0002_8067]);
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// The laboratory's boot program: `lui t0, 0x20010` and `jr t0`. The board's own one does more before it jumps there.
const BOOT: [u32; 2] = [0x2001_02B7, 0x0002_8067];

/// Whether a receiver reads a frame of ten bits right: it samples each bit in the middle of where it takes it to be, and
/// the last sample still lies in the last bit. A bit lasts `sent` at the sender and `taken` at the receiver.
fn is_read(sent: u128, taken: u128) -> bool {
    18 * sent < 19 * taken && 19 * taken < 20 * sent
}

/// The other end of the serial port.
#[derive(Clone, Debug, Default)]
struct Terminal {
    /// What has not arrived. The first of them is on the line while the port listens.
    recorded: VecDeque<u8>,
    /// How much of its frame has passed: bits, in parts of a cycle of `hz`.
    part: u64,
    hz: u64,
    heard: Vec<u8>,
    /// Characters that came at a rate at which the terminal reads something else, and the last such rate.
    misheard: u64,
    wrong_rate: u64,
    /// Characters of the terminal that the port could not read, for the same reason.
    unread: u64,
}

/// What is around the chip on this board.
#[derive(Clone, Debug)]
struct Outside {
    flash: Flash,
    terminal: Terminal,
    /// The lights that are on, how often each has gone on, and for how many steps it has been on.
    lit: u32,
    lightings: [u64; 3],
    lit_for: [u64; 3],
}

impl Around for Outside {
    fn flash(&mut self) -> &mut impl Wires {
        &mut self.flash
    }

    fn pins(&mut self, ours: Control) -> Control {
        let mut lit = 0;
        for (which, (_, pin)) in LIGHTS.iter().enumerate() {
            if ours.pins >> pin & 1 != 0 && ours.value >> pin & 1 == 0 {
                lit |= 1 << which;
                self.lit_for[which] += 1;
                self.lightings[which] += u64::from(self.lit >> which & 1 == 0);
            }
        }
        self.lit = lit;
        // The terminal's line is at rest between characters, which arrive whole.
        let pin = 1 << TERMINAL_PIN;
        Control {
            pins: pin,
            value: pin,
        }
    }

    fn hear(&mut self, character: Character) {
        let Character {
            port,
            byte,
            bit,
            hz,
        } = character;
        // The second port goes to the connectors, where nothing listens.
        if port != 0 {
            return;
        }
        if is_read(u128::from(bit) * u128::from(BAUD), hz.into()) {
            self.terminal.heard.push(byte);
        } else {
            self.terminal.misheard += 1;
            self.terminal.wrong_rate = hz / bit;
        }
    }

    fn speak(&mut self, hz: u64, bit: u64) -> Option<u8> {
        let terminal = &mut self.terminal;
        if terminal.recorded.is_empty() {
            return None;
        }
        if terminal.hz != hz {
            // The part of the frame that has passed stays that part.
            let part = u128::from(terminal.part) * u128::from(hz) / u128::from(terminal.hz.max(1));
            (terminal.part, terminal.hz) = (part as u64, hz);
        }
        terminal.part += BAUD;
        if terminal.part < 10 * hz {
            return None;
        }
        terminal.part = 0;
        let character = terminal.recorded.pop_front();
        if is_read(hz.into(), u128::from(bit) * u128::from(BAUD)) {
            return character;
        }
        terminal.unread += 1;
        None
    }

    fn passes(&mut self, hz: u64) {
        self.flash.passes(hz);
    }
}

/// Why [`Hifive1::run`] returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The step budget is spent.
    Steps,
    /// The processor's model or its contract failed. Never the program's doing.
    Failed(ModelError),
}

/// A program does not fit where the board has memory for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoMemory;

/// A light, as a run leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Light {
    /// Its colour.
    pub name: &'static str,
    /// It is on.
    pub is_on: bool,
    /// How often it has gone on.
    pub times: u64,
    /// For how many steps it has been on.
    pub steps: u64,
}

/// The board, with the chip on it.
#[derive(Clone, Debug)]
pub struct Hifive1 {
    chip: Fe310,
    outside: Outside,
}

impl Hifive1 {
    /// The board when power is applied, with the laboratory's boot program in its flash memory. `serial_input` is what
    /// the terminal will send, from when the first serial port listens.
    #[must_use]
    pub fn new(serial_input: &[u8]) -> Self {
        let made = Made {
            clocks: prci::Sources {
                ring: ring(69_000_000, 1_000_000),
                crystal: 16_000_000,
            },
            slow: aon::Sources {
                ring: ring(150_000, 1_000),
                external: 32_768,
                selects_external: true,
            },
            mode: 0b11,
            otp: factory(),
            depth: 8,
        };
        let mut flash = Flash::new();
        let boot: Vec<u8> = BOOT.iter().flat_map(|word| word.to_le_bytes()).collect();
        assert!(flash.put(0, &boot));
        let terminal = Terminal {
            recorded: serial_input.iter().copied().collect(),
            ..Terminal::default()
        };
        Self {
            chip: Fe310::new(made),
            outside: Outside {
                flash,
                terminal,
                lit: 0,
                lightings: [0; 3],
                lit_for: [0; 3],
            },
        }
    }

    /// Place `image` at `addr` before the run: in the flash memory, or in one of the chip's own two.
    ///
    /// # Errors
    /// [`NoMemory`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), NoMemory> {
        if let Some(at) = map::FLASH.offset(addr, image.len() as u64) {
            let is_there = at < flash::SIZE as u64 && self.outside.flash.put(at as usize, image);
            return is_there.then_some(()).ok_or(NoMemory);
        }
        self.chip.load_image(addr, image).map_err(|_| NoMemory)
    }

    /// Copy what the chip's memory holds at `addr` into `out`.
    ///
    /// # Errors
    /// [`bus::OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), bus::OutsideRam> {
        self.chip.read_ram(addr, out)
    }

    /// Run `hart` on this board for at most `steps` steps.
    pub fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        self.run_observed(hart, steps, &mut NoHartObserver)
    }

    /// [`Hifive1::run`], reporting the hart's own events, such as the traps it takes, to `seen`.
    pub fn run_observed(
        &mut self,
        hart: &mut ArchitecturalState,
        steps: u64,
        seen: &mut dyn HartObserver,
    ) -> Stop {
        for _ in 0..steps {
            if let Err(error) = self.chip.step(hart, &mut self.outside, seen) {
                return Stop::Failed(error);
            }
        }
        Stop::Steps
    }

    /// The chip, for its clocks and for what it noted.
    #[must_use]
    pub fn chip(&self) -> &Fe310 {
        &self.chip
    }

    /// Nothing but a button can make the board do anything again, if the program of `hart` stays where it is
    /// ([`Fe310::rests`]).
    pub fn rests(&self, hart: &mut ArchitecturalState) -> bool {
        self.chip.rests(hart)
    }

    /// Press the reset button and let it go.
    pub fn press_reset(&mut self) {
        self.chip.press_reset();
    }

    /// Say whether the wake button is held down.
    pub fn press_wake(&mut self, is_down: bool) {
        self.chip.press_wakeup(is_down);
    }

    /// The flash memory, for what it holds and what it did not answer.
    #[must_use]
    pub fn flash(&self) -> &Flash {
        &self.outside.flash
    }

    /// What the terminal has read so far.
    #[must_use]
    pub fn console(&self) -> &[u8] {
        &self.outside.terminal.heard
    }

    /// Characters that left at a rate at which the terminal reads something else, with the last such rate in bits a second.
    #[must_use]
    pub fn misheard(&self) -> (u64, u64) {
        let terminal = &self.outside.terminal;
        (terminal.misheard, terminal.wrong_rate)
    }

    /// The terminal sends `characters` too, after what it still has to send.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.outside.terminal.recorded.extend(characters);
    }

    /// The characters that the terminal has not sent yet, and those that the port could not read.
    #[must_use]
    pub fn left_over(&self) -> (usize, u64) {
        let terminal = &self.outside.terminal;
        (terminal.recorded.len(), terminal.unread)
    }

    /// The three lights.
    #[must_use]
    pub fn lights(&self) -> [Light; 3] {
        std::array::from_fn(|which| Light {
            name: LIGHTS[which].0,
            is_on: self.outside.lit >> which & 1 != 0,
            times: self.outside.lightings[which],
            steps: self.outside.lit_for[which],
        })
    }
}

#[cfg(test)]
mod tests;
