//! Caches that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU32, Ordering};

/// A cache that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The two counters are exchanged.
    RegistersExchanged,
    /// The window past the cache leads through it.
    UncachedIsCached,
    /// The cache has half as many sets.
    HalfTheSets,
    /// Every read goes to the memory.
    NeverHits,
    /// A miss reads one word, not a line.
    FillsOneWord,
    /// A read past the cache leaves the line there.
    UncachedFills,
    /// The last window translates too.
    TranslatesAll,
    /// Behind the two memories they begin again.
    UpperHalfIsRead,
    /// A write goes to the memory at once.
    WritesThrough,
    /// A memory that may not be written is written.
    WritesReadOnly,
    /// A write past the cache changes the line in it.
    UncachedWritesHitToo,
    /// What a line has changed is lost when it gives way.
    EvictionForgets,
    /// The first way always gives way.
    EvictsTheFirst,
    /// Each run has a sequence of its own.
    RunsDiffer,
    /// A pinned line gives way like any other.
    PinnedGivesWay,
    /// Both sides have the switch of the secure one.
    SideIsIgnored,
    /// `SPLIT_WAYS` does nothing.
    SplitDoesNothing,
    /// `NO_UNCACHED_SEC` and `NO_UNCACHED_NONSEC` do nothing.
    UncachedIsOpen,
    /// `NO_UNTRANSLATED_SEC` and `NO_UNTRANSLATED_NONSEC` do nothing.
    UntranslatedIsOpen,
    /// `MAINT_NONSEC` is always set.
    AnyoneMaintains,
    /// A line is written back before it is invalid.
    InvalidateWritesBack,
    /// A line that is cleaned is invalid.
    CleanForgets,
    /// A clean by set and way leaves the address of the line.
    CleanKeepsTheTag,
    /// A pin leaves the line of its address in the other way.
    PinLeavesTheOther,
    /// A pin reads the data of its address.
    PinCopies,
    /// A line behind the two memories cannot be written.
    PinnedUpperIsReadOnly,
    /// A read in the window of maintenance gives ones.
    MaintReadsOnes,
    /// The operations without a name invalidate.
    OthersInvalidate,
    /// Maintenance needs the cache to be on.
    MaintNeedsEn,
    /// Maintenance reaches both ways while they are split.
    SplitMaintainsBoth,
    /// A line that its memory does not take is lost.
    CleanErrorForgets,
    /// A memory without an answer gives zeros.
    ErrorFillsZeros,
    /// A hit takes a cycle more.
    HitsTakeTwo,
    /// The bus does not wait for a memory.
    MissesAreFree,
    /// Two accesses reach the memories at once.
    TwoAtOnce,
    /// A hit waits for the access before.
    HitsWaitToo,
    /// The cache can be on while it is powered down.
    EnabledWhileDown,
    /// The lines are lost when it is powered down.
    DownForgets,
    /// The other side writes `CTRL`.
    AnyoneSwitches,
    /// A write is not counted.
    CountsReadsOnly,
    /// Every access is a hit.
    CountsMissesToo,
    /// Maintenance is counted.
    CountsMaintenance,
    /// A counter begins again behind its end.
    CountersGoRound,
    /// A write to a counter clears the bits that are set in its data.
    CountersAreWritten,
    /// The words of a stream come in pairs that are turned round.
    StreamOtherWord,
    /// `STREAM_ADDR` stays as it was written.
    AddressStays,
    /// A word on its way still comes when the stream is stopped.
    TheLastOneStillComes,
    /// A new address holds from the next word on.
    ChangeWaits,
    /// The stream reads at once after a miss.
    StreamNeverPauses,
    /// An access ends a read of the stream.
    StreamIsPushedAside,
    /// Each word of a stream is counted.
    StreamIsCounted,
    /// A stream without an answer is over.
    StreamErrorEnds,
    /// The two flags of the queue are exchanged.
    FlagsExchanged,
    /// A read of the queue leaves its word there.
    ReadLeavesTheWord,
    /// An empty queue gives ones.
    EmptyReadsOnes,
    /// A read on the other bus leaves the word there.
    AuxLeavesTheWord,
    /// The DMA controller is asked when the queue is full.
    AsksWhenFull,
    /// The cache is off after a reset.
    StartsDisabled,
    /// A reset makes all lines invalid.
    ResetForgets,
    /// A line is valid after a power-up.
    WakesValid,
}

/// The cache behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    xip: Xip,
    wrong: Option<Wrong>,
    /// What was written to `STREAM_ADDR` last.
    begun: u32,
}

