//! The cache in front of the RP2350's external memories (data sheet, §4.4), unit `rp2350-xip-lab-v0`.
//!
//! A bus address has 28 bits here. The upper two choose a window: through the cache, past it, past it and past the
//! translation of addresses, or the window where a write does something to a line of the cache. The other 26 are the
//! address behind the cache, and only the lower half of those leads to a memory. [`Xip::fetch`] and [`Xip::put`] are
//! an access. Beside this the block reads a stretch of a memory on its own and puts the words into a small queue:
//! [`Xip::advance`] lets its cycles pass.
//!
//! What lies behind it is a [`Memory`]: on the chip, [`crate::rp2350_qmi::Qmi`].
//!
//! Erratum RP2350-E11, which every revision has, is part of the model: a clean by set and way gives a line that it
//! writes back the address of the maintenance access.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Xip::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `UPPER-HALF`: an address there that is in no line is refused.
//! - `EVICT-ORDER`: a new line takes an empty place, or else one by a sequence that is the same in each run.
//! - `HIT-UNDER-MISS`: a hit waits for nobody.
//! - `MAINT-READ`: a read there gives 0.
//! - `MAINT-OTHER`: the three operations without a name do nothing.
//! - `MAINT-OFF`: they work while the cache is disabled, and do nothing while it is powered down.
//! - `SPLIT-MAINT`: while the ways are split, maintenance reaches the own way alone.
//! - `CLEAN-ERROR`: a line that its memory does not take, or that no memory has, stays as it is, and the access is
//!   refused.
//! - `COUNT-OTHER`: maintenance is not counted, and neither is an access that is refused.
//! - `STREAM-CHANGE`: a write to the address or the length of a stream drops the read that is under way.
//! - `STREAM-WAIT`: an access waits for a read of the stream that is under way.
//! - `STREAM-CACHE`: the stream does not know the cache, and is not counted.
//! - `STREAM-ERROR`: a stream without an answer asks again.
//! - `FIFO-EMPTY`: an empty queue reads 0.
//! - `POWER-UP`: no line is valid, and the data are zeros.
use crate::rp2040_bus::{Block, Change};
use std::collections::VecDeque;

/// Offset of the switches of the cache.
pub const CTRL: u64 = 0x00;
/// Of the flags of the queue.
pub const STAT: u64 = 0x08;
/// Of the number of accesses that the cache has answered.
pub const CTR_HIT: u64 = 0x0C;
/// Of the number of all accesses.
pub const CTR_ACC: u64 = 0x10;
/// Of the address of the stream.
pub const STREAM_ADDR: u64 = 0x14;
/// Of the number of words that are still to come.
pub const STREAM_CTR: u64 = 0x18;
/// Of the queue into which they come.
pub const STREAM_FIFO: u64 = 0x1C;

// The switches. Of a pair the lower bit is that of the secure side. The lowest pair enables the cache.
const EN: u32 = 3;
const POWER_DOWN: u32 = 1 << 3;
const NO_UNCACHED: u32 = 4;
const NO_UNTRANSLATED: u32 = 6;
const MAINT_NONSEC: u32 = 1 << 8;
const SPLIT_WAYS: u32 = 1 << 9;
/// From here on a bit for each memory that may be written.
const WRITABLE: u32 = 10;
/// What a program can write in `CTRL`.
const SWITCHES: u32 = 0xFFB;

// The flags.
const FIFO_FULL: u32 = 1 << 2;
const FIFO_EMPTY: u32 = 1 << 1;

/// The windows, by bits 26 and 27 of an address.
const CACHED: u32 = 0;
const UNCACHED: u32 = 1;
const MAINTENANCE: u32 = 2;

/// An address behind the cache.
const WITHIN: u32 = 0x3FF_FFFF;
/// Half of that space belongs to no memory.
const UPPER_HALF: u32 = 1 << 25;
const SETS: usize = 1024;
/// Bytes in a line.
const LINE: usize = 8;
/// Cycles between the last miss and the next read of the stream.
const PAUSE: u64 = 9;
/// Room in the queue of the stream.
const DEPTH: usize = 2;
/// The length of a stream has so many bits.
const LENGTH: u32 = 0x3F_FFFF;

