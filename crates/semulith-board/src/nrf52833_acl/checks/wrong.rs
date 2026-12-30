//! Lists that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use Answer::{Allowed, BusFault};
use Asker::Debugger;

/// Lists that break one obligation and are the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The address and the size are exchanged.
    RegistersExchanged,
    /// A region is a page longer.
    ProtectsThePageBehind,
    /// A store is always allowed.
    WritesPass,
    /// A load is always allowed.
    ReadsPass,
    /// An instruction can always be fetched.
    FetchesPass,
    /// With both bits a region forbids reading alone.
    LockedCanBeWritten,
    /// An erase is always allowed.
    ErasesPass,
    /// A forbidden erase does nothing.
    ErasesAreIgnored,
    /// An erase of the whole flash is always allowed.
    EraseAllPasses,
    /// The processor gets no bus fault.
    RefusalIsSilent,
    /// A region counts from the write on.
    ProtectsAtOnce,
    /// An address inside of a page stands for the page.
    InsideProtectsItsPage,
    /// A region without an address begins with the first page.
    FirstPageNeedsNoAddress,
    /// A size of 0 is one page.
    ZeroIsAPage,
    /// A write of 0 is the one write of `SIZE` and `PERM`.
    ZeroIsTheOneWrite,
    /// Every write counts.
    LastWriteCounts,
    /// A later write to `PERM` can set the other bit.
    PermissionsAddUp,
    /// All registers read 0.
    RegistersReadZero,
    /// A size is made one of whole pages.
    OddSizeRoundsUp,
    /// A region can be as great as the flash.
    GreatSizeProtects,
    /// A region that reaches behind the flash protects nothing.
    BehindProtectsNothing,
    /// The first region that has a page decides alone.
    FirstRegionDecides,
    /// A debugger reads everything.
    DebuggerReadsAll,
    /// It writes everything.
    DebuggerWritesAll,
    /// It erases everything.
    DebuggerErases,
    /// The regions outlive a reset.
    RegionsSurvive,
}

/// The lists behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    lists: Lists,
    wrong: Option<Wrong>,
    /// The registers that a 0 has been written to.
    closed: Vec<u64>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (0, |_: &mut Odd| false),
            written: &[
                (PERM, NO_WRITES | NO_READS),
                (PERM + 7 * APART, NO_WRITES | NO_READS),
            ],
            gaps: &[
                0, 0x100, 0x400, 0x504, 0x7FC, 0x80C, 0x81C, 0x87C, 0x880, 0xFFC,
            ],
            read_only: &[],
        };
        let odd = Odd {
            lists: Lists::new(),
            wrong,
            closed: Vec::new(),
        };
        Self::new(odd, shape, fault)
    }
}

impl Odd {
    pub fn advance(&mut self, cycles: u64) {
        self.lists.advance(cycles);
    }

    pub fn reset(&mut self) {
        if self.wrong != Some(Wrong::RegionsSurvive) {
            self.lists.reset();
        }
    }

    /// The model with the regions as the wrong lists understand them.
    fn seen(&self) -> Lists {
        let mut lists = self.lists.clone();
        for region in &mut lists.regions {
            match self.wrong {
                Some(Wrong::ProtectsThePageBehind) if region.size != 0 => region.size += PAGE_SIZE,
                Some(Wrong::LockedCanBeWritten) if region.forbids == NO_WRITES | NO_READS => {
                    region.forbids = NO_READS;
                }
                Some(Wrong::ProtectsAtOnce) => region.wait = 0,
                Some(Wrong::InsideProtectsItsPage) => {
                    region.start = region.start.map(|start| start / PAGE_SIZE * PAGE_SIZE);
                }
                Some(Wrong::FirstPageNeedsNoAddress) => {
                    region.start.get_or_insert(0);
                }
                Some(Wrong::ZeroIsAPage) if region.size == 0 => region.size = PAGE_SIZE,
                Some(Wrong::OddSizeRoundsUp) => {
                    region.size = region.size.next_multiple_of(PAGE_SIZE);
                }
                Some(Wrong::GreatSizeProtects) => region.size = region.size.min(FLASH / 2),
                Some(Wrong::BehindProtectsNothing)
                    if region.start.is_none_or(|start| start > FLASH - region.size) =>
                {
                    region.size = 0;
                }
                _ => {}
            }
        }
        lists
    }

    pub fn ask(&self, asker: Asker, access: Access, address: u32) -> Answer {
        let mut lists = self.seen();
        if self.wrong == Some(Wrong::FirstRegionDecides) {
            let first = lists.regions.iter().find(|region| region.holds(address));
            lists.regions = [first.copied().unwrap_or_default(); REGIONS];
        }
        let answer = lists.ask(asker, access, address);
        let passes = match self.wrong {
            Some(Wrong::WritesPass) => access == Access::Write,
            Some(Wrong::ReadsPass) => access == Access::Read,
            Some(Wrong::FetchesPass) => access == Access::Fetch,
            Some(Wrong::ErasesPass) => access == Access::Erase,
            Some(Wrong::DebuggerReadsAll) => asker == Debugger && access == Access::Read,
            Some(Wrong::DebuggerWritesAll) => asker == Debugger && access == Access::Write,
            Some(Wrong::DebuggerErases) => asker == Debugger && access == Access::Erase,
            _ => false,
        };
        match self.wrong {
            _ if passes => Allowed,
            Some(Wrong::ErasesAreIgnored) if answer == BusFault && access == Access::Erase => {
                Answer::Ignored
            }
            Some(Wrong::RefusalIsSilent) if answer == BusFault => Answer::Ignored,
            _ => answer,
        }
    }

    pub fn ask_for_all(&self, asker: Asker) -> Answer {
        if self.wrong == Some(Wrong::EraseAllPasses) {
            return Allowed;
        }
        self.seen().ask_for_all(asker)
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.lists.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.lists.signals()
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let found = self.lists.read(offset)?;
        Some(match self.wrong {
            Some(Wrong::RegistersReadZero) => 0,
            Some(Wrong::RegistersExchanged) => match offset % APART {
                0 => self.lists.read(offset + 4)?,
                4 => self.lists.read(offset - 4)?,
                _ => found,
            },
            _ => found,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let old = self.lists.read(offset)?;
        let is_permission = offset % APART == PERM % APART;
        match self.wrong {
            Some(Wrong::ZeroIsTheOneWrite) if self.closed.contains(&offset) => return Some(()),
            Some(Wrong::ZeroIsTheOneWrite) if data == 0 && !offset.is_multiple_of(APART) => {
                self.closed.push(offset);
            }
            Some(Wrong::LastWriteCounts) if data != 0 => {
                let (region, register) = self.lists.region(offset)?;
                match register {
                    ADDR => region.start = None,
                    SIZE => region.size = 0,
                    _ => region.forbids = 0,
                }
            }
            Some(Wrong::PermissionsAddUp) if is_permission => {
                self.lists.region(offset)?.0.forbids = 0;
                return self.lists.write(offset, old | data);
            }
            _ => {}
        }
        self.lists.write(offset, data)
    }
}
