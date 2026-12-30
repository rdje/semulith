//! Caches that each break one of the contract's obligations, for its negative checks.
use super::super::tests::Slow;
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A cache that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The two counters are exchanged.
    RegistersExchanged,
    /// There are 512 sets.
    HalfTheSets,
    /// All 32 bits of an address reach the memory.
    AddressIsWhole,
    /// The memory is read though the cache has the word.
    HitsAskTheMemory,
    /// Only the word that was asked for is kept.
    KeepsOneWord,
    /// The bus waits for one word of a line.
    WaitsForOneWord,
    /// A new line takes the place of the one that was used last.
    ReplacesTheLastUsed,
    /// The second window fills the cache.
    LooksAndFills,
    /// The third window asks the cache.
    RefillsFromItself,
    /// It leaves an old line where it is.
    KeepsTheLineTwice,
    /// The fourth window asks the cache.
    BypassIsAnswered,
    /// The cache is filled while it is disabled.
    OffFillsToo,
    /// It forgets its lines when it is disabled.
    OffForgets,
    /// A write deletes no line.
    WritesDeleteNothing,
    /// One deletes a line while the cache is disabled.
    DeletesWhileOff,
    /// A write in another window is never refused.
    BadWritesPass,
    /// A hit takes a cycle more.
    HitsTakeTwo,
    /// Nobody waits for the memory.
    MissesAreFree,
    /// An access does not wait for another one.
    TwoAtOnce,
    /// A memory without an answer reads 0.
    SilenceReadsZero,
    /// The memory of the cache is only at the first place.
    SramIsThereOnce,
    /// It is open while the cache is enabled.
    SramIsOpen,
    /// Its halves are exchanged.
    LinesExchanged,
    /// A read after a write does not wait.
    SramNeverWaits,
    /// The cache can be enabled while it is powered down.
    EnabledWhileDown,
    /// Its memory is open then.
    SramWhileDown,
    /// It loses its contents then.
    DownForgets,
    /// It holds ones after a power-up.
    WakesWithOnes,
    /// A flush leaves the second line of each set.
    FlushSparesALine,
    /// A flush clears the memory too.
    FlushClearsTheData,
    /// A flush takes 1,024 cycles.
    FlushIsShorter,
    /// Reads of the flash memory do not wait for a flush.
    NobodyWaitsForAFlush,
    /// A read of `FLUSH` does not.
    FlushReadsAtOnce,
    /// A second flush is ignored while there is one.
    SecondFlushIsLost,
    /// A flush needs a cache that is enabled.
    FlushNeedsEn,
    /// The memory of the cache is shut during a flush.
    SramIsShutInAFlush,
    /// The flag of the flush is always set.
    AlwaysReady,
    /// Reads that do not ask the cache are not counted.
    CountsWhatIsAsked,
    /// Every read is a hit.
    CountsMissesToo,
    /// Writes are counted.
    CountsWrites,
    /// So are the accesses to the memory of the cache.
    CountsTheSram,
    /// The counters begin again at 0.
    CountersGoRound,
    /// Only the bits are cleared that the data has set.
    ClearNeedsAOne,
    /// No stream runs.
    StreamStands,
    /// The length of a stream is in bytes.
    StreamCountsInBytes,
    /// A word that is under way comes after the stream is ended.
    TheLastOneStillComes,
    /// It comes though the address is another one.
    ChangeWaitsForTheWord,
    /// The stream goes on at once.
    NoPause,
    /// A read drops one of the stream.
    StreamIsPushedAside,
    /// Only a read that asked the cache makes a pause.
    BypassMakesNoPause,
    /// The stream is counted.
    StreamIsCounted,
    /// It goes on during a flush.
    StreamsDuringAFlush,
    /// It reads a word before there is room.
    ReadsAhead,
    /// The two flags of the queue are exchanged.
    FlagsExchanged,
    /// A read leaves the word in the queue.
    ReadLeavesTheWord,
    /// An empty queue reads ones.
    EmptyReadsOnes,
    /// A read on the other bus leaves the word.
    AuxLeavesTheWord,
    /// The DMA controller is asked when the queue is full.
    AsksWhenFull,
    /// The cache is disabled after a reset.
    StartsDisabled,
    /// A reset clears its memory.
    ResetClearsTheData,
}

