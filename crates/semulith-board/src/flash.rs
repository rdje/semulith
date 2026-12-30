//! A serial NOR flash memory: the part beside a microcontroller that holds its programs (`MCU-FE310.3`, `MCU-RP2040.2`).
//!
//! The model has the commands that memories of this kind share, as the data sheet of one of them describes them
//! (W25Q128JV, §8), and its dossier is `profiles/spi-nor-lab-v0/`: reads over one, two and four lines, the write enable
//! latch, programming and erasing, the status registers and the reset. A command that is not among them is not guessed:
//! the memory lets the lines go, and the model notes the command.
//!
//! What differs from type to type is a [`Part`]. [`Flash::new`] is the one of the HiFive1 Rev B, an IS25LP032D of
//! 32 Mbit, whose data sheet the project does not have yet.
//!
//! - A write takes the time that §9.6 gives as typical. Until it is over the memory answers nothing but its status
//!   (§7.1.1), so a program that does not wait, or that runs from this memory meanwhile, finds nothing.
//! - A command that comes over other lines, in another clock mode, in parts of a byte, with a pause of another length or
//!   with more than belongs to it does nothing (§8 asks for whole bytes when a command writes; of the rest the data sheet
//!   says nothing).
//! - The commands over four lines work at once. On this kind of memory a bit of a status register allows them (§7.1.4),
//!   and the model has it set, as if whoever made the board had done so.
//! - With `A0h` in the eight mode bits behind the address of `BBh` and `EBh` a memory that can go on reading takes the
//!   next address without a command, which saves a microcontroller eight clocks at each read. Any other bits end it.
//!   While it waits for such an address it cannot know what the host means, so it takes its lines as they are, and one
//!   that nobody drives is high. That is how 32 clocks with every line high end it (RP2040 data sheet, §2.8.1.2). A
//!   read that is cut off before its mode bits changes nothing.
//! - A memory that cannot go on reading does not look at the mode bits.
use crate::spi::{Frame, Wires};

/// Bytes of the memory on the HiFive1 Rev B: 32 Mbit.
pub const SIZE: usize = 4 << 20;

/// What differs between types of memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// How many bytes it has: a whole number of MiB.
    pub size: usize,
    /// With `A0h` as its mode bits a read lets the next one begin without its command.
    pub goes_on: bool,
    /// `35h` gives a second status register, with the bit that allows four lines.
    pub has_second_status: bool,
}

/// Bytes of a page, which one programming command stays in.
const PAGE: usize = 256;

/// The status register's bits that say that a write is in progress and that writing is enabled.
const BUSY: u8 = 1;
const WEL: u8 = 1 << 1;
/// The second one's bit that says that the commands over four lines work.
const QE: u8 = 1 << 1;
/// The mode bits with which the next read has no command.
const GO_ON: u32 = 0xA0;

/// Picoseconds in a microsecond.
const US: u64 = 1_000_000;
/// The typical times of §9.6. The one for a whole memory is 40 s for 16 MiB there, and here it goes by the size.
const TO_PROGRAM: u64 = 400 * US;
const TO_ERASE_4K: u64 = 45_000 * US;
const TO_ERASE_32K: u64 = 120_000 * US;
const TO_ERASE_64K: u64 = 150_000 * US;
const TO_ERASE_MIB: u64 = 2_500_000 * US;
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
const READ_STATUS_2: u8 = 0x35;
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

