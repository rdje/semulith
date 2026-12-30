//! The cache in front of the RP2040's flash memory (data sheet, §2.6.3), unit `rp2040-xip-lab-v0`.
//!
//! The processors see the flash memory through four windows, which differ in what the cache does: [`Cache::fetch`]
//! and [`Cache::put`] are an access to one of them. A fifth window shows the cache's own memory while it is not
//! used as a cache. Beside this the block reads a stretch of the flash memory on its own, when nobody else
//! wants to, and puts the words into a small queue: [`Cache::advance`] lets its cycles pass.
//!
//! What lies behind it is a [`Memory`]: on the chip, [`crate::rp2040_ssi::Ssi::fetch`].
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Cache::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FILL-ORDER`: the lower word of a line is read first, and the bus waits for both.
//! - `REPLACE`: a new line takes an empty place, or that of the line whose last use is longer ago.
//! - `FILL-AGAIN`: a line that is there already is replaced where it stands.
//! - `OFF-KEEPS`: lines are still valid when the cache is enabled again.
//! - `DELETE-OFF`: while it is disabled, a write deletes nothing.
//! - `SRAM-PLACE`: the first line of each set is in the lower half of the memory, the second one in the upper half.
//! - `FLUSH-TIME`: a flush takes 1,025 cycles.
//! - `FLUSH-AGAIN`: a second one begins anew.
//! - `FLUSH-OFF`: it works while the cache is disabled, or powered down, too.
//! - `FLUSH-SRAM`: a write to the memory of the cache during a flush is done, and counted.
//! - `COUNT-SRAM`: accesses to that memory are not counted.
//! - `UNANSWERED`: a read that the flash memory does not answer is refused.
//! - `STREAM-CHANGE`: a write to the address or the length of a stream drops the read that is under way.
//! - `STREAM-ROOM`: a read begins when there is a place for its word.
//! - `STREAM-WAIT`: a read through a window waits for one of the stream that is under way.
//! - `STREAM-BYPASS`: the pause of the stream follows every read of the flash memory.
//! - `STREAM-CACHE`: the stream does not know the cache, and is not counted.
//! - `STREAM-FLUSH`: no read of the stream begins during a flush.
//! - `FIFO-EMPTY`: an empty queue reads 0.
//! - `POWER-UP`: the memory of the cache holds zeros.
use crate::rp2040_bus::{Block, Change};
use std::collections::VecDeque;

/// Offset of the switches of the cache.
pub const CTRL: u64 = 0x00;
/// Of the register whose write flushes it.
pub const FLUSH: u64 = 0x04;
/// Of the flags.
pub const STAT: u64 = 0x08;
/// Of the number of reads that the cache has answered.
pub const CTR_HIT: u64 = 0x0C;
/// Of the number of all reads.
pub const CTR_ACC: u64 = 0x10;
/// Of the address of the stream.
pub const STREAM_ADDR: u64 = 0x14;
/// Of the number of words that are still to come.
pub const STREAM_CTR: u64 = 0x18;
/// Of the queue into which they come.
pub const STREAM_FIFO: u64 = 0x1C;

// The switches.
const POWER_DOWN: u32 = 1 << 3;
const ERR_BADWRITE: u32 = 1 << 1;
const EN: u32 = 1;

// The flags.
const FIFO_FULL: u32 = 1 << 2;
const FIFO_EMPTY: u32 = 1 << 1;
const FLUSH_READY: u32 = 1;

/// The windows, by the highest byte of an address: the cache is asked and filled,
const CACHED: u32 = 0x10;
/// is asked and not filled,
const LOOKS: u32 = 0x11;
/// is filled and not asked,
const FILLS: u32 = 0x12;
/// or neither.
const BYPASS: u32 = 0x13;
/// The memory of the cache itself.
const SRAM: u32 = 0x15;

const SETS: usize = 1024;
/// Bytes in a line.
const LINE: usize = 8;
/// Bytes in the cache: two lines in each set.
const SIZE: usize = 2 * SETS * LINE;
/// Cycles of a flush.
const FLUSHING: u64 = 1025;
/// Cycles between a read of the flash memory and the next one of the stream.
const PAUSE: u64 = 7;
/// Room in the queue of the stream.
const DEPTH: usize = 2;
/// The length of a stream has so many bits.
const LENGTH: u32 = 0x3F_FFFF;
/// So much of an address reaches the flash memory.
const WITHIN: u32 = 0xFF_FFFF;

/// What lies behind the cache.
pub trait Memory {
    /// The word at `address`, and how many cycles it takes. `None` if there is no answer.
    fn word(&mut self, address: u32) -> Option<(u32, u64)>;
}

/// Why an access has no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The block answers with a bus error.
    Fault,
    /// The flash memory does not answer.
    Unanswered,
}

/// What no register says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Writes to the memory of the cache during a flush, which can corrupt it.
    pub risky: u64,
}

/// The cache, with its stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cache {
    control: u32,
    /// For each line the upper bits of its address, if it is valid.
    tags: [[Option<u32>; 2]; SETS],
    /// Which line of a set was used last.
    last: [usize; SETS],
    data: Box<[u8]>,
    /// Cycles until the flush is over.
    flush: u64,
    /// Cycles until the last access is over.
    busy: u64,
    /// Cycles in which a read of the memory of the cache follows a write at once.
    fresh: u64,
    hits: u32,
    accesses: u32,
    stream_address: u32,
    stream_length: u32,
    /// The word that is on its way, and how many cycles it still takes.
    flight: Option<(u32, u64)>,
    /// Cycles until the stream may read again.
    pause: u64,
    queue: VecDeque<u32>,
    notes: Notes,
    off_map: u64,
}

impl Default for Cache {
    fn default() -> Self {
        Self::new()
    }
}

impl Cache {
    /// The block after a power-up.
    #[must_use]
    pub fn new() -> Self {
        Self {
            control: ERR_BADWRITE | EN,
            tags: [[None; 2]; SETS],
            last: [1; SETS],
            data: vec![0; SIZE].into(),
            flush: FLUSHING,
            busy: 0,
            fresh: 0,
            hits: 0,
            accesses: 0,
            stream_address: 0,
            stream_length: 0,
            flight: None,
            pause: 0,
            queue: VecDeque::new(),
            notes: Notes::default(),
            off_map: 0,
        }
    }

    /// A reset of the block. The memory of the cache keeps its contents.
    pub fn reset(&mut self) {
        *self = Self {
            data: std::mem::take(&mut self.data),
            notes: self.notes,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let `cycles` cycles of `clk_sys` pass.
    pub fn advance(&mut self, cycles: u64, memory: &mut dyn Memory) {
        let mut left = cycles;
        while left > 0 {
            let step = if let Some((word, rest)) = self.flight {
                let step = rest.min(left);
                self.flight = Some((word, rest - step));
                if step == rest {
                    self.arrive(word);
                }
                step
            } else if self.stream_length == 0 || self.queue.len() == DEPTH {
                left
            } else if self.pause.max(self.flush) > 0 {
                self.pause.max(self.flush).min(left)
            } else {
                self.flight = memory.word(self.stream_address & WITHIN);
                if self.flight.is_none() {
                    left
                } else {
                    0
                }
            };
            self.pause = self.pause.saturating_sub(step);
            self.flush = self.flush.saturating_sub(step);
            self.busy = self.busy.saturating_sub(step);
            self.fresh = self.fresh.saturating_sub(step);
            left -= step;
        }
    }

    /// Read the word at `address`, in one of the windows. With it comes how many cycles the bus waits.
    pub fn fetch(&mut self, address: u32, memory: &mut dyn Memory) -> Result<(u32, u64), Refusal> {
        let window = address >> 24;
        let place = address & WITHIN & !3;
        if window == SRAM {
            let at = self.sram(address)?;
            let waits = self.busy + u64::from(self.fresh > 0);
            self.fresh = 0;
            self.busy = waits;
            return Ok((self.kept(at), waits));
        }
        if !(CACHED..=BYPASS).contains(&window) {
            return Err(Refusal::Fault);
        }
        self.accesses = self.accesses.saturating_add(1);
        let is_on = self.control & EN != 0;
        let (set, tag) = Self::split(place);
        let found = self.tags[set].iter().position(|have| *have == Some(tag));
        let waits = self.busy.max(self.flush);
        if let (true, CACHED | LOOKS, Some(way)) = (is_on, window, found) {
            self.hits = self.hits.saturating_add(1);
            self.last[set] = way;
            self.busy = waits;
            return Ok((self.kept(Self::at(set, way, place)), waits));
        }
        let mut waits = waits.max(self.flight.map_or(0, |(_, rest)| rest));
        let word = if is_on && matches!(window, CACHED | FILLS) {
            let mut line = [0; LINE];
            for (n, part) in line.chunks_exact_mut(4).enumerate() {
                let (word, cycles) = memory
                    .word((place & !7) + 4 * n as u32)
                    .ok_or(Refusal::Unanswered)?;
                part.copy_from_slice(&word.to_le_bytes());
                waits += cycles;
            }
            let empty = self.tags[set].iter().position(Option::is_none);
            let way = found.or(empty).unwrap_or(1 - self.last[set]);
            self.tags[set][way] = Some(tag);
            self.last[set] = way;
            let from = Self::at(set, way, 0);
            self.data[from..from + LINE].copy_from_slice(&line);
            self.kept(Self::at(set, way, place))
        } else {
            let (word, cycles) = memory.word(place).ok_or(Refusal::Unanswered)?;
            waits += cycles;
            word
        };
        self.busy = waits;
        self.pause = waits + PAUSE;
        Ok((word, waits))
    }

    /// Write `data` at `address`, in one of the windows, and say how many cycles the bus waits. Nothing is written
    /// to the flash memory.
    pub fn put(&mut self, address: u32, data: &[u8]) -> Result<u64, Refusal> {
        match address >> 24 {
            SRAM => {
                let at = self.sram(address)?;
                self.notes.risky += u64::from(self.flush > 0);
                self.data[at..at + data.len()].copy_from_slice(data);
                // the cycle of the write, and the one after it
                self.fresh = self.busy + 2;
                Ok(self.busy)
            }
            CACHED => {
                let (set, tag) = Self::split(address & WITHIN);
                if self.control & EN != 0 {
                    for have in &mut self.tags[set] {
                        have.take_if(|have| *have == tag);
                    }
                }
                self.busy = self.busy.max(self.flush);
                Ok(self.busy)
            }
            LOOKS..=BYPASS if self.control & ERR_BADWRITE == 0 => {
                self.busy = self.busy.max(self.flush);
                Ok(self.busy)
            }
            _ => Err(Refusal::Fault),
        }
    }

    /// How many cycles the bus waits at a register, before the access is done.
    #[must_use]
    pub fn waits(&self, offset: u64, is_write: bool) -> u64 {
        if offset == FLUSH && !is_write {
            self.busy.max(self.flush)
        } else {
            self.busy
        }
    }

    /// A read of the queue at its place on the other bus, `XIP_AUX`, where nothing waits.
    pub fn take(&mut self) -> u32 {
        self.queue.pop_front().unwrap_or(0)
    }

    /// Whether the block asks the DMA controller to read a word of the stream.
    #[must_use]
    pub fn is_requested(&self) -> bool {
        !self.queue.is_empty()
    }

    /// What no register says. A guest cannot see it.
    #[must_use]
    pub const fn notes(&self) -> Notes {
        self.notes
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The set of an address, and what tells its line from the others there.
    const fn split(place: u32) -> (usize, u32) {
        let line = place as usize / LINE;
        (line % SETS, (line / SETS) as u32)
    }

    /// Where a line of a set keeps the byte of an address.
    const fn at(set: usize, way: usize, place: u32) -> usize {
        (way * SETS + set) * LINE + place as usize % LINE
    }

    /// The place of an address in the memory of the cache, if it is open.
    const fn sram(&self, address: u32) -> Result<usize, Refusal> {
        if self.control & (EN | POWER_DOWN) == 0 {
            Ok(address as usize % SIZE)
        } else {
            Err(Refusal::Fault)
        }
    }

    /// A word of that memory.
    fn kept(&self, at: usize) -> u32 {
        let at = at & !3;
        (0..4).fold(0, |word, n| word | u32::from(self.data[at + n]) << (8 * n))
    }

    /// A word of the stream has come.
    fn arrive(&mut self, word: u32) {
        self.flight = None;
        self.queue.push_back(word);
        self.stream_address = self.stream_address.wrapping_add(4);
        self.stream_length -= 1;
    }

    fn flags(&self) -> u32 {
        let flag = |is_set: bool, bit: u32| if is_set { bit } else { 0 };
        flag(self.queue.len() == DEPTH, FIFO_FULL)
            | flag(self.queue.is_empty(), FIFO_EMPTY)
            | flag(self.flush == 0, FLUSH_READY)
    }
}

impl Block for Cache {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            CTRL => self.control,
            FLUSH => 0,
            STAT => self.flags(),
            CTR_HIT => self.hits,
            CTR_ACC => self.accesses,
            STREAM_ADDR => self.stream_address,
            STREAM_CTR => self.stream_length,
            STREAM_FIFO => self.take(),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            CTRL => {
                let next = change.of(self.control, data) & (POWER_DOWN | ERR_BADWRITE | EN);
                self.control = if next & POWER_DOWN == 0 {
                    next
                } else {
                    next & !EN
                };
            }
            FLUSH => {
                if change.of(0, data) & 1 != 0 {
                    self.tags = [[None; 2]; SETS];
                    self.flush = FLUSHING;
                }
            }
            CTR_HIT => self.hits = 0,
            CTR_ACC => self.accesses = 0,
            STREAM_ADDR => {
                self.stream_address = change.of(self.stream_address, data) & !3;
                self.flight = None;
            }
            STREAM_CTR => {
                self.stream_length = change.of(self.stream_length, data) & LENGTH;
                self.flight = None;
            }
            _ => return None,
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
