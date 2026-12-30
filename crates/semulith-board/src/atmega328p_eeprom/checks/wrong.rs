//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `EEDR` and `EEARL` are exchanged.
    RegistersExchanged,
    /// `GPIOR1` and `GPIOR2` are the same register.
    GeneralUseSharesOne,
    /// EEAR9 is not there.
    HalfOfTheBytes,
    /// A reset leaves the address.
    AddressSurvivesAReset,
    /// To erase makes zeros.
    ErasedIsZero,
    /// Without a supply every byte is erased.
    ForgetsWithoutASupply,
    /// A read gives the byte behind the one that is meant.
    ReadsTheNextByte,
    /// The processor stands still for two cycles at a read.
    ReadHaltsForTwo,
    /// EERE reads as it was written.
    ReadStrobeStays,
    /// EEPE does nothing.
    WritesNothing,
    /// EEPE needs no EEMPE.
    WritesWithoutTheKey,
    /// EEMPE does not go away.
    KeyStays,
    /// The processor does not stand still at a write.
    WriteDoesNotHalt,
    /// A byte takes half of the time.
    TimeIsHalf,
    /// To erase alone or to write alone takes as long as both.
    HalfTakesAsLong,
    /// EEPM does nothing.
    EveryModeIsWhole,
    /// Mode 2 can make ones of zeros.
    WriteOnlyReplaces,
    /// Mode 3 writes nothing.
    ReservedDoesNothing,
    /// The address can always be changed.
    AddressChangesInAWrite,
    /// A byte can always be read.
    ReadsInAWrite,
    /// The processor stands still for a read that is not possible.
    RefusedReadHalts,
    /// EEPM can always be changed.
    ModeChangesInAWrite,
    /// The byte that is written is what `EEDR` has in the end.
    DataReachesTheByte,
    /// A second strobe begins anew.
    SecondWriteBeginsAnew,
    /// A zero in EEPE ends the write.
    ZeroEndsTheWrite,
    /// A zero in EEMPE does nothing.
    KeyIgnoresAZero,
    /// EEMPE cannot be set together with EEPE.
    KeyNeedsAZeroBeside,
    /// A second one in EEMPE does nothing.
    KeyDoesNotRenew,
    /// With both strobes the byte is read.
    ReadGoesFirst,
    /// The interrupt does not wait for the end of a write.
    AsksDuringAWrite,
    /// The interrupt does not wait for the program memory.
    AsksBesideTheFlash,
    /// A byte can be written beside the program memory.
    WritesBesideTheFlash,
    /// A reset leaves EEPM.
    ModeSurvivesAReset,
    /// A reset ends a write.
    ResetEndsTheWrite,
    /// A byte is written to its end without a supply.
    LostByteIsWhole,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub eeprom: Eeprom,
    wrong: Option<Wrong>,
    /// EERE, as it was written.
    strobe: u8,
}

const SHAPE: Shape = Shape {
    absent: &[(EECR, 0xC0), (EEARH, 0xFC)],
    read_only: &[],
};

