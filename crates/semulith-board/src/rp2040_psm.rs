//! The power-on state machine of the RP2040 (data sheet, §2.13), unit `rp2040-psm-lab-v0`: it lets the parts of the
//! chip that a program needs before it can run come out of reset, one after another.
//!
//! The block knows nothing of what a part does. [`Psm::out`] says which parts are out of reset, and the chip resets
//! each one that is not. [`Psm::advance`] lets cycles pass, and [`Psm::fire`] is the watchdog.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Psm::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `STEP-TIME`: each step of the sequence takes a cycle.
//! - `TOGETHER`: the ROM and the six memories are one step, and do not wait for each other.
//! - `SIO-PLACE`: the block of the processors, `SIO`, comes with them, in the last step.
//! - `STOPPED`: a ring oscillator that a program stops later is still done.
//! - `FORCE-BOTH`: a part that is forced both ways is in reset.
//! - `FORCE-CHAIN`: a part waits only for the step before its own.
//! - `WATCHDOG-KEEPS`: the registers keep what they hold when the watchdog fires.
use crate::rp2040_bus::{Block, Change};

/// Offset of the parts that are held out of reset.
pub const FRCE_ON: u64 = 0x0;
/// Of those that are held in reset.
pub const FRCE_OFF: u64 = 0x4;
/// Of those that the watchdog resets.
pub const WDSEL: u64 = 0x8;
/// Of those that are ready.
pub const DONE: u64 = 0xC;

/// The ring oscillator's bit in each register.
pub const ROSC: u32 = 1;
/// The crystal oscillator's.
pub const XOSC: u32 = 1 << 1;
/// That of the clock generators.
pub const CLOCKS: u32 = 1 << 2;
/// Of the reset controller.
pub const RESETS: u32 = 1 << 3;
/// Of the bus fabric.
pub const BUSFABRIC: u32 = 1 << 4;
/// Of the ROM.
pub const ROM: u32 = 1 << 5;
/// Of the six memories.
pub const SRAMS: u32 = 0x3F << 6;
/// Of the cache of the flash memory and its interface.
pub const XIP: u32 = 1 << 12;
/// Of the registers of the supply and the chip reset.
pub const VREG_AND_CHIP_RESET: u32 = 1 << 13;
/// Of the block that both processors share.
pub const SIO: u32 = 1 << 14;
/// Of the first processor.
pub const PROC0: u32 = 1 << 15;
/// Of the second one.
pub const PROC1: u32 = 1 << 16;

/// All parts.
const PARTS: u32 = 0x1_FFFF;
/// The steps of the sequence.
const STEPS: [u32; 9] = [
    ROSC,
    XOSC,
    CLOCKS,
    RESETS,
    VREG_AND_CHIP_RESET,
    XIP,
    ROM | SRAMS,
    BUSFABRIC,
    SIO | PROC0 | PROC1,
];

/// The state machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Psm {
    on: u32,
    off: u32,
    selected: u32,
    /// The parts that are out of reset.
    out: u32,
    /// The ring oscillator has been stable since its reset.
    is_stable: bool,
    off_map: u64,
}

impl Psm {
    /// The block while the reset of the chip lasts: every part is in reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The reset of the chip.
    pub fn reset(&mut self) {
        *self = Self {
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let `cycles` cycles pass. `is_stable`: the ring oscillator says that it is stable.
    pub fn advance(&mut self, cycles: u64, is_stable: bool) {
        for _ in 0..cycles {
            self.is_stable |= is_stable && self.out & ROSC != 0;
            let before = self.clone();
            self.settle(true);
            if *self == before {
                break;
            }
        }
    }

    /// The watchdog fires.
    pub fn fire(&mut self) {
        self.out &= !self.selected;
        self.settle(false);
    }

    /// The parts that are out of reset, a bit for each.
    #[must_use]
    pub const fn out(&self) -> u32 {
        self.out
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The parts that are ready.
    const fn done(&self) -> u32 {
        if self.is_stable {
            self.out
        } else {
            self.out & !ROSC
        }
    }

    /// Put into reset what has to be there, and let go what may leave it, if `rises`. A part that goes into reset
    /// takes those with it that wait for it.
    fn settle(&mut self, rises: bool) {
        let was = self.done();
        let mut earlier = 0;
        for step in STEPS {
            let may_stay = self.done() & earlier == earlier;
            let may_leave = rises && was & earlier == earlier;
            let mut out = if !may_stay {
                0
            } else if may_leave {
                step
            } else {
                self.out & step
            };
            out = (out | self.on & step) & !self.off;
            self.out = self.out & !step | out;
            if self.out & ROSC == 0 {
                self.is_stable = false;
            }
            earlier = step;
        }
    }
}

impl Block for Psm {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            FRCE_ON => self.on,
            FRCE_OFF => self.off,
            WDSEL => self.selected,
            DONE => self.done(),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let register = match offset {
            FRCE_ON => &mut self.on,
            FRCE_OFF => &mut self.off,
            WDSEL => &mut self.selected,
            _ => return None,
        };
        *register = change.of(*register, data) & PARTS;
        self.settle(false);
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
