//! What the processor finds behind an address: the program memory, the registers of the devices, and 2,048 bytes of data (§8.2, §8.3).
use super::{Around, Rest, CONVERTER, SPI, TIMER0, TIMER1, TIMER2, TWI, USART};
use crate::atmega328p_bus::{Registers, ALL};
use semulith_avr::Bus;

/// Where the memory for the data is.
pub const FIRST: u16 = 0x0100;

/// The memory for the data. It holds nothing that a program could rely on before it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sram(Box<[u8; 2048]>);

impl Default for Sram {
    fn default() -> Self {
        Self::new()
    }
}

impl Sram {
    /// A memory that has just got its supply. Its bytes look random, and are the same in each run.
    #[must_use]
    pub fn new() -> Self {
        let mut state = 0x2A65_u32;
        Self(Box::new(std::array::from_fn(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            state.to_le_bytes()[2]
        })))
    }

    /// The byte at this address, if one is there.
    #[must_use]
    pub fn load(&self, address: u16) -> Option<u8> {
        let at = address.checked_sub(FIRST)?;
        self.0.get(usize::from(at)).copied()
    }

    /// Write it, if one is there.
    pub fn store(&mut self, address: u16, value: u8) -> Option<()> {
        let at = address.checked_sub(FIRST)?;
        *self.0.get_mut(usize::from(at))? = value;
        Some(())
    }
}

impl Rest {
    /// The device whose register is at this address, and the bit of `PRR` that shuts it. The registers of a port count from its first one.
    fn device(&mut self, at: u16) -> Option<(&mut dyn Registers, u8, u16)> {
        let (device, module): (&mut dyn Registers, u8) = match at {
            0x23..=0x2B => {
                let register = at - 0x23;
                return Some((&mut self.ports[usize::from(register / 3)], 0, register % 3));
            }
            0x3B | 0x3C | 0x3D | 0x68 | 0x69 | 0x6B | 0x6C | 0x6D => (&mut self.lines, 0),
            0x35 | 0x44..=0x48 | 0x6E => (&mut self.timer0, TIMER0),
            0x36 | 0x6F | 0x80..=0x8B => (&mut self.timer1, TIMER1),
            0x37 | 0x70 | 0xB0..=0xB6 => (&mut self.timer2, TIMER2),
            0x3E..=0x42 | 0x4A | 0x4B => (&mut self.eeprom, 0),
            0x43 => (&mut self.prescaler, 0),
            0x4C..=0x4E => (&mut self.spi, SPI),
            0x78..=0x7E => (&mut self.converter, CONVERTER),
            0x50 | 0x7F => (&mut self.comparator, 0),
            0x53 | 0x55 | 0x61 | 0x64 | 0x66 => (&mut self.clock, 0),
            0x54 | 0x60 => (&mut self.reset, 0),
            0x57 => (&mut self.flash, 0),
            0xB8..=0xBD => (&mut self.twi, TWI),
            0xC0..=0xC6 => (&mut self.usart, USART),
            _ => return None,
        };
        Some((device, module, at))
    }

    /// What a register reads, for the chip itself. It must be one that nothing happens to when it is read.
    pub(super) fn peek(&mut self, at: u16) -> u8 {
        self.device(at)
            .and_then(|(device, _, at)| device.read(at))
            .unwrap_or_default()
    }

    fn read(&mut self, at: u16) -> u8 {
        if let Some(byte) = self.sram.load(at) {
            return byte;
        }
        let shut = self.clock.shut(self.is_timer2_apart());
        match self.device(at) {
            Some((_, module, _)) if shut & module != 0 => {
                self.notes.shut += 1;
                0
            }
            found => found
                .and_then(|(device, _, at)| device.read(at))
                .unwrap_or_else(|| {
                    self.notes.unmapped += 1;
                    0
                }),
        }
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) {
        if self.is_new || self.sram.store(at, data).is_some() {
            return;
        }
        let shut = self.clock.shut(self.is_timer2_apart());
        match self.device(at) {
            Some((_, module, _)) if shut & module != 0 => self.notes.shut += 1,
            found => {
                if found
                    .and_then(|(device, _, at)| device.write(at, data, bits))
                    .is_none()
                {
                    self.notes.unmapped += 1;
                }
            }
        }
    }
}

/// The chip as the processor sees it.
pub(super) struct OnBus<'a, A> {
    pub rest: &'a mut Rest,
    pub around: &'a mut A,
}

impl<A: Around> Bus for OnBus<'_, A> {
    fn fetch(&mut self, word: u16) -> u16 {
        self.rest.flash.fetch(word)
    }

    fn pass(&mut self, cycles: u32) {
        (0..cycles).for_each(|_| self.rest.cycle(self.around));
    }

    fn load(&mut self, address: u16) -> u8 {
        self.rest.read(address)
    }

    fn store(&mut self, address: u16, value: u8) {
        self.rest.write(address, value, ALL);
    }

    fn set_bit(&mut self, address: u16, bit: u8, value: bool) {
        self.rest
            .write(address, if value { ALL } else { 0 }, 1 << bit);
    }

    fn program(&mut self, address: u16) -> u8 {
        self.rest.flash.load(self.rest.from, address)
    }

    fn store_program(&mut self, address: u16, value: u16) -> u32 {
        self.rest.flash.store(self.rest.from, address, value);
        0
    }

    fn interrupt(&mut self) -> Option<u16> {
        let is_moved = self.rest.clock.moves_the_vectors();
        let base = if is_moved { self.rest.flash.boot() } else { 0 };
        if self.rest.holds || !self.rest.flash.allows_interrupts(self.rest.from, is_moved) {
            return None;
        }
        let number = self.rest.first()?;
        self.rest.take(number);
        Some(base + 2 * number as u16)
    }

    fn sleep(&mut self) -> bool {
        self.rest.sleep()
    }

    fn watchdog_reset(&mut self) {
        self.rest.reset.restart_the_watchdog();
    }
}