impl Bench {
    /// An EEPROM in which each byte is what `byte` says of its address.
    pub fn holding(wrong: Option<Wrong>, byte: impl Fn(usize) -> u8) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            eeprom: Eeprom::new(Box::new(std::array::from_fn(byte))),
            wrong,
            strobe: 0,
        };
        Self::of(odd, SHAPE, fault)
    }

    pub fn new(wrong: Option<Wrong>) -> Self {
        Self::holding(wrong, |_| ERASED)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn tick(&mut self) {
        let mode = self.eeprom.control & MODE;
        let data = self.eeprom.data;
        if let (Some(wrong), Some(work)) = (self.wrong, &mut self.eeprom.work) {
            match wrong {
                Wrong::DataReachesTheByte => work.data = data,
                Wrong::ErasedIsZero if mode == 0x10 => work.data = 0,
                _ => {}
            }
        }
        self.eeprom.tick();
    }

    pub fn requests(&self) -> bool {
        let asks = self.eeprom.control & INTERRUPTS != 0;
        match self.wrong {
            Some(Wrong::AsksDuringAWrite) => asks && !self.eeprom.is_flash_busy,
            Some(Wrong::AsksBesideTheFlash) => asks && !self.eeprom.is_busy(),
            _ => self.eeprom.requests(),
        }
    }

    pub fn reset(&mut self) {
        let before = self.eeprom.clone();
        self.eeprom.reset();
        self.strobe = 0;
        match self.wrong {
            Some(Wrong::AddressSurvivesAReset) => self.eeprom.address = before.address,
            Some(Wrong::ModeSurvivesAReset) => self.eeprom.control |= before.control & MODE,
            Some(Wrong::ResetEndsTheWrite) => self.eeprom.work = None,
            _ => {}
        }
    }

    pub fn lose_power(&mut self) {
        if let (Some(Wrong::LostByteIsWhole), Some(work)) = (self.wrong, &mut self.eeprom.work) {
            work.broken = work.data;
        }
        self.eeprom.lose_power();
        if self.is(Wrong::ForgetsWithoutASupply) {
            self.eeprom.bytes.fill(ERASED);
        }
    }

    fn place(&self, at: u16) -> u16 {
        match (self.wrong, at) {
            (Some(Wrong::RegistersExchanged), EEDR) => EEARL,
            (Some(Wrong::RegistersExchanged), EEARL) => EEDR,
            (Some(Wrong::GeneralUseSharesOne), GPIOR2) => GPIOR1,
            _ => at,
        }
    }

    /// A cycle of the processor in which nothing is stored.
    pub fn cycle(&mut self) {
        let key = self.eeprom.may_write;
        self.eeprom.cycle();
        if self.is(Wrong::KeyStays) && key.is_open() {
            self.eeprom.may_write = key;
        }
    }

    /// A store to `EECR` and its cycle. For how long the processor stands still.
    pub fn control(&mut self, data: u8, bits: u8) -> u32 {
        let before = self.eeprom.clone();
        let mut data = data;
        let strobes = data & bits;
        let is_busy = before.is_busy();
        match self.wrong {
            Some(Wrong::WritesNothing) => data &= !WRITE,
            Some(Wrong::WritesWithoutTheKey) => self.eeprom.may_write.open(1),
            Some(Wrong::ReadGoesFirst) if strobes & READ != 0 => data &= !WRITE,
            Some(Wrong::WritesBesideTheFlash) => self.eeprom.is_flash_busy = false,
            Some(Wrong::SecondWriteBeginsAnew) if strobes & WRITE != 0 => self.eeprom.work = None,
            Some(Wrong::ZeroEndsTheWrite) if bits & WRITE != 0 && strobes & WRITE == 0 => {
                self.eeprom.work = None
            }
            Some(Wrong::ReadsInAWrite) if is_busy && strobes & READ != 0 => {
                self.eeprom.data = before.bytes[usize::from(before.address)];
            }
            _ => {}
        }
        self.eeprom.written = Some((EECR, data, bits));
        let halts = self.eeprom.cycle();
        let has_begun = self.eeprom.is_busy() && !is_busy;
        let has_read = strobes & READ != 0 && !is_busy && !has_begun;
        let mut key = before.may_write;
        key.cycle();
        match self.wrong {
            Some(Wrong::WritesWithoutTheKey) if strobes & MASTER == 0 => {
                self.eeprom.may_write.close()
            }
            Some(Wrong::WritesBesideTheFlash) => self.eeprom.is_flash_busy = before.is_flash_busy,
            Some(Wrong::ReadsTheNextByte) if has_read => {
                self.eeprom.data = before.bytes[(usize::from(before.address) + 1) % SIZE];
            }
            Some(Wrong::HalfOfTheBytes) if has_read => {
                self.eeprom.data = before.bytes[usize::from(before.address) % 512];
            }
            Some(Wrong::KeyIgnoresAZero) if bits & MASTER != 0 && strobes & MASTER == 0 => {
                self.eeprom.may_write = key
            }
            Some(Wrong::KeyNeedsAZeroBeside) if strobes & (MASTER | WRITE) == MASTER | WRITE => {
                self.eeprom.may_write = key;
            }
            Some(Wrong::KeyDoesNotRenew) if before.may_write.is_open() && strobes & MASTER != 0 => {
                self.eeprom.may_write = key;
            }
            Some(Wrong::ModeChangesInAWrite) => {
                self.eeprom.control = kept(before.control, data, bits) & (MODE | INTERRUPTS);
            }
            Some(Wrong::ReadStrobeStays) => self.strobe = strobes & READ,
            Some(Wrong::ReadHaltsForTwo) if has_read => return 2,
            Some(Wrong::WriteDoesNotHalt) if has_begun => return 0,
            Some(Wrong::RefusedReadHalts) if is_busy && strobes & READ != 0 => return READ_HALTS,
            _ => {}
        }
        if has_begun {
            self.bend();
        }
        halts
    }

    /// What is wrong with a write that has begun.
    fn bend(&mut self) {
        let mode = self.eeprom.control & MODE;
        let data = self.eeprom.data;
        let Some(work) = &mut self.eeprom.work else {
            return;
        };
        match self.wrong {
            Some(Wrong::TimeIsHalf) => work.left /= 2,
            Some(Wrong::HalfTakesAsLong) => work.left = WHOLE,
            Some(Wrong::EveryModeIsWhole) => (work.data, work.left) = (data, WHOLE),
            Some(Wrong::WriteOnlyReplaces) if mode == 0x20 => work.data = data,
            Some(Wrong::ReservedDoesNothing) if mode == MODE => self.eeprom.work = None,
            _ => {}
        }
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let value = self.eeprom.read(self.place(at))?;
        Some(value | if at == EECR { self.strobe } else { 0 })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        if at == EECR {
            self.control(data, bits);
            return Some(());
        }
        self.eeprom.write(self.place(at), data, bits)?;
        let is_open = self.is(Wrong::AddressChangesInAWrite);
        let work = self.eeprom.work.take_if(|_| is_open);
        self.cycle();
        self.eeprom.work = work.or(self.eeprom.work);
        Some(())
    }
}
