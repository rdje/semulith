//! What the second microcontroller of the micro:bit V2 does on the board's two wires.
//!
//! The maker calls it the interface MCU. It connects the board to a computer: its program, DAPLink, writes the flash memory of the other chip and
//! carries the serial line to USB. For that the laboratory has the command and the terminal. This model is its other side: two addresses on the
//! wires of the motion sensor. At 0x70 a program asks what the board is and how it gets its power. At 0x72 it finds a memory of 127 KiB, which
//! the computer sees as a file, and in which programs keep their log.
//!
//! The source is the maker's "micro:bit I2C Protocol Specification", version 2.03. Where that says nothing, this model does what the published
//! program does: an answer that is not ready is the error "busy", and so is what stands behind an answer of one byte.
use crate::two_wire::{Registers, Target};

/// The addresses.
const TALKS: u8 = 0x70;
const STORES: u8 = 0x72;

/// Bytes that one transfer can have: a sector, and what stands before it.
const MOST: usize = 1024 + 8;
/// Bytes that are erased at once, and all of them.
const SECTOR: usize = 1024;
const SIZE: usize = 127 * SECTOR;

/// The first byte of an answer that says what is wrong.
const ERROR: u8 = 0x20;
const UNKNOWN_COMMAND: u8 = 0x32;
const COMMAND_DISALLOWED: u8 = 0x33;
const UNKNOWN_PROPERTY: u8 = 0x34;
const WRONG_SIZE: u8 = 0x35;
const READ_DISALLOWED: u8 = 0x36;
const WRITE_DISALLOWED: u8 = 0x37;
const WRITE_FAILS: u8 = 0x38;
const BUSY: u8 = 0x39;

/// The board of the circuit diagram 2.0.
const BOARD: u16 = 0x9904;
const PROTOCOL: u16 = 2;
const DAPLINK: u16 = 257;
/// Power comes from USB, 5 volts in millionths, and a computer is there.
const USB_ONLY: u8 = 1;
const USB_VOLTAGE: u32 = 5_000_000;
const USB_CONNECTED: u8 = 2;

const MICROSECOND: u64 = 1_000_000;
/// How long it takes to look at a command. This is assumed too: the program does it when it comes to it.
const THINKS: u64 = 50 * MICROSECOND;
/// What the memory takes for a word and for a sector. This is assumed, in the order of what such memories take: the data sheet of the chip is not
/// held here.
const PROGRAMS: u64 = 65 * MICROSECOND;
const ERASES: u64 = 14_000 * MICROSECOND;

/// How the memory looks as a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File {
    /// Eight letters and three.
    pub name: [u8; 11],
    /// Whether a computer sees it.
    pub is_visible: bool,
    /// Its bytes, as they stand in the memory.
    pub size: u32,
    /// From where to where it is shown as digits.
    pub window: [u32; 2],
}

impl File {
    const FIRST: Self = Self {
        name: *b"DATA    BIN",
        is_visible: false,
        size: (SIZE - SECTOR) as u32,
        window: [0; 2],
    };
}

/// What is behind the wires.
#[derive(Clone, PartialEq, Eq)]
struct Inside {
    /// The transfer that goes on: its address, and whether the chip gives.
    called: Option<(u8, bool)>,
    taken: Vec<u8>,
    answer: [u8; MOST],
    /// How many bytes of it were given.
    given: usize,
    /// It pulls the line down that says that an answer is there.
    calls: bool,
    /// The address and the time until what was taken has been done.
    does: Option<(u8, u64)>,
    memory: Vec<u8>,
    file: File,
    /// The file as it stands in the memory of the chip.
    kept: File,
}

impl std::fmt::Debug for Inside {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Not the memory.
        f.debug_struct("Inside")
            .field("called", &self.called)
            .field("calls", &self.calls)
            .field("does", &self.does)
            .field("file", &self.file)
            .finish_non_exhaustive()
    }
}

/// The error "busy", which stands there until there is an answer.
const NO_ANSWER: [u8; MOST] = {
    let mut answer = [0; MOST];
    (answer[0], answer[1]) = (ERROR, BUSY);
    answer
};

/// The four bytes, the highest one first.
fn number(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .fold(0, |all, byte| all << 8 | usize::from(*byte))
}

impl Inside {
    fn answers(&mut self, bytes: &[u8]) {
        self.answer[..bytes.len()].copy_from_slice(bytes);
    }

    /// What a program wrote to 0x70.
    fn talks(&mut self) {
        let property = self.taken.get(1).copied().unwrap_or_default();
        let answer = match self.taken[0] {
            0x10 => Self::reads(property),
            0x11 => Err(COMMAND_DISALLOWED),
            0x12 => self.writes(property).map(|()| vec![0x13, property]),
            // Its own answers, sent back to it: it says nothing to them.
            0x13 | ERROR => Ok(vec![0, 0]),
            _ => Err(UNKNOWN_COMMAND),
        };
        self.answers(&answer.unwrap_or_else(|why| vec![ERROR, why]));
        // What stands behind it is 0 here.
        self.calls = true;
    }

