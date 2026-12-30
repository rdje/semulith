//! The contract checks of the EEPROM, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::atmega328p_bus::ALL;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-EEPROM-MAP-POS",
        obligation: "OB-EEPROM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-EEPROM-MAP-NEG",
        obligation: "OB-EEPROM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-EEPROM-ONE-BIT-POS",
        obligation: "OB-EEPROM-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-EEPROM-ONE-BIT-NEG",
        obligation: "OB-EEPROM-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::Bus(Fault::SingleBitsWriteAll)),
    },
    ContractCheck {
        id: "CHK-EEPROM-ABSENT-BITS-POS",
        obligation: "OB-EEPROM-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-EEPROM-ABSENT-BITS-NEG",
        obligation: "OB-EEPROM-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-EEPROM-GENERAL-POS",
        obligation: "OB-EEPROM-GENERAL",
        evidence: Evidence::Keeps(general),
    },
    ContractCheck {
        id: "CHK-EEPROM-GENERAL-NEG",
        obligation: "OB-EEPROM-GENERAL",
        evidence: Evidence::Refuses(general, Wrong::GeneralUseSharesOne),
    },
    ContractCheck {
        id: "CHK-EEPROM-ADDRESS-POS",
        obligation: "OB-EEPROM-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-EEPROM-ADDRESS-NEG",
        obligation: "OB-EEPROM-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::HalfOfTheBytes),
    },
    ContractCheck {
        id: "CHK-EEPROM-ADDRESS-START-POS",
        obligation: "OB-EEPROM-ADDRESS-START",
        evidence: Evidence::Keeps(address_start),
    },
    ContractCheck {
        id: "CHK-EEPROM-ADDRESS-START-NEG",
        obligation: "OB-EEPROM-ADDRESS-START",
        evidence: Evidence::Refuses(address_start, Wrong::AddressSurvivesAReset),
    },
    ContractCheck {
        id: "CHK-EEPROM-ERASED-POS",
        obligation: "OB-EEPROM-ERASED",
        evidence: Evidence::Keeps(erased),
    },
    ContractCheck {
        id: "CHK-EEPROM-ERASED-NEG",
        obligation: "OB-EEPROM-ERASED",
        evidence: Evidence::Refuses(erased, Wrong::ErasedIsZero),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEEPS-POS",
        obligation: "OB-EEPROM-KEEPS",
        evidence: Evidence::Keeps(keeps),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEEPS-NEG",
        obligation: "OB-EEPROM-KEEPS",
        evidence: Evidence::Refuses(keeps, Wrong::ForgetsWithoutASupply),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-POS",
        obligation: "OB-EEPROM-READ",
        evidence: Evidence::Keeps(read),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-NEG",
        obligation: "OB-EEPROM-READ",
        evidence: Evidence::Refuses(read, Wrong::ReadsTheNextByte),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-HALT-POS",
        obligation: "OB-EEPROM-READ-HALT",
        evidence: Evidence::Keeps(read_halt),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-HALT-NEG",
        obligation: "OB-EEPROM-READ-HALT",
        evidence: Evidence::Refuses(read_halt, Wrong::ReadHaltsForTwo),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-BIT-POS",
        obligation: "OB-EEPROM-READ-BIT",
        evidence: Evidence::Keeps(read_bit),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-BIT-NEG",
        obligation: "OB-EEPROM-READ-BIT",
        evidence: Evidence::Refuses(read_bit, Wrong::ReadStrobeStays),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-POS",
        obligation: "OB-EEPROM-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-NEG",
        obligation: "OB-EEPROM-WRITE",
        evidence: Evidence::Refuses(write, Wrong::WritesNothing),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-KEY-POS",
        obligation: "OB-EEPROM-WRITE-KEY",
        evidence: Evidence::Keeps(write_key),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-KEY-NEG",
        obligation: "OB-EEPROM-WRITE-KEY",
        evidence: Evidence::Refuses(write_key, Wrong::WritesWithoutTheKey),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-WINDOW-POS",
        obligation: "OB-EEPROM-WRITE-WINDOW",
        evidence: Evidence::Keeps(write_window),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-WINDOW-NEG",
        obligation: "OB-EEPROM-WRITE-WINDOW",
        evidence: Evidence::Refuses(write_window, Wrong::KeyStays),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-HALT-POS",
        obligation: "OB-EEPROM-WRITE-HALT",
        evidence: Evidence::Keeps(write_halt),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-HALT-NEG",
        obligation: "OB-EEPROM-WRITE-HALT",
        evidence: Evidence::Refuses(write_halt, Wrong::WriteDoesNotHalt),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-TIME-POS",
        obligation: "OB-EEPROM-WRITE-TIME",
        evidence: Evidence::Keeps(write_time),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-TIME-NEG",
        obligation: "OB-EEPROM-WRITE-TIME",
        evidence: Evidence::Refuses(write_time, Wrong::TimeIsHalf),
    },
    ContractCheck {
        id: "CHK-EEPROM-TIME-SPLIT-POS",
        obligation: "OB-EEPROM-TIME-SPLIT",
        evidence: Evidence::Keeps(time_split),
    },
    ContractCheck {
        id: "CHK-EEPROM-TIME-SPLIT-NEG",
        obligation: "OB-EEPROM-TIME-SPLIT",
        evidence: Evidence::Refuses(time_split, Wrong::HalfTakesAsLong),
    },
    ContractCheck {
        id: "CHK-EEPROM-MODES-POS",
        obligation: "OB-EEPROM-MODES",
        evidence: Evidence::Keeps(modes),
    },
    ContractCheck {
        id: "CHK-EEPROM-MODES-NEG",
        obligation: "OB-EEPROM-MODES",
        evidence: Evidence::Refuses(modes, Wrong::EveryModeIsWhole),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-ONLY-POS",
        obligation: "OB-EEPROM-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-EEPROM-WRITE-ONLY-NEG",
        obligation: "OB-EEPROM-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::WriteOnlyReplaces),
    },
    ContractCheck {
        id: "CHK-EEPROM-MODE-RESERVED-POS",
        obligation: "OB-EEPROM-MODE-RESERVED",
        evidence: Evidence::Keeps(mode_reserved),
    },
    ContractCheck {
        id: "CHK-EEPROM-MODE-RESERVED-NEG",
        obligation: "OB-EEPROM-MODE-RESERVED",
        evidence: Evidence::Refuses(mode_reserved, Wrong::ReservedDoesNothing),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-ADDRESS-POS",
        obligation: "OB-EEPROM-BUSY-ADDRESS",
        evidence: Evidence::Keeps(busy_address),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-ADDRESS-NEG",
        obligation: "OB-EEPROM-BUSY-ADDRESS",
        evidence: Evidence::Refuses(busy_address, Wrong::AddressChangesInAWrite),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-READ-POS",
        obligation: "OB-EEPROM-BUSY-READ",
        evidence: Evidence::Keeps(busy_read),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-READ-NEG",
        obligation: "OB-EEPROM-BUSY-READ",
        evidence: Evidence::Refuses(busy_read, Wrong::ReadsInAWrite),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-READ-HALT-POS",
        obligation: "OB-EEPROM-BUSY-READ-HALT",
        evidence: Evidence::Keeps(busy_read_halt),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-READ-HALT-NEG",
        obligation: "OB-EEPROM-BUSY-READ-HALT",
        evidence: Evidence::Refuses(busy_read_halt, Wrong::RefusedReadHalts),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-MODE-POS",
        obligation: "OB-EEPROM-BUSY-MODE",
        evidence: Evidence::Keeps(busy_mode),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-MODE-NEG",
        obligation: "OB-EEPROM-BUSY-MODE",
        evidence: Evidence::Refuses(busy_mode, Wrong::ModeChangesInAWrite),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-DATA-POS",
        obligation: "OB-EEPROM-BUSY-DATA",
        evidence: Evidence::Keeps(busy_data),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-DATA-NEG",
        obligation: "OB-EEPROM-BUSY-DATA",
        evidence: Evidence::Refuses(busy_data, Wrong::DataReachesTheByte),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-WRITE-POS",
        obligation: "OB-EEPROM-BUSY-WRITE",
        evidence: Evidence::Keeps(busy_write),
    },
    ContractCheck {
        id: "CHK-EEPROM-BUSY-WRITE-NEG",
        obligation: "OB-EEPROM-BUSY-WRITE",
        evidence: Evidence::Refuses(busy_write, Wrong::SecondWriteBeginsAnew),
    },
    ContractCheck {
        id: "CHK-EEPROM-STROBE-ZERO-POS",
        obligation: "OB-EEPROM-STROBE-ZERO",
        evidence: Evidence::Keeps(strobe_zero),
    },
    ContractCheck {
        id: "CHK-EEPROM-STROBE-ZERO-NEG",
        obligation: "OB-EEPROM-STROBE-ZERO",
        evidence: Evidence::Refuses(strobe_zero, Wrong::ZeroEndsTheWrite),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEY-ZERO-POS",
        obligation: "OB-EEPROM-KEY-ZERO",
        evidence: Evidence::Keeps(key_zero),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEY-ZERO-NEG",
        obligation: "OB-EEPROM-KEY-ZERO",
        evidence: Evidence::Refuses(key_zero, Wrong::KeyIgnoresAZero),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEY-WITH-STROBE-POS",
        obligation: "OB-EEPROM-KEY-WITH-STROBE",
        evidence: Evidence::Keeps(key_with_strobe),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEY-WITH-STROBE-NEG",
        obligation: "OB-EEPROM-KEY-WITH-STROBE",
        evidence: Evidence::Refuses(key_with_strobe, Wrong::KeyNeedsAZeroBeside),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEY-AGAIN-POS",
        obligation: "OB-EEPROM-KEY-AGAIN",
        evidence: Evidence::Keeps(key_again),
    },
    ContractCheck {
        id: "CHK-EEPROM-KEY-AGAIN-NEG",
        obligation: "OB-EEPROM-KEY-AGAIN",
        evidence: Evidence::Refuses(key_again, Wrong::KeyDoesNotRenew),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-AND-WRITE-POS",
        obligation: "OB-EEPROM-READ-AND-WRITE",
        evidence: Evidence::Keeps(read_and_write),
    },
    ContractCheck {
        id: "CHK-EEPROM-READ-AND-WRITE-NEG",
        obligation: "OB-EEPROM-READ-AND-WRITE",
        evidence: Evidence::Refuses(read_and_write, Wrong::ReadGoesFirst),
    },
    ContractCheck {
        id: "CHK-EEPROM-INTERRUPT-POS",
        obligation: "OB-EEPROM-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-EEPROM-INTERRUPT-NEG",
        obligation: "OB-EEPROM-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksDuringAWrite),
    },
    ContractCheck {
        id: "CHK-EEPROM-INTERRUPT-FLASH-POS",
        obligation: "OB-EEPROM-INTERRUPT-FLASH",
        evidence: Evidence::Keeps(interrupt_flash),
    },
    ContractCheck {
        id: "CHK-EEPROM-INTERRUPT-FLASH-NEG",
        obligation: "OB-EEPROM-INTERRUPT-FLASH",
        evidence: Evidence::Refuses(interrupt_flash, Wrong::AsksBesideTheFlash),
    },
    ContractCheck {
        id: "CHK-EEPROM-FLASH-POS",
        obligation: "OB-EEPROM-FLASH",
        evidence: Evidence::Keeps(flash),
    },
    ContractCheck {
        id: "CHK-EEPROM-FLASH-NEG",
        obligation: "OB-EEPROM-FLASH",
        evidence: Evidence::Refuses(flash, Wrong::WritesBesideTheFlash),
    },
    ContractCheck {
        id: "CHK-EEPROM-RESET-POS",
        obligation: "OB-EEPROM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-EEPROM-RESET-NEG",
        obligation: "OB-EEPROM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ModeSurvivesAReset),
    },
    ContractCheck {
        id: "CHK-EEPROM-RESET-BUSY-POS",
        obligation: "OB-EEPROM-RESET-BUSY",
        evidence: Evidence::Keeps(reset_busy),
    },
    ContractCheck {
        id: "CHK-EEPROM-RESET-BUSY-NEG",
        obligation: "OB-EEPROM-RESET-BUSY",
        evidence: Evidence::Refuses(reset_busy, Wrong::ResetEndsTheWrite),
    },
    ContractCheck {
        id: "CHK-EEPROM-POWER-LOST-POS",
        obligation: "OB-EEPROM-POWER-LOST",
        evidence: Evidence::Keeps(power_lost),
    },
    ContractCheck {
        id: "CHK-EEPROM-POWER-LOST-NEG",
        obligation: "OB-EEPROM-POWER-LOST",
        evidence: Evidence::Refuses(power_lost, Wrong::LostByteIsWhole),
    },
];

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

