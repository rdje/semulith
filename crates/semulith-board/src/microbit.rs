//! `microbit-v2-lab-v0`: the micro:bit V2, with the nRF52833 (`MCU-NRF52833.4`).
//!
//! The board's circuit diagram gives what is around the chip: 25 lights in five rows and five columns, two buttons, the logo and three rings
//! that feel a finger, a light beside the microphone, a sensor for movement and direction, and a second microcontroller
//! ([`crate::interface_chip`]) that carries a serial line to USB. At the other end of that line the laboratory has a terminal.
//!
//! A second board can be in reach of its radio ([`air`]). What the board has and this one has not yet: the loudspeaker and the microphone.
//!
//! The names of the serial line on the diagram are those of the second microcontroller: the nRF52833 sends on `UART_INT_RX`, P0.06, and listens on
//! `UART_INT_TX`, P1.08.

pub mod air;

use crate::interface_chip::InterfaceChip;
use crate::light::Light;
use crate::lsm303agr::{Lsm303agr, Surroundings};
use crate::nrf52833::number::{GPIOTE, UARTE0, UARTE1};
use crate::nrf52833::pins::Levels;
use crate::nrf52833::{Around, Made, Nrf52833};
use crate::nrf52833_ficr::{Made as Factory, Package};
use crate::nrf52833_power::Supply;
use crate::nrf52833_radio::Signal;
use crate::serial_line::{Line, Time};
use air::Antenna;
use semulith_armv7m::Step;
use semulith_core::env::ContractViolation;

/// The rate of the serial line in bits a second.
const RATE: u64 = 115_200;
/// The clock of the chip's devices.
const HZ: u64 = 16_000_000;

/// The number of a pin of the second port.
const fn p1(pin: u32) -> u32 {
    32 + pin
}

const TO_TERMINAL: u32 = 6;
const FROM_TERMINAL: u32 = p1(8);
/// The pins of the rows, which give the current, and of the columns, which take it.
const ROWS: [u32; 5] = [21, 22, 15, 24, 19];
const COLUMNS: [u32; 5] = [28, 11, 31, p1(5), 30];
/// The supply of the microphone, with a red light at it.
const MICROPHONE: u32 = 20;

/// The two wires to the sensor, and the pin that it can pull down.
const SCL: u32 = 8;
const SDA: u32 = 16;
const SENSOR: u32 = 25;
/// The two wires for the board's own sensors and those for the outside, with a resistor to the supply at each.
const WIRES: u64 = 1 << SCL | 1 << SDA | 1 << 26 | 1 << p1(0);
/// The three rings and the logo: a resistor of 10 MOhm, which every other one overcomes.
const FEELERS: u64 = 1 << 2 | 1 << 3 | 1 << 4 | 1 << p1(4);
/// Until such a pin is high again after it was low, in picoseconds. Programs tell by it whether a finger is there. Ten picofarad are assumed.
const RISES: u64 = 120_000_000;

/// What a finger can do on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// Button A, on the left.
    A,
    /// Button B, on the right.
    B,
    /// The logo above the lights. A finger that also touches the edge of the board pulls it down.
    Logo,
    /// One of the three rings at the edge, felt in the same way.
    Ring(u8),
}

impl Touch {
    const fn pin(self) -> u32 {
        match self {
            Self::A => 14,
            Self::B => 23,
            Self::Logo => p1(4),
            Self::Ring(n) => 2 + n as u32 % 3,
        }
    }
}

/// The resistors at the two buttons.
const BUTTONS: u64 = 1 << Touch::A.pin() | 1 << Touch::B.pin();

/// What is around the chip on this board.
#[derive(Clone, Debug)]
struct Outside {
    /// The pins that fingers pull down.
    pressed: u64,
    /// Those of [`FEELERS`] that are not high yet, and when each was held low last.
    empty: u64,
    held: [u64; 4],
    terminal: Line,
    /// The chip reads what the terminal sends.
    listens: bool,
    /// Row by row, from the left.
    lights: [Light; 25],
    microphone: Light,
    sensor: Lsm303agr,
    interface: InterfaceChip,
    time: Time,
    /// There is another board in reach.
    antenna: Option<Antenna>,
    /// What the chip did with its pins when the lights were looked at last.
    seen: Levels,
}