/// The cache behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken, and the memory behind it.
pub struct Odd {
    cache: Cache,
    wrong: Option<Wrong>,
    pub memory: Slow,
}

const SHAPE: Shape = Shape {
    plain: (STREAM_ADDR, 0xFFFF_FFFC),
    written: &[
        (CTRL, POWER_DOWN | ERR_BADWRITE),
        (STREAM_ADDR, 0xFFFF_FFFC),
        (STREAM_CTR, LENGTH),
    ],
    gaps: &[0x20, 0x24, 0x100, 0xFFC],
    read_only: &[(STAT, u32::MAX), (STREAM_FIFO, u32::MAX)],
};

impl Port {
    /// A cache after its power-up, before a memory that takes 20 cycles for a word.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            cache: Cache::new(),
            wrong,
            memory: Slow::new(20),
        };
        if wrong == Some(Wrong::WakesWithOnes) {
            odd.cache.data.fill(0xFF);
        }
        odd.is_reset();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Cache;
    fn deref(&self) -> &Cache {
        &self.cache
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Cache {
        &mut self.cache
    }
}

impl Odd {
    fn is_reset(&mut self) {
        match self.wrong {
            Some(Wrong::StartsDisabled) => self.cache.control = ERR_BADWRITE,
            Some(Wrong::FlushIsShorter) => self.cache.flush -= 1,
            _ => {}
        }
    }

    pub fn reset(&mut self) {
        self.cache.reset();
        if self.wrong == Some(Wrong::ResetClearsTheData) {
            self.cache.data.fill(0);
        }
        self.is_reset();
    }

    /// Let a cycle pass.
    pub fn cycle(&mut self) {
        let cache = &mut self.cache;
        let before = cache.clone();
        match self.wrong {
            Some(Wrong::StreamStands) if cache.flight.is_none() => {
                let length = std::mem::take(&mut cache.stream_length);
                cache.advance(1, &mut self.memory);
                cache.stream_length = length;
                return;
            }
            Some(Wrong::NoPause) => cache.pause = 0,
            Some(Wrong::StreamsDuringAFlush) => {
                cache.flush = 0;
                cache.advance(1, &mut self.memory);
                cache.flush = before.flush.saturating_sub(1);
                return;
            }
            Some(Wrong::ReadsAhead)
                if cache.queue.len() == DEPTH
                    && cache.flight.is_none()
                    && cache.stream_length > 0 =>
            {
                let word = Slow::holds(cache.stream_address & WITHIN);
                cache.flight = Some((word, u64::MAX));
                self.memory.asked.push(cache.stream_address);
            }
            _ => {}
        }
        cache.advance(1, &mut self.memory);
        let has_come = cache.stream_length < before.stream_length;
        match self.wrong {
            Some(Wrong::StreamCountsInBytes) if has_come => {
                cache.stream_length = (before.stream_length - 1).saturating_sub(3);
            }
            Some(Wrong::StreamIsCounted) if has_come => cache.accesses += 1,
            _ => {}
        }
    }