    fn reads(property: u8) -> Result<Vec<u8>, u8> {
        let value = match property {
            1 => BOARD.to_le_bytes().to_vec(),
            2 => PROTOCOL.to_le_bytes().to_vec(),
            3 => DAPLINK.to_le_bytes().to_vec(),
            4 => vec![USB_ONLY],
            // The battery comes first.
            5 => [0, USB_VOLTAGE].map(u32::to_le_bytes).concat(),
            6 => vec![USB_CONNECTED],
            7 => return Err(READ_DISALLOWED),
            _ => return Err(UNKNOWN_PROPERTY),
        };
        Ok([&[0x11, property, value.len() as u8], value.as_slice()].concat())
    }

    /// With a computer at USB it does not turn itself off, and the light of the power stays on. So nothing changes.
    fn writes(&self, property: u8) -> Result<(), u8> {
        let size = self.taken.get(2).copied().unwrap_or_default();
        let value = self.taken.get(3).copied().unwrap_or_default();
        match property {
            1..=6 => Err(WRITE_DISALLOWED),
            7 | 8 | 10 if size != 1 => Err(WRONG_SIZE),
            7 if value != 8 => Err(WRITE_FAILS),
            7 | 8 | 10 => Ok(()),
            _ => Err(UNKNOWN_PROPERTY),
        }
    }

    /// What a program wrote to 0x72.
    fn stores(&mut self) {
        let taken = std::mem::take(&mut self.taken);
        let (command, data) = (taken[0], &taken[1..]);
        let is_done = match (command, data.len()) {
            (..=3 | 9, 0) => {
                let file = self.file;
                let [from, to] = file.window.map(u32::to_be_bytes);
                match command {
                    1 => self.answer[1..12].copy_from_slice(&file.name),
                    2 => self.answer[1..5].copy_from_slice(&file.size.to_be_bytes()),
                    3 => self.answer[1] = file.is_visible.into(),
                    _ => self.answer[1..9].copy_from_slice(&[from, to].concat()),
                }
                true
            }
            (1, 11) | (2, 4) | (3, 1) | (9, 8) => {
                self.answer[1..taken.len()].copy_from_slice(data);
                self.names(command, data)
            }
            (4, _) => {
                self.kept = self.file;
                true
            }
            (5, _) => {
                (self.file, self.kept) = (File::FIRST, File::FIRST);
                true
            }
            (6, _) => {
                self.answer[1] = (SIZE / SECTOR) as u8;
                true
            }
            (7, _) => {
                self.answer[1..3].copy_from_slice(&(SECTOR as u16).to_be_bytes());
                true
            }
            (8, _) => true,
            (10..=12, 7..) => self.works(command, &taken),
            _ => false,
        };
        if is_done {
            self.answer[0] = command;
        } else {
            self.answer = NO_ANSWER;
        }
        self.calls = true;
    }

    /// The file gets a name, a size, or what else there is. The answer is whether that is allowed.
    fn names(&mut self, command: u8, data: &[u8]) -> bool {
        let number = number(data) as u32;
        match command {
            1 => {
                let is_name = |c: &u8| matches!(c, b'A'..=b'Z' | b'0'..=b'9' | b'_' | b' ');
                let is_right = data[0] != b' ' && data.iter().all(is_name);
                if is_right {
                    self.file.name.copy_from_slice(data);
                    let is_known = [b"BIN", b"TXT", b"CSV", b"HTM", b"WAV"]
                        .iter()
                        .any(|ending| data[8..] == ending[..]);
                    if !is_known {
                        self.file.name[8..].copy_from_slice(b"BIN");
                    }
                }
                is_right
            }
            2 => {
                let is_right = number as usize <= SIZE;
                if is_right {
                    self.file.size = number;
                }
                is_right
            }
            3 => {
                self.file.is_visible = data[0] != 0;
                true
            }
            _ => {
                let window =
                    [&data[..4], &data[4..]].map(|half| crate::interface_chip::number(half) as u32);
                let is_right = window[0] <= window[1];
                if is_right {
                    self.file.window = window;
                }
                is_right
            }
        }
    }

    /// Reads, writes or erases the memory. The answer is whether it can be done.
    fn works(&mut self, command: u8, taken: &[u8]) -> bool {
        let at = number(&taken[1..4]);
        if command == 12 {
            let last = number(&taken[5..8]);
            let is_right = at.is_multiple_of(SECTOR)
                && last.is_multiple_of(SECTOR)
                && at <= last
                && last < SIZE;
            if is_right {
                self.memory[at..last + SECTOR].fill(0xFF);
            }
            return is_right;
        }
        let size = number(&taken[4..8]);
        let end = at + size;
        if command == 10 {
            let is_right = at < SIZE;
            if is_right {
                self.answer[..8].copy_from_slice(&taken[..8]);
                // An answer that is too long for one transfer has none of its bytes.
                if 8 + size <= MOST && end <= SIZE {
                    self.answer[8..8 + size].copy_from_slice(&self.memory[at..end]);
                }
            }
            return is_right;
        }
        let is_right = taken.len() == 8 + size
            && end <= SIZE
            && at.is_multiple_of(4)
            && size.is_multiple_of(4);
        if is_right {
            // A bit that is 0 stays 0 until its sector is erased.
            let bytes = self.memory[at..end].iter_mut().zip(&taken[8..]);
            bytes.for_each(|(old, new)| *old &= new);
            self.answers(taken);
        }
        // It looks whether the bytes are there.
        is_right && self.memory[at..end] == taken[8..]
    }

