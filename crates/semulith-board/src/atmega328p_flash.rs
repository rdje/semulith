//! The program memory of the ATmega328P (data sheet, §27 and §28), unit `atmega328p-flash-lab-v0`: 32 kibibytes that
//! a program can write itself. This is how an Arduino gets a new sketch without another tool.
//!
//! The memory has pages of 64 words. The instruction SPM erases one, fills a buffer word by word, and writes the
//! buffer into the page. It works only from the section at the end of the memory, the one of the boot loader. A
//! program says with a store to `SPMCSR` what the next SPM does, and has four cycles to execute it.
//!
//! LPM reads the memory, and with the same register also the fuses, the lock bits and the signature.
//!
//! [`Flash::cycle`] lets a cycle of the processor pass, and [`Flash::tick`] one of the calibrated oscillator, which
//! times the writes. Addresses of instructions count words, and those of LPM and SPM count bytes.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `TIME`: to erase or to write takes 4.5 milliseconds.
//! - `BUSY-STORE`: while that lasts, a store to `SPMCSR` changes only SPMIE.
//! - `UNERASED`: a page that was not erased has a 1 afterwards where both words have one.
//! - `WORD-BITS`: Z6 to Z1 do nothing when a page is written.
//! - `BLOCKED-READ`: a blocked section reads as ones.
//! - `LOCKED-READ`: LPM reads ones where the lock bits do not allow it.
//! - `FUSES-OTHER`: only Z1 and Z0 choose a byte of fuses, and bits without a name are 1.
//! - `SIGNATURE-OTHER`: the other addresses of the signature read as ones.
//! - `SIGNATURE-WITH`: SIGRD together with more than SPMEN does nothing.
//! - `RESET-TIME`: a write is complete at once when a reset comes.
//! - `POWER`: a page that was being changed when the supply went is erased.
use crate::atmega328p_bus::Registers;
use crate::atmega328p_clock::Fuses;

/// Where the register is, among the data.
pub const SPMCSR: u16 = 0x57;

/// `SPMCSR`: SPMIE, RWWSB, SIGRD, RWWSRE, BLBSET, PGWRT, PGERS and SPMEN.
const INTERRUPTS: u8 = 1 << 7;
const BLOCKED: u8 = 1 << 6;
const SIGNATURE: u8 = 1 << 5;
const OPEN: u8 = 1 << 4;
const LOCK: u8 = 1 << 3;
const WRITE: u8 = 1 << 2;
const ERASE: u8 = 1 << 1;
const ENABLE: u8 = 1;

/// The memory, in bytes, and the words of a page.
pub const SIZE: usize = 0x8000;
const PAGE: usize = 64;
/// The first page that can only be written while the processor stands still.
const HALTING: u16 = 224;

/// The cycles in which SPM has to follow, and those that are left of them when it is too late for LPM.
const TIME_TO_FOLLOW: u8 = 4;
const TOO_LATE_TO_READ: u8 = 1;
/// 4.5 milliseconds of 8 MHz.
const TIME_OF_A_WRITE: u32 = 36_000;

/// The lock bits. One that is 0 forbids something.
const BOOT_READ: u8 = 1 << 5;
const BOOT_WRITE: u8 = 1 << 4;
const APPLICATION_READ: u8 = 1 << 3;
const APPLICATION_WRITE: u8 = 1 << 2;
/// The bits of the lock byte and of the extended fuses that have no name.
const NO_LOCKS: u8 = 0b1100_0000;
const NO_FUSES: u8 = 0b1111_1000;

/// Three bytes that say which chip it is (Table 28-10).
const WHICH_CHIP: [u8; 3] = [0x1E, 0x95, 0x0F];

/// What takes its time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Erase(u16),
    Write(u16),
    Lock(u8),
}

/// The memory with its register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flash {
    words: Box<[u16]>,
    fuses: Fuses,
    lock: u8,
    /// The byte for the calibrated oscillator.
    calibration: u8,
    buffer: [u16; PAGE],
    /// One bit for each word of the buffer that has been written.
    loaded: u64,
    /// SPMIE, and the bits below RWWSB.
    asks: bool,
    command: u8,
    /// The cycles in which an instruction has to follow.
    left: u8,
    /// RWWSB.
    is_blocked: bool,
    /// What is on its way, and its cycles of the calibrated oscillator.
    work: Option<(Work, u32)>,
    is_eeprom_busy: bool,
    /// What a program writes to `SPMCSR` in this cycle.
    written: Option<u8>,
}

