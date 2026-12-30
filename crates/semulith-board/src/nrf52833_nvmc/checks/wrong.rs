//! Controllers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use std::collections::BTreeMap;

/// A controller that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The two counters are exchanged.
    RegistersExchanged,
    /// A store changes nothing.
    NeverWrites,
    /// A word takes the value that is stored.
    WritesOnes,
    /// A store that is not enabled ends in a hard fault.
    DisabledWriteFaults,
    /// A store of a byte does nothing.
    BytesAreIgnored,
    /// The third write to a word does nothing.
    ThirdWriteFails,
    /// `READY` reads 1.
    AlwaysReady,
    /// Every operation takes half of its time.
    HalfTheTime,
    /// A second word is lost.
    SecondWordIsLost,
    /// A third word is lost.
    ThirdWordIsLost,
    /// `READYNEXT` reads 1 during an erase.
    NextDuringAnErase,
    /// The memory changes at the beginning of an operation.
    ChangesAtOnce,
    /// No processor stands still.
    NobodyWaits,
    /// The page behind the one that is named is erased.
    ErasesTheNextPage,
    /// `ERASEPCR0` does nothing.
    OldOneDoesNothing,
    /// An address inside of a page does nothing.
    InsideDoesNothing,
    /// Behind the last page the first one comes again.
    OutsideBeginsAnew,
    /// An erase needs not be enabled.
    ErasesAnyway,
    /// A second erase takes the place of the first one.
    SecondEraseReplaces,
    /// The registers for an erase read 1.
    EraseReadsOne,
    /// `ERASEALL` leaves the user's settings.
    AllSparesTheUser,
    /// `ERASEUICR` erases the first page.
    UserEraseTakesPageZero,
    /// The user's settings cannot be written.
    UserCannotBeWritten,
    /// The user's settings count without a reset.
    UserCountsAtOnce,
    /// The protection changes nothing.
    ProtectionBlocksNothing,
    /// A low supply does not matter to a store.
    WritesWithALowSupply,
    /// Nor to an erase.
    ErasesWithALowSupply,
    /// A supply that falls ends an operation.
    LowSupplyBreaksOff,
    /// Each part of an erase is a whole one.
    OnePartIsEnough,
    /// A page has only zeros after a part of an erase.
    PartLeavesZeros,
    /// A whole erase leaves the sum of the parts.
    WholeEraseKeepsTheTotal,
    /// A part of 0 ms takes 1 ms.
    ZeroIsOneMillisecond,
    /// The value 3 enables an erase.
    ThreeErases,
    /// A write to `CONFIG` ends an operation.
    ConfigBreaksOff,
    /// Nothing is ever in the cache.
    CacheIsEmpty,
    /// The lines of the cache have eight bytes.
    LinesOfEightBytes,
    /// The cache keeps its content when writing is enabled.
    CacheSurvivesAWrite,
    /// It keeps it when it is disabled.
    CacheKeepsItsContent,
    /// The counters always count.
    CountsAlways,
    /// They go on with 0 after their greatest value.
    CountsBeginAnew,
    /// They cannot be cleared.
    CountsStay,
    /// They take every value.
    TakesAnyCount,
    /// Without a cache every fetch is a miss.
    CountsWithoutACache,
    /// `CONFIG` outlives a reset.
    SettingsSurvive,
    /// A reset waits for the end of an operation.
    ResetFinishesIt,
}

/// The controller behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub flash: Flash,
    wrong: Option<Wrong>,
    /// How often each word has been written.
    counts: BTreeMap<usize, u32>,
}

