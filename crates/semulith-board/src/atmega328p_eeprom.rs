//! The EEPROM of the ATmega328P (data sheet, §8.4 and §8.6), unit `atmega328p-eeprom-lab-v0`: 1024 bytes that stay
//! when the supply goes.
//!
//! The EEPROM is no part of the data that a program can load and store. It has an address register, a data register and
//! two strobes, one to read a byte and one to write it. A byte is read at once, and the processor stands still for four
//! cycles. To write one takes about 3.3 milliseconds, in which the program goes on. So that a program that has lost its
//! way does not write by accident, a store to a third bit has to come first, at most four cycles before.
//!
//! The time to write is counted in cycles of the calibrated oscillator, one with each [`Eeprom::tick`], whatever clock
//! the processor has. [`Eeprom::cycle`] is one of the processor's, and says for how many more it has to stand still.
//!
//! The three registers for general use are here as well, since the same chapter of the data sheet has them.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ADDRESS-START`: a reset sets the address to 0.
//! - `READ-BIT`: EERE reads 0.
//! - `TIME-SPLIT`: to erase or to write alone takes 14400 cycles, which are 1.8 ms at 8 MHz.
//! - `WRITE-ONLY`: to write without erasing can only make zeros of ones.
//! - `MODE-RESERVED`: mode 3 is the same as mode 0.
//! - `BUSY-READ-HALT`: a read that is not possible does not stop the processor.
//! - `BUSY-DATA`: the data register can change while a byte is written, and that byte does not.
//! - `BUSY-WRITE`: a second strobe does nothing.
//! - `STROBE-ZERO`: a zero that is written to EEPE does nothing.
//! - `KEY-ZERO`: a zero that is written to EEMPE clears it.
//! - `KEY-WITH-STROBE`: a store of ones to EEMPE and to EEPE sets EEMPE, and writes only if EEMPE was 1 before.
//! - `KEY-AGAIN`: a one that is written to EEMPE again starts the four cycles again.
//! - `READ-AND-WRITE`: with both strobes in one store the byte is written, and none is read.
//! - `POWER-LOST`: a byte that is being written when the supply goes is erased, if its mode erases.
use crate::atmega328p_bus::{kept, Registers};
use crate::atmega328p_clock::Window;

// Where the registers are, among the data.
/// General Purpose I/O Register 0.
pub const GPIOR0: u16 = 0x3E;
/// The EEPROM Control Register.
pub const EECR: u16 = 0x3F;
/// The EEPROM Data Register.
pub const EEDR: u16 = 0x40;
/// The low byte of the EEPROM Address Register.
pub const EEARL: u16 = 0x41;
/// Its high byte.
pub const EEARH: u16 = 0x42;
/// General Purpose I/O Register 1.
pub const GPIOR1: u16 = 0x4A;
/// General Purpose I/O Register 2.
pub const GPIOR2: u16 = 0x4B;

/// How many bytes it has.
pub const SIZE: usize = 1024;
/// A byte that has been erased.
pub const ERASED: u8 = 0xFF;

/// `EECR`: EEPM, EERIE, EEMPE, EEPE and EERE.
const MODE: u8 = 0b11 << 4;
const INTERRUPTS: u8 = 1 << 3;
const MASTER: u8 = 1 << 2;
const WRITE: u8 = 1 << 1;
const READ: u8 = 1;

/// How long a program has for the strobe after EEMPE.
const TIME_FOR_THE_STROBE: u8 = 4;
/// How long the processor stands still.
const READ_HALTS: u32 = 4;
const WRITE_HALTS: u32 = 2;
/// How long a byte takes, in cycles of the calibrated oscillator, and half of the work alone.
const WHOLE: u32 = 26_368;
const HALF: u32 = 14_400;

/// A byte that is being written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Work {
    at: usize,
    /// What it will be, and what it is until then if the supply goes.
    data: u8,
    broken: u8,
    left: u32,
}

/// The EEPROM and the registers for general use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eeprom {
    bytes: Box<[u8; SIZE]>,
    address: u16,
    data: u8,
    /// EEPM and EERIE.
    control: u8,
    general: [u8; 3],
    may_write: Window,
    work: Option<Work>,
    /// What a program writes in this cycle: where, what, and which bits.
    written: Option<(u16, u8, u8)>,
    /// The program memory is being written.
    is_flash_busy: bool,
}

impl Eeprom {
    /// An EEPROM that holds these bytes.
    #[must_use]
    pub fn new(bytes: Box<[u8; SIZE]>) -> Self {
        Self {
            bytes,
            address: 0,
            data: 0,
            control: 0,
            general: [0; 3],
            may_write: Window::default(),
            work: None,
            written: None,
            is_flash_busy: false,
        }
    }