/// What a program can ask for: SPMEN alone or with one more bit.
const fn is_a_command(data: u8) -> bool {
    matches!(data & !ENABLE, 0 | SIGNATURE | OPEN | LOCK | WRITE | ERASE) && data & ENABLE != 0
}

impl Flash {
    /// A chip that holds `program`, as many bytes as there are, and ones behind it.
    ///
    /// # Panics
    ///
    /// If the program is longer than the memory.
    #[must_use]
    pub fn new(program: &[u8], fuses: Fuses, lock: u8, calibration: u8) -> Self {
        assert!(program.len() <= SIZE);
        let mut bytes = program.to_vec();
        bytes.resize(SIZE, 0xFF);
        Self {
            words: bytes
                .chunks(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect(),
            fuses,
            lock: lock | NO_LOCKS,
            calibration,
            buffer: [0xFFFF; PAGE],
            loaded: 0,
            asks: false,
            command: 0,
            left: 0,
            is_blocked: false,
            work: None,
            is_eeprom_busy: false,
            written: None,
        }
    }

    /// The memory as it is now, in words.
    #[must_use]
    pub fn words(&self) -> &[u16] {
        &self.words
    }

    /// The lock bits as they are now.
    #[must_use]
    pub const fn lock(&self) -> u8 {
        self.lock
    }

    /// The first word of the section of the boot loader (Table 27-13).
    #[must_use]
    pub const fn boot(&self) -> u16 {
        0x4000 - (0x100 << (3 - (self.fuses.high >> 1 & 3)))
    }

    /// The word at which the program begins after a reset (Table 27-4).
    #[must_use]
    pub const fn start(&self) -> u16 {
        if self.fuses.high & 1 == 0 {
            self.boot()
        } else {
            0
        }
    }

    const fn allows(&self, bit: u8) -> bool {
        self.lock & bit != 0
    }

    /// The word of the program at this address.
    #[must_use]
    pub fn fetch(&self, word: u16) -> u16 {
        let word = word & 0x3FFF;
        if self.is_blocked && word < HALTING * PAGE as u16 {
            return 0xFFFF;
        }
        self.words[usize::from(word)]
    }

    /// LPM in the instruction at the word `from`.
    pub fn load(&mut self, from: u16, z: u16) -> u8 {
        let is_in_time = self.work.is_none() && self.left > TOO_LATE_TO_READ;
        if is_in_time && self.command & (SIGNATURE | LOCK) != 0 {
            let is_signature = std::mem::take(&mut self.command) & SIGNATURE != 0;
            return if is_signature {
                self.signature(z)
            } else {
                self.fuse(z)
            };
        }
        let word = z >> 1 & 0x3FFF;
        let is_allowed = match (from >= self.boot(), word >= self.boot()) {
            (true, false) => self.allows(APPLICATION_READ),
            (false, true) => self.allows(BOOT_READ),
            _ => true,
        };
        if !is_allowed {
            return 0xFF;
        }
        self.fetch(word).to_le_bytes()[usize::from(z & 1)]
    }

    const fn fuse(&self, z: u16) -> u8 {
        match z & 3 {
            0 => self.fuses.low,
            1 => self.lock,
            2 => self.fuses.extended | NO_FUSES,
            _ => self.fuses.high,
        }
    }

    const fn signature(&self, z: u16) -> u8 {
        match z {
            0 => WHICH_CHIP[0],
            1 => self.calibration,
            2 => WHICH_CHIP[1],
            4 => WHICH_CHIP[2],
            _ => 0xFF,
        }
    }

    /// SPM in the instruction at the word `from`, with R1 and R0 in `value`.
    pub fn store(&mut self, from: u16, z: u16, value: u16) {
        if self.work.is_some() || self.is_eeprom_busy || from < self.boot() {
            return;
        }
        let page = z >> 7 & 0xFF;
        let work = match self.command & !ENABLE {
            0 if self.command != 0 => {
                self.fill(z >> 1, value);
                None
            }
            OPEN => None,
            LOCK => Some(Work::Lock(value as u8)),
            WRITE if self.may_change(page) => Some(Work::Write(page)),
            ERASE if self.may_change(page) => Some(Work::Erase(page)),
            WRITE | ERASE => {
                self.command = 0;
                return;
            }
            _ => return,
        };
        match work {
            None => (self.command, self.is_blocked) = (0, false),
            Some(Work::Lock(_)) => {}
            Some(Work::Erase(page) | Work::Write(page)) => self.is_blocked |= page < HALTING,
        }
        self.work = work.map(|work| (work, TIME_OF_A_WRITE));
    }

    /// A word for the buffer. Each one can be written once.
    fn fill(&mut self, word: u16, value: u16) {
        let index = usize::from(word) % PAGE;
        if self.loaded >> index & 1 == 0 {
            self.buffer[index] = value;
            self.loaded |= 1 << index;
        }
    }

    fn empty(&mut self) {
        (self.buffer, self.loaded) = ([0xFFFF; PAGE], 0);
    }

    fn may_change(&self, page: u16) -> bool {
        self.allows(if page * PAGE as u16 >= self.boot() {
            BOOT_WRITE
        } else {
            APPLICATION_WRITE
        })
    }

    /// One cycle of the processor passes.
    pub fn cycle(&mut self) {
        if self.work.is_none() && self.command != 0 {
            self.left -= 1;
            if self.left == 0 {
                self.command = 0;
            }
        }
        let Some(data) = self.written.take() else {
            return;
        };
        if self.is_eeprom_busy {
            return;
        }
        self.asks = data & INTERRUPTS != 0;
        if self.work.is_none() {
            let command = data & !(INTERRUPTS | BLOCKED);
            self.command = if is_a_command(command) { command } else { 0 };
            self.left = TIME_TO_FOLLOW;
            if self.command & OPEN != 0 {
                self.empty();
            }
        }
    }

    /// One cycle of the calibrated oscillator passes.
    pub fn tick(&mut self) {
        if let Some((_, left)) = &mut self.work {
            *left -= 1;
            if *left == 0 {
                self.finish();
            }
        }
    }

    fn finish(&mut self) {
        let Some((work, _)) = self.work.take() else {
            return;
        };
        self.command = 0;
        match work {
            Work::Lock(bits) => self.lock &= bits | NO_LOCKS,
            Work::Erase(page) => self.page(page).fill(0xFFFF),
            Work::Write(page) => {
                let buffer = self.buffer;
                self.page(page)
                    .iter_mut()
                    .zip(buffer)
                    .for_each(|(word, new)| *word &= new);
                self.empty();
            }
        }
    }

    fn page(&mut self, page: u16) -> &mut [u16] {
        let first = usize::from(page) * PAGE;
        &mut self.words[first..first + PAGE]
    }

    /// Whether the processor has to stand still.
    #[must_use]
    pub const fn is_halting(&self) -> bool {
        matches!(self.work, Some((Work::Erase(page) | Work::Write(page), _)) if page >= HALTING)
    }

    /// Whether something is on its way, so that the EEPROM cannot be written.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.work.is_some()
    }