const SHAPE: Shape = Shape {
    plain: (STREAM_ADDR, 0xFFFF_FFFC),
    written: &[
        (CTRL, SWITCHES & !EN),
        (STREAM_ADDR, 0xFFFF_FFFC),
        (STREAM_CTR, LENGTH),
    ],
    gaps: &[0x04, 0x20, 0x100, 0xFFC],
    read_only: &[(STAT, u32::MAX), (STREAM_FIFO, u32::MAX)],
};

/// The memories behind a cache that asks them in a wrong way.
struct Through<'a> {
    memory: &'a mut dyn Memory,
    wrong: Option<Wrong>,
    is_stream: bool,
}

impl Memory for Through<'_> {
    fn fetch(&mut self, address: u32, bytes: u32, is_translated: bool) -> Option<(u64, u64)> {
        let is_translated = is_translated || self.wrong == Some(Wrong::TranslatesAll);
        let (address, bytes) = match self.wrong {
            Some(Wrong::StreamOtherWord) if self.is_stream => (address ^ 4, bytes),
            Some(Wrong::FillsOneWord) if bytes == 8 => (address, 4),
            _ => (address, bytes),
        };
        let answer = self.memory.fetch(address, bytes, is_translated);
        if self.wrong == Some(Wrong::ErrorFillsZeros) {
            answer.or(Some((0, 1)))
        } else {
            answer
        }
    }

    fn put(&mut self, address: u32, data: &[u8], is_translated: bool) -> Option<u64> {
        self.memory.put(
            address,
            data,
            is_translated || self.wrong == Some(Wrong::TranslatesAll),
        )
    }
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        static RUNS: AtomicU32 = AtomicU32::new(1);
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            xip: Xip::new(),
            wrong,
            begun: 0,
        };
        match wrong {
            Some(Wrong::RunsDiffer) => {
                odd.dice = RUNS.fetch_add(0x0123_4567, Ordering::Relaxed) | 1
            }
            Some(Wrong::WakesValid) => odd.lines[0][0] = Some((State::Clean, 0)),
            _ => {}
        }
        odd.starts();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Xip;
    fn deref(&self) -> &Xip {
        &self.xip
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Xip {
        &mut self.xip
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn starts(&mut self) {
        if self.is(Wrong::StartsDisabled) {
            self.xip.control &= !EN;
        }
    }

    pub fn reset(&mut self) {
        self.xip.reset();
        self.starts();
        if self.is(Wrong::ResetForgets) {
            self.xip.lines = [[None; 2]; SETS];
        }
    }

    pub fn advance(&mut self, cycles: u64, memory: &mut dyn Memory) {
        let mut memory = Through {
            memory,
            wrong: self.wrong,
            is_stream: true,
        };
        for _ in 0..cycles {
            let left = self.xip.stream_length;
            if self.is(Wrong::StreamNeverPauses) {
                self.xip.pause = 0;
            }
            self.xip.advance(1, &mut memory);
            if self.is(Wrong::StreamIsCounted) && self.xip.stream_length < left {
                self.xip.accesses += 1;
            }
            let has_none =
                self.xip.flight.is_none() && self.xip.pause == 0 && self.xip.stream_length == left;
            if self.is(Wrong::StreamErrorEnds) && has_none && self.xip.queue.is_empty() {
                self.xip.stream_length = 0;
            }
        }
    }

    pub fn fetch(
        &mut self,
        address: u32,
        bytes: u32,
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<(u64, u64), Refusal> {
        let mut data = [0; LINE];
        let time = self.goes(
            address,
            &mut data[..bytes as usize],
            false,
            is_secure,
            memory,
        )?;
        Ok((u64::from_le_bytes(data), time))
    }

    pub fn put(
        &mut self,
        address: u32,
        data: &[u8],
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<u64, Refusal> {
        self.goes(address, &mut data.to_vec(), true, is_secure, memory)
    }

    /// The next line that has to give way is the one in the first way.
    fn first_gives_way(&mut self) {
        loop {
            let mut next = self.xip.dice;
            next ^= next << 13;
            next ^= next >> 17;
            next ^= next << 5;
            if next >> 16 & 1 == 0 {
                return;
            }
            self.xip.dice = self.xip.dice.wrapping_add(1);
        }
    }

    fn goes(
        &mut self,
        address: u32,
        data: &mut [u8],
        is_write: bool,
        is_secure: bool,
        memory: &mut dyn Memory,
    ) -> Result<u64, Refusal> {
        let before = self.xip.clone();
        let (window, place) = (address >> 26 & 3, address & WITHIN);
        let (set, tag) = split(place);
        let found = before.find(place, is_secure);
        let is_care = window == MAINTENANCE;
        let is_miss = window == CACHED && found.is_none();
        let changes = is_write && before.is_writable(place);
        let (way, operation) = (tag as usize & 1, place & 7);
        let mut address = address;
        let mut memory = Through {
            memory,
            wrong: self.wrong,
            is_stream: false,
        };
        let xip = &mut self.xip;
        match self.wrong {
            Some(Wrong::UncachedIsCached) if window == UNCACHED => address = place,
            Some(Wrong::NeverHits) if window == CACHED => {
                if let Some(way) =
                    found.filter(|way| matches!(before.lines[set][*way], Some((State::Clean, _))))
                {
                    xip.lines[set][way] = None;
                }
            }
            Some(Wrong::WritesReadOnly) => xip.control |= 3 << WRITABLE,
            Some(Wrong::EvictionForgets) if is_miss => {
                xip.lines[set]
                    .iter_mut()
                    .flatten()
                    .for_each(|line| line.0 = State::Clean);
            }
            Some(Wrong::PinnedGivesWay) if is_miss => {
                for line in xip.lines[set]
                    .iter_mut()
                    .flatten()
                    .filter(|line| line.0 == State::Pinned)
                {
                    line.0 = State::Clean;
                }
            }
            Some(Wrong::SideIsIgnored) => {
                xip.control = (before.control & !EN) | ((before.control & 1) * EN)
            }
            Some(Wrong::SplitDoesNothing) => xip.control &= !SPLIT_WAYS,
            Some(Wrong::UncachedIsOpen) => xip.control &= !(3 << NO_UNCACHED),
            Some(Wrong::UntranslatedIsOpen) => xip.control &= !(3 << NO_UNTRANSLATED),
            Some(Wrong::AnyoneMaintains) => xip.control |= MAINT_NONSEC,
            Some(Wrong::SplitMaintainsBoth) if is_care => xip.control &= !SPLIT_WAYS,
            Some(Wrong::MaintNeedsEn) if is_care && before.control & EN == 0 => return Ok(0),
            Some(Wrong::InvalidateWritesBack)
                if is_care && is_write && matches!(operation, 0 | 2) =>
            {
                for way in [0, 1] {
                    xip.clean(set, way, &mut memory)?;
                }
            }
            Some(Wrong::TwoAtOnce) => xip.busy = 0,
            Some(Wrong::StreamIsPushedAside) => xip.flight = None,
            Some(Wrong::EvictsTheFirst) => self.first_gives_way(),
            _ => {}
        }
        let answer = if is_write {
            self.xip.put(address, data, is_secure, &mut memory)
        } else {
            self.xip
                .fetch(address, data.len() as u32, is_secure, &mut memory)
                .map(|(word, time)| {
                    data.copy_from_slice(&word.to_le_bytes()[..data.len()]);
                    time
                })
        };
        let xip = &mut self.xip;
        xip.control = before.control;
        let was_hit = xip.hits != before.hits;
        let was_dirty = |way: usize| matches!(before.lines[set][way], Some((State::Dirty, _)));
        match self.wrong {
            Some(Wrong::HalfTheSets) if is_miss => xip.lines[set ^ (SETS / 2)] = [None; 2],
            Some(Wrong::UncachedFills) if window == UNCACHED && found.is_none() => {
                let (line, _) = memory.memory.fetch(place & !7, 8, true).ok_or(Refusal)?;
                xip.lines[set][0] = Some((State::Clean, tag));
                xip.data[set][0] = line.to_le_bytes();
            }
            Some(Wrong::UpperHalfIsRead) if answer.is_err() && place & UPPER_HALF != 0 => {
                return memory
                    .fetch(place & !UPPER_HALF, 4, true)
                    .map(|(_, time)| time)
                    .ok_or(Refusal);
            }
            Some(Wrong::WritesThrough) if window == CACHED && changes => {
                memory.put(place, data, true).ok_or(Refusal)?;
            }
            Some(Wrong::UncachedWritesHitToo) if window == UNCACHED && changes => {
                if let Some(way) = found {
                    let at = place as usize % LINE;
                    xip.data[set][way][at..at + data.len()].copy_from_slice(data);
                }
            }
            Some(Wrong::CleanForgets) if is_care && matches!(operation, 1 | 3) => {
                if let Some(way) = [0, 1]
                    .into_iter()
                    .find(|way| was_dirty(*way) && xip.lines[set][*way] != before.lines[set][*way])
                {
                    xip.lines[set][way] = None;
                }
            }
            Some(Wrong::CleanKeepsTheTag) if is_care && operation == 1 && was_dirty(way) => {
                xip.lines[set][way] = before.lines[set][way].map(|(_, tag)| (State::Clean, tag));
            }
            Some(Wrong::PinLeavesTheOther) if is_care && operation == 7 => {
                if let Some(other) = found.filter(|other| *other != way) {
                    xip.lines[set][other] = before.lines[set][other];
                }
            }
            Some(Wrong::PinCopies) if is_care && operation == 7 && place & UPPER_HALF == 0 => {
                let (line, _) = memory.memory.fetch(place & !7, 8, true).ok_or(Refusal)?;
                xip.data[set][way] = line.to_le_bytes();
            }
            Some(Wrong::PinnedUpperIsReadOnly) if is_write && place & UPPER_HALF != 0 => {
                xip.data = before.data
            }
            Some(Wrong::MaintReadsOnes) if is_care && !is_write => data.fill(0xFF),
            Some(Wrong::OthersInvalidate) if is_care && is_write && matches!(operation, 4..=6) => {
                xip.lines[set][way] = None
            }
            Some(Wrong::CleanErrorForgets) if is_care && answer.is_err() => {
                xip.lines[set] = [None; 2]
            }
            Some(Wrong::HitsTakeTwo) if was_hit => return answer.map(|time| time + 1),
            Some(Wrong::MissesAreFree) if !was_hit => return answer.map(|_| 0),
            Some(Wrong::HitsWaitToo) if was_hit => return answer.map(|_| before.busy),
            Some(Wrong::CountsReadsOnly) if is_write => xip.accesses = before.accesses,
            Some(Wrong::CountsMissesToo) => xip.hits = xip.accesses,
            Some(Wrong::CountsMaintenance) if is_care => xip.accesses += 1,
            Some(Wrong::CountersGoRound) if before.accesses == u32::MAX => {
                (xip.accesses, xip.hits) = (0, 0)
            }
            _ => {}
        }
        answer
    }

    pub fn take(&mut self) -> u32 {
        if self.is(Wrong::AuxLeavesTheWord) {
            return self.xip.queue.front().copied().unwrap_or(0);
        }
        self.xip.take()
    }

    pub fn is_requested(&self) -> bool {
        self.xip.is_requested() && (!self.is(Wrong::AsksWhenFull) || self.xip.queue.len() == DEPTH)
    }

    fn at(&self, offset: u64) -> u64 {
        match offset {
            CTR_HIT if self.is(Wrong::RegistersExchanged) => CTR_ACC,
            CTR_ACC if self.is(Wrong::RegistersExchanged) => CTR_HIT,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let front = self.xip.queue.front().copied();
        let word = self.xip.read(self.at(offset))?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::AddressStays), STREAM_ADDR) => self.begun,
            (Some(Wrong::FlagsExchanged), STAT) => word >> 1 & 2 | word << 1 & 4,
            (Some(Wrong::ReadLeavesTheWord), STREAM_FIFO) => {
                if let Some(word) = front {
                    self.xip.queue.push_front(word);
                }
                word
            }
            (Some(Wrong::EmptyReadsOnes), STREAM_FIFO) if front.is_none() => u32::MAX,
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.xip.clone();
        if self.is(Wrong::AnyoneSwitches) {
            self.xip.is_secure = true;
        }
        self.xip.write(self.at(offset), change, data)?;
        let xip = &mut self.xip;
        xip.is_secure = before.is_secure;
        match (self.wrong, offset) {
            (_, STREAM_ADDR) => {
                self.begun = xip.stream_address;
                if self.wrong == Some(Wrong::ChangeWaits) {
                    xip.flight = before.flight;
                }
            }
            (Some(Wrong::EnabledWhileDown), CTRL) => {
                xip.control = change.of(before.control, data) & SWITCHES
            }
            (Some(Wrong::DownForgets), CTRL) if xip.control & POWER_DOWN != 0 => {
                xip.lines = [[None; 2]; SETS]
            }
            (Some(Wrong::CountersAreWritten), CTR_HIT) => xip.hits = before.hits & !data,
            (Some(Wrong::CountersAreWritten), CTR_ACC) => xip.accesses = before.accesses & !data,
            (Some(Wrong::TheLastOneStillComes), STREAM_CTR) => {
                if let Some((word, _)) = before.flight {
                    xip.queue.push_back(word);
                }
            }
            _ => {}
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.xip.strays()
    }
}