    /// How long that takes, in picoseconds.
    fn time(&self, address: u8) -> u64 {
        let words = (self.taken.len().saturating_sub(8) / 4) as u64;
        let sectors = |all: &[u8]| {
            let [first, last] = [&all[1..4], &all[5..8]].map(|place| number(place) / SECTOR);
            (last + 1).saturating_sub(first).min(SIZE / SECTOR) as u64
        };
        let more = match (address, self.taken[0]) {
            (STORES, 11) => words * PROGRAMS,
            (STORES, 12) if self.taken.len() >= 8 => sectors(&self.taken) * ERASES,
            (STORES, 4) if self.kept != self.file => ERASES,
            (STORES, 5) => ERASES,
            _ => 0,
        };
        THINKS + more
    }
}

impl Registers for Inside {
    fn is_called(&mut self, address: u8, is_read: bool) -> bool {
        let is_own = [TALKS, STORES].contains(&address);
        if is_own {
            self.called = Some((address, is_read));
            self.given = 0;
            if !is_read {
                self.taken.clear();
            }
        }
        is_own
    }

    fn takes(&mut self, byte: u8) -> bool {
        let is_room = self.taken.len() < MOST;
        if is_room {
            self.taken.push(byte);
        }
        is_room
    }

    fn gives(&mut self) -> u8 {
        let byte = self.answer.get(self.given).copied().unwrap_or_default();
        self.given += 1;
        byte
    }

    fn ends(&mut self) {
        match self.called.take() {
            // Nothing, and what does nothing: it wakes the chip up.
            Some((_, false)) if self.taken.first().is_none_or(|first| *first == 0) => {}
            Some((address, false)) => self.does = Some((address, self.time(address))),
            // One answer for one question.
            Some((_, true)) => (self.answer, self.calls) = (NO_ANSWER, false),
            None => {}
        }
    }
}

/// The second microcontroller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceChip {
    wires: Target,
    inside: Inside,
}

impl Default for InterfaceChip {
    fn default() -> Self {
        Self {
            wires: Target::default(),
            inside: Inside {
                called: None,
                taken: Vec::new(),
                answer: NO_ANSWER,
                given: 0,
                calls: false,
                does: None,
                memory: vec![0xFF; SIZE],
                file: File::FIRST,
                kept: File::FIRST,
            },
        }
    }
}

impl InterfaceChip {
    /// The wires have these levels now.
    pub fn sees(&mut self, scl: bool, sda: bool) {
        self.wires.sees(scl, sda, &mut self.inside);
    }

    /// Whether it lets SDA go. If not, SDA is 0. It never holds SCL.
    #[must_use]
    pub const fn sda(&self) -> bool {
        self.wires.sda()
    }

    /// It pulls the line down that it shares with the motion sensor: an answer is there.
    #[must_use]
    pub const fn calls(&self) -> bool {
        self.inside.calls
    }

    /// Time goes on.
    pub fn passes(&mut self, picoseconds: u64) {
        let Some((address, left)) = self.inside.does else {
            return;
        };
        let left = left.saturating_sub(picoseconds);
        self.inside.does = (left > 0).then_some((address, left));
        if left == 0 {
            if address == TALKS {
                self.inside.talks();
            } else {
                self.inside.stores();
            }
        }
    }

    /// The memory that programs keep their log in.
    #[must_use]
    pub fn memory(&self) -> &[u8] {
        &self.inside.memory
    }

    /// The memory as a file.
    #[must_use]
    pub const fn file(&self) -> &File {
        &self.inside.file
    }

    /// The name and the bytes of the file that a computer sees, if a program lets it see one.
    #[must_use]
    pub fn shown(&self) -> Option<(String, Vec<u8>)> {
        let Inside { file, memory, .. } = &self.inside;
        let [from, to] = file.window.map(|place| (place as usize).min(SIZE));
        let digit = |four: u8| b"0123456789ABCDEF"[usize::from(four)];
        let digits = memory[from..to]
            .iter()
            .flat_map(|byte| [digit(byte >> 4), digit(byte & 0xF)]);
        let before = memory[..from].iter().copied();
        let all = before.chain(digits).chain(memory[to..].iter().copied());
        let size = file.size as usize + (to - from);
        let [name, ending] = [&file.name[..8], &file.name[8..]]
            .map(|part| String::from_utf8_lossy(part).trim_end().to_owned());
        file.is_visible
            .then(|| (format!("{name}.{ending}"), all.take(size).collect()))
    }
}

#[cfg(test)]
mod tests;