const COMMANDS: [Shape; 18] = [
    shape(0x03, 1, 0, 1),
    shape(0x0B, 1, 8, 1),
    shape(0x3B, 1, 8, 2),
    shape(0x6B, 1, 8, 4),
    shape(0xBB, 2, 4, 2),
    shape(0xEB, 4, 6, 4),
    shape(READ_STATUS, 0, 0, 1),
    shape(READ_STATUS_2, 0, 0, 1),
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
    part: Part,
    bytes: Vec<u8>,
    is_selected: bool,
    /// The command since the select pin fell, and how many bits of its address and its mode it has heard.
    command: Option<Shape>,
    heard: u32,
    address: u32,
    mode: u32,
    pause: u32,
    /// The read that the next fall of the select pin begins again, and that this one has begun so.
    goes_on: Option<Shape>,
    is_open: bool,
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
    /// The erased memory of a HiFive1 Rev B.
    #[must_use]
    pub fn new() -> Self {
        Self::of(Part {
            size: SIZE,
            goes_on: false,
            has_second_status: false,
        })
    }

    /// An erased memory of this type.
    #[must_use]
    pub fn of(part: Part) -> Self {
        Self {
            part,
            bytes: vec![0xFF; part.size],
            is_selected: false,
            command: None,
            heard: 0,
            address: 0,
            mode: 0,
            pause: 0,
            goes_on: None,
            is_open: false,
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
        let is_whole = self.heard == 24;
        let at = self.address as usize % self.bytes.len();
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
            ERASE_ALL | ERASE_ALL_TOO => {
                let size = self.bytes.len();
                (Some((0, size)), (size >> 20) as u64 * TO_ERASE_MIB)
            }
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

    /// A clock before the data: the lines have a part of the address, then of the mode bits, and then nothing.
    fn clock(&mut self, shape: Shape, lines: u32) {
        let is_address = self.heard < 24;
        if is_address {
            self.address = self.address << shape.address | lines;
        } else {
            self.pause -= 1;
            if shape.address == 1 {
                return;
            }
            self.mode = self.mode << shape.address | lines;
        }
        self.heard += shape.address;
        if self.heard == 32 {
            let goes_on = self.part.goes_on && self.mode == GO_ON;
            self.goes_on = goes_on.then_some(shape);
        }
    }

    /// A frame has come that does not belong to the command. The rest of it is lost.
    fn is_lost(&mut self) {
        self.notes.out_of_form += 1;
        self.command = None;
        self.heard = u32::MAX;
    }

    /// A frame of the data, in its direction.
    fn data(&mut self, command: u8, sent: Option<u8>) -> u8 {
        match command {
            PROGRAM => {
                self.page.push(sent.unwrap_or(0xFF));
                0xFF
            }
            READ_STATUS => (u8::from(self.writes) * WEL) | (u8::from(self.left != 0) * BUSY),
            READ_STATUS_2 => QE,
            _ => {
                let byte = self.bytes[self.address as usize % self.bytes.len()];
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
        if is_selected == self.is_selected {
            // The pin of another device has moved.
            return;
        }
        if !is_selected {
            self.end();
        }
        self.is_selected = is_selected;
        self.command = self.goes_on;
        self.is_open = self.command.is_some();
        self.pause = self.command.map_or(0, |shape| shape.pause);
        (self.heard, self.mode) = (0, 0);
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
            let is_status = matches!(code, READ_STATUS | READ_STATUS_2);
            if self.left != 0 && (!is_status || self.is_resetting) {
                self.notes.too_early += 1;
                return LET_GO;
            }
            let has_it = code != READ_STATUS_2 || self.part.has_second_status;
            let is_it = |shape: &&Shape| shape.command == code && has_it;
            self.command = COMMANDS.iter().find(is_it).copied();
            if let Some(shape) = self.command {
                self.heard = 0;
                self.pause = shape.pause;
            } else if code != LET_GO {
                // Eight ones are no command: a host sends them to end a mode that a memory may have.
                self.notes.unknown += 1;
                self.notes.last_unknown = Some(code);
            }
            return LET_GO;
        };
        let is_address = shape.address > 0 && self.heard < 24;
        let is_pause = !is_address && self.pause > 0;
        let clocks = frame.bits.div_ceil(frame.lanes);
        // A read without a command cannot know over how many lines the host sends its address, and in a pause it is of
        // no matter.
        let lanes = if is_address {
            shape.address
        } else {
            shape.data
        };
        let is_free = is_pause || is_address && self.is_open;
        if !mode_fits || !is_free && (frame.lanes != lanes || frame.bits != 8) {
            self.is_lost();
            return LET_GO;
        }
        if !is_address && !is_pause {
            return self.data(shape.command, frame.sent);
        }
        let sent = u32::from(frame.sent.unwrap_or(LET_GO));
        // The first bits stand highest, and a line that is not driven is high.
        let high = 0xF << frame.lanes;
        for clock in 1..=clocks {
            if self.heard >= 24 && self.pause == 0 {
                // The frame is longer than the pause.
                self.is_lost();
                return LET_GO;
            }
            let lines = sent << (clock * frame.lanes) >> 8 & (0xF >> (4 - frame.lanes));
            self.clock(shape, (lines | high) & (0xF >> (4 - shape.address)));
        }
        LET_GO
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