impl Around for Outside {
    fn passes(&mut self, ours: Levels) -> Levels {
        if let Some(antenna) = &mut self.antenna {
            antenna.passes();
        }
        let before = self.time.now();
        self.time.passes(1, HZ);
        let now = self.time.now();
        let sensor = self.senses(now - before, ours);
        if self.seen != ours {
            self.seen = ours;
            self.look(now, ours);
        }
        // While the chip does not drive the line, the terminal keeps it high.
        let is_high = (ours.high | !ours.driven) >> TO_TERMINAL & 1 != 0;
        self.terminal.has(now, is_high);
        let gives = self.terminal.gives(now, self.listens);
        let holds = self.holds(ours);
        if holds | self.empty != 0 {
            self.fills(holds, now);
        }
        let feelers = FEELERS & !self.empty;
        Levels {
            driven: self.pressed | sensor | 1 << FROM_TERMINAL,
            pulled: WIRES | BUTTONS | feelers | 1 << TO_TERMINAL,
            high: (WIRES | BUTTONS | feelers | 1 << TO_TERMINAL) & !(self.pressed | sensor)
                | u64::from(gives) << FROM_TERMINAL,
        }
    }

    fn air(&mut self, ours: Option<Signal>) -> Option<Signal> {
        self.antenna.as_mut()?.has(ours)
    }
}

impl Outside {
    /// The places for a finger that something holds low: the chip or a finger.
    fn holds(&self, ours: Levels) -> u64 {
        FEELERS & ((ours.driven | ours.pulled) & !ours.high | self.pressed)
    }

    /// Nothing but its resistor makes such a place high again, and that takes its time.
    fn fills(&mut self, holds: u64, now: u64) {
        for (pin, held) in [2, 3, 4, p1(4)].into_iter().zip(&mut self.held) {
            let bit = 1 << pin;
            if holds & bit != 0 {
                *held = now;
                self.empty |= bit;
            } else if now - *held >= RISES {
                self.empty &= !bit;
            }
        }
    }

    /// The sensor and the second microcontroller see their two wires for a while. The answer is the pins that they pull down.
    fn senses(&mut self, picoseconds: u64, ours: Levels) -> u64 {
        let is_free = |pin: u32| (ours.driven & !ours.high) >> pin & 1 == 0;
        let (sensor, interface) = (&mut self.sensor, &mut self.interface);
        sensor.passes(picoseconds);
        interface.passes(picoseconds);
        let sda = is_free(SDA) && sensor.sda() && interface.sda();
        sensor.sees(is_free(SCL), sda);
        interface.sees(is_free(SCL), sda);
        // A transistor at each of two pins: while the pin is 1, it pulls the line down.
        let calls =
            sensor.interrupts()[0] || sensor.field_interrupt() == Some(true) || interface.calls();
        u64::from(!sensor.sda() || !interface.sda()) << SDA | u64::from(calls) << SENSOR
    }

    /// A light is on while its row is high and its column low.
    fn look(&mut self, now: u64, ours: Levels) {
        let drives = |pin: u32, level: bool| {
            ours.driven >> pin & 1 != 0 && (ours.high >> pin & 1 != 0) == level
        };
        for (at, light) in self.lights.iter_mut().enumerate() {
            let is_on = drives(ROWS[at / 5], true) && drives(COLUMNS[at % 5], false);
            light.shows(now, is_on);
        }
        self.microphone.shows(now, drives(MICROPHONE, true));
    }
}

/// The board lies on a table with its lights up, at 25 degrees, and its edge connector points south. The field is that of the middle of Europe.
const STILL: Surroundings = Surroundings {
    acceleration: [0, 0, -1000],
    field: [0, 200, 440],
    temperature: 25 * 4,
};

/// A program does not fit into the chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoMemory;

/// The board, with the chip on it.
#[derive(Clone, Debug)]
pub struct Microbit {
    chip: Nrf52833,
    outside: Outside,
}

impl Microbit {
    /// The board with an empty flash, before power is applied. The terminal sends `serial_input`, from when the chip listens.
    #[must_use]
    pub fn new(serial_input: &[u8]) -> Self {
        Self::numbered(1, serial_input)
    }

    /// Another board of the same kind: what the maker wrote into its chip and its random numbers are other ones.
    #[must_use]
    pub fn another() -> Self {
        Self::numbered(2, b"")
    }

    fn numbered(number: u32, serial_input: &[u8]) -> Self {
        let mut terminal = Line::new(RATE);
        terminal.sends(serial_input);
        Self {
            chip: Nrf52833::new(&Made {
                factory: factory(number),
                // The board's regulator gives 3.3 V.
                supply: Supply {
                    vdd: 3300,
                    vddh: None,
                },
                power_up: 60,
                seed: u64::from(number),
                quarters: 25 * 4,
            }),
            outside: Outside {
                pressed: 0,
                empty: 0,
                held: [0; 4],
                terminal,
                listens: false,
                lights: [Light::default(); 25],
                microphone: Light::default(),
                sensor: Lsm303agr::new(STILL),
                interface: InterfaceChip::default(),
                time: Time::default(),
                antenna: None,
                seen: Levels::default(),
            },
        }
    }