/// What lies behind the cache. An address is an offset in the 32 MiB of both memories.
pub trait Memory {
    /// Read up to 8 bytes, the first one the lowest, and say how many cycles that takes. `None` is a bus error.
    fn fetch(&mut self, address: u32, bytes: u32, is_translated: bool) -> Option<(u64, u64)>;
    /// Write them.
    fn put(&mut self, address: u32, data: &[u8], is_translated: bool) -> Option<u64>;
}

/// The block answers with a bus error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Clean,
    /// It holds what its memory does not have yet.
    Dirty,
    Pinned,
}

/// A line that is valid: its state, and the upper bits of its address.
type Line = Option<(State, u32)>;

/// The cache, with its stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Xip {
    /// The side from which the registers are reached next.
    pub is_secure: bool,
    control: u32,
    lines: [[Line; 2]; SETS],
    data: Box<[[[u8; LINE]; 2]]>,
    /// Chooses the line that gives way.
    dice: u32,
    /// Cycles until the memories are free.
    busy: u64,
    hits: u32,
    accesses: u32,
    stream_address: u32,
    stream_length: u32,
    /// The word that is on its way, and how many cycles it still takes.
    flight: Option<(u32, u64)>,
    /// Cycles until the stream may read again.
    pause: u64,
    queue: VecDeque<u32>,
    off_map: u64,
}

impl Default for Xip {
    fn default() -> Self {
        Self::new()
    }
}

/// The set of an address, and what tells its line from the others there.
const fn split(place: u32) -> (usize, u32) {
    ((place >> 3) as usize % SETS, place >> 13)
}

impl Xip {
    /// The block after a power-up.
    #[must_use]
    pub fn new() -> Self {
        Self {
            is_secure: true,
            control: 0x83,
            lines: [[None; 2]; SETS],
            data: vec![[[0; LINE]; 2]; SETS].into(),
            dice: 0x9E37_79B9,
            busy: 0,
            hits: 0,
            accesses: 0,
            stream_address: 0,
            stream_length: 0,
            flight: None,
            pause: 0,
            queue: VecDeque::new(),
            off_map: 0,
        }
    }

