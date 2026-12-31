//! The identity and the settings of the RP2350 (data sheet, §12.15.1 to §12.15.3), unit `rp2350-sys-lab-v0`: what a
//! program reads to know on which chip it runs ([`Identity`], [`Platform`]), and switches that belong to no other
//! block ([`Settings`]).
//!
//! The switches act on other parts of the chip. This block holds them, and the chip asks for them. The register of
//! `TBMAN` is the RP2040's.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. Each `off_map` counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `CHIP-VALUE`: `CHIP_ID` reads what the maker's register description says, revision 3 of part 4.
//! - `GIT-VALUE`: `GITREF_RP2350` reads 0.
//! - `PLATFORM-VALUE`: `PLATFORM` of `SYSINFO` reads 1.
//! - `SWDO-FREE`: `SWDO` shows the output of the port whether it is attached or not.
//! - `POWER-REST`: the bits of the ROM and of the boot RAM act as those of the other memories do.
//! - `AUX-SPARE`: bits 3 to 7 of `AUXCTRL` hold what is written, and do nothing.
use crate::rp2040_bus::{Block, Change};
pub use crate::rp2040_sys::{Forced, Platform, TBMAN_PLATFORM};

/// Offset of the identity of the chip, in `SYSINFO`.
pub const CHIP_ID: u64 = 0x00;
/// Of its package.
pub const PACKAGE_SEL: u64 = 0x04;
/// Of what kind of platform it is.
pub const PLATFORM: u64 = 0x08;
/// Of the version of its source.
pub const GITREF_RP2350: u64 = 0x14;

/// Offset of what the processors show, in `SYSCFG`.
pub const PROC_CONFIG: u64 = 0x00;
/// Of the pins 0 to 31 whose input comes without a synchroniser.
pub const PROC_IN_SYNC_BYPASS: u64 = 0x04;
/// Of the others.
pub const PROC_IN_SYNC_BYPASS_HI: u64 = 0x08;
/// Of the lines of the debug port.
pub const DBGFORCE: u64 = 0x0C;
/// Of the memories that are powered down.
pub const MEMPOWERDOWN: u64 = 0x10;
/// Of three more switches.
pub const AUXCTRL: u64 = 0x14;

/// Revision 3 of part 4 of the manufacturer 0x493, and a 1.
const CHIP: u32 = 0x3000_4927;

const HIGH_PINS: u32 = 0xFF00_FFFF;
const FORCES: u32 = 0xE;
const MEMORIES: u32 = 0x1FFF;
const AUXILIARY: u32 = 0xFF;

const ATTACH: u32 = 1 << 3;
const SWCLK: u32 = 1 << 2;
const SWDI: u32 = 1 << 1;

const POWMAN_TO_LPOSC: u32 = 1;
const LPOSC_STAYS_OUT: u32 = 1 << 1;
const OTP_SUPPLY_MASKED: u32 = 1 << 2;

/// The ten memories in what [`Settings::powered_down`] gives, `SRAM0` lowest.
pub const SRAMS: u32 = 0x3FF;
/// The memory of the USB controller.
pub const USB: u32 = 1 << 10;
/// The ROM.
pub const ROM: u32 = 1 << 11;
/// The boot RAM.
pub const BOOTRAM: u32 = 1 << 12;

/// The packages of the chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Package {
    /// 80 pins, with 48 for programs: the RP2350B.
    Qfn80,
    /// 60 pins, with 30 for programs: the RP2350A.
    Qfn60,
}

/// The block `SYSINFO`: which chip this is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    package: Package,
    off_map: u64,
}

/// The block `SYSCFG`: the switches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Which processor is halted, a bit for each.
    halted: u32,
    bypass: [u32; 2],
    force: u32,
    /// The output of the debug port.
    output: bool,
    down: u32,
    auxiliary: u32,
    off_map: u64,
}

impl Identity {
    /// The block of a chip in this package.
    #[must_use]
    pub const fn new(package: Package) -> Self {
        Self {
            package,
            off_map: 0,
        }
    }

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
            halted: 0,
            bypass: [0; 2],
            force: SWCLK | SWDI,
            output: false,
            down: 0,
            auxiliary: 0,
            off_map: 0,
        }
    }

    /// A reset of the block. What it only shows stays.
    pub fn reset(&mut self) {
        *self = Self {
            halted: self.halted,
            output: self.output,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// The pins whose input comes without a synchroniser: bits 0 to 47 those of the bank, 56 and 57 those of USB, 58 to
    /// 63 those of the flash memory.
    #[must_use]
    pub const fn bypassed(&self) -> u64 {
        self.bypass[0] as u64 | (self.bypass[1] as u64) << 32
    }

    /// The lines of the debug port, if a program drives them. `None`: the pads do.
    #[must_use]
    pub fn forced(&self) -> Option<Forced> {
        (self.force & ATTACH != 0).then_some(Forced {
            clock: self.force & SWCLK != 0,
            data: self.force & SWDI != 0,
        })
    }

    /// The memories that are powered down. They keep what they hold, and cannot be accessed.
    #[must_use]
    pub const fn powered_down(&self) -> u32 {
        self.down
    }

    /// Whether the power manager has to take the low-power oscillator as its clock.
    #[must_use]
    pub const fn is_low_power_forced(&self) -> bool {
        self.auxiliary & POWMAN_TO_LPOSC != 0
    }

    /// Whether the low-power oscillator takes part in the random numbers.
    #[must_use]
    pub const fn is_low_power_mixed(&self) -> bool {
        self.auxiliary & LPOSC_STAYS_OUT == 0
    }

    /// Whether a low supply of the memory that is written once resets nothing.
    #[must_use]
    pub const fn is_supply_ignored(&self) -> bool {
        self.auxiliary & OTP_SUPPLY_MASKED != 0
    }

    /// Whether `processor` is halted by its debugger.
    pub fn set_halted(&mut self, processor: usize, is_halted: bool) {
        self.halted = self.halted & !(1 << processor) | u32::from(is_halted) << processor;
    }

    /// The level at the output of the debug port.
    pub fn set_output(&mut self, level: bool) {
        self.output = level;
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
            PACKAGE_SEL => Some((self.package == Package::Qfn60).into()),
            PLATFORM => Some(1),
            GITREF_RP2350 => Some(0),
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

impl Block for Settings {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            PROC_CONFIG => self.halted,
            PROC_IN_SYNC_BYPASS => self.bypass[0],
            PROC_IN_SYNC_BYPASS_HI => self.bypass[1],
            DBGFORCE => self.force | u32::from(self.output),
            MEMPOWERDOWN => self.down,
            AUXCTRL => self.auxiliary,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let (register, mask) = match offset {
            PROC_IN_SYNC_BYPASS => (&mut self.bypass[0], u32::MAX),
            PROC_IN_SYNC_BYPASS_HI => (&mut self.bypass[1], HIGH_PINS),
            DBGFORCE => (&mut self.force, FORCES),
            MEMPOWERDOWN => (&mut self.down, MEMORIES),
            AUXCTRL => (&mut self.auxiliary, AUXILIARY),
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
