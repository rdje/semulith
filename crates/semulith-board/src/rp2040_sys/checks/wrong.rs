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
    /// The chip is of revision 1.
    FirstRevision,
    /// The source has a version.
    GitHasAHash,
    /// `PLATFORM` reads 0.
    PlatformIsZero,
    /// `TBMAN` says that this is an FPGA.
    TbmanIsAnFpga,
    /// The masks of the two processors are exchanged.
    MasksExchanged,
    /// The masks have 26 bits.
    SpareBitsAreGone,
    /// The pins of the flash memory have the lowest numbers.
    FlashPinsComeFirst,
    /// The bits of the two halted processors are exchanged.
    HaltsExchanged,
    /// The numbers of the two debug ports are exchanged.
    InstancesExchanged,
    /// A program always has the debug ports.
    AlwaysAttached,
    /// The outputs of the two debug ports are exchanged.
    OutputsExchanged,
    /// The output is 0 while the pads have the port.
    SwdoNeedsAttach,
    /// `SRAM0` has the highest bit of the six.
    MemoriesInAnotherOrder,
    /// The ROM is never powered down.
    RomStaysOn,
    /// Both debug ports have the number 0 after a reset.
    StartsWithoutInstances,
}

/// The settings behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    settings: Settings,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    plain: (PROC0_NMI_MASK, u32::MAX),
    written: &[
        (PROC0_NMI_MASK, u32::MAX),
        (PROC1_NMI_MASK, u32::MAX),
        (PROC_CONFIG, INSTANCES),
        (PROC_IN_SYNC_BYPASS, PINS),
        (PROC_IN_SYNC_BYPASS_HI, FLASH_PINS),
        (DBGFORCE, FORCES),
        (MEMPOWERDOWN, MEMORIES),
    ],
    gaps: &[0x1C, 0x100, 0xFFC],
    read_only: &[(PROC_CONFIG, 3), (DBGFORCE, 0x11)],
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
        if self.is_wrong(Wrong::StartsWithoutInstances) {
            self.settings.instances = 0;
        }
    }

    /// What `SYSINFO` reads.
    pub fn identity(&self, offset: u64) -> Option<u32> {
        let word = Identity::default().read(offset)?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::RevisionIsLowest), CHIP_ID) => word.rotate_left(4),
            (Some(Wrong::FirstRevision), CHIP_ID) => word - 0x1000_0000,
            (Some(Wrong::GitHasAHash), GITREF_RP2040) => 0x1234_5678,
            (Some(Wrong::PlatformIsZero), PLATFORM) => 0,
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

    pub fn is_nmi(&self, processor: usize, lines: u32) -> bool {
        self.settings.is_nmi(
            processor ^ usize::from(self.is_wrong(Wrong::MasksExchanged)),
            lines,
        )
    }

    pub fn instance(&self, processor: usize) -> u32 {
        self.settings
            .instance(processor ^ usize::from(self.is_wrong(Wrong::InstancesExchanged)))
    }

    pub fn bypassed(&self) -> u64 {
        let pins = self.settings.bypassed();
        if self.is_wrong(Wrong::FlashPinsComeFirst) {
            pins >> 30 | pins << 6 & 0xF_FFFF_FFFF
        } else {
            pins
        }
    }

    pub fn forced(&self, processor: usize) -> Option<Forced> {
        let mut settings = self.settings.clone();
        if self.is_wrong(Wrong::AlwaysAttached) {
            settings.force |= 0x88;
        }
        settings.forced(processor)
    }

    pub fn powered_down(&self) -> u32 {
        let down = self.settings.powered_down();
        match self.wrong {
            Some(Wrong::MemoriesInAnotherOrder) => {
                (down & SRAMS).reverse_bits() >> 26 | down & !SRAMS
            }
            Some(Wrong::RomStaysOn) => down & !ROM,
            _ => down,
        }
    }

    pub fn set_halted(&mut self, processor: usize, is_halted: bool) {
        self.settings.set_halted(
            processor ^ usize::from(self.is_wrong(Wrong::HaltsExchanged)),
            is_halted,
        );
    }

    pub fn set_output(&mut self, processor: usize, level: bool) {
        self.settings.set_output(
            processor ^ usize::from(self.is_wrong(Wrong::OutputsExchanged)),
            level,
        );
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.settings.read(self.place(offset))?;
        let is_free = |processor: usize| word >> (4 * processor + 3) & 1 == 0;
        Some(
            if self.is_wrong(Wrong::SwdoNeedsAttach) && offset == DBGFORCE {
                word & !(u32::from(is_free(0)) | u32::from(is_free(1)) << 4)
            } else {
                word
            },
        )
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        self.settings.write(self.place(offset), change, data)?;
        if self.is_wrong(Wrong::SpareBitsAreGone) {
            self.settings.masks = self.settings.masks.map(|mask| mask & 0x3FF_FFFF);
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.settings.strays()
    }
}

impl Odd {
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
