//! Factory registers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use super::tests::sample;
use crate::nrf52833_temp::Thermometer;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use semulith_core::env::AccessWidth::W;

/// Registers that break one obligation and are the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The two sizes are exchanged.
    RegistersExchanged,
    /// What belongs to one chip alone is not written.
    NothingIsProgrammed,
    /// `CODEPAGESIZE` counts kilobytes.
    PageInKilobytes,
    /// `CODESIZE` counts kilobytes.
    SizeInKilobytes,
    /// The upper half of the identifier is the first word.
    UpperHalfFirst,
    /// The two roots are exchanged.
    RootsExchanged,
    /// A 1 stands for a public address.
    TypeIsInverted,
    /// The other bits of the type are 0.
    RestOfTheTypeIsZero,
    /// The two words of the address are exchanged.
    AddressWordsExchanged,
    /// The bits behind the address are 0.
    RestOfTheAddressIsZero,
    /// The chip says that it is an nRF52840.
    PartOfAnotherChip,
    /// The first letter of the version is in the lowest byte.
    LettersAreReversed,
    /// Every chip has the package QD.
    EveryPackageIsQd,
    /// The sizes of the memories are bytes.
    MemoriesInBytes,
    /// The tests of the production are not done.
    TestsAreMissing,
    /// Slopes and intercepts are exchanged.
    SlopesAndInterceptsExchanged,
    /// The temperature sensor gets the correction by itself.
    BringsThemToTheSensor,
    /// The lowest byte of the tag is its first own one.
    TagWithoutAMaker,
}

/// The registers behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    facts: Facts,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::of(wrong, sample())
    }

    pub fn of(wrong: Option<Wrong>, made: Made) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (0, |_: &mut Odd| false),
            written: &[],
            gaps: &[
                0, 0x00C, 0x018, 0x05C, 0x068, 0x07C, 0x0AC, 0x0FC, 0x114, 0x11C, 0x34C, 0x35C,
                0x400, 0x448, 0x44C, 0x460, 0xFFC,
            ],
            read_only: &[
                (0x010, u32::MAX),
                (0x060, u32::MAX),
                (0x0A8, u32::MAX),
                (0x100, u32::MAX),
                (0x450, u32::MAX),
            ],
        };
        let facts = Facts::new(made);
        Self::new(Odd { facts, wrong }, shape, fault)
    }
}

impl Odd {
    /// The chip has a temperature sensor, too.
    pub fn meets(&mut self, sensor: &mut Thermometer) {
        if self.wrong == Some(Wrong::BringsThemToTheSensor) {
            for (at, slope) in (0x520..).step_by(4).zip(self.facts.made.slopes) {
                sensor.store(at, W, slope.into()).expect("a register");
            }
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.facts.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.facts.signals()
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let found = self.facts.read(offset)?;
        let mut other = |offset: u64| self.facts.read(offset);
        let is_own = matches!(offset, 0x060..0x0B0 | 0x104..0x10C | 0x400..0x500);
        let Some(wrong) = self.wrong else {
            return Some(found);
        };
        Some(match (wrong, offset) {
            (Wrong::RegistersExchanged, 0x010 | 0x014) => other(offset ^ 4)?,
            (Wrong::NothingIsProgrammed, _) if is_own => u32::MAX,
            (Wrong::PageInKilobytes, 0x010) => 4,
            (Wrong::SizeInKilobytes, 0x014) => 512,
            (Wrong::UpperHalfFirst, 0x060 | 0x064) => other(offset ^ 4)?,
            (Wrong::RootsExchanged, 0x080..0x0A0) => other(offset ^ 0x10)?,
            (Wrong::TypeIsInverted, 0x0A0) => found ^ 1,
            (Wrong::RestOfTheTypeIsZero, 0x0A0) => found & 1,
            (Wrong::AddressWordsExchanged, 0x0A4) => other(0x0A8)?,
            (Wrong::AddressWordsExchanged, 0x0A8) => other(0x0A4)?,
            (Wrong::RestOfTheAddressIsZero, 0x0A8) => found & 0xFFFF,
            (Wrong::PartOfAnotherChip, 0x100) => 0x52840,
            (Wrong::LettersAreReversed, 0x104) => found.swap_bytes(),
            (Wrong::EveryPackageIsQd, 0x108) => 0x2007,
            (Wrong::MemoriesInBytes, 0x10C | 0x110) => found << 10,
            (Wrong::TestsAreMissing, 0x350..0x35C) => u32::MAX,
            (Wrong::SlopesAndInterceptsExchanged, 0x404..0x41C) => other(offset + 0x18)?,
            (Wrong::SlopesAndInterceptsExchanged, 0x41C..0x434) => other(offset - 0x18)?,
            (Wrong::TagWithoutAMaker, 0x450) => found >> 8 | 4 << 24,
            _ => found,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.facts.write(offset, data)
    }
}