/// A byte for each address, so that two that are near, or a power of two apart, differ.
fn pattern(at: usize) -> u8 {
    (at * 7 + (at >> 8) * 3) as u8
}

impl Bench {
    fn address(&mut self, at: u16) -> Result<(), String> {
        self.store(EEARL, at.to_le_bytes()[0])?;
        self.store(EEARH, at.to_le_bytes()[1])
    }

    /// Read a byte as §8.6.3 has it.
    fn byte(&mut self, at: u16) -> Result<u8, String> {
        self.address(at)?;
        self.store(EECR, READ)?;
        self.load(EEDR)
    }

    /// Begin to write a byte as §8.6.3 has it, with this mode.
    fn begin(&mut self, at: u16, data: u8, mode: u8) -> Result<(), String> {
        self.address(at)?;
        self.store(EEDR, data)?;
        self.store(EECR, mode << 4 | MASTER)?;
        self.store(EECR, mode << 4 | WRITE)
    }

    /// EEPE.
    fn is_busy(&mut self) -> Result<bool, String> {
        Ok(self.load(EECR)? & WRITE != 0)
    }

    /// Let the oscillator run until EEPE is 0. After how many cycles.
    fn ends(&mut self) -> Result<u32, String> {
        for cycles in 0..100_000 {
            if !self.is_busy()? {
                return Ok(cycles);
            }
            self.block.tick();
        }
        Err("the write does not end".into())
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let values = [
        (GPIOR0, 0x11),
        (EECR, 0x18),
        (EEDR, 0x33),
        (EEARL, 0x44),
        (EEARH, 1),
        (GPIOR1, 0x66),
        (GPIOR2, 0x77),
    ];
    for (at, value) in values {
        bench.store(at, value)?;
    }
    values
        .iter()
        .try_for_each(|(at, value)| bench.reads(*at, *value, "each keeps its own"))?;
    bench.store(EECR, READ)?;
    bench.reads(EEDR, ERASED, "the data")?;
    bench.reads(EEARL, 0x44, "the address")
}

fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set_bit(EECR, 2, true)?;
    (0..2).for_each(|_| bench.block.cycle());
    bench.set_bit(EECR, 3, true)?;
    bench.reads(EECR, MASTER | INTERRUPTS, "EERIE beside EEMPE")?;
    (0..1).for_each(|_| bench.block.cycle());
    bench.reads(EECR, INTERRUPTS, "EEMPE goes when its own time is over")?;
    bench.store(GPIOR0, 0x0F)?;
    bench.set_bit(GPIOR0, 6, true)?;
    bench.set_bit(GPIOR0, 0, false)?;
    bench.reads(GPIOR0, 0x4E, "SBI and CBI")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn general(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (at, value) in [(GPIOR0, 0xA5), (GPIOR1, 0x5A), (GPIOR2, 0xFF)] {
        bench.reads(at, 0, "in the beginning")?;
        bench.store(at, value)?;
    }
    bench.reads(GPIOR0, 0xA5, "the first")?;
    bench.reads(GPIOR1, 0x5A, "the second")?;
    bench.reads(GPIOR2, 0xFF, "the third")?;
    bench.block.reset();
    [GPIOR0, GPIOR1, GPIOR2]
        .iter()
        .try_for_each(|at| bench.reads(*at, 0, "after a reset"))
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    for at in 0..SIZE as u16 {
        same(
            bench.byte(at)?,
            pattern(at.into()),
            &format!("the byte at {at:#x}"),
        )?;
    }
    bench.address(0x3FF)?;
    bench.reads(EEARL, 0xFF, "the lower half")?;
    bench.reads(EEARH, 3, "the upper half")
}

/// The choice: 0.
fn address_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.address(0x2A5)?;
    bench.block.reset();
    bench.reads(EEARL, 0, "the lower half")?;
    bench.reads(EEARH, 0, "the upper half")
}

