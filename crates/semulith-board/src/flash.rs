//! A serial NOR flash memory: the part beside the chip that holds the programs of the HiFive1 Rev B (`MCU-FE310.3`).
//!
//! The board carries an IS25LP032D of 32 Mbit, whose data sheet the project does not have yet. The model has the
//! commands that memories of this kind share, as the data sheet of another one describes them (W25Q128JV, §8), and its
//! dossier is `profiles/spi-nor-lab-v0/`: reads
//! over one, two and four lines, the write enable latch, programming and erasing, the status register and the reset. A
//! command that is not among them is not guessed: the memory lets the lines go, and the model notes the command.
//!
//! - A write takes the time that §9.6 gives as typical. Until it is over the memory answers nothing but its status
//!   (§7.1.1), so a program that does not wait, or that runs from this memory meanwhile, finds nothing.
//! - A command that comes over other lines, in another clock mode, in parts of a byte, with a pause of another length or
//!   with more than belongs to it does nothing (§8 asks for whole bytes when a command writes; of the rest the data sheet
//!   says nothing).
//! - The commands over four lines work at once. On this kind of memory a bit of a status register allows them (§7.1.4),
//!   and the model has it set, as if whoever made the board had done so.
//! - The eight mode bits behind the address of `BBh` and `EBh` are not looked at: continuous reading is not modelled.
use crate::spi::{Frame, Wires};

/// Bytes of the board's memory: 32 Mbit.
pub const SIZE: usize = 4 << 20;
/// Bytes of a page, which one programming command stays in.
const PAGE: usize = 256;

/// The status register's bits that say that a write is in progress and that writing is enabled.
const BUSY: u8 = 1;
const WEL: u8 = 1 << 1;

/// Picoseconds in a microsecond.
const US: u64 = 1_000_000;
/// The typical times of §9.6. The one for the whole memory is of a part with four times the size, so a quarter of it.
const TO_PROGRAM: u64 = 400 * US;
const TO_ERASE_4K: u64 = 45_000 * US;
const TO_ERASE_32K: u64 = 120_000 * US;
const TO_ERASE_64K: u64 = 150_000 * US;
const TO_ERASE_ALL: u64 = 10_000_000 * US;
/// What a reset takes (§6.4).
const TO_RESET: u64 = 30 * US;

/// How the bytes after a command come: lines and clocks.
#[derive(Clone, Copy, Debug)]
struct Shape {
    command: u8,
    /// Lines of the three bytes of the address. 0: the command has no address.
    address: u32,
    /// Clocks between the address and the data.
    pause: u32,
    /// Lines of the data. 0: the command has none.
    data: u32,
}

const fn shape(command: u8, address: u32, pause: u32, data: u32) -> Shape {
    Shape {
        command,
        address,
        pause,
        data,
    }
}

const READ_STATUS: u8 = 0x05;
const ENABLE: u8 = 0x06;
const DISABLE: u8 = 0x04;
const PROGRAM: u8 = 0x02;
const ERASE_4K: u8 = 0x20;
const ERASE_32K: u8 = 0x52;
const ERASE_64K: u8 = 0xD8;
const ERASE_ALL: u8 = 0xC7;
const ERASE_ALL_TOO: u8 = 0x60;
const ENABLE_RESET: u8 = 0x66;
const RESET: u8 = 0x99;

const COMMANDS: [Shape; 17] = [
    shape(0x03, 1, 0, 1),
    shape(0x0B, 1, 8, 1),
    shape(0x3B, 1, 8, 2),
    shape(0x6B, 1, 8, 4),
    shape(0xBB, 2, 4, 2),
    shape(0xEB, 4, 6, 4),
    shape(READ_STATUS, 0, 0, 1),
    shape(ENABLE, 0, 0, 0),
    shape(DISABLE, 0, 0, 0),
    shape(PROGRAM, 1, 0, 1),
    shape(ERASE_4K, 1, 0, 0),
    shape(ERASE_32K, 1, 0, 0),
    shape(ERASE_64K, 1, 0, 0),
    shape(ERASE_ALL, 0, 0, 0),
    shape(ERASE_ALL_TOO, 0, 0, 0),
    shape(ENABLE_RESET, 0, 0, 0),
    shape(RESET, 0, 0, 0),
];

/// What a program did that the memory did not answer. No read of the memory says so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Commands that the model does not have, and the last of them.
    pub unknown: u64,
    /// The last command that the model does not have.
    pub last_unknown: Option<u8>,
    /// Frames that came in another form than the command has them, or after its end.
    pub out_of_form: u64,
    /// Commands that write and came while writing was not enabled.
    pub not_enabled: u64,
    /// Commands that came before the memory was ready again.
    pub too_early: u64,
}

/// The memory.
#[derive(Clone, Debug)]
pub struct Flash {
    bytes: Vec<u8>,
    is_selected: bool,
    /// The command since the select pin fell, and the bytes of its address so far.
    command: Option<Shape>,
    heard: u32,
    address: u32,
    pause: u32,
    /// The bytes to be programmed, which take effect when the select pin rises.
    page: Vec<u8>,
    writes: bool,
    resets: bool,
    /// Picoseconds until the memory is ready again, and that it is a reset which takes them.
    left: u64,
    is_resetting: bool,
    notes: Notes,
}

