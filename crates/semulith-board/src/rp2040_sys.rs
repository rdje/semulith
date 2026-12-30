//! The identity and the settings of the RP2040 (data sheet, §2.20 to §2.22), unit `rp2040-sys-lab-v0`: what a
//! program reads to know on which chip it runs ([`Identity`], [`Platform`]), and switches that belong to no other
//! block ([`Settings`]).
//!
//! The switches act on other parts of the chip. This block holds them, and the chip asks for them.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. Each `off_map` counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `CHIP-VALUE`: `CHIP_ID` reads what the maker's register description says, revision 2 of part 2.
//! - `GIT-VALUE`: `GITREF_RP2040` reads 0.
//! - `PLATFORM-VALUE`: `PLATFORM` of `SYSINFO` reads 1.
//! - `MASK-SPARE`: a bit of a mask without an interrupt holds what is written, and does nothing.
//! - `ROM-POWER`: the bit of the ROM acts as those of the memories do.
//! - `SWDO-FREE`: `SWDO` shows the output of the port whether it is attached or not.
use crate::rp2040_bus::{Block, Change};

/// Offset of the identity of the chip, in `SYSINFO`.
pub const CHIP_ID: u64 = 0x0;
/// Of what kind of platform it is, there and in `TBMAN`.
pub const PLATFORM: u64 = 0x4;
/// Of the version of its source.
pub const GITREF_RP2040: u64 = 0x40;
/// Of the kind of platform in `TBMAN`.
pub const TBMAN_PLATFORM: u64 = 0x0;

/// Offset of the first mask, in `SYSCFG`. The second one follows it.
pub const PROC0_NMI_MASK: u64 = 0x0;
/// Of the second one.
pub const PROC1_NMI_MASK: u64 = 0x4;
/// Of the numbers of the debug ports, and of whether the processors are halted.
pub const PROC_CONFIG: u64 = 0x8;
/// Of the pins whose input comes without a synchroniser.
pub const PROC_IN_SYNC_BYPASS: u64 = 0xC;
/// Of those of the flash memory.
pub const PROC_IN_SYNC_BYPASS_HI: u64 = 0x10;
/// Of the lines of the debug ports.
pub const DBGFORCE: u64 = 0x14;
/// Of the memories that are powered down.
pub const MEMPOWERDOWN: u64 = 0x18;

/// Revision 2 of part 2 of the manufacturer 0x927.
const CHIP: u32 = 0x2000_2927;
/// Real silicon.
const ASIC: u32 = 1;

const INSTANCES: u32 = 0xFF00_0000;
const PINS: u32 = 0x3FFF_FFFF;
const FLASH_PINS: u32 = 0x3F;
const FORCES: u32 = 0xEE;
const MEMORIES: u32 = 0xFF;

/// The six memories in what [`Settings::powered_down`] gives, `SRAM0` lowest.
pub const SRAMS: u32 = 0x3F;
/// The memory of the USB controller.
pub const USB: u32 = 1 << 6;
/// The ROM.
pub const ROM: u32 = 1 << 7;

/// The lines that a program drives at the debug port of a processor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forced {
    /// The clock, `SWCLK`.
    pub clock: bool,
    /// The input, `SWDI`.
    pub data: bool,
}

/// The block `SYSINFO`: which chip this is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    off_map: u64,
}

/// The block `TBMAN`: whether this is a chip or a simulation of one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Platform {
    off_map: u64,
}

/// The block `SYSCFG`: the switches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    masks: [u32; 2],
    instances: u32,
    /// Which processor is halted, a bit for each.
    halted: u32,
    bypass: u32,
    bypass_flash: u32,
    force: u32,
    /// The outputs of the two debug ports.
    outputs: [bool; 2],
    down: u32,
    off_map: u64,
}

impl Identity {
    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Platform {
    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

impl Settings {
    /// The block after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            masks: [0; 2],
            instances: 0x1000_0000,
            halted: 0,
            bypass: 0,
            bypass_flash: 0,
            force: 0x66,
            outputs: [false; 2],
            down: 0,
            off_map: 0,
        }
    }

    /// A reset of the block. What it only shows stays.
    pub fn reset(&mut self) {
        *self = Self {
            halted: self.halted,
            outputs: self.outputs,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Whether the interrupts `lines` request the interrupt of `processor` that cannot be masked.
    #[must_use]
    pub const fn is_nmi(&self, processor: usize, lines: u32) -> bool {
        self.masks[processor] & lines != 0
    }

    /// The number of the debug port of `processor`.
    #[must_use]
    pub const fn instance(&self, processor: usize) -> u32 {
        self.instances >> (24 + 4 * processor) & 0xF
    }

    /// The pins whose input comes without a synchroniser: bits 0 to 29 those of the bank, 30 to 35 those of the flash
    /// memory.
    #[must_use]
    pub const fn bypassed(&self) -> u64 {
        self.bypass as u64 | (self.bypass_flash as u64) << 30
    }

    /// The lines of the debug port of `processor`, if a program drives them. `None`: the pads do.
    #[must_use]
    pub fn forced(&self, processor: usize) -> Option<Forced> {
        let bits = self.force >> (4 * processor);
        let line = |bit: u32| bits >> bit & 1 != 0;
        line(3).then(|| Forced {
            clock: line(2),
            data: line(1),
        })
    }

    /// The memories that are powered down. They keep what they hold, and cannot be accessed.
    #[must_use]
    pub const fn powered_down(&self) -> u32 {
        self.down
    }

    /// Whether `processor` is halted by its debugger.
    pub fn set_halted(&mut self, processor: usize, is_halted: bool) {
        self.halted = self.halted & !(1 << processor) | u32::from(is_halted) << processor;
    }

    /// The level at the output of the debug port of `processor`.
    pub fn set_output(&mut self, processor: usize, level: bool) {
        self.outputs[processor] = level;
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for Identity {
    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            CHIP_ID => Some(CHIP),
            PLATFORM => Some(1),
            GITREF_RP2040 => Some(0),
            _ => None,
        }
    }

    fn write(&mut self, _: u64, _: Change, _: u32) -> Option<()> {
        None
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

impl Block for Platform {
    fn read(&mut self, offset: u64) -> Option<u32> {
        (offset == TBMAN_PLATFORM).then_some(ASIC)
    }

    fn write(&mut self, _: u64, _: Change, _: u32) -> Option<()> {
        None
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

impl Block for Settings {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let output = |processor: usize| u32::from(self.outputs[processor]) << (4 * processor);
        Some(match offset {
            PROC0_NMI_MASK => self.masks[0],
            PROC1_NMI_MASK => self.masks[1],
            PROC_CONFIG => self.instances | self.halted,
            PROC_IN_SYNC_BYPASS => self.bypass,
            PROC_IN_SYNC_BYPASS_HI => self.bypass_flash,
            DBGFORCE => self.force | output(0) | output(1),
            MEMPOWERDOWN => self.down,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let (register, mask) = match offset {
            PROC0_NMI_MASK => (&mut self.masks[0], u32::MAX),
            PROC1_NMI_MASK => (&mut self.masks[1], u32::MAX),
            PROC_CONFIG => (&mut self.instances, INSTANCES),
            PROC_IN_SYNC_BYPASS => (&mut self.bypass, PINS),
            PROC_IN_SYNC_BYPASS_HI => (&mut self.bypass_flash, FLASH_PINS),
            DBGFORCE => (&mut self.force, FORCES),
            MEMPOWERDOWN => (&mut self.down, MEMORIES),
            _ => return None,
        };
        *register = change.of(*register, data) & mask;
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