fn erased(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    bench.begin(0x21, 0x12, 1)?;
    bench.ends()?;
    same(bench.byte(0x21)?, 0xFF, "erased")
}

fn keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    bench.block.reset();
    same(bench.byte(0x1FF)?, pattern(0x1FF), "after a reset")?;
    bench.block.lose_power();
    same(
        bench.byte(0x1FF)?,
        pattern(0x1FF),
        "after a time without a supply",
    )
}

fn read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    bench.address(0x10)?;
    bench.reads(EEDR, 0, "not without the strobe")?;
    bench.store(EECR, READ)?;
    bench.reads(EEDR, pattern(0x10), "at once")?;
    bench.address(0x11)?;
    bench.reads(EEDR, pattern(0x10), "it stays")
}

fn read_halt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.control(READ, ALL), 4, "EERE")?;
    same(bench.block.control(READ, READ), 4, "EERE with SBI")?;
    same(bench.block.control(INTERRUPTS, ALL), 0, "no strobe")
}

/// The choice: 0.
fn read_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(EECR, READ | INTERRUPTS)?;
    bench.reads(EECR, INTERRUPTS, "after a read")
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    bench.begin(0x155, 0xC3, 0)?;
    same(bench.is_busy()?, true, "EEPE")?;
    bench.ends()?;
    same(bench.byte(0x155)?, 0xC3, "the byte")?;
    same(bench.byte(0x154)?, pattern(0x154), "the one before")?;
    same(bench.byte(0x156)?, pattern(0x156), "the one after")
}