impl Port {
    /// The flash of a new chip. The words of the last page and the first settings of the user have zeros.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (0, |_: &mut Odd| false),
            written: &[(CONFIG, 3), (ERASEPAGEPARTIALCFG, 0x7F), (ICACHECNF, 0x101)],
            gaps: &[
                0, 0x100, 0x200, 0x304, 0x3FC, 0x404, 0x40C, 0x500, 0x520, 0x53C, 0x544, 0x550,
                0xFFC,
            ],
            read_only: &[(READY, 1), (READYNEXT, 1)],
        };
        let mut flash = Flash::new();
        flash.code_mut()[(PAGES - 1) * PAGE..].fill(0x5A);
        flash.user_mut()[..8].fill(0x5A);
        let odd = Odd {
            flash,
            wrong,
            counts: BTreeMap::new(),
        };
        Self::new(odd, shape, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn program(&mut self, area: Area, offset: usize, width: AccessWidth, data: u32) -> Stored {
        let is_enabled = self.flash.config == WRITES;
        let was_idle = self.flash.work.is_none();
        let was_low = self.flash.is_low;
        match self.wrong {
            Some(Wrong::NeverWrites) if is_enabled && width == AccessWidth::W => {
                return Stored::Taken;
            }
            Some(Wrong::DisabledWriteFaults) if !is_enabled => return Stored::Faults,
            Some(Wrong::BytesAreIgnored) if width != AccessWidth::W => return Stored::Ignored,
            Some(Wrong::SecondWordIsLost) if !was_idle => return Stored::Ignored,
            Some(Wrong::UserCannotBeWritten) if area == Area::User => return Stored::Ignored,
            Some(Wrong::WritesWithALowSupply) => self.flash.is_low = false,
            Some(Wrong::ThirdWriteFails) => {
                let count = self.counts.entry(offset).or_default();
                *count += 1;
                if *count > 2 {
                    return Stored::Ignored;
                }
            }
            _ => {}
        }
        let answer = self.flash.program(area, offset, width, data);
        self.flash.is_low = was_low;
        if was_idle {
            self.begun();
        }
        match answer {
            Stored::Waits if self.is(Wrong::ThirdWordIsLost) => Stored::Ignored,
            answer => answer,
        }
    }

    /// An operation may have begun.
    fn begun(&mut self) {
        let Some((work, left)) = &mut self.flash.work else {
            return;
        };
        match (self.wrong, *work) {
            (Some(Wrong::HalfTheTime), _) => *left /= 2,
            (Some(Wrong::ChangesAtOnce), now) => self.flash.finish(now),
            (Some(Wrong::UserEraseTakesPageZero), Work::User) => *work = Work::Page(0),
            (Some(Wrong::OnePartIsEnough), Work::Part(page, _)) => *work = Work::Page(page),
            _ => {}
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        let work = self.flash.work.map(|(work, _)| work);
        let user = self.flash.user.clone();
        let totals = self.flash.totals;
        self.flash.advance(cycles);
        if self.flash.work.map(|(work, _)| work) == work {
            return;
        }
        match (self.wrong, work) {
            (Some(Wrong::WritesOnes), Some(Work::Write((area, offset, data)))) => {
                self.flash.place(area)[offset..offset + 4].copy_from_slice(&data.to_le_bytes());
            }
            (Some(Wrong::AllSparesTheUser), Some(Work::All)) => self.flash.user = user,
            (Some(Wrong::WholeEraseKeepsTheTotal), Some(Work::Page(_))) => {
                self.flash.totals = totals;
            }
            (Some(Wrong::PartLeavesZeros), Some(Work::Part(page, _)))
                if self.flash.totals[page] != 0 =>
            {
                self.flash.code[page * PAGE..][..PAGE].fill(0);
            }
            _ => {}
        }
    }

    pub fn halts(&self, address: u32) -> bool {
        self.flash.halts(address) && !self.is(Wrong::NobodyWaits)
    }

    pub fn settings(&self) -> &[u8] {
        if self.is(Wrong::UserCountsAtOnce) {
            self.flash.user()
        } else {
            self.flash.settings()
        }
    }

    pub fn supply_is_low(&mut self, is_low: bool) {
        self.flash.supply_is_low(is_low);
        if is_low && self.is(Wrong::LowSupplyBreaksOff) {
            (self.flash.work, self.flash.next) = (None, None);
        }
    }

    pub fn protect(&mut self) {
        self.flash.protect(!self.is(Wrong::ProtectionBlocksNothing));
    }

    pub fn reset(&mut self) {
        let config = self.flash.config;
        match self.flash.work {
            Some((work, _)) if self.is(Wrong::ResetFinishesIt) => self.flash.finish(work),
            _ => {}
        }
        self.flash.reset();
        if self.is(Wrong::SettingsSurvive) {
            self.flash.config = config;
        }
    }

    pub fn fetch(&mut self, address: u32) -> bool {
        let it = &mut self.flash;
        let cache = it.cache;
        match self.wrong {
            Some(Wrong::CacheIsEmpty) => return false,
            Some(Wrong::LinesOfEightBytes) => return it.fetch(2 * address),
            Some(Wrong::CountsAlways) => it.cache |= COUNTS,
            Some(Wrong::CountsWithoutACache) if cache == COUNTS => it.misses += 1,
            Some(Wrong::CountsBeginAnew) if it.hits == u32::MAX => it.hits = u32::MAX - 1,
            _ => {}
        }
        let answer = it.fetch(address);
        it.cache = cache;
        if self.wrong == Some(Wrong::CountsBeginAnew) && it.hits == u32::MAX {
            it.hits = 0;
        }
        answer
    }

    /// A write to one of the registers for an erase.
    fn erases(&mut self, offset: u64, mut data: u32) -> Option<()> {
        let is_page = matches!(offset, ERASEPAGE | ERASEPCR0 | ERASEPAGEPARTIAL);
        let it = &mut self.flash;
        let (config, is_low, part) = (it.config, it.is_low, it.part);
        match self.wrong {
            Some(Wrong::OldOneDoesNothing) if offset == ERASEPCR0 => return Some(()),
            Some(Wrong::ErasesTheNextPage) if is_page => data = data.wrapping_add(PAGE as u32),
            Some(Wrong::InsideDoesNothing) if is_page && !data.is_multiple_of(PAGE as u32) => {
                return Some(());
            }
            Some(Wrong::OutsideBeginsAnew) if is_page => data %= (PAGES * PAGE) as u32,
            Some(Wrong::ErasesAnyway) => it.config = ERASES,
            Some(Wrong::SecondEraseReplaces) => it.work = None,
            Some(Wrong::ErasesWithALowSupply) => it.is_low = false,
            Some(Wrong::ZeroIsOneMillisecond) if part == 0 => it.part = 1,
            _ => {}
        }
        let was_idle = it.work.is_none();
        let answer = it.write(offset, data);
        (it.config, it.is_low, it.part) = (config, is_low, part);
        if was_idle {
            self.begun();
        }
        answer
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.flash.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.flash.signals()
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let is_erase =
            matches!(self.flash.work, Some((work, _)) if !matches!(work, Work::Write(_)));
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), IHIT) => self.flash.read(IMISS),
            (Some(Wrong::RegistersExchanged), IMISS) => self.flash.read(IHIT),
            (Some(Wrong::AlwaysReady), READY) => Some(1),
            (Some(Wrong::NextDuringAnErase), READYNEXT) if is_erase => Some(1),
            (Some(Wrong::EraseReadsOne), ERASEPAGE..=ERASEPAGEPARTIAL) => Some(1),
            _ => self.flash.read(offset),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        if matches!(offset, ERASEPAGE..=ERASEPAGEPARTIAL) {
            return self.erases(offset, data);
        }
        let lines = self.flash.lines;
        let is_count = matches!(offset, IHIT | IMISS);
        if is_count && data == 0 && self.is(Wrong::CountsStay) {
            return Some(());
        }
        let answer = self.flash.write(offset, data);
        let it = &mut self.flash;
        match (self.wrong, offset) {
            (Some(Wrong::TakesAnyCount), IHIT) => it.hits = data,
            (Some(Wrong::TakesAnyCount), IMISS) => it.misses = data,
            (Some(Wrong::ThreeErases), CONFIG) if data == 3 => it.config = ERASES,
            (Some(Wrong::ConfigBreaksOff), CONFIG) => it.work = None,
            (Some(Wrong::CacheSurvivesAWrite), CONFIG)
            | (Some(Wrong::CacheKeepsItsContent), ICACHECNF) => it.lines = lines,
            _ => {}
        }
        answer
    }
}
