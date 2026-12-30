//! The contract checks of the program memory, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-FLASH-MAP-POS",
        obligation: "OB-FLASH-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-FLASH-MAP-NEG",
        obligation: "OB-FLASH-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegisterIsElsewhere),
    },
    ContractCheck {
        id: "CHK-FLASH-READ-ONLY-POS",
        obligation: "OB-FLASH-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-FLASH-READ-ONLY-NEG",
        obligation: "OB-FLASH-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-FLASH-BYTES-POS",
        obligation: "OB-FLASH-BYTES",
        evidence: Evidence::Keeps(bytes),
    },
    ContractCheck {
        id: "CHK-FLASH-BYTES-NEG",
        obligation: "OB-FLASH-BYTES",
        evidence: Evidence::Refuses(bytes, Wrong::BytesExchanged),
    },
    ContractCheck {
        id: "CHK-FLASH-SECTIONS-POS",
        obligation: "OB-FLASH-SECTIONS",
        evidence: Evidence::Keeps(sections),
    },
    ContractCheck {
        id: "CHK-FLASH-SECTIONS-NEG",
        obligation: "OB-FLASH-SECTIONS",
        evidence: Evidence::Refuses(sections, Wrong::SizesTheOtherWayRound),
    },
    ContractCheck {
        id: "CHK-FLASH-START-POS",
        obligation: "OB-FLASH-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-FLASH-START-NEG",
        obligation: "OB-FLASH-START",
        evidence: Evidence::Refuses(start, Wrong::AlwaysStartsAtZero),
    },
    ContractCheck {
        id: "CHK-FLASH-ONLY-BOOT-POS",
        obligation: "OB-FLASH-ONLY-BOOT",
        evidence: Evidence::Keeps(only_boot),
    },
    ContractCheck {
        id: "CHK-FLASH-ONLY-BOOT-NEG",
        obligation: "OB-FLASH-ONLY-BOOT",
        evidence: Evidence::Refuses(only_boot, Wrong::WorksFromEverywhere),
    },
    ContractCheck {
        id: "CHK-FLASH-WINDOW-POS",
        obligation: "OB-FLASH-WINDOW",
        evidence: Evidence::Keeps(window),
    },
    ContractCheck {
        id: "CHK-FLASH-WINDOW-NEG",
        obligation: "OB-FLASH-WINDOW",
        evidence: Evidence::Refuses(window, Wrong::WindowStaysOpen),
    },
    ContractCheck {
        id: "CHK-FLASH-WINDOW-READ-POS",
        obligation: "OB-FLASH-WINDOW-READ",
        evidence: Evidence::Keeps(window_read),
    },
    ContractCheck {
        id: "CHK-FLASH-WINDOW-READ-NEG",
        obligation: "OB-FLASH-WINDOW-READ",
        evidence: Evidence::Refuses(window_read, Wrong::ReadsLater),
    },
    ContractCheck {
        id: "CHK-FLASH-COMBINATION-POS",
        obligation: "OB-FLASH-COMBINATION",
        evidence: Evidence::Keeps(combination),
    },
    ContractCheck {
        id: "CHK-FLASH-COMBINATION-NEG",
        obligation: "OB-FLASH-COMBINATION",
        evidence: Evidence::Refuses(combination, Wrong::TakesEveryCombination),
    },
    ContractCheck {
        id: "CHK-FLASH-FILL-POS",
        obligation: "OB-FLASH-FILL",
        evidence: Evidence::Keeps(fill),
    },
    ContractCheck {
        id: "CHK-FLASH-FILL-NEG",
        obligation: "OB-FLASH-FILL",
        evidence: Evidence::Refuses(fill, Wrong::FillsTheWordAfter),
    },
    ContractCheck {
        id: "CHK-FLASH-FILL-ONCE-POS",
        obligation: "OB-FLASH-FILL-ONCE",
        evidence: Evidence::Keeps(fill_once),
    },
    ContractCheck {
        id: "CHK-FLASH-FILL-ONCE-NEG",
        obligation: "OB-FLASH-FILL-ONCE",
        evidence: Evidence::Refuses(fill_once, Wrong::FillsAgain),
    },
    ContractCheck {
        id: "CHK-FLASH-BUFFER-POS",
        obligation: "OB-FLASH-BUFFER",
        evidence: Evidence::Keeps(buffer),
    },
    ContractCheck {
        id: "CHK-FLASH-BUFFER-NEG",
        obligation: "OB-FLASH-BUFFER",
        evidence: Evidence::Refuses(buffer, Wrong::BufferStays),
    },
    ContractCheck {
        id: "CHK-FLASH-ERASE-POS",
        obligation: "OB-FLASH-ERASE",
        evidence: Evidence::Keeps(erase),
    },
    ContractCheck {
        id: "CHK-FLASH-ERASE-NEG",
        obligation: "OB-FLASH-ERASE",
        evidence: Evidence::Refuses(erase, Wrong::ErasesThePageAfter),
    },
    ContractCheck {
        id: "CHK-FLASH-WRITE-POS",
        obligation: "OB-FLASH-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-FLASH-WRITE-NEG",
        obligation: "OB-FLASH-WRITE",
        evidence: Evidence::Refuses(write, Wrong::WritesHalfAPage),
    },
    ContractCheck {
        id: "CHK-FLASH-UNERASED-POS",
        obligation: "OB-FLASH-UNERASED",
        evidence: Evidence::Keeps(unerased),
    },
    ContractCheck {
        id: "CHK-FLASH-UNERASED-NEG",
        obligation: "OB-FLASH-UNERASED",
        evidence: Evidence::Refuses(unerased, Wrong::WritesOverTheOldOne),
    },
    ContractCheck {
        id: "CHK-FLASH-WORD-BITS-POS",
        obligation: "OB-FLASH-WORD-BITS",
        evidence: Evidence::Keeps(word_bits),
    },
    ContractCheck {
        id: "CHK-FLASH-WORD-BITS-NEG",
        obligation: "OB-FLASH-WORD-BITS",
        evidence: Evidence::Refuses(word_bits, Wrong::BeginsAtTheWord),
    },
    ContractCheck {
        id: "CHK-FLASH-TIME-POS",
        obligation: "OB-FLASH-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-FLASH-TIME-NEG",
        obligation: "OB-FLASH-TIME",
        evidence: Evidence::Refuses(time, Wrong::TakesTheShortestTime),
    },
    ContractCheck {
        id: "CHK-FLASH-BUSY-POS",
        obligation: "OB-FLASH-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-FLASH-BUSY-NEG",
        obligation: "OB-FLASH-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::EnableGoesAtOnce),
    },
    ContractCheck {
        id: "CHK-FLASH-BUSY-STORE-POS",
        obligation: "OB-FLASH-BUSY-STORE",
        evidence: Evidence::Keeps(busy_store),
    },
    ContractCheck {
        id: "CHK-FLASH-BUSY-STORE-NEG",
        obligation: "OB-FLASH-BUSY-STORE",
        evidence: Evidence::Refuses(busy_store, Wrong::BusyTakesACommand),
    },
    ContractCheck {
        id: "CHK-FLASH-BLOCK-POS",
        obligation: "OB-FLASH-BLOCK",
        evidence: Evidence::Keeps(block),
    },
    ContractCheck {
        id: "CHK-FLASH-BLOCK-NEG",
        obligation: "OB-FLASH-BLOCK",
        evidence: Evidence::Refuses(block, Wrong::NothingIsBlocked),
    },
    ContractCheck {
        id: "CHK-FLASH-BLOCKED-READ-POS",
        obligation: "OB-FLASH-BLOCKED-READ",
        evidence: Evidence::Keeps(blocked_read),
    },
    ContractCheck {
        id: "CHK-FLASH-BLOCKED-READ-NEG",
        obligation: "OB-FLASH-BLOCKED-READ",
        evidence: Evidence::Refuses(blocked_read, Wrong::BlockedReadsAsZero),
    },
    ContractCheck {
        id: "CHK-FLASH-OPEN-POS",
        obligation: "OB-FLASH-OPEN",
        evidence: Evidence::Keeps(open),
    },
    ContractCheck {
        id: "CHK-FLASH-OPEN-NEG",
        obligation: "OB-FLASH-OPEN",
        evidence: Evidence::Refuses(open, Wrong::OpensByItself),
    },
    ContractCheck {
        id: "CHK-FLASH-HALT-POS",
        obligation: "OB-FLASH-HALT",
        evidence: Evidence::Keeps(halt),
    },
    ContractCheck {
        id: "CHK-FLASH-HALT-NEG",
        obligation: "OB-FLASH-HALT",
        evidence: Evidence::Refuses(halt, Wrong::NeverHalts),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-SET-POS",
        obligation: "OB-FLASH-LOCK-SET",
        evidence: Evidence::Keeps(lock_set),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-SET-NEG",
        obligation: "OB-FLASH-LOCK-SET",
        evidence: Evidence::Refuses(lock_set, Wrong::LockBitsComeBack),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-WRITE-POS",
        obligation: "OB-FLASH-LOCK-WRITE",
        evidence: Evidence::Keeps(lock_write),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-WRITE-NEG",
        obligation: "OB-FLASH-LOCK-WRITE",
        evidence: Evidence::Refuses(lock_write, Wrong::LocksDoNotStopAWrite),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-READ-POS",
        obligation: "OB-FLASH-LOCK-READ",
        evidence: Evidence::Keeps(lock_read),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-READ-NEG",
        obligation: "OB-FLASH-LOCK-READ",
        evidence: Evidence::Refuses(lock_read, Wrong::LocksDoNotStopARead),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCKED-READ-POS",
        obligation: "OB-FLASH-LOCKED-READ",
        evidence: Evidence::Keeps(locked_read),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCKED-READ-NEG",
        obligation: "OB-FLASH-LOCKED-READ",
        evidence: Evidence::Refuses(locked_read, Wrong::LockedReadsAsZero),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-INTERRUPTS-POS",
        obligation: "OB-FLASH-LOCK-INTERRUPTS",
        evidence: Evidence::Keeps(lock_interrupts),
    },
    ContractCheck {
        id: "CHK-FLASH-LOCK-INTERRUPTS-NEG",
        obligation: "OB-FLASH-LOCK-INTERRUPTS",
        evidence: Evidence::Refuses(lock_interrupts, Wrong::LocksDoNotStopInterrupts),
    },
    ContractCheck {
        id: "CHK-FLASH-FUSES-POS",
        obligation: "OB-FLASH-FUSES",
        evidence: Evidence::Keeps(fuses),
    },
    ContractCheck {
        id: "CHK-FLASH-FUSES-NEG",
        obligation: "OB-FLASH-FUSES",
        evidence: Evidence::Refuses(fuses, Wrong::FusesExchanged),
    },
    ContractCheck {
        id: "CHK-FLASH-FUSES-OTHER-POS",
        obligation: "OB-FLASH-FUSES-OTHER",
        evidence: Evidence::Keeps(fuses_other),
    },
    ContractCheck {
        id: "CHK-FLASH-FUSES-OTHER-NEG",
        obligation: "OB-FLASH-FUSES-OTHER",
        evidence: Evidence::Refuses(fuses_other, Wrong::NamelessBitsAreZero),
    },
    ContractCheck {
        id: "CHK-FLASH-SIGNATURE-POS",
        obligation: "OB-FLASH-SIGNATURE",
        evidence: Evidence::Keeps(signature),
    },
    ContractCheck {
        id: "CHK-FLASH-SIGNATURE-NEG",
        obligation: "OB-FLASH-SIGNATURE",
        evidence: Evidence::Refuses(signature, Wrong::IsAnotherChip),
    },
    ContractCheck {
        id: "CHK-FLASH-SIGNATURE-OTHER-POS",
        obligation: "OB-FLASH-SIGNATURE-OTHER",
        evidence: Evidence::Keeps(signature_other),
    },
    ContractCheck {
        id: "CHK-FLASH-SIGNATURE-OTHER-NEG",
        obligation: "OB-FLASH-SIGNATURE-OTHER",
        evidence: Evidence::Refuses(signature_other, Wrong::SignatureRepeats),
    },
    ContractCheck {
        id: "CHK-FLASH-SIGNATURE-WITH-POS",
        obligation: "OB-FLASH-SIGNATURE-WITH",
        evidence: Evidence::Keeps(signature_with),
    },
    ContractCheck {
        id: "CHK-FLASH-SIGNATURE-WITH-NEG",
        obligation: "OB-FLASH-SIGNATURE-WITH",
        evidence: Evidence::Refuses(signature_with, Wrong::SignatureIsLeftOut),
    },
    ContractCheck {
        id: "CHK-FLASH-EEPROM-POS",
        obligation: "OB-FLASH-EEPROM",
        evidence: Evidence::Keeps(eeprom),
    },
    ContractCheck {
        id: "CHK-FLASH-EEPROM-NEG",
        obligation: "OB-FLASH-EEPROM",
        evidence: Evidence::Refuses(eeprom, Wrong::IgnoresTheEeprom),
    },
    ContractCheck {
        id: "CHK-FLASH-EEPROM-BUFFER-POS",
        obligation: "OB-FLASH-EEPROM-BUFFER",
        evidence: Evidence::Keeps(eeprom_buffer),
    },
    ContractCheck {
        id: "CHK-FLASH-EEPROM-BUFFER-NEG",
        obligation: "OB-FLASH-EEPROM-BUFFER",
        evidence: Evidence::Refuses(eeprom_buffer, Wrong::BufferSurvivesTheEeprom),
    },
    ContractCheck {
        id: "CHK-FLASH-INTERRUPT-POS",
        obligation: "OB-FLASH-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-FLASH-INTERRUPT-NEG",
        obligation: "OB-FLASH-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWhileBusy),
    },
    ContractCheck {
        id: "CHK-FLASH-RESET-POS",
        obligation: "OB-FLASH-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-FLASH-RESET-NEG",
        obligation: "OB-FLASH-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ControlSurvivesAReset),
    },
    ContractCheck {
        id: "CHK-FLASH-RESET-WRITE-POS",
        obligation: "OB-FLASH-RESET-WRITE",
        evidence: Evidence::Keeps(reset_write),
    },
    ContractCheck {
        id: "CHK-FLASH-RESET-WRITE-NEG",
        obligation: "OB-FLASH-RESET-WRITE",
        evidence: Evidence::Refuses(reset_write, Wrong::ResetStopsTheWrite),
    },
    ContractCheck {
        id: "CHK-FLASH-RESET-TIME-POS",
        obligation: "OB-FLASH-RESET-TIME",
        evidence: Evidence::Keeps(reset_time),
    },
    ContractCheck {
        id: "CHK-FLASH-RESET-TIME-NEG",
        obligation: "OB-FLASH-RESET-TIME",
        evidence: Evidence::Refuses(reset_time, Wrong::BusyAfterAReset),
    },
    ContractCheck {
        id: "CHK-FLASH-POWER-POS",
        obligation: "OB-FLASH-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-FLASH-POWER-NEG",
        obligation: "OB-FLASH-POWER",
        evidence: Evidence::Refuses(power, Wrong::OldPageStays),
    },
];