fn write_key(wrong: Option<Wrong>) -> Result<(), String> {
    for store in [WRITE, WRITE | MASTER, WRITE | INTERRUPTS] {
        let mut bench = Bench::new(wrong);
        same(
            bench.block.control(store, ALL),
            0,
            &format!("{store:#x} without a key"),
        )?;
        same(bench.is_busy()?, false, &format!("{store:#x}, EEPE"))?;
    }
    Ok(())
}

fn write_window(wrong: Option<Wrong>) -> Result<(), String> {
    for (cycles, has_key) in [(0, true), (3, true), (4, false), (9, false)] {
        let mut bench = Bench::new(wrong);
        bench.store(EECR, MASTER)?;
        (0..cycles).for_each(|_| bench.block.cycle());
        bench.reads(
            EECR,
            if has_key { MASTER } else { 0 },
            &format!("EEMPE after {cycles} cycles"),
        )?;
        bench.set_bit(EECR, 1, true)?;
        same(
            bench.is_busy()?,
            has_key,
            &format!("EEPE after {cycles} cycles"),
        )?;
    }
    Ok(())
}

fn write_halt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.control(MASTER, ALL), 0, "EEMPE")?;
    same(bench.block.control(WRITE, ALL), 2, "EEPE")
}

fn write_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(0, 0, 0)?;
    same(bench.ends()?, 26_368, "the whole")
}

