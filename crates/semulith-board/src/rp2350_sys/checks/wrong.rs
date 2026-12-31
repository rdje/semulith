//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The registers of the synchronisers are exchanged.
    RegistersExchanged,
    /// The revision stands in the lowest bits.
    RevisionIsLowest,
    /// The chip is of revision 2.
    SecondRevision,
    /// The two packages are exchanged.
    PackagesExchanged,
    /// The source has a version.
    GitHasAHash,
    /// `PLATFORM` reads 2.
    PlatformIsAsic,
    /// `TBMAN` says that this is an FPGA.
    TbmanIsAnFpga,
    /// The pins from 32 on stand below the others.
    HighPinsComeFirst,
    /// The bits of the two halted processors are exchanged.
    HaltsExchanged,
    /// A program always has the debug port.
    AlwaysAttached,
    /// The output is shown turned round.
    OutputIsTurned,
    /// The output is 0 while the pads have the port.
    SwdoNeedsAttach,
    /// `SRAM0` has the highest bit of the ten.
    MemoriesInAnotherOrder,
    /// The ROM and the boot RAM are never powered down.
    RestStaysOn,
    /// The bit for the clock of the power manager does nothing.
    PowmanKeepsItsClock,
    /// The low-power oscillator takes part when its bit is set.
    MixedWhenSet,
    /// A low supply always resets.
    SupplyAlwaysCounts,
    /// `AUXCTRL` has three bits.
    SpareBitsAreGone,
    /// The debug port belongs to a program after a reset.
    StartsAttached,
}

/// The settings behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    settings: Settings,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    plain: (PROC_IN_SYNC_BYPASS, u32::MAX),
    written: &[
        (PROC_IN_SYNC_BYPASS, u32::MAX),
        (PROC_IN_SYNC_BYPASS_HI, HIGH_PINS),
        (DBGFORCE, FORCES),
        (MEMPOWERDOWN, MEMORIES),
        (AUXCTRL, 0xFF),
    ],
    gaps: &[0x18, 0x100, 0xFFC],
    read_only: &[(PROC_CONFIG, 3), (DBGFORCE, 1)],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            settings: Settings::new(),
            wrong,
        };
        odd.reset();
        Self::new(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is_wrong(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn reset(&mut self) {
        self.settings.reset();
        if self.is_wrong(Wrong::StartsAttached) {
            self.settings.force |= ATTACH;
        }
    }

    /// What `SYSINFO` of a chip in this package reads.
    pub fn identity(&self, package: Package, offset: u64) -> Option<u32> {
        let word = Identity::new(package).read(offset)?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::RevisionIsLowest), CHIP_ID) => word.rotate_left(4),
            (Some(Wrong::SecondRevision), CHIP_ID) => word - 0x1000_0000,
            (Some(Wrong::PackagesExchanged), PACKAGE_SEL) => 1 - word,
            (Some(Wrong::GitHasAHash), GITREF_RP2350) => 0x1234_5678,
            (Some(Wrong::PlatformIsAsic), PLATFORM) => 2,
            _ => word,
        })
    }

    /// What `TBMAN` reads.
    pub fn platform(&self, offset: u64) -> Option<u32> {
        let word = Platform::default().read(offset)?;
        Some(if self.is_wrong(Wrong::TbmanIsAnFpga) {
            2
        } else {
            word
        })
    }

    pub fn bypassed(&self) -> u64 {
        let pins = self.settings.bypassed();
        if self.is_wrong(Wrong::HighPinsComeFirst) {
            pins.rotate_left(32)
        } else {
            pins
        }
    }

    pub fn forced(&self) -> Option<Forced> {
        let mut settings = self.settings.clone();
        if self.is_wrong(Wrong::AlwaysAttached) {
            settings.force |= ATTACH;
        }
        settings.forced()
    }

    pub fn powered_down(&self) -> u32 {
        let down = self.settings.powered_down();
        match self.wrong {
            Some(Wrong::MemoriesInAnotherOrder) => {
                (down & SRAMS).reverse_bits() >> 22 | down & !SRAMS
            }
            Some(Wrong::RestStaysOn) => down & !(ROM | BOOTRAM),
            _ => down,
        }
    }

    /// What the three auxiliary switches do: the clock of the power manager, the random numbers, the low supply.
    pub fn auxiliary(&self) -> [bool; 3] {
        let settings = &self.settings;
        [
            settings.is_low_power_forced() && !self.is_wrong(Wrong::PowmanKeepsItsClock),
            settings.is_low_power_mixed() != self.is_wrong(Wrong::MixedWhenSet),
            settings.is_supply_ignored() && !self.is_wrong(Wrong::SupplyAlwaysCounts),
        ]
    }

    pub fn set_halted(&mut self, processor: usize, is_halted: bool) {
        self.settings.set_halted(
            processor ^ usize::from(self.is_wrong(Wrong::HaltsExchanged)),
            is_halted,
        );
    }

    pub fn set_output(&mut self, level: bool) {
        self.settings.set_output(level);
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            PROC_IN_SYNC_BYPASS if self.is_wrong(Wrong::RegistersExchanged) => {
                PROC_IN_SYNC_BYPASS_HI
            }
            PROC_IN_SYNC_BYPASS_HI if self.is_wrong(Wrong::RegistersExchanged) => {
                PROC_IN_SYNC_BYPASS
            }
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.settings.read(self.place(offset))?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::OutputIsTurned), DBGFORCE) => word ^ 1,
            (Some(Wrong::SwdoNeedsAttach), DBGFORCE) if word & ATTACH == 0 => word & !1,
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        self.settings.write(self.place(offset), change, data)?;
        if self.is_wrong(Wrong::SpareBitsAreGone) {
            self.settings.auxiliary &= 7;
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.settings.strays()
    }
}