/// The commands that a program writes to `SPMCSR`.
const FILL_IT: u8 = 0x01;
const ERASE_IT: u8 = 0x03;
const WRITE_IT: u8 = 0x05;
const LOCK_IT: u8 = 0x09;
const OPEN_IT: u8 = 0x11;
const SIGNATURE_IT: u8 = 0x21;

/// A word of the boot loader with BOOTSZ at 3, and one of the application.
const BOOT: u16 = 0x3F10;
const APPLICATION: u16 = 0x0010;
/// These fuses: BOOTSZ is 3, and BOOTRST is 1.
const FUSES: Fuses = Fuses {
    low: 0x62,
    high: 0xDF,
    extended: 0xFD,
};

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:x?}, not {wanted:x?}")
    })
}

/// A byte for each address, so that two that are near, or a power of two apart, differ, and none has only ones.
fn pattern(at: usize) -> u8 {
    ((at * 7 + (at >> 8) * 3) % 251) as u8
}

/// The word at this address before anything is done.
fn old(word: u16) -> u16 {
    let at = usize::from(word) * 2;
    u16::from_le_bytes([pattern(at), pattern(at + 1)])
}

/// The 64 words of a page before anything is done.
fn old_page(page: u16) -> Vec<u16> {
    (page * 64..page * 64 + 64).map(old).collect()
}