/// The choice: 1.8 ms at 8 MHz.
fn time_split(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [1, 2] {
        let mut bench = Bench::new(wrong);
        bench.begin(0, 0, mode)?;
        same(bench.ends()?, 14_400, &format!("mode {mode}"))?;
    }
    Ok(())
}

fn modes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, |_| 0x0F);
    for (mode, data, wanted) in [(1, 0x55, 0xFF), (2, 0x33, 0x33), (0, 0xCC, 0xCC)] {
        bench.begin(7, data, mode)?;
        bench.ends()?;
        same(bench.byte(7)?, wanted, &format!("mode {mode}"))?;
    }
    Ok(())
}

/// The choice: zeros of ones, and never the other way.
fn write_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, |_| 0x0F);
    bench.begin(7, 0x3C, 2)?;
    bench.ends()?;
    same(bench.byte(7)?, 0x0C, "0x3c over 0x0f")
}

/// The choice: as mode 0.
fn mode_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, |_| 0x0F);
    bench.begin(7, 0x3C, 3)?;
    same(bench.ends()?, 26_368, "the time")?;
    same(bench.byte(7)?, 0x3C, "the byte")
}

fn busy_address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(0x123, 1, 0)?;
    bench.address(0x2FF)?;
    bench.reads(EEARL, 0x23, "the lower half")?;
    bench.reads(EEARH, 1, "the upper half")?;
    bench.ends()?;
    bench.address(0x2FF)?;
    bench.reads(EEARL, 0xFF, "afterwards")
}

fn busy_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    bench.begin(0x44, 0x99, 0)?;
    bench.store(EECR, READ)?;
    bench.reads(EEDR, 0x99, "no read during the write")
}

/// The choice: it goes on.
fn busy_read_halt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(0x44, 0x99, 0)?;
    same(bench.block.control(READ, ALL), 0, "a read during the write")
}

fn busy_mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(0, 0, 1)?;
    bench.store(EECR, 0x20 | INTERRUPTS)?;
    bench.reads(
        EECR,
        0x10 | WRITE | INTERRUPTS,
        "EERIE changes, and EEPM does not",
    )?;
    bench.ends()?;
    bench.store(EECR, 0x20)?;
    bench.reads(EECR, 0x20, "afterwards")
}

/// The choice: EEDR changes, and the byte does not.
fn busy_data(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(5, 0x81, 0)?;
    bench.store(EEDR, 0x18)?;
    bench.reads(EEDR, 0x18, "EEDR")?;
    bench.ends()?;
    same(bench.byte(5)?, 0x81, "the byte")
}

