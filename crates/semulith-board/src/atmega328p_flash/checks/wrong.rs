//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `SPMCSR` is at 0x56.
    RegisterIsElsewhere,
    /// Z0 at 0 gives the upper byte.
    BytesExchanged,
    /// BOOTSZ at 0 gives the smallest section of a boot loader.
    SizesTheOtherWayRound,
    /// BOOTRST does nothing.
    AlwaysStartsAtZero,
    /// SPM works in the application too.
    WorksFromEverywhere,
    /// A command waits for ever.
    WindowStaysOpen,
    /// LPM has four cycles too.
    ReadsLater,
    /// Every combination of bits stays in the register.
    TakesEveryCombination,
    /// A word goes to the place behind the one that is meant.
    FillsTheWordAfter,
    /// A word of the buffer can be written again.
    FillsAgain,
    /// The buffer is still there after a page is written.
    BufferStays,
    /// The page behind the one that is meant is erased.
    ErasesThePageAfter,
    /// Only the first half of a page is written.
    WritesHalfAPage,
    /// A page takes the buffer as it is, erased or not.
    WritesOverTheOldOne,
    /// The buffer begins at the word that Z has.
    BeginsAtTheWord,
    /// 3.7 milliseconds.
    TakesTheShortestTime,
    /// The bits of the command are 0 at once.
    EnableGoesAtOnce,
    /// A store changes the command of what is on its way.
    BusyTakesACommand,
    /// RWWSB is never set.
    NothingIsBlocked,
    /// A blocked word reads as zeros.
    BlockedReadsAsZero,
    /// RWWSB goes away at the end of a write.
    OpensByItself,
    /// The processor never stands still.
    NeverHalts,
    /// A lock bit can be set again.
    LockBitsComeBack,
    /// Every page can be written.
    LocksDoNotStopAWrite,
    /// Every byte can be read.
    LocksDoNotStopARead,
    /// What may not be read reads as zeros.
    LockedReadsAsZero,
    /// Every interrupt is allowed.
    LocksDoNotStopInterrupts,
    /// The low and the high fuses are exchanged.
    FusesExchanged,
    /// Bits without a name are 0.
    NamelessBitsAreZero,
    /// The last byte of the signature is that of the chip without P.
    IsAnotherChip,
    /// The signature is there again eight bytes later.
    SignatureRepeats,
    /// SIGRD does nothing if there is another bit beside it.
    SignatureIsLeftOut,
    /// The EEPROM stops nothing.
    IgnoresTheEeprom,
    /// The EEPROM leaves the buffer.
    BufferSurvivesTheEeprom,
    /// The interrupt does not wait for the end.
    AsksWhileBusy,
    /// A reset leaves SPMIE.
    ControlSurvivesAReset,
    /// A reset ends a write.
    ResetStopsTheWrite,
    /// A write goes on after a reset.
    BusyAfterAReset,
    /// Without a supply the page is as it was before.
    OldPageStays,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub flash: Flash,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    absent: &[],
    read_only: &[(SPMCSR, 0x40)],
};