    pub fn fetch(&mut self, address: u32) -> Result<(u32, u64), Refusal> {
        let (window, place) = (address >> 24, address & WITHIN & !3);
        let (set, tag) = Cache::split(place);
        let cache = &mut self.cache;
        let before = cache.clone();
        let reads = self.memory.asked.len();
        let is_flash = window != SRAM;
        let mut to = address;
        match self.wrong {
            Some(Wrong::HalfTheSets) if is_flash => {
                // the upper bit of the set tells lines apart, and no more
                let other = set ^ (SETS / 2);
                if window == CACHED && !cache.tags[set].contains(&Some(tag)) {
                    cache.tags[other] = [None; 2];
                }
            }
            Some(Wrong::RefillsFromItself) if window == FILLS => to = CACHED << 24 | place,
            Some(Wrong::BypassIsAnswered) if window == BYPASS => to = LOOKS << 24 | place,
            Some(Wrong::LooksAndFills) if window == LOOKS => to = CACHED << 24 | place,
            Some(Wrong::OffFillsToo) if window == CACHED => cache.control |= EN,
            Some(Wrong::ReplacesTheLastUsed) => cache.last[set] = 1 - cache.last[set],
            Some(Wrong::TwoAtOnce) => cache.busy = 0,
            Some(Wrong::NobodyWaitsForAFlush) if is_flash => cache.flush = 0,
            Some(Wrong::SilenceReadsZero) => {
                let answer = cache.fetch(to, &mut self.memory);
                return Ok(answer.unwrap_or((0, 0)));
            }
            Some(Wrong::SramIsThereOnce) if !is_flash && place >= SIZE as u32 => {
                return Err(Refusal::Fault)
            }
            Some(Wrong::SramIsOpen) if !is_flash => cache.control &= !EN,
            Some(Wrong::SramWhileDown) if !is_flash => cache.control &= !POWER_DOWN,
            Some(Wrong::LinesExchanged) if !is_flash => to ^= SIZE as u32 / 2,
            Some(Wrong::SramNeverWaits) => cache.fresh = 0,
            Some(Wrong::SramIsShutInAFlush) if !is_flash && cache.flush > 0 => {
                return Err(Refusal::Fault)
            }
            Some(Wrong::StreamIsPushedAside) if is_flash => cache.flight = None,
            _ => {}
        }
        let answer = cache.fetch(to, &mut self.memory);
        let misses = self.memory.asked.len() > reads;
        cache.control = before.control;
        if self.wrong == Some(Wrong::NobodyWaitsForAFlush) {
            cache.flush = before.flush;
        }
        let (word, mut waits) = answer?;
        match self.wrong {
            Some(Wrong::AddressIsWhole) if misses => {
                self.memory.asked.truncate(reads);
                self.memory.asked.push(address & !3);
            }
            Some(Wrong::HitsAskTheMemory) if !misses && is_flash => {
                self.memory.word(place);
            }
            Some(Wrong::KeepsOneWord) if misses && cache.tags[set].contains(&Some(tag)) => {
                // the other word of the line is not what the memory holds
                let way = cache.tags[set]
                    .iter()
                    .position(|have| *have == Some(tag))
                    .unwrap();
                let from = Cache::at(set, way, place ^ 4);
                cache.data[from..from + 4].fill(0);
            }
            Some(Wrong::WaitsForOneWord) if waits == 40 => waits = 20,
            Some(Wrong::KeepsTheLineTwice)
                if window == FILLS && before.tags[set].contains(&Some(tag)) =>
            {
                cache.data.clone_from(&before.data);
            }
            Some(Wrong::HitsTakeTwo) if !misses && is_flash => waits += 1,
            Some(Wrong::MissesAreFree) if misses => waits = before.busy.max(before.flush),
            Some(Wrong::CountsWhatIsAsked) if window == BYPASS || window == FILLS => {
                cache.accesses = before.accesses
            }
            Some(Wrong::CountsMissesToo) if misses => cache.hits += 1,
            Some(Wrong::CountsTheSram) if !is_flash => cache.accesses += 1,
            Some(Wrong::CountersGoRound) => {
                cache.accesses = before
                    .accesses
                    .wrapping_add(cache.accesses.abs_diff(before.accesses).max(1));
                if !misses {
                    cache.hits = before.hits.wrapping_add(1);
                }
            }
            Some(Wrong::BypassMakesNoPause) if window == BYPASS => cache.pause = 0,
            _ => {}
        }
        Ok((word, waits))
    }

    pub fn put(&mut self, address: u32, data: &[u8]) -> Result<u64, Refusal> {
        let window = address >> 24;
        let cache = &mut self.cache;
        let control = cache.control;
        let mut to = address;
        match self.wrong {
            Some(Wrong::WritesDeleteNothing) if window == CACHED => cache.control &= !EN,
            Some(Wrong::DeletesWhileOff) if window == CACHED => cache.control |= EN,
            Some(Wrong::BadWritesPass) => cache.control &= !ERR_BADWRITE,
            Some(Wrong::CountsWrites) => cache.accesses += 1,
            Some(Wrong::SramIsOpen) if window == SRAM => cache.control &= !EN,
            Some(Wrong::SramWhileDown) if window == SRAM => cache.control &= !POWER_DOWN,
            Some(Wrong::LinesExchanged) if window == SRAM => to ^= SIZE as u32 / 2,
            Some(Wrong::NobodyWaitsForAFlush) if window == CACHED => {
                let flush = std::mem::take(&mut cache.flush);
                let waits = cache.put(to, data);
                cache.flush = flush;
                return waits;
            }
            Some(Wrong::SramIsShutInAFlush) if window == SRAM && cache.flush > 0 => {
                return Err(Refusal::Fault)
            }
            _ => {}
        }
        let waits = cache.put(to, data);
        cache.control = control;
        waits
    }