    /// A reset of the block. The lines stay, and so do the pinned ones.
    pub fn reset(&mut self) {
        *self = Self {
            lines: self.lines,
            data: std::mem::take(&mut self.data),
            dice: self.dice,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let `cycles` cycles of the system clock pass.
    pub fn advance(&mut self, mut cycles: u64, memory: &mut dyn Memory) {
        while cycles > 0 {
            let step = if let Some((word, rest)) = self.flight {
                let step = rest.min(cycles);
                self.flight = Some((word, rest - step));
                if step == rest {
                    self.arrive(word);
                }
                step
            } else if self.stream_length == 0 || self.queue.len() == DEPTH {
                cycles
            } else if self.pause > 0 {
                self.pause.min(cycles)
            } else {
                let word = memory.fetch(self.stream_address & (UPPER_HALF - 1), 4, true);
                self.flight = word.map(|(word, time)| (word as u32, time));
                u64::from(self.flight.is_none())
            };
            self.pause = self.pause.saturating_sub(step);
            self.busy = self.busy.saturating_sub(step);
            cycles -= step;
        }
    }

    /// A word of the stream has come.
    fn arrive(&mut self, word: u32) {
        self.flight = None;
        self.queue.push_back(word);
        self.stream_address = self.stream_address.wrapping_add(4);
        self.stream_length -= 1;
    }

    /// Read `bytes` bytes, 1, 2, 4 or 8, and say how many cycles the bus waits. The first byte is the lowest.
    ///
    /// # Errors
    /// A bus error.
    pub fn fetch(
        &mut self,
        address: u32,
        bytes: u32,
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<(u64, u64), Refusal> {
        if self.window(address, is_secure)? == MAINTENANCE {
            return Ok((0, 0));
        }
        let mut data = [0; LINE];
        let time = self.access(
            address,
            &mut data[..bytes as usize],
            false,
            is_secure,
            memory,
        )?;
        Ok((u64::from_le_bytes(data), time))
    }

    /// Write `data`, the first byte at `address`, and say how many cycles the bus waits.
    ///
    /// # Errors
    /// A bus error.
    pub fn put(
        &mut self,
        address: u32,
        data: &[u8],
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<u64, Refusal> {
        if self.window(address, is_secure)? == MAINTENANCE {
            return self.maintain(address & WITHIN, is_secure, memory);
        }
        let mut data = data.to_vec();
        self.access(address, &mut data, true, is_secure, memory)
    }

    /// The window of an address, if this side may use it.
    fn window(&self, address: u32, is_secure: bool) -> Result<u32, Refusal> {
        let window = address >> 26 & 3;
        let side = u32::from(!is_secure);
        let is_open = match window {
            CACHED => true,
            UNCACHED => self.control >> (NO_UNCACHED + side) & 1 == 0,
            MAINTENANCE => is_secure || self.control & MAINT_NONSEC != 0,
            _ => self.control >> (NO_UNTRANSLATED + side) & 1 == 0,
        };
        is_open.then_some(window).ok_or(Refusal)
    }

    /// The ways that a side reaches.
    const fn ways(&self, is_secure: bool) -> &'static [usize] {
        match (self.control & SPLIT_WAYS != 0, is_secure) {
            (false, _) => &[0, 1],
            (true, true) => &[0],
            (true, false) => &[1],
        }
    }

    /// The way in which an address is.
    fn find(&self, place: u32, is_secure: bool) -> Option<usize> {
        let (set, tag) = split(place);
        let is_it = |way: &usize| self.lines[set][*way].is_some_and(|(_, have)| have == tag);
        self.ways(is_secure).iter().copied().find(is_it)
    }

    /// Whether a write at this address changes something.
    const fn is_writable(&self, place: u32) -> bool {
        place & UPPER_HALF != 0 || self.control >> (WRITABLE + (place >> 24)) & 1 != 0
    }

    /// Read `data`, or write it.
    fn access(
        &mut self,
        address: u32,
        data: &mut [u8],
        is_write: bool,
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<u64, Refusal> {
        let (window, place) = (address >> 26 & 3, address & WITHIN);
        let changes = is_write && self.is_writable(place);
        let is_on = self.control & (1 << u32::from(!is_secure)) != 0;
        let asks = window == CACHED && is_on;
        let (set, tag) = split(place);
        if let Some(way) = self.find(place, is_secure).filter(|_| asks) {
            self.accesses = self.accesses.saturating_add(1);
            self.hits = self.hits.saturating_add(1);
            self.touch(set, way, place, data, is_write, changes);
            return Ok(0);
        }
        if place & UPPER_HALF != 0 {
            return Err(Refusal);
        }
        let mut waits = self.busy.max(self.flight.map_or(0, |(_, rest)| rest));
        let way = if asks {
            self.makes_room(set, is_secure, &mut waits, memory)?
        } else {
            None
        };
        if let Some(way) = way {
            let (line, time) = memory.fetch(place & !7, 8, true).ok_or(Refusal)?;
            waits += time;
            self.lines[set][way] = Some((State::Clean, tag));
            self.data[set][way] = line.to_le_bytes();
            self.touch(set, way, place, data, is_write, changes);
        } else {
            let is_translated = window <= UNCACHED;
            waits += if changes {
                memory.put(place, data, is_translated).ok_or(Refusal)?
            } else {
                let (word, time) = memory
                    .fetch(place, data.len() as u32, is_translated)
                    .ok_or(Refusal)?;
                if !is_write {
                    data.copy_from_slice(&word.to_le_bytes()[..data.len()]);
                }
                time
            };
        }
        self.accesses = self.accesses.saturating_add(1);
        self.busy = waits;
        self.pause = waits + PAUSE;
        Ok(waits)
    }

    /// Read or write a line that is there.
    fn touch(
        &mut self,
        set: usize,
        way: usize,
        place: u32,
        data: &mut [u8],
        is_write: bool,
        changes: bool,
    ) {
        let at = place as usize % LINE;
        let kept = &mut self.data[set][way][at..at + data.len()];
        if !is_write {
            data.copy_from_slice(kept);
        } else if changes {
            kept.copy_from_slice(data);
            if let Some((state @ State::Clean, _)) = &mut self.lines[set][way] {
                *state = State::Dirty;
            }
        }
    }

    /// A way for a new line, `None` if the one that is chosen is pinned.
    fn makes_room(
        &mut self,
        set: usize,
        is_secure: bool,
        waits: &mut u64,
        memory: &mut dyn Memory,
    ) -> Result<Option<usize>, Refusal> {
        let ways = self.ways(is_secure);
        let empty = ways
            .iter()
            .copied()
            .find(|way| self.lines[set][*way].is_none());
        let way = empty.unwrap_or_else(|| {
            self.dice ^= self.dice << 13;
            self.dice ^= self.dice >> 17;
            self.dice ^= self.dice << 5;
            ways[(self.dice >> 16) as usize % ways.len()]
        });
        if matches!(self.lines[set][way], Some((State::Pinned, _))) {
            return Ok(None);
        }
        *waits += self.clean(set, way, memory)?;
        self.lines[set][way] = None;
        Ok(Some(way))
    }

    /// Write a line back, if its memory does not have it, and say how many cycles that takes.
    fn clean(&mut self, set: usize, way: usize, memory: &mut dyn Memory) -> Result<u64, Refusal> {
        let Some((state @ State::Dirty, tag)) = &mut self.lines[set][way] else {
            return Ok(0);
        };
        let place = *tag << 13 | (set as u32) << 3;
        if place & UPPER_HALF != 0 {
            return Err(Refusal);
        }
        let time = memory
            .put(place, &self.data[set][way], true)
            .ok_or(Refusal)?;
        *state = State::Clean;
        Ok(time)
    }

    /// A write to the window of maintenance.
    fn maintain(
        &mut self,
        place: u32,
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<u64, Refusal> {
        if self.control & POWER_DOWN != 0 {
            return Ok(0);
        }
        let (set, tag) = split(place);
        let found = self.find(place, is_secure);
        let named = Some(tag as usize & 1).filter(|way| self.ways(is_secure).contains(way));
        let way = if place & 7 < 2 { named } else { found };
        match (place & 7, way, named) {
            (0 | 2, Some(way), _) => self.lines[set][way] = None,
            (1 | 3, Some(way), _) => {
                if !matches!(self.lines[set][way], Some((State::Dirty, _))) {
                    return Ok(0);
                }
                let mut waits = self.busy.max(self.flight.map_or(0, |(_, rest)| rest));
                waits += self.clean(set, way, memory)?;
                if place & 7 == 1 {
                    // the erratum
                    self.lines[set][way] = Some((State::Clean, tag));
                }
                self.busy = waits;
                self.pause = waits + PAUSE;
                return Ok(waits);
            }
            (7, _, Some(named)) => {
                if let Some(way) = found {
                    self.lines[set][way] = None;
                }
                self.lines[set][named] = Some((State::Pinned, tag));
            }
            _ => {}
        }
        Ok(0)
    }

    /// A read of the queue at its place on the other bus, `XIP_AUX`.
    pub fn take(&mut self) -> u32 {
        self.queue.pop_front().unwrap_or(0)
    }

    /// Whether the block asks the DMA controller to read a word of the stream.
    #[must_use]
    pub fn is_requested(&self) -> bool {
        !self.queue.is_empty()
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for Xip {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let flag = |is_set: bool, bit| if is_set { bit } else { 0 };
        Some(match offset {
            CTRL => self.control,
            STAT => {
                flag(self.queue.len() == DEPTH, FIFO_FULL) | flag(self.queue.is_empty(), FIFO_EMPTY)
            }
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
                if self.is_secure {
                    let next = change.of(self.control, data) & SWITCHES;
                    self.control = if next & POWER_DOWN == 0 {
                        next
                    } else {
                        next & !EN
                    };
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
