//! The memory of the FE310-G002 that is programmed once, with its controller (manual v1p7, §12), unit
//! `sifive-otp-lab-v0`: 8 KiB that a program reads like any memory, and in which it can turn each bit from 0
//! to 1, never back.
//!
//! [`Otp::read`] is a read of the window. [`Otp::advance`] lets cycles pass and is told how fast they are, since
//! the manual gives the times of the programming in microseconds.
//!
//! The manual leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `RESERVED`, `RESERVED-BITS`: they read 0 and ignore writes. [`Otp::off_map`] counts the accesses to an
//!   offset without a register.
//! - `FIELDS`: a register keeps 32 bits, and the lock is bit 0, which is all that it has. The clock is bit 0.
//! - `RESET-KEPT`: what has no value after a reset is 0.
//! - `WINDOW-WIDTH`: reads of 8, 16 and 32 bits are answered, and wider ones refused with an access fault.
//! - `UNLOCKED`: without the lock the registers can be written, and no bit is programmed.
//! - `WORD`: a word has 32 bits. `otp_a` is its number and has 11 bits that count.
//! - `Q`, `Q-WRITE`: `otp_q` always shows the word that `otp_a` names. A write to it is counted with the others.
//! - `SIGNALS`: `otp_oe`, `otp_sel`, `otp_we`, `otp_mr` and `otp_vrren` are kept and do nothing.
//! - `ONE-BIT`, `PULSE-SHORT`, `VOLTAGES`, `UNSTEADY`, `CLOCK-RANGE`: a pulse that is not as the procedure has it
//!   programs nothing.
//! - `MARGIN`: a bit is programmed or not. There are no weak ones.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the lock.
pub const LOCK: u64 = 0x00;
/// Offset of the clock of the memory.
pub const CK: u64 = 0x04;
/// Offset of the signal that enables its output.
pub const OE: u64 = 0x08;
/// Offset of the signal that selects it.
pub const SEL: u64 = 0x0C;
/// Offset of the signal that enables a write.
pub const WE: u64 = 0x10;
/// Offset of its mode.
pub const MR: u64 = 0x14;
/// Offset of the control of the voltage for reading.
pub const MRR: u64 = 0x18;
/// Offset of the control of the voltage for writing.
pub const MPP: u64 = 0x1C;
/// Offset of the signal that enables the voltage for reading.
pub const VRREN: u64 = 0x20;
/// Offset of the signal that enables the voltage for writing.
pub const VPPEN: u64 = 0x24;
/// Offset of the address.
pub const A: u64 = 0x28;
/// Offset of the data that go into the memory.
pub const D: u64 = 0x2C;
/// Offset of the data that come out of it.
pub const Q: u64 = 0x30;
/// Offset of the times of a read.
pub const RSCTRL: u64 = 0x34;
/// How many bytes the memory has (Table 4).
pub const SIZE: usize = 0x2000;

const MICROSECOND: u64 = 1_000_000;
/// The voltages settle in 20 us, and a pulse has 50 us (§12.6), in picoseconds.
const TO_SETTLE: u64 = 20 * MICROSECOND;
const PULSE: u64 = 50 * MICROSECOND;
/// The voltages of a pulse (§12.6, step 2).
const VOLTAGES: [(u64, u32); 3] = [(MRR, 4), (MPP, 0), (VPPEN, 0)];

/// The memory with its controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Otp {
    /// The memory, in words.
    words: Vec<u32>,
    /// The registers, each at its word.
    registers: [u32; 14],
    /// Cycles to the end of the read that is under way.
    busy: u64,
    /// Picoseconds since the last change of a voltage.
    settled: u64,
    /// Picoseconds since the clock went high, for a pulse that is as it has to be.
    pulse: Option<u64>,
    off_map: u64,
}

carried!(Otp {
    words,
    registers,
    busy,
    settled,
    pulse,
    off_map
});

impl Otp {
    /// A memory with these bytes, and zeros after them, after a reset.
    ///
    /// # Panics
    /// If there are more than [`SIZE`] bytes.
    #[must_use]
    pub fn new(content: &[u8]) -> Self {
        assert!(content.len() <= SIZE, "the memory has 8 KiB");
        let mut bytes = content.to_vec();
        bytes.resize(SIZE, 0);
        let word = |bytes: &[u8]| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let mut otp = Self {
            words: bytes.chunks_exact(4).map(word).collect(),
            registers: [0; 14],
            busy: 0,
            settled: 0,
            pulse: None,
            off_map: 0,
        };
        otp.reset();
        otp
    }