    /// Whether a byte of the EEPROM is being written. When that begins, the buffer is lost.
    pub fn set_eeprom_busy(&mut self, is_busy: bool) {
        self.is_eeprom_busy = is_busy;
        if is_busy {
            self.empty();
        }
    }

    /// Whether the memory asks for its interrupt.
    #[must_use]
    pub const fn requests(&self) -> bool {
        self.asks && self.command & ENABLE == 0
    }

    /// Whether the lock bits allow an interrupt to the instruction at the word `from`.
    #[must_use]
    pub const fn allows_interrupts(&self, from: u16, are_vectors_in_boot: bool) -> bool {
        match (from >= self.boot(), are_vectors_in_boot) {
            (false, true) => self.allows(APPLICATION_READ),
            (true, false) => self.allows(BOOT_READ),
            _ => true,
        }
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        self.finish();
        self.empty();
        (self.asks, self.command, self.is_blocked, self.written) = (false, 0, false, None);
    }

    /// The supply goes.
    pub fn lose_power(&mut self) {
        if let Some((Work::Erase(page) | Work::Write(page), _)) = self.work.take() {
            self.page(page).fill(0xFFFF);
        }
        self.reset();
    }
}

impl Registers for Flash {
    fn read(&mut self, at: u16) -> Option<u8> {
        let flag = |is: bool, bit| if is { bit } else { 0 };
        (at == SPMCSR)
            .then(|| self.command | flag(self.asks, INTERRUPTS) | flag(self.is_blocked, BLOCKED))
    }

    /// SBI and CBI do not reach the register, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        (at == SPMCSR).then(|| self.written = Some(data))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