impl Bench {
    fn locked(wrong: Option<Wrong>, lock: u8) -> Self {
        Self::holding(wrong, pattern, FUSES, lock)
    }

    fn new(wrong: Option<Wrong>) -> Self {
        Self::locked(wrong, 0xFF)
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle());
    }

    /// Write `SPMCSR`, and execute SPM in the boot loader right after it.
    fn asks(&mut self, control: u8, z: u16, value: u16) -> Result<(), String> {
        self.store(SPMCSR, control)?;
        self.block.spm(BOOT, z, value);
        self.block.cycle();
        Ok(())
    }

    /// Let the oscillator run until SPMEN is 0. After how many cycles.
    fn ends(&mut self) -> Result<u32, String> {
        for cycles in 0..100_000 {
            if self.load(SPMCSR)? & 1 == 0 {
                return Ok(cycles);
            }
            self.block.tick();
        }
        Err("SPMEN stays 1".into())
    }

    /// The same, and wait for the end. Then the first section can be read again.
    fn does(&mut self, control: u8, z: u16, value: u16) -> Result<(), String> {
        self.asks(control, z, value)?;
        self.ends()?;
        self.asks(OPEN_IT, 0, 0)
    }

    /// LPM in the boot loader after this command.
    fn read(&mut self, control: u8, z: u16) -> Result<u8, String> {
        self.store(SPMCSR, control)?;
        let byte = self.block.lpm(BOOT, z);
        self.cycles(3);
        Ok(byte)
    }

    fn page(&self, page: u16) -> Vec<u16> {
        (page * 64..page * 64 + 64)
            .map(|word| self.block.fetch(word))
            .collect()
    }

    fn is_empty(&self, page: u16) -> bool {
        self.page(page).iter().all(|word| *word == 0xFFFF)
    }

    /// Write the buffer into a page that is erased first. Only then is it looked at.
    fn shown(&mut self) -> Result<Vec<u16>, String> {
        self.asks(ERASE_IT, 0x0800, 0)?;
        self.ends()?;
        self.does(WRITE_IT, 0x0800, 0)?;
        Ok(self.page(0x10))
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(SPMCSR, 0x81)?;
    bench.reads(SPMCSR, 0x81, "SPMIE and SPMEN")?;
    same(bench.block.flash.words().len(), 16_384, "the words")?;
    for word in [0, 1, 0x1555, 0x2AAA, 0x3FFF] {
        same(bench.block.fetch(word), old(word), "a word")?;
    }
    Ok(())
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).ignores_a_store_to_what_is_read_only()
}