impl Flash {
    /// An erased memory.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bytes: vec![0xFF; SIZE],
            is_selected: false,
            command: None,
            heard: 0,
            address: 0,
            pause: 0,
            page: Vec::new(),
            writes: false,
            resets: false,
            left: 0,
            is_resetting: false,
            notes: Notes::default(),
        }
    }

    /// Write `image` at `at`, as whoever makes the board does. False if it does not fit, and nothing is written.
    #[must_use]
    pub fn put(&mut self, at: usize, image: &[u8]) -> bool {
        let there = at
            .checked_add(image.len())
            .and_then(|end| self.bytes.get_mut(at..end));
        there.map(|there| there.copy_from_slice(image)).is_some()
    }

    /// What it holds.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// What it did not answer.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.notes
    }

    /// A cycle passes of a clock with `hz` cycles in a second. A part of a picosecond counts as one.
    #[inline]
    pub fn passes(&mut self, hz: u64) {
        if self.left != 0 {
            self.waits(1_000_000_000_000_u64.div_ceil(hz));
        }
    }

    fn waits(&mut self, picoseconds: u64) {
        self.left = self.left.saturating_sub(picoseconds);
        if self.left == 0 {
            (self.writes, self.is_resetting) = (false, false);
        }
    }

    /// The select pin rises: a command that writes begins now. What it changes is there at once, and cannot be seen
    /// before its time is over.
    fn end(&mut self) {
        // Any other command between the two that make a reset ends the first one's effect.
        let resets = std::mem::take(&mut self.resets);
        let Some(Shape { command, .. }) = self.command.take() else {
            return;
        };
        let is_whole = self.heard == 3;
        let at = self.address as usize % SIZE;
        let erases = |size: usize| (at / size * size, size);
        let (erased, time) = match command {
            ENABLE => {
                self.writes = true;
                return;
            }
            DISABLE => {
                self.writes = false;
                return;
            }
            RESET if resets => {
                (self.writes, self.is_resetting, self.left) = (false, true, TO_RESET);
                return;
            }
            ENABLE_RESET => {
                self.resets = true;
                return;
            }
            PROGRAM if !self.page.is_empty() => (None, TO_PROGRAM),
            ERASE_4K if is_whole => (Some(erases(0x1000)), TO_ERASE_4K),
            ERASE_32K if is_whole => (Some(erases(0x8000)), TO_ERASE_32K),
            ERASE_64K if is_whole => (Some(erases(0x1_0000)), TO_ERASE_64K),
            ERASE_ALL | ERASE_ALL_TOO => (Some((0, SIZE)), TO_ERASE_ALL),
            _ => return,
        };
        if !self.writes {
            self.notes.not_enabled += 1;
            return;
        }
        self.left = time;
        if let Some((from, size)) = erased {
            self.bytes[from..from + size].fill(0xFF);
            return;
        }
        // The address stays in its page, and only the last 256 bytes of a longer one count.
        let start = at / PAGE * PAGE;
        for (index, byte) in self.page.iter().enumerate() {
            if index + PAGE >= self.page.len() {
                self.bytes[start + (at + index) % PAGE] &= byte;
            }
        }
    }

    /// A frame of the data, in its direction.
    fn data(&mut self, command: u8, sent: Option<u8>) -> u8 {
        match command {
            PROGRAM => {
                self.page.push(sent.unwrap_or(0xFF));
                0xFF
            }
            READ_STATUS => (u8::from(self.writes) * WEL) | (u8::from(self.left != 0) * BUSY),
            _ => {
                let byte = self.bytes[self.address as usize % SIZE];
                self.address = self.address.wrapping_add(1);
                byte
            }
        }
    }
}

impl Default for Flash {
    fn default() -> Self {
        Self::new()
    }
}

impl Wires for Flash {
    fn select(&mut self, levels: u32) {
        let is_selected = levels & 1 == 0;
        if self.is_selected && !is_selected {
            self.end();
        }
        self.is_selected = is_selected;
        self.command = None;
        self.heard = 0;
        self.page.clear();
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        const LET_GO: u8 = 0xFF;
        if !self.is_selected {
            return LET_GO;
        }
        // Modes 0 and 3 sample at the rising edge.
        let mode_fits = matches!(frame.mode, 0 | 3);
        let Some(shape) = self.command else {
            let code = frame.sent.unwrap_or(LET_GO);
            if self.heard > 0 {
                return LET_GO;
            }
            self.heard = u32::MAX;
            if frame.lanes != 1 || frame.bits != 8 || !mode_fits {
                self.notes.out_of_form += 1;
                return LET_GO;
            }
            if self.left != 0 && (code != READ_STATUS || self.is_resetting) {
                self.notes.too_early += 1;
                return LET_GO;
            }
            self.command = COMMANDS.iter().find(|shape| shape.command == code).copied();
            if let Some(shape) = self.command {
                self.heard = 0;
                self.pause = shape.pause;
            } else {
                self.notes.unknown += 1;
                self.notes.last_unknown = Some(code);
            }
            return LET_GO;
        };
        let is_address = shape.address > 0 && self.heard < 3;
        let is_pause = !is_address && self.pause > 0;
        let clocks = frame.bits.div_ceil(frame.lanes);
        let lanes = if is_address {
            shape.address
        } else {
            shape.data
        };
        let fits = if is_pause {
            clocks <= self.pause
        } else {
            frame.lanes == lanes && frame.bits == 8
        };
        if !fits || !mode_fits {
            self.notes.out_of_form += 1;
            self.command = None;
            self.heard = u32::MAX;
            return LET_GO;
        }
        if is_pause {
            self.pause -= clocks;
            return LET_GO;
        }
        if is_address {
            self.address = self.address << 8 | u32::from(frame.sent.unwrap_or(LET_GO));
            self.heard += 1;
            return LET_GO;
        }
        self.data(shape.command, frame.sent)
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