    pub fn waits(&self, offset: u64, is_write: bool) -> u64 {
        match self.wrong {
            Some(Wrong::FlushReadsAtOnce) => self.cache.busy,
            _ => self.cache.waits(offset, is_write),
        }
    }

    /// A read of the queue on the other bus.
    pub fn take(&mut self) -> u32 {
        let word = self.cache.queue.front().copied();
        let found = self.cache.take();
        match (self.wrong, word) {
            (Some(Wrong::AuxLeavesTheWord), Some(word)) => {
                self.cache.queue.push_front(word);
                word
            }
            _ => found,
        }
    }

    pub fn is_requested(&self) -> bool {
        if self.wrong == Some(Wrong::AsksWhenFull) {
            self.cache.queue.len() == DEPTH
        } else {
            self.cache.is_requested()
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let front = self.cache.queue.front().copied();
        let word = self.cache.read(offset)?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), CTR_HIT) => self.cache.accesses,
            (Some(Wrong::RegistersExchanged), CTR_ACC) => self.cache.hits,
            (Some(Wrong::AlwaysReady), STAT) => word | FLUSH_READY,
            (Some(Wrong::FlagsExchanged), STAT) => {
                word & 1 | (word >> 1 & 1) << 2 | (word >> 2 & 1) << 1
            }
            (Some(Wrong::ReadLeavesTheWord), STREAM_FIFO) => {
                self.cache.queue.extend(front);
                self.cache.queue.make_contiguous().reverse();
                word
            }
            (Some(Wrong::EmptyReadsOnes), STREAM_FIFO) if front.is_none() => u32::MAX,
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.cache.clone();
        let done = self.cache.write(offset, change, data);
        let cache = &mut self.cache;
        let is_flush = offset == FLUSH && cache.tags != before.tags || cache.flush > before.flush;
        match (self.wrong, offset) {
            (Some(Wrong::OffForgets), CTRL) if cache.control & EN == 0 => {
                cache.tags = [[None; 2]; SETS]
            }
            (Some(Wrong::EnabledWhileDown), CTRL) => {
                cache.control = change.of(before.control, data) & (POWER_DOWN | ERR_BADWRITE | EN);
            }
            (Some(Wrong::DownForgets), CTRL) if cache.control & POWER_DOWN != 0 => {
                cache.data.fill(0)
            }
            (Some(Wrong::FlushSparesALine), FLUSH) => {
                for (tags, had) in cache.tags.iter_mut().zip(before.tags) {
                    tags[1] = had[1];
                }
            }
            (Some(Wrong::FlushClearsTheData), FLUSH) if is_flush => cache.data.fill(0),
            (Some(Wrong::FlushIsShorter), FLUSH) if is_flush => cache.flush -= 1,
            (Some(Wrong::SecondFlushIsLost), FLUSH) if before.flush > 0 => *cache = before,
            (Some(Wrong::FlushNeedsEn), FLUSH) if cache.control & EN == 0 => *cache = before,
            (Some(Wrong::ClearNeedsAOne), CTR_HIT) => cache.hits = before.hits & !data,
            (Some(Wrong::ClearNeedsAOne), CTR_ACC) => cache.accesses = before.accesses & !data,
            (Some(Wrong::TheLastOneStillComes), STREAM_CTR)
                if data == 0 && before.flight.is_some() =>
            {
                cache.stream_length = 1;
                cache.flight = before.flight;
            }
            (Some(Wrong::ChangeWaitsForTheWord), STREAM_ADDR) => cache.flight = before.flight,
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.cache.strays()
    }
}