fn bytes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for at in [0_u16, 1, 2, 0x1235, 0x5A5A, 0x7FFF] {
        for z in [at, at | 0x8000] {
            same(
                bench.block.lpm(APPLICATION, z),
                pattern(at.into()),
                &format!("the byte {z:#x}"),
            )?;
        }
    }
    Ok(())
}

/// A chip with these high fuses.
fn with_high_fuses(wrong: Option<Wrong>, high: u8) -> Bench {
    Bench::holding(wrong, pattern, Fuses { high, ..FUSES }, 0xFF)
}

fn sections(wrong: Option<Wrong>) -> Result<(), String> {
    for (high, first) in [
        (0xDF, 0x3F00),
        (0xDD, 0x3E00),
        (0xDB, 0x3C00),
        (0xD9, 0x3800),
    ] {
        same(
            with_high_fuses(wrong, high).block.flash.boot(),
            first,
            &format!("the first word with {high:#x}"),
        )?;
    }
    Ok(())
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for (high, first) in [(0xDF, 0), (0xDE, 0x3F00), (0xD8, 0x3800)] {
        same(
            with_high_fuses(wrong, high).block.start(),
            first,
            &format!("the first word with {high:#x}"),
        )?;
    }
    Ok(())
}

fn only_boot(wrong: Option<Wrong>) -> Result<(), String> {
    for (from, wanted) in [(0, 0), (0x3EFF, 0), (0x3F00, 0x43), (0x3FFF, 0x43)] {
        let mut bench = Bench::new(wrong);
        bench.store(SPMCSR, ERASE_IT)?;
        bench.block.spm(from, 0x0100, 0);
        bench.cycles(5);
        bench.reads(SPMCSR, wanted, &format!("SPM at the word {from:#x}"))?;
    }
    Ok(())
}

