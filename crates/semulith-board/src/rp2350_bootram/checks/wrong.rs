//! Boot RAMs that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A boot RAM that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The first two locks are exchanged.
    RegistersExchanged,
    /// The memory has 512 bytes, which are there twice.
    HalfTheMemory,
    /// A narrow write to the memory writes the whole word.
    MemoryIsWrittenWhole,
    /// A reset clears the memory.
    MemoryIsCleared,
    /// A write to `WRITE_ONCE0` replaces what was there.
    OnceIsWritten,
    /// A 1 sets a bit of `WRITE_ONCE0` at every place.
    EveryPlaceSets,
    /// A read leaves a lock free.
    LockIsNeverTaken,
    /// A free lock gives 1.
    LockGivesOne,
    /// A write of 0 releases nothing.
    ZeroReleasesNothing,
    /// A write to a lock at another place does nothing.
    OtherPlacesReleaseNothing,
    /// `BOOTLOCK_STAT` has a 1 for each lock that is taken.
    StatusReadsTaken,
    /// A write to `BOOTLOCK_STAT` takes no lock.
    StatusOnlyReleases,
    /// A reset leaves the bits that stay set.
    OnceSurvivesAReset,
}

/// The boot RAM behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    ram: BootRam,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    plain: (BOOTLOCK_STAT, LOCKS),
    written: &[(BOOTLOCK_STAT, LOCKS)],
    gaps: &[0x400, 0x7FC, 0x82C, 0xFFC],
    read_only: &[],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let ram = BootRam::new();
        Self::new(Odd { ram, wrong }, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = BootRam;
    fn deref(&self) -> &BootRam {
        &self.ram
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut BootRam {
        &mut self.ram
    }
}

impl Odd {
    pub fn reset(&mut self) {
        let once = self.ram.once;
        self.ram.reset();
        match self.wrong {
            Some(Wrong::OnceSurvivesAReset) => self.ram.once = once,
            Some(Wrong::MemoryIsCleared) => self.ram = BootRam::new(),
            _ => {}
        }
    }

    fn place(&self, offset: u64) -> u64 {
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), BOOTLOCK0) => BOOTLOCK0 + 4,
            (Some(Wrong::RegistersExchanged), 0x810) => BOOTLOCK0,
            (Some(Wrong::HalfTheMemory), 0..MEMORY) => offset % (MEMORY / 2),
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let free = self.ram.free;
        let word = self.ram.read(self.place(offset));
        match (self.wrong, offset) {
            (Some(Wrong::StatusReadsTaken), BOOTLOCK_STAT) => Some(!free & LOCKS),
            (Some(Wrong::LockIsNeverTaken), BOOTLOCK0..=BOOTLOCK7) => {
                self.ram.free = free;
                word
            }
            (Some(Wrong::LockGivesOne), BOOTLOCK0..=BOOTLOCK7) => word.map(|word| word.min(1)),
            _ => word,
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.ram.clone();
        let done = self.ram.write(self.place(offset), change, data);
        match (self.wrong, offset) {
            (Some(Wrong::OnceIsWritten), WRITE_ONCE0) => {
                self.ram.once[0] = change.of(before.once[0], data)
            }
            (Some(Wrong::EveryPlaceSets), WRITE_ONCE0) => self.ram.once[0] = before.once[0] | data,
            (Some(Wrong::ZeroReleasesNothing), BOOTLOCK0..=BOOTLOCK7) if data == 0 => {
                self.ram = before
            }
            (Some(Wrong::OtherPlacesReleaseNothing), BOOTLOCK0..=BOOTLOCK7)
                if change != Change::Write =>
            {
                self.ram = before;
            }
            (Some(Wrong::StatusOnlyReleases), BOOTLOCK_STAT) => self.ram.free |= before.free,
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.ram.strays()
    }

    fn keeps_the_rest(&self, offset: u64) -> bool {
        self.wrong != Some(Wrong::MemoryIsWrittenWhole) && self.ram.keeps_the_rest(offset)
    }
}
