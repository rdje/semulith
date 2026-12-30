//! The access control lists of the nRF52833, ACL (product specification, §6.3), unit `nrf52833-acl-lab-v0`: eight
//! regions of the flash that a program can protect from writing, from reading, or from both until the next reset.
//!
//! The lists stand in the same 4 KiB as the registers of [`crate::nrf52833_nvmc`], from [`ADDR`] on. Before each access
//! to the flash the chip asks [`Lists::ask`], and before an erase of all of it [`Lists::ask_for_all`].
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says. `RESERVED-BITS`: they read 0 and ignore writes.
//! - `ERASE-ANSWER`: a store that asks for a forbidden erase ends in a bus fault.
//! - `ERASE-ALL`: an erase of the whole flash is forbidden while a region forbids writing.
//! - `PERM-ONCE`: a second write to `PERM` is ignored as a whole.
//! - `SIZE-ODD`, `SIZE-GREAT`: a size that is not one of whole pages, or more than half of the flash, protects nothing.
//! - `BEHIND`: a region that reaches behind the flash protects its pages in the flash.
//! - `OVERLAP`: what one region forbids is forbidden, whatever another one says.
//! - `DEBUG-ERASE`: a forbidden erase that a debugger asks for does nothing.
use crate::nrf52833_nvmc::{PAGE, PAGES};
use crate::nrf52_bus::{Block, Kind, Signals};

/// Offset of the address of the first region. The next region is [`APART`] bytes further on.
pub const ADDR: u64 = 0x800;
/// Offset of its size.
pub const SIZE: u64 = 0x804;
/// Offset of what it forbids.
pub const PERM: u64 = 0x808;
/// From one region to the next.
pub const APART: u64 = 0x10;
/// The number of regions.
pub const REGIONS: usize = 8;

/// The bits of `PERM`.
const NO_WRITES: u32 = 2;
const NO_READS: u32 = 4;
/// Cycles of the processor until a region counts.
const DELAY: u64 = 2;
/// The bytes of the flash, and of a page.
const FLASH: u32 = (PAGE * PAGES) as u32;
const PAGE_SIZE: u32 = PAGE as u32;

/// What is done with a word of the flash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// A load.
    Read,
    /// An instruction is fetched.
    Fetch,
    /// A store.
    Write,
    /// The page of the address is erased.
    Erase,
}

/// Who does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The processor, for its program.
    Processor,
    /// Somebody at the debug port.
    Debugger,
}

/// What becomes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It is allowed.
    Allowed,
    /// Nothing is done, and the processor gets a bus fault.
    BusFault,
    /// It reads 0.
    ReadsZero,
    /// Nothing is done.
    Ignored,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Region {
    /// Nothing until it is written, because 0 is the address of a page.
    start: Option<u32>,
    size: u32,
    forbids: u32,
    /// Cycles until the region counts.
    wait: u64,
}

impl Region {
    fn is_written(&self) -> bool {
        self.start.is_some() && self.size != 0 && self.forbids != 0
    }

    /// Whether the region counts and forbids this.
    fn forbids(&self, what: u32) -> bool {
        self.is_written()
            && self.wait == 0
            && self.forbids & what != 0
            && self
                .start
                .is_some_and(|start| start.is_multiple_of(PAGE_SIZE))
            && self.size.is_multiple_of(PAGE_SIZE)
            && self.size <= FLASH / 2
    }

    fn holds(&self, address: u32) -> bool {
        self.start
            .is_some_and(|start| address >= start && address - start < self.size)
    }
}

/// The lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lists {
    signals: Signals,
    regions: [Region; REGIONS],
}

impl Lists {
    /// The lists after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The chip is reset.
    pub fn reset(&mut self) {
        self.regions = [Region::default(); REGIONS];
    }

    /// So many cycles of the processor's clock pass, 64 MHz.
    pub fn advance(&mut self, cycles: u64) {
        for region in &mut self.regions {
            region.wait = region.wait.saturating_sub(cycles);
        }
    }

    /// Whether such an access to an address of the flash is allowed, and what comes in its place if it is not.
    #[must_use]
    pub fn ask(&self, asker: Asker, access: Access, address: u32) -> Answer {
        let what = match access {
            Access::Read | Access::Fetch => NO_READS,
            Access::Write | Access::Erase => NO_WRITES,
        };
        let is_forbidden = |region: &Region| region.forbids(what) && region.holds(address);
        match (self.regions.iter().any(is_forbidden), asker) {
            (false, _) => Answer::Allowed,
            (true, Asker::Processor) => Answer::BusFault,
            (true, Asker::Debugger) if what == NO_READS => Answer::ReadsZero,
            (true, Asker::Debugger) => Answer::Ignored,
        }
    }

    /// The same for an erase of the whole flash.
    #[must_use]
    pub fn ask_for_all(&self, asker: Asker) -> Answer {
        let is_forbidden = |region: &Region| {
            region.forbids(NO_WRITES) && region.start.is_some_and(|start| start < FLASH)
        };
        match (self.regions.iter().any(is_forbidden), asker) {
            (false, _) => Answer::Allowed,
            (true, Asker::Processor) => Answer::BusFault,
            (true, Asker::Debugger) => Answer::Ignored,
        }
    }

    /// The region of a register, and the offset of the same register of the first region.
    fn region(&mut self, offset: u64) -> Option<(&mut Region, u64)> {
        let place = offset.checked_sub(ADDR)?;
        let region = self.regions.get_mut((place / APART) as usize)?;
        Some((region, ADDR + place % APART))
    }
}

static KIND: Kind = Kind {
    tasks: 0,
    events: 0,
    shortcuts: &[],
    has_inten: false,
};

impl Block for Lists {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let (region, register) = self.region(offset)?;
        Some(match register {
            ADDR => region.start.unwrap_or(0),
            SIZE => region.size,
            PERM => region.forbids,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let (region, register) = self.region(offset)?;
        let was_written = region.is_written();
        match register {
            ADDR => {
                region.start.get_or_insert(data);
            }
            SIZE if region.size == 0 => region.size = data,
            PERM if region.forbids == 0 => region.forbids = data & (NO_WRITES | NO_READS),
            // Each can be written once.
            SIZE | PERM => {}
            _ => return None,
        }
        if region.is_written() && !was_written {
            region.wait = DELAY;
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