fn window(wrong: Option<Wrong>) -> Result<(), String> {
    for (wait, before, after) in [(0, 3, 0x43), (3, 3, 0x43), (4, 0, 0), (50, 0, 0)] {
        let mut bench = Bench::new(wrong);
        bench.store(SPMCSR, ERASE_IT)?;
        bench.cycles(wait);
        bench.reads(SPMCSR, before, &format!("{wait} cycles later"))?;
        bench.block.spm(BOOT, 0x0100, 0);
        bench.reads(SPMCSR, after, "after SPM")?;
    }
    let mut bench = Bench::new(wrong);
    bench.asks(FILL_IT, 0, 0)?;
    bench.reads(SPMCSR, 0, "after an SPM that takes no time")
}

fn window_read(wrong: Option<Wrong>) -> Result<(), String> {
    for (wait, wanted) in [(0, 0x62), (2, 0x62), (3, pattern(0)), (4, pattern(0))] {
        let mut bench = Bench::new(wrong);
        bench.store(SPMCSR, LOCK_IT)?;
        bench.cycles(wait);
        same(
            bench.block.lpm(BOOT, 0),
            wanted,
            &format!("{wait} cycles later"),
        )?;
    }
    Ok(())
}

fn combination(wrong: Option<Wrong>) -> Result<(), String> {
    for bits in 0..32 {
        let mut bench = Bench::new(wrong);
        bench.store(SPMCSR, bits)?;
        let is_one = [0b1_0001, 0b0_1001, 0b0_0101, 0b0_0011, 0b0_0001].contains(&bits);
        bench.reads(
            SPMCSR,
            if is_one { bits } else { 0 },
            &format!("{bits:#07b}"),
        )?;
    }
    Ok(())
}

/// A page with these words, and with ones everywhere else.
fn only(words: &[(usize, u16)]) -> Vec<u16> {
    let mut page = vec![0xFFFF; 64];
    for (index, word) in words {
        page[*index] = *word;
    }
    page
}

fn fill(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (z, word) in [(0x0000, 0x1234), (0x1F0A, 0x5678), (0x00FC, 0x9ABC)] {
        bench.asks(FILL_IT, z, word)?;
    }
    same(
        bench.shown()?,
        only(&[(0, 0x1234), (5, 0x5678), (62, 0x9ABC)]),
        "the words",
    )
}

fn fill_once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for word in [0x1234, 0x0F0F] {
        bench.asks(FILL_IT, 6, word)?;
    }
    same(bench.shown()?, only(&[(3, 0x1234)]), "the first word stays")
}

fn buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(FILL_IT, 6, 0x1234)?;
    bench.asks(WRITE_IT, 0x7000, 0)?;
    bench.ends()?;
    same(bench.shown()?, only(&[]), "after a page is written")?;
    bench.asks(FILL_IT, 6, 0x1234)?;
    bench.store(SPMCSR, OPEN_IT)?;
    bench.cycles(5);
    same(bench.shown()?, only(&[]), "after RWWSRE")?;
    bench.asks(FILL_IT, 6, 0x1234)?;
    bench.block.reset();
    same(bench.shown()?, only(&[]), "after a reset")?;
    bench.asks(FILL_IT, 6, 0x5678)?;
    same(
        bench.shown()?,
        only(&[(3, 0x5678)]),
        "the word can be written again",
    )
}

fn erase(wrong: Option<Wrong>) -> Result<(), String> {
    for (z, page) in [(0x0100, 2), (0x81FF, 3), (0x6F80, 0xDF), (0x7F80, 0xFF)] {
        let mut bench = Bench::new(wrong);
        bench.does(ERASE_IT, z, 0)?;
        same(bench.is_empty(page), true, &format!("the page of {z:#x}"))?;
        same(
            bench.page(page - 1),
            old_page(page - 1),
            "the page before it",
        )?;
        if page < 0xFF {
            same(
                bench.page(page + 1),
                old_page(page + 1),
                "the page behind it",
            )?;
        }
    }
    Ok(())
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    for (z, page) in [(0x0100, 2), (0x8180, 3), (0x7F80, 0xFF)] {
        let mut bench = Bench::new(wrong);
        bench.does(ERASE_IT, z, 0)?;
        let words: Vec<_> = (0..64).map(|index| 0x8000 + index * 0x0101).collect();
        for (index, word) in words.iter().enumerate() {
            bench.asks(FILL_IT, index as u16 * 2, *word)?;
        }
        bench.does(WRITE_IT, z, 0x1234)?;
        same(bench.page(page), words, "the whole page")?;
        same(
            bench.page(page - 1),
            old_page(page - 1),
            "the page before it",
        )?;
    }
    Ok(())
}