    /// An EEPROM that has been erased.
    #[must_use]
    pub fn erased() -> Self {
        Self::new(Box::new([ERASED; SIZE]))
    }

    /// What it holds. A byte that is being written has its old value.
    #[must_use]
    pub fn bytes(&self) -> &[u8; SIZE] {
        &self.bytes
    }

    /// EEPE: a byte is being written.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.work.is_some()
    }

    /// Whether the program memory is being written from now on. Nothing else can be written then.
    pub fn set_flash_busy(&mut self, is_busy: bool) {
        self.is_flash_busy = is_busy;
    }

    /// Whether the EEPROM asks for its interrupt.
    #[must_use]
    pub fn requests(&self) -> bool {
        self.control & INTERRUPTS != 0 && !self.is_busy() && !self.is_flash_busy
    }

    /// Let one cycle of the calibrated oscillator pass.
    pub fn tick(&mut self) {
        let Some(work) = &mut self.work else {
            return;
        };
        work.left -= 1;
        if work.left == 0 {
            self.bytes[work.at] = work.data;
            self.work = None;
        }
    }

    /// Let one cycle of the processor pass. For how many more cycles it stands still.
    pub fn cycle(&mut self) -> u32 {
        let halts = match self.written.take() {
            Some((EECR, data, bits)) => self.store_control(data, bits),
            Some((at, data, bits)) => {
                self.store(at, data, bits);
                0
            }
            None => 0,
        };
        self.may_write.cycle();
        halts
    }

    fn store(&mut self, at: u16, data: u8, bits: u8) {
        let [low, high] = self.address.to_le_bytes();
        match at {
            EEDR => self.data = kept(self.data, data, bits),
            GPIOR0 => self.general[0] = kept(self.general[0], data, bits),
            GPIOR1 => self.general[1] = kept(self.general[1], data, bits),
            GPIOR2 => self.general[2] = kept(self.general[2], data, bits),
            _ if self.is_busy() => {}
            EEARL => self.address = u16::from_le_bytes([kept(low, data, bits), high]),
            _ => self.address = u16::from_le_bytes([low, kept(high, data, bits) & 0b11]),
        }
    }

    fn store_control(&mut self, data: u8, bits: u8) -> u32 {
        let may_write = self.may_write.is_open();
        let free = if self.is_busy() {
            INTERRUPTS
        } else {
            MODE | INTERRUPTS
        };
        self.control = kept(self.control, data, bits & free);
        if bits & MASTER != 0 {
            self.may_write.close();
            if data & MASTER != 0 {
                self.may_write.open(TIME_FOR_THE_STROBE);
            }
        }
        let strobes = data & bits;
        if self.is_busy() {
            return 0;
        }
        if strobes & WRITE != 0 && may_write && !self.is_flash_busy {
            self.begin();
            return WRITE_HALTS;
        }
        if strobes & READ != 0 {
            self.data = self.bytes[usize::from(self.address)];
            return READ_HALTS;
        }
        0
    }

    /// Begin to write the byte.
    fn begin(&mut self) {
        let at = usize::from(self.address);
        let old = self.bytes[at];
        let (data, broken, left) = match self.control & MODE {
            0x10 => (ERASED, ERASED, HALF),
            0x20 => (old & self.data, old, HALF),
            _ => (self.data, ERASED, WHOLE),
        };
        self.work = Some(Work {
            at,
            data,
            broken,
            left,
        });
    }

    /// A reset of the chip. A byte that is being written is finished.
    pub fn reset(&mut self) {
        if self.is_busy() {
            self.control &= MODE;
        } else {
            self.control = 0;
        }
        (self.address, self.data, self.general) = (0, 0, [0; 3]);
        self.may_write.close();
        self.written = None;
    }

    /// The supply goes.
    pub fn lose_power(&mut self) {
        if let Some(work) = self.work.take() {
            self.bytes[work.at] = work.broken;
        }
        self.reset();
    }
}

impl Registers for Eeprom {
    fn read(&mut self, at: u16) -> Option<u8> {
        let flag = |is: bool, bit| if is { bit } else { 0 };
        Some(match at {
            GPIOR0 => self.general[0],
            GPIOR1 => self.general[1],
            GPIOR2 => self.general[2],
            EECR => {
                self.control | flag(self.may_write.is_open(), MASTER) | flag(self.is_busy(), WRITE)
            }
            EEDR => self.data,
            EEARL => self.address.to_le_bytes()[0],
            EEARH => self.address.to_le_bytes()[1],
            _ => return None,
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        matches!(at, GPIOR0..=EEARH | GPIOR1..=GPIOR2)
            .then(|| self.written = Some((at, data, bits)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