/// The choice: nothing.
fn busy_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(5, 0x81, 0)?;
    (0..1000).for_each(|_| bench.block.tick());
    bench.store(EECR, MASTER | WRITE)?;
    same(bench.block.control(WRITE, ALL), 0, "the processor goes on")?;
    same(bench.ends()?, 25_368, "the first write ends")
}

/// The choice: nothing.
fn strobe_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.begin(5, 0x81, 0)?;
    bench.store(EECR, 0)?;
    same(bench.is_busy()?, true, "a store of 0")?;
    bench.set_bit(EECR, 1, false)?;
    same(bench.is_busy()?, true, "CBI")
}

/// The choice: it can.
fn key_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(EECR, MASTER)?;
    bench.store(EECR, 0)?;
    bench.reads(EECR, 0, "EEMPE")?;
    bench.store(EECR, WRITE)?;
    same(bench.is_busy()?, false, "EEPE")
}

/// The choice: it is.
fn key_with_strobe(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(EECR, MASTER | WRITE)?;
    bench.reads(EECR, MASTER, "EEMPE")?;
    bench.store(EECR, MASTER | WRITE)?;
    bench.reads(EECR, MASTER | WRITE, "the same store again")
}

/// The choice: it does.
fn key_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(EECR, MASTER)?;
    (0..2).for_each(|_| bench.block.cycle());
    bench.store(EECR, MASTER)?;
    (0..3).for_each(|_| bench.block.cycle());
    bench.reads(EECR, MASTER, "six cycles after the first one")?;
    bench.block.cycle();
    bench.reads(EECR, 0, "four cycles after the second one")
}

/// The choice: a write, and no read.
fn read_and_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, pattern);
    bench.address(0x31)?;
    bench.store(EEDR, 0x77)?;
    bench.store(EECR, MASTER)?;
    same(
        bench.block.control(WRITE | READ, ALL),
        2,
        "the processor stands still",
    )?;
    bench.reads(EEDR, 0x77, "no read")?;
    bench.ends()?;
    same(bench.byte(0x31)?, 0x77, "the byte")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.requests(), false, "EERIE is 0")?;
    bench.store(EECR, INTERRUPTS)?;
    same(bench.block.requests(), true, "EERIE is 1")?;
    bench.store(EECR, MASTER | INTERRUPTS)?;
    bench.store(EECR, WRITE | INTERRUPTS)?;
    same(bench.block.requests(), false, "during a write")?;
    bench.ends()?;
    same(bench.block.requests(), true, "after it")?;
    same(bench.block.requests(), true, "and again")
}

fn interrupt_flash(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(EECR, INTERRUPTS)?;
    bench.block.eeprom.set_flash_busy(true);
    same(bench.block.requests(), false, "during SPM")?;
    bench.block.eeprom.set_flash_busy(false);
    same(bench.block.requests(), true, "after it")
}

fn flash(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.eeprom.set_flash_busy(true);
    bench.begin(9, 1, 0)?;
    same(bench.is_busy()?, false, "beside the program memory")?;
    same(bench.byte(9)?, ERASED, "it can be read")?;
    bench.block.eeprom.set_flash_busy(false);
    bench.begin(9, 1, 0)?;
    same(bench.is_busy()?, true, "afterwards")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(EEDR, 0x5A)?;
    bench.store(EECR, 0x30 | INTERRUPTS | MASTER)?;
    bench.block.reset();
    bench.reads(EEDR, 0, "EEDR")?;
    bench.reads(EECR, 0, "EECR")
}

fn reset_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::holding(wrong, |_| 0);
    bench.begin(0x3A, 0x5A, 1)?;
    bench.set_bit(EECR, 3, true)?;
    (0..400).for_each(|_| bench.block.tick());
    bench.block.reset();
    bench.reads(EECR, 0x10 | WRITE, "EEPM and EEPE stay")?;
    same(bench.ends()?, 14_000, "the time goes on")?;
    same(bench.byte(0x3A)?, ERASED, "the byte")
}

/// The choice: it is erased, if the mode erases.
fn power_lost(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, wanted) in [(0, 0xFF), (1, 0xFF), (2, 0x0F), (3, 0xFF)] {
        let mut bench = Bench::holding(wrong, |_| 0x0F);
        bench.begin(0x3A, 0x5A, mode)?;
        (0..400).for_each(|_| bench.block.tick());
        bench.block.lose_power();
        bench.reads(EECR, 0, "nothing goes on")?;
        same(bench.byte(0x3A)?, wanted, &format!("mode {mode}"))?;
        same(bench.byte(0x3B)?, 0x0F, "the next one")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-eeprom-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