/// The choice: a one stays where both have one.
fn unerased(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(FILL_IT, 6, 0x0FF0)?;
    bench.does(WRITE_IT, 0x0100, 0)?;
    let mut wanted = old_page(2);
    wanted[3] &= 0x0FF0;
    same(bench.page(2), wanted, "zeros are added")
}

/// The choice: nothing.
fn word_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.does(ERASE_IT, 0x0100, 0)?;
    bench.asks(FILL_IT, 6, 0x1234)?;
    bench.does(WRITE_IT, 0x0114, 0)?;
    same(
        bench.page(2),
        only(&[(3, 0x1234)]),
        "the word is where the buffer has it",
    )
}

/// The choice: 4.5 milliseconds.
fn time(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [ERASE_IT, WRITE_IT, LOCK_IT] {
        let mut bench = Bench::new(wrong);
        bench.asks(control, 0x0100, 0xFF)?;
        same(
            bench.ends()?,
            36_000,
            &format!("the cycles after {control:#x}"),
        )?;
    }
    Ok(())
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, wanted) in [(ERASE_IT, 0x43), (WRITE_IT, 0x45), (LOCK_IT, 0x09)] {
        let mut bench = Bench::new(wrong);
        bench.asks(control, 0x0100, 0xFF)?;
        for _ in 0..100 {
            bench.reads(SPMCSR, wanted, "on its way")?;
            same(bench.block.flash.is_busy(), true, "on its way")?;
            bench.block.spm(BOOT, 0x0300, 0);
            bench.cycles(10);
            bench.block.tick();
        }
        bench.ends()?;
        same(bench.block.flash.is_busy(), false, "at the end")?;
        bench.asks(OPEN_IT, 0, 0)?;
        same(bench.page(6), old_page(6), "the second SPM did nothing")?;
    }
    Ok(())
}

/// The choice: only SPMIE.
fn busy_store(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(ERASE_IT, 0x0100, 0)?;
    for (control, wanted) in [(0x91, 0xC3), (0x05, 0x43), (0x80, 0xC3), (0x00, 0x43)] {
        bench.store(SPMCSR, control)?;
        bench.reads(SPMCSR, wanted, &format!("after a store of {control:#x}"))?;
    }
    bench.ends()?;
    bench.reads(SPMCSR, 0x40, "at the end")?;
    bench.asks(OPEN_IT, 0, 0)?;
    same(
        (bench.is_empty(2), bench.page(1)),
        (true, old_page(1)),
        "the page is erased",
    )
}

fn block(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, z) in [(ERASE_IT, 0x0100), (WRITE_IT, 0x6F80)] {
        let mut bench = Bench::new(wrong);
        bench.asks(control, z, 0)?;
        same(bench.load(SPMCSR)? & 0x40, 0x40, "RWWSB")?;
        for word in [0, 0x0080, 0x37FF] {
            same(
                bench.block.fetch(word) == old(word),
                false,
                "a word that is blocked",
            )?;
        }
        for word in [0x3800, 0x3F00, 0x3FFF] {
            same(bench.block.fetch(word), old(word), "a word that is not")?;
        }
    }
    Ok(())
}

/// The choice: ones.
fn blocked_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(ERASE_IT, 0x0100, 0)?;
    same(
        (bench.block.fetch(0), bench.block.fetch(0x37FF)),
        (0xFFFF, 0xFFFF),
        "blocked words",
    )?;
    same(
        (bench.block.lpm(BOOT, 0x6FFE), bench.block.lpm(BOOT, 0x7000)),
        (0xFF, pattern(0x7000)),
        "LPM",
    )
}

fn open(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [OPEN_IT, FILL_IT] {
        let mut bench = Bench::new(wrong);
        bench.asks(ERASE_IT, 0x0100, 0)?;
        bench.ends()?;
        bench.block.tick();
        bench.reads(SPMCSR, 0x40, "after the end")?;
        bench.store(SPMCSR, control)?;
        bench.cycles(5);
        bench.reads(SPMCSR, 0x40, "a command without its SPM")?;
        bench.asks(control, 0, 0)?;
        bench.reads(SPMCSR, 0, &format!("SPM after {control:#x}"))?;
        same(bench.block.fetch(0), old(0), "it can be read")?;
    }
    Ok(())
}

fn halt(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [ERASE_IT, WRITE_IT] {
        for (z, is_halting, wanted) in [(0x6F80, false, 0x40), (0x7000, true, 0), (0x7F80, true, 0)]
        {
            let mut bench = Bench::new(wrong);
            same(bench.block.is_halting(), false, "before")?;
            bench.asks(control, z, 0)?;
            same(
                bench.block.is_halting(),
                is_halting,
                &format!("the page of {z:#x}"),
            )?;
            bench.reads(SPMCSR, wanted | control, "RWWSB")?;
            bench.ends()?;
            same(bench.block.is_halting(), false, "afterwards")?;
        }
    }
    let mut bench = Bench::new(wrong);
    for z in [0x0100, 0x7000] {
        bench.asks(ERASE_IT, z, 0)?;
        bench.ends()?;
    }
    bench.reads(SPMCSR, 0x40, "RWWSB stays 1 too")
}