    /// Write `image` into the flash or the user's settings before the run, where the address says.
    ///
    /// # Errors
    /// [`NoMemory`], with nothing written.
    pub fn load_image(&mut self, address: u32, image: &[u8]) -> Result<(), NoMemory> {
        use crate::nrf52833::bus::{FLASH, UICR};
        let (at, flash) = (u64::from(address), self.chip.flash_mut());
        // The flash begins at 0.
        let (place, bytes) = if at < FLASH.size {
            (at, flash.code_mut())
        } else {
            (at.checked_sub(UICR.base).ok_or(NoMemory)?, flash.user_mut())
        };
        let place = usize::try_from(place).map_err(|_| NoMemory)?;
        let end = place.checked_add(image.len()).ok_or(NoMemory)?;
        bytes
            .get_mut(place..end)
            .ok_or(NoMemory)?
            .copy_from_slice(image);
        Ok(())
    }

    /// Power is applied.
    ///
    /// # Errors
    /// The model broke its contract.
    pub fn start(&mut self) -> Result<(), ContractViolation> {
        self.chip.start()
    }

    /// One step of the chip: [`Nrf52833::step`].
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step(&mut self) -> Result<Option<Step>, ContractViolation> {
        self.outside.listens = self.listens();
        if let Some(antenna) = &mut self.outside.antenna {
            antenna.now = self.chip.ticks();
        }
        self.chip.step(&mut self.outside)
    }

    /// The chip reads what the terminal sends.
    fn listens(&self) -> bool {
        self.chip.hears(FROM_TERMINAL)
    }

    /// Nothing but a finger can make the board do anything again.
    #[must_use]
    pub fn rests(&self) -> bool {
        let terminal = &self.outside.terminal;
        let is_silent = !terminal.is_busy() && (terminal.left() == 0 || !self.listens());
        let is_still = self.outside.empty & !self.outside.holds(self.chip.levels()) == 0;
        is_silent && is_still && self.chip.rests()
    }

    /// Whether a character of the terminal could make a processor go on that sleeps: the program listens to the interrupt of a serial port or
    /// of the pins.
    #[must_use]
    pub fn answers_a_key(&self) -> bool {
        self.listens()
            && [UARTE0, UARTE1, GPIOTE]
                .iter()
                .any(|line| self.chip.listens_to(*line))
    }

    /// The chip, to look at.
    #[must_use]
    pub fn chip(&self) -> &Nrf52833 {
        &self.chip
    }

    /// A finger is on a place, or goes away.
    pub fn touch(&mut self, what: Touch, is_down: bool) {
        let bit = 1 << what.pin();
        self.outside.pressed = self.outside.pressed & !bit | if is_down { bit } else { 0 };
    }

    /// The sensor for movement and direction.
    #[must_use]
    pub fn sensor(&self) -> &Lsm303agr {
        &self.outside.sensor
    }

    /// The board is held or moved in another way from now on.
    pub fn moves(&mut self, around: Surroundings) {
        self.outside.sensor.feels(around);
    }

    /// The lights, row by row, from the left.
    #[must_use]
    pub fn lights(&self) -> &[Light; 25] {
        &self.outside.lights
    }

    /// The red light beside the microphone, on while the microphone has its supply.
    #[must_use]
    pub fn microphone(&self) -> Light {
        self.outside.microphone
    }

    /// The second microcontroller, to look at its memory.
    #[must_use]
    pub fn interface(&self) -> &InterfaceChip {
        &self.outside.interface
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

    /// The picoseconds since power was applied.
    #[must_use]
    pub fn time(&self) -> u64 {
        self.outside.time.now()
    }
}

/// What the maker wrote into the chip of the board with this number. Every number that belongs to one chip alone is invented.
fn factory(number: u32) -> Factory {
    let more = number - 1;
    let own = |first: u32| first ^ more;
    Factory {
        identifier: 0x5EC0_17D0_0B17_2026 + u64::from(more),
        encryption_root: [0x11, 0x22, 0x33, 0x44].map(own),
        identity_root: [0x55, 0x66, 0x77, 0x88].map(own),
        address: 0xC0DE_0052_0833 + u64::from(more),
        is_random: true,
        variant: *b"AAB0",
        package: Package::Qi,
        slopes: [0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3],
        intercepts: [0x3FEF, 0x3FBE, 0x3FBE, 0x012, 0x124, 0x27C],
        ends: [0xE2, 0x00, 0x19, 0x3C, 0x50],
        tag: [0; 15],
    }
}

#[cfg(test)]
mod tests;