    /// The reset that the chip gives its devices. The memory keeps its bits.
    pub fn reset(&mut self) {
        self.registers = [0; 14];
        self.registers[VRREN as usize / 4] = 1;
        self.registers[RSCTRL as usize / 4] = 1;
        self.busy = 0;
        self.settled = 0;
        self.pulse = None;
    }

    /// Let `cycles` pass of a clock with `hz` cycles in a second. A part of a picosecond counts as one, so a
    /// pulse that is long enough stays so when its cycles come one by one.
    ///
    /// # Panics
    /// If `hz` is 0.
    pub fn advance(&mut self, cycles: u64, hz: u64) {
        self.busy = self.busy.saturating_sub(cycles);
        let picoseconds = (u128::from(cycles) * 1_000_000_000_000).div_ceil(u128::from(hz));
        let time = u64::try_from(picoseconds).unwrap_or(u64::MAX);
        self.settled = self.settled.saturating_add(time);
        // The memory is made for 1 MHz to 37 MHz (§12.5).
        let is_in_range = (1_000_000..=37_000_000).contains(&hz);
        self.pulse = self
            .pulse
            .filter(|_| is_in_range)
            .map(|pulse| pulse.saturating_add(time));
    }

    /// How many cycles a read of the window takes: the setup of the address, the pulse and the access (§12.4).
    #[must_use]
    pub fn cycles(&self) -> u64 {
        let rsctrl = self.register(RSCTRL);
        let phase = |bit: u32| u64::from(1 + 2 * (rsctrl >> bit & 1)) << (rsctrl & 0b111);
        phase(3) + phase(4) + phase(5)
    }

    /// A read of the window, `offset` from its start. The composing board refuses writes.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for more than 32 bits, or behind the end of the memory.
    pub fn read(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if !offset.is_multiple_of(width.bytes()) {
            return Err(Failure::Misaligned);
        }
        if width == AccessWidth::D || offset >= SIZE as u64 {
            return Err(Failure::AccessFault);
        }
        if self.register(LOCK) != 0 {
            return Ok(0);
        }
        self.busy = self.cycles();
        let word = u64::from(self.words[offset as usize / 4]);
        let value = word >> (8 * (offset % 4));
        Ok(value & (u64::MAX >> (64 - 8 * width.bytes())))
    }

    /// The memory, in words.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.words
    }

    /// Accesses to a place where nothing is to be read or written, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    fn register(&self, offset: u64) -> u32 {
        self.registers[offset as usize / 4]
    }

    /// The word that `otp_a` names.
    fn place(&self) -> usize {
        self.register(A) as usize % self.words.len()
    }

    /// The clock of the memory gets another level.
    fn clock(&mut self, is_high: bool) {
        if is_high {
            let is_ready = self.register(LOCK) != 0
                && self.register(D).is_power_of_two()
                && self.settled >= TO_SETTLE
                && VOLTAGES
                    .iter()
                    .all(|(at, value)| self.register(*at) == *value);
            self.pulse = is_ready.then_some(0);
        } else if self.pulse.take().is_some_and(|pulse| pulse >= PULSE) {
            let place = self.place();
            self.words[place] |= self.register(D);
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
            Q => self.words[self.place()],
            LOCK..=RSCTRL => self.register(offset),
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
    /// As [`Otp::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        one_word(offset, width)?;
        let data = match offset {
            // A read that is under way keeps the lock.
            LOCK => data as u32 & u32::from(self.busy == 0),
            RSCTRL => data as u32 & 0x3F,
            Q | 0x38.. => {
                self.off_map += 1;
                return Ok(());
            }
            _ => data as u32,
        };
        let before = std::mem::replace(&mut self.registers[offset as usize / 4], data);
        if offset == CK {
            if (before ^ data) & 1 != 0 {
                self.clock(data & 1 != 0);
            }
        } else if before != data {
            self.pulse = None;
            if VOLTAGES.iter().any(|(at, _)| *at == offset) {
                self.settled = 0;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