impl Bench {
    /// A chip with this program, these fuses and these lock bits.
    pub fn holding(
        wrong: Option<Wrong>,
        byte: impl Fn(usize) -> u8,
        fuses: Fuses,
        lock: u8,
    ) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let program: Vec<_> = (0..SIZE).map(byte).collect();
        let mut flash = Flash::new(&program, fuses, lock, 0xA7);
        if wrong == Some(Wrong::SizesTheOtherWayRound) {
            flash.fuses.high ^= 0b110;
        }
        Self::of(Odd { flash, wrong }, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn start(&self) -> u16 {
        if self.is(Wrong::AlwaysStartsAtZero) {
            0
        } else {
            self.flash.start()
        }
    }

    pub fn fetch(&self, word: u16) -> u16 {
        let is_shut = self.flash.is_blocked && word < HALTING * PAGE as u16;
        if self.is(Wrong::BlockedReadsAsZero) && is_shut {
            0
        } else {
            self.flash.fetch(word)
        }
    }

    pub fn is_halting(&self) -> bool {
        self.flash.is_halting() && !self.is(Wrong::NeverHalts)
    }

    pub fn allows_interrupts(&self, from: u16, are_vectors_in_boot: bool) -> bool {
        self.flash.allows_interrupts(from, are_vectors_in_boot)
            || self.is(Wrong::LocksDoNotStopInterrupts)
    }

    pub fn requests(&self) -> bool {
        if self.is(Wrong::AsksWhileBusy) {
            self.flash.asks
        } else {
            self.flash.requests()
        }
    }

    pub fn set_eeprom_busy(&mut self, is_busy: bool) {
        let (buffer, loaded) = (self.flash.buffer, self.flash.loaded);
        self.flash.set_eeprom_busy(is_busy);
        match self.wrong {
            Some(Wrong::IgnoresTheEeprom) => self.flash.is_eeprom_busy = false,
            Some(Wrong::BufferSurvivesTheEeprom) => {
                (self.flash.buffer, self.flash.loaded) = (buffer, loaded)
            }
            _ => {}
        }
    }

    /// LPM.
    pub fn lpm(&mut self, from: u16, z: u16) -> u8 {
        let (command, lock) = (self.flash.command, self.flash.lock);
        if self.is(Wrong::ReadsLater) && self.flash.left == 1 {
            self.flash.left = 2;
        }
        let z = match (self.wrong, command) {
            (Some(Wrong::BytesExchanged), 0) => z ^ 1,
            (Some(Wrong::FusesExchanged), 0x09) => z ^ 3,
            (Some(Wrong::SignatureRepeats), 0x21) => z % 8,
            _ => z,
        };
        if command == 0
            && matches!(
                self.wrong,
                Some(Wrong::LocksDoNotStopARead | Wrong::LockedReadsAsZero)
            )
        {
            let locked = self.flash.load(from, z);
            self.flash.lock = 0xFF;
            let byte = self.flash.load(from, z);
            self.flash.lock = lock;
            return if self.is(Wrong::LocksDoNotStopARead) || byte == locked {
                byte
            } else {
                0
            };
        }
        let byte = self.flash.load(from, z);
        match (self.wrong, command, z) {
            (Some(Wrong::IsAnotherChip), 0x21, 4) => 0x14,
            (Some(Wrong::NamelessBitsAreZero), 0x09, 1) => byte & !NO_LOCKS,
            (Some(Wrong::NamelessBitsAreZero), 0x09, 2) => byte & !NO_FUSES,
            _ => byte,
        }
    }

    /// SPM.
    pub fn spm(&mut self, from: u16, z: u16, value: u16) {
        let (command, lock) = (self.flash.command, self.flash.lock);
        let was_busy = self.flash.is_busy();
        let mut place = z;
        match self.wrong {
            Some(Wrong::LocksDoNotStopAWrite) => self.flash.lock = 0xFF,
            Some(Wrong::FillsAgain) => self.flash.loaded = 0,
            Some(Wrong::FillsTheWordAfter) if command == 0x01 => place += 2,
            Some(Wrong::ErasesThePageAfter) if command == 0x03 => place += 0x80,
            Some(Wrong::BeginsAtTheWord) if command == 0x05 => {
                self.flash.buffer.rotate_right(usize::from(z >> 1) % PAGE);
            }
            _ => {}
        }
        let from = if self.is(Wrong::WorksFromEverywhere) {
            0x3FFF
        } else {
            from
        };
        self.flash.store(from, place, value);
        self.flash.lock = lock;
        if was_busy {
            return;
        }
        match (self.wrong, &mut self.flash.work) {
            (Some(Wrong::NothingIsBlocked), _) => self.flash.is_blocked = false,
            (Some(Wrong::TakesTheShortestTime), Some((_, left))) => *left = 29_600,
            _ => {}
        }
    }

    pub fn tick(&mut self) {
        let Some((work, 1)) = self.flash.work else {
            self.flash.tick();
            return;
        };
        let (buffer, loaded) = (self.flash.buffer, self.flash.loaded);
        let mut old = [0; PAGE];
        if let Work::Write(page) = work {
            old.copy_from_slice(self.flash.page(page));
        }
        self.flash.tick();
        match (self.wrong, work) {
            (Some(Wrong::OpensByItself), _) => self.flash.is_blocked = false,
            (Some(Wrong::LockBitsComeBack), Work::Lock(bits)) => self.flash.lock = bits | NO_LOCKS,
            (Some(Wrong::BufferStays), _) => {
                (self.flash.buffer, self.flash.loaded) = (buffer, loaded)
            }
            (Some(Wrong::WritesOverTheOldOne), Work::Write(page)) => {
                self.flash.page(page).copy_from_slice(&buffer)
            }
            (Some(Wrong::WritesHalfAPage), Work::Write(page)) => {
                self.flash.page(page)[PAGE / 2..].copy_from_slice(&old[PAGE / 2..]);
            }
            _ => {}
        }
    }

    /// A cycle of the processor.
    pub fn cycle(&mut self) {
        if self.is(Wrong::WindowStaysOpen) && !self.flash.is_busy() && self.flash.command != 0 {
            self.flash.left += 1;
        }
        self.flash.cycle();
    }

    pub fn reset(&mut self) {
        let before = self.flash.clone();
        if self.is(Wrong::ResetStopsTheWrite) {
            self.flash.work = None;
        }
        self.flash.reset();
        match self.wrong {
            Some(Wrong::ControlSurvivesAReset) => self.flash.asks = before.asks,
            Some(Wrong::BusyAfterAReset) => {
                (self.flash.words, self.flash.work) = (before.words, before.work);
                self.flash.command = before.command;
            }
            _ => {}
        }
    }

    pub fn lose_power(&mut self) {
        if self.is(Wrong::OldPageStays) {
            self.flash.work = None;
        }
        self.flash.lose_power();
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let at = if self.is(Wrong::RegisterIsElsewhere) {
            at + 1
        } else {
            at
        };
        let value = self.flash.read(at)?;
        let is_early = self.is(Wrong::EnableGoesAtOnce) && self.flash.is_busy();
        Some(if is_early { value & 0xC0 } else { value })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let at = if self.is(Wrong::RegisterIsElsewhere) {
            at + 1
        } else {
            at
        };
        let is_left_out = self.is(Wrong::SignatureIsLeftOut) && data & 0x1E != 0;
        self.flash
            .write(at, if is_left_out { data & !0x20 } else { data }, bits)?;
        self.cycle();
        match self.wrong {
            Some(Wrong::BusyTakesACommand) if self.flash.is_busy() => {
                self.flash.command = data & 0x3F
            }
            Some(Wrong::TakesEveryCombination) if !self.flash.is_busy() && data & 1 != 0 => {
                (self.flash.command, self.flash.left) = (data & 0x3F, 4);
            }
            _ => {}
        }
        Some(())
    }
}
