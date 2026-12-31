//! What is around the chip on the first Raspberry Pi Pico and on the second.
//!
//! Both boards have the same things at the same pins, so this is one for both: only the flash memory has another size.
use crate::flash::{self, Flash};
use crate::light::Light;
use crate::rp2040_pads::Outside as Hangs;
use crate::rp2040_usb::Host;
use crate::serial_line::{Line, Time};
use crate::spi::Wires;
use crate::usb_host::Computer;
use crate::{rp2040, rp2350};

/// The terminal's rate in bits a second, and the pins of the chip that it is wired to.
const RATE: u64 = 115_200;
const TO_TERMINAL: u32 = 0;
pub const FROM_TERMINAL: u32 = 1;
/// The light. It is on while its pin is high.
const LIGHT: u32 = 25;
/// The mode of the supply, which a resistor pulls low, and whether USB gives power, which it does here.
const SUPPLY_MODE: u32 = 23;
const HAS_USB_POWER: u32 = 24;

/// What the outside does all the time, a bit for each pin: it drives these, and pulls those.
const DRIVEN: u32 = 1 << FROM_TERMINAL | 1 << HAS_USB_POWER;
/// The terminal's input is high while nobody drives it.
const PULLED: u32 = 1 << TO_TERMINAL | 1 << SUPPLY_MODE;
const HIGH: u32 = 1 << TO_TERMINAL | 1 << HAS_USB_POWER;

/// What is around the chip.
#[derive(Clone, Debug)]
pub struct Outside {
    pub flash: Flash,
    pub is_pressed: bool,
    pub terminal: Line,
    /// The chip reads what the terminal sends.
    pub listens: bool,
    pub light: Light,
    pub time: Time,
    /// What is at the USB cable.
    pub computer: Option<Computer>,
}

impl Outside {
    /// The board when power is applied, with so many bytes of empty flash memory. The terminal sends `serial_input` once the chip listens.
    pub fn new(flash_size: usize, serial_input: &[u8]) -> Self {
        let mut terminal = Line::new(RATE);
        terminal.sends(serial_input);
        Self {
            flash: Flash::of(flash::Part {
                size: flash_size,
                goes_on: true,
                has_second_status: true,
            }),
            is_pressed: false,
            terminal,
            listens: false,
            light: Light::default(),
            time: Time::default(),
            computer: None,
        }
    }

    /// The terminal has nothing under way, and nothing more that the chip would hear.
    pub fn is_silent(&self) -> bool {
        !self.terminal.is_busy() && (self.terminal.left() == 0 || !self.listens)
    }

    /// What hangs on the line that selects the flash memory.
    fn button(&self) -> Hangs {
        if self.is_pressed {
            Hangs::Pulled(false)
        } else {
            Hangs::Open
        }
    }

    /// The chip drives these pins to these levels. The answer has the levels of the outside.
    fn has(&mut self, driven: u32, high: u32) -> u32 {
        let now = self.time.now();
        // While the chip does not drive the line, the terminal keeps it high.
        self.terminal
            .has(now, (high | !driven) >> TO_TERMINAL & 1 != 0);
        self.light.shows(now, (driven & high) >> LIGHT & 1 != 0);
        let gives = self.terminal.gives(now, self.listens);
        HIGH | u32::from(gives) << FROM_TERMINAL
    }

    fn go_on(&mut self, cycles: u64, hz: u64) {
        self.time.passes(cycles, hz);
        for _ in 0..cycles {
            self.flash.passes(hz);
        }
    }
}

impl rp2040::Around for Outside {
    fn flash(&mut self) -> &mut dyn Wires {
        &mut self.flash
    }

    fn on_select(&mut self) -> Hangs {
        self.button()
    }

    fn pins(&mut self, ours: rp2040::pins::Levels) -> rp2040::pins::Levels {
        rp2040::pins::Levels {
            driven: DRIVEN,
            pulled: PULLED,
            high: self.has(ours.driven, ours.high),
        }
    }

    fn cable(&mut self) -> Option<&mut dyn Host> {
        self.computer
            .as_mut()
            .map(|computer| computer as &mut dyn Host)
    }

    fn passes(&mut self, cycles: u64, hz: u64) {
        self.go_on(cycles, hz);
    }
}

impl rp2350::Around for Outside {
    fn flash(&mut self) -> &mut dyn Wires {
        &mut self.flash
    }

    fn on_select(&mut self) -> Hangs {
        self.button()
    }

    fn pins(&mut self, ours: rp2350::pins::Levels) -> rp2350::pins::Levels {
        // The board has nothing at the pins behind the first 32: its chip has 30.
        rp2350::pins::Levels {
            driven: DRIVEN.into(),
            pulled: PULLED.into(),
            high: self.has(ours.driven as u32, ours.high as u32).into(),
        }
    }

    fn passes(&mut self, cycles: u64, hz: u64) {
        self.go_on(cycles, hz);
    }
}