fn lock_set(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (value, wanted) in [
        (0x00EF, 0xEF),
        (0x553B, 0xEB),
        (0xFFFF, 0xEB),
        (0x0000, 0xC0),
    ] {
        bench.asks(LOCK_IT, 0x1234, value)?;
        same(
            (bench.block.is_halting(), bench.block.fetch(0x091A)),
            (false, old(0x091A)),
            "the program goes on",
        )?;
        bench.ends()?;
        same(
            bench.block.flash.lock(),
            wanted,
            &format!("the lock bits after {value:#x}"),
        )?;
    }
    Ok(())
}

fn lock_write(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [ERASE_IT, WRITE_IT] {
        for (lock, application, boot) in [
            (0xFF, true, true),
            (0xFB, false, true),
            (0xEF, true, false),
            (0xD7, true, true),
        ] {
            for (z, page, is_allowed) in [
                (0, 0, application),
                (0x7D80, 0xFB, application),
                (0x7E00, 0xFC, boot),
                (0x7F80, 0xFF, boot),
            ] {
                let mut bench = Bench::locked(wrong, lock);
                bench.asks(FILL_IT, 0, 0)?;
                bench.asks(control, z, 0)?;
                let is_busy = bench.load(SPMCSR)? & 1 != 0;
                same(
                    is_busy,
                    is_allowed,
                    &format!("the page of {z:#x} with {lock:#x}"),
                )?;
                bench.does(OPEN_IT, 0, 0)?;
                same(bench.page(page) == old_page(page), !is_allowed, "the page")?;
            }
        }
    }
    Ok(())
}

fn lock_read(wrong: Option<Wrong>) -> Result<(), String> {
    let (own, other) = (0x0ABC, 0x7E10);
    for (lock, from_boot, from_application) in [
        (0xFF, true, true),
        (0xF7, false, true),
        (0xDF, true, false),
        (0xEB, true, true),
    ] {
        let mut bench = Bench::locked(wrong, lock);
        for (from, z, is_allowed) in [
            (BOOT, own, from_boot),
            (APPLICATION, other, from_application),
            (BOOT, other, true),
            (APPLICATION, own, true),
        ] {
            let is_read = bench.block.lpm(from, z) == pattern(z.into());
            same(
                is_read,
                is_allowed,
                &format!("{z:#x} from the word {from:#x} with {lock:#x}"),
            )?;
        }
    }
    let mut bench = Bench::locked(wrong, 0xD7);
    for (from, z, is_allowed) in [
        (0x3EFF, 0x7E00, false),
        (0x3EFF, 0x7DFF, true),
        (0x3F00, 0x7DFF, false),
        (0x3F00, 0x7E00, true),
    ] {
        let is_read = bench.block.lpm(from, z) == pattern(z.into());
        same(
            is_read,
            is_allowed,
            &format!("{z:#x} from the word {from:#x}, at the border"),
        )?;
    }
    Ok(())
}

/// The choice: ones.
fn locked_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::locked(wrong, 0xD7);
    same(
        (
            bench.block.lpm(BOOT, 0),
            bench.block.lpm(APPLICATION, 0x7E10),
        ),
        (0xFF, 0xFF),
        "what may not be read",
    )
}

fn lock_interrupts(wrong: Option<Wrong>) -> Result<(), String> {
    for (lock, in_application, in_boot) in [
        (0xFF, true, true),
        (0xF7, false, true),
        (0xDF, true, false),
        (0xEB, true, true),
    ] {
        let bench = Bench::locked(wrong, lock);
        for (from, in_other) in [(0x3EFF, in_application), (0x3F00, in_boot)] {
            let is_boot = from == 0x3F00;
            let found =
                [is_boot, !is_boot].map(|vectors| bench.block.allows_interrupts(from, vectors));
            same(
                found,
                [true, in_other],
                &format!(
                    "in {from:#x} with {lock:#x}, the table on the same side and on the other"
                ),
            )?;
        }
    }
    Ok(())
}

fn fuses(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::locked(wrong, 0xEF);
    for (z, wanted) in [(0, 0x62), (1, 0xEF), (2, 0xFD), (3, 0xDF)] {
        same(bench.read(LOCK_IT, z)?, wanted, &format!("Z is {z}"))?;
        bench.reads(SPMCSR, 0, "BLBSET is 0 again")?;
    }
    same(bench.read(LOCK_IT, 0)?, 0x62, "the first LPM after it")?;
    bench.store(SPMCSR, LOCK_IT)?;
    let two = (bench.block.lpm(BOOT, 0), bench.block.lpm(BOOT, 0));
    same(two, (0x62, pattern(0)), "only the first LPM after it")
}

