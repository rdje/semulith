//! The tick generators of the RP2350 (data sheet, §8.5), unit `rp2350-ticks-lab-v0`: six dividers of the
//! reference clock, from which the chip's timers have their microsecond.
//!
//! The model is given each cycle of the reference clock, with [`Ticks::cycle`], and says whose tick came with it.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Ticks::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `START`: the first tick comes after a whole interval.
//! - `COUNT-STOPPED`: `COUNT` reads 0 while no ticks are made.
//! - `ZERO`: with 0 cycles for a tick none comes.
//! - `CHANGE`: a write to `CYCLES` while ticks are made begins a new interval.
//! - `AGAIN`: a write to `CTRL` that leaves `ENABLE` set changes nothing.
use crate::rp2040_bus::{Block, Change};

/// Offset of what starts and stops the first group.
pub const CTRL: u64 = 0x0;
/// Of how many cycles its tick takes.
pub const CYCLES: u64 = 0x4;
/// Of how many of these remain.
pub const COUNT: u64 = 0x8;
/// From a register of one group to the same one of the next group.
pub const EACH: u64 = 0xC;

const RUNNING: u32 = 1 << 1;
const ENABLE: u32 = 1 << 0;
const LONGEST: u32 = 0x1FF;

/// Who gets the ticks of a group. Its number is the place of the group (Table 617).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Destination {
    /// The timer inside the first Arm processor, SysTick.
    Proc0,
    /// That of the second one.
    Proc1,
    /// The first timer.
    Timer0,
    /// The second timer.
    Timer1,
    /// The watchdog.
    Watchdog,
    /// The timer of the RISC-V processors.
    Riscv,
}

/// The ticks that came with one cycle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Due(u8);

impl Due {
    /// Whether `destination` gets one.
    #[must_use]
    pub const fn has(self, destination: Destination) -> bool {
        self.0 >> destination as u8 & 1 != 0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Group {
    is_enabled: bool,
    cycles: u32,
    left: u32,
}

impl Group {
    const fn is_running(self) -> bool {
        self.is_enabled && self.cycles != 0
    }

    const fn begin(&mut self) {
        self.left = if self.is_running() { self.cycles } else { 0 };
    }

    const fn cycle(&mut self) -> bool {
        if !self.is_running() {
            return false;
        }
        self.left -= 1;
        let is_due = self.left == 0;
        if is_due {
            self.begin();
        }
        is_due
    }
}

/// The six groups.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ticks {
    groups: [Group; 6],
    off_map: u64,
}

impl Ticks {
    /// The block after a power-up: no group is started.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The block is reset.
    pub fn reset(&mut self) {
        self.groups = Default::default();
    }

    /// One cycle of the reference clock.
    pub fn cycle(&mut self) -> Due {
        let mut due = 0;
        for (place, group) in self.groups.iter_mut().enumerate() {
            due |= u8::from(group.cycle()) << place;
        }
        Due(due)
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for Ticks {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let group = self.groups.get((offset / EACH) as usize)?;
        Some(match offset % EACH {
            CTRL => u32::from(group.is_enabled) | if group.is_running() { RUNNING } else { 0 },
            CYCLES => group.cycles,
            _ => group.left,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let group = self.groups.get_mut((offset / EACH) as usize)?;
        match offset % EACH {
            CTRL => {
                let was_enabled = group.is_enabled;
                group.is_enabled = change.of(was_enabled.into(), data) & ENABLE != 0;
                if group.is_enabled != was_enabled {
                    group.begin();
                }
            }
            CYCLES => {
                group.cycles = change.of(group.cycles, data) & LONGEST;
                group.begin();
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
