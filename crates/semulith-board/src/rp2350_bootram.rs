//! The boot RAM of the RP2350 (data sheet, §4.3), unit `rp2350-bootram-lab-v0`: 1024 bytes for the program in the
//! ROM, eight locks, and bits that stay set until a reset.
//!
//! Only the secure side, or a RISC-V processor in machine mode, may reach the block. It does not know who asks, so
//! whoever composes the chip refuses the others.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`BootRam::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `MEMORY-NARROW`: a narrow write to the memory changes only the bytes that it names.
//! - `MEMORY-START`: the memory is 0 after a power-up, and a reset leaves it.
//! - `ONCE-PLACE`: at the place that toggles bits a 1 sets one, and at the one that clears them nothing changes.
//! - `LOCK-PLACE`: a lock is taken and released at every place.
use crate::rp2040_bus::{Block, Change};

/// How many bytes of memory there are, from offset 0 on.
pub const MEMORY: u64 = 0x400;
/// Offset of the first word whose bits stay set. The other one follows.
pub const WRITE_ONCE0: u64 = 0x800;
const WRITE_ONCE1: u64 = 0x804;
/// Of the free locks.
pub const BOOTLOCK_STAT: u64 = 0x808;
/// Of the first lock. The other seven follow.
pub const BOOTLOCK0: u64 = 0x80C;
const BOOTLOCK7: u64 = 0x828;

/// A bit for each lock.
const LOCKS: u32 = 0xFF;

/// The boot RAM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootRam {
    memory: [u32; MEMORY as usize / 4],
    once: [u32; 2],
    free: u32,
    off_map: u64,
}

impl Default for BootRam {
    fn default() -> Self {
        Self::new()
    }
}

impl BootRam {
    /// The block after a power-up.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            memory: [0; MEMORY as usize / 4],
            once: [0; 2],
            free: LOCKS,
            off_map: 0,
        }
    }

    /// A reset of the block. The memory stays.
    pub fn reset(&mut self) {
        (self.once, self.free) = ([0; 2], LOCKS);
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for BootRam {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            0..MEMORY => self.memory[offset as usize / 4],
            WRITE_ONCE0..=WRITE_ONCE1 => self.once[(offset - WRITE_ONCE0) as usize / 4],
            BOOTLOCK_STAT => self.free,
            BOOTLOCK0..=BOOTLOCK7 => {
                let lock = 1 << ((offset - BOOTLOCK0) / 4);
                let taken = self.free & lock;
                self.free &= !lock;
                taken
            }
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            0..MEMORY => {
                let word = &mut self.memory[offset as usize / 4];
                *word = change.of(*word, data);
            }
            WRITE_ONCE0..=WRITE_ONCE1 => {
                let word = &mut self.once[(offset - WRITE_ONCE0) as usize / 4];
                *word |= change.of(*word, data);
            }
            BOOTLOCK_STAT => self.free = change.of(self.free, data) & LOCKS,
            BOOTLOCK0..=BOOTLOCK7 => self.free |= 1 << ((offset - BOOTLOCK0) / 4),
            _ => return None,
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }

    fn keeps_the_rest(&self, offset: u64) -> bool {
        offset < MEMORY
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