/// The choice: only Z1 and Z0 count, and bits without a name are 1.
fn fuses_other(wrong: Option<Wrong>) -> Result<(), String> {
    let fuses = Fuses {
        extended: 0x04,
        ..FUSES
    };
    let mut bench = Bench::holding(wrong, pattern, fuses, 0x2F);
    for (z, wanted) in [(1, 0xEF), (2, 0xFC), (4, 0x62), (0x8007, 0xDF)] {
        same(bench.read(LOCK_IT, z)?, wanted, &format!("Z is {z:#x}"))?;
    }
    Ok(())
}

fn signature(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (z, wanted) in [(0, 0x1E), (2, 0x95), (4, 0x0F), (1, 0xA7)] {
        same(bench.read(SIGNATURE_IT, z)?, wanted, &format!("Z is {z}"))?;
        bench.reads(SPMCSR, 0, "SIGRD is 0 again")?;
    }
    bench.store(SPMCSR, SIGNATURE_IT)?;
    bench.block.spm(BOOT, 0x0100, 0);
    same(bench.block.flash.is_busy(), false, "SPM does nothing")?;
    same(bench.block.lpm(BOOT, 2), 0x95, "LPM is still in time")
}

/// The choice: ones.
fn signature_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for z in [3, 5, 6, 7, 8, 0x10, 0x8000] {
        same(bench.read(SIGNATURE_IT, z)?, 0xFF, &format!("Z is {z:#x}"))?;
    }
    Ok(())
}

/// The choice: nothing.
fn signature_with(wrong: Option<Wrong>) -> Result<(), String> {
    for more in [0x10, 0x08, 0x04, 0x02] {
        let mut bench = Bench::new(wrong);
        bench.store(SPMCSR, SIGNATURE_IT | more)?;
        bench.reads(SPMCSR, 0, &format!("SIGRD with {more:#x}"))?;
    }
    Ok(())
}

fn eeprom(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.set_eeprom_busy(true);
    bench.store(SPMCSR, 0x83)?;
    bench.reads(SPMCSR, 0, "a store")?;
    bench.block.set_eeprom_busy(false);
    bench.store(SPMCSR, ERASE_IT)?;
    bench.block.set_eeprom_busy(true);
    bench.block.spm(BOOT, 0x0100, 0);
    same(bench.block.flash.is_busy(), false, "SPM")?;
    bench.block.set_eeprom_busy(false);
    bench.asks(ERASE_IT, 0x0100, 0)?;
    same(bench.block.flash.is_busy(), true, "afterwards")
}

fn eeprom_buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(FILL_IT, 6, 0x1234)?;
    bench.block.set_eeprom_busy(false);
    bench.asks(FILL_IT, 8, 0x5678)?;
    same(
        bench.shown()?,
        only(&[(3, 0x1234), (4, 0x5678)]),
        "no byte is written",
    )?;
    bench.asks(FILL_IT, 6, 0x1234)?;
    bench.block.set_eeprom_busy(true);
    bench.block.set_eeprom_busy(false);
    same(bench.shown()?, only(&[]), "a byte was written")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.requests(), false, "SPMIE is 0")?;
    bench.store(SPMCSR, 0x80)?;
    same(bench.block.requests(), true, "SPMIE is 1")?;
    bench.asks(0x83, 0x0100, 0)?;
    same(bench.block.requests(), false, "a page is being erased")?;
    bench.ends()?;
    same(bench.block.requests(), true, "it is erased")?;
    bench.store(SPMCSR, 0)?;
    same(bench.block.requests(), false, "SPMIE is 0 again")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(ERASE_IT, 0x0100, 0)?;
    bench.ends()?;
    bench.store(SPMCSR, 0x83)?;
    bench.reads(SPMCSR, 0xC3, "before it")?;
    bench.block.reset();
    bench.reads(SPMCSR, 0, "after it")?;
    same(
        (bench.block.requests(), bench.block.fetch(0)),
        (false, old(0)),
        "nothing is blocked",
    )
}

fn reset_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(ERASE_IT, 0x0100, 0)?;
    bench.block.reset();
    (0..50_000).for_each(|_| bench.block.tick());
    same(bench.is_empty(2), true, "the page after 50,000 cycles")
}

/// The choice: it is complete at once.
fn reset_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.asks(ERASE_IT, 0x0100, 0)?;
    bench.block.reset();
    same(
        (bench.block.flash.is_busy(), bench.is_empty(2)),
        (false, true),
        "right after it",
    )
}

/// The choice: the page is erased.
fn power(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [ERASE_IT, WRITE_IT] {
        let mut bench = Bench::new(wrong);
        bench.asks(FILL_IT, 6, 0x1234)?;
        bench.asks(control, 0x0100, 0)?;
        bench.block.lose_power();
        same(
            (bench.is_empty(2), bench.page(3)),
            (true, old_page(3)),
            "the page and the one behind it",
        )?;
        bench.reads(SPMCSR, 0, "as after a reset")?;
    }
    let mut bench = Bench::new(wrong);
    bench.asks(LOCK_IT, 0, 0)?;
    bench.block.lose_power();
    same(
        (bench.block.flash.lock(), bench.page(0)),
        (0xFF, old_page(0)),
        "lock bits that were on their way",
    )
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-flash-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
