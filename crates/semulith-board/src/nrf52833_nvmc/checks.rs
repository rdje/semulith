//! The contract checks of the flash and its controller, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the controllers that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use semulith_core::env::AccessWidth::{B, H, W};
use Area::{Code, User};
use Stored::{Faults, Ignored, Taken, Waits};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-NVMC-MAP-POS",
        obligation: "OB-NVMC-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-NVMC-MAP-NEG",
        obligation: "OB-NVMC-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-NVMC-ACCESS-OTHER-POS",
        obligation: "OB-NVMC-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-NVMC-ACCESS-OTHER-NEG",
        obligation: "OB-NVMC-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-NVMC-RESERVED-POS",
        obligation: "OB-NVMC-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-NVMC-RESERVED-NEG",
        obligation: "OB-NVMC-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-NVMC-RESERVED-BITS-POS",
        obligation: "OB-NVMC-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-NVMC-RESERVED-BITS-NEG",
        obligation: "OB-NVMC-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-NVMC-READ-ONLY-POS",
        obligation: "OB-NVMC-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-NVMC-READ-ONLY-NEG",
        obligation: "OB-NVMC-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-POS",
        obligation: "OB-NVMC-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-NEG",
        obligation: "OB-NVMC-WRITE",
        evidence: Evidence::Refuses(write, Wrong::NeverWrites),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-ZEROS-POS",
        obligation: "OB-NVMC-WRITE-ZEROS",
        evidence: Evidence::Keeps(write_zeros),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-ZEROS-NEG",
        obligation: "OB-NVMC-WRITE-ZEROS",
        evidence: Evidence::Refuses(write_zeros, Wrong::WritesOnes),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-DISABLED-POS",
        obligation: "OB-NVMC-WRITE-DISABLED",
        evidence: Evidence::Keeps(write_disabled),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-DISABLED-NEG",
        obligation: "OB-NVMC-WRITE-DISABLED",
        evidence: Evidence::Refuses(write_disabled, Wrong::DisabledWriteFaults),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-WIDTH-POS",
        obligation: "OB-NVMC-WRITE-WIDTH",
        evidence: Evidence::Keeps(write_width),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-WIDTH-NEG",
        obligation: "OB-NVMC-WRITE-WIDTH",
        evidence: Evidence::Refuses(write_width, Wrong::BytesAreIgnored),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-OFTEN-POS",
        obligation: "OB-NVMC-WRITE-OFTEN",
        evidence: Evidence::Keeps(write_often),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-OFTEN-NEG",
        obligation: "OB-NVMC-WRITE-OFTEN",
        evidence: Evidence::Refuses(write_often, Wrong::ThirdWriteFails),
    },
    ContractCheck {
        id: "CHK-NVMC-BUSY-POS",
        obligation: "OB-NVMC-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-NVMC-BUSY-NEG",
        obligation: "OB-NVMC-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::AlwaysReady),
    },
    ContractCheck {
        id: "CHK-NVMC-TIMES-POS",
        obligation: "OB-NVMC-TIMES",
        evidence: Evidence::Keeps(times),
    },
    ContractCheck {
        id: "CHK-NVMC-TIMES-NEG",
        obligation: "OB-NVMC-TIMES",
        evidence: Evidence::Refuses(times, Wrong::HalfTheTime),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-NEXT-POS",
        obligation: "OB-NVMC-WRITE-NEXT",
        evidence: Evidence::Keeps(write_next),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-NEXT-NEG",
        obligation: "OB-NVMC-WRITE-NEXT",
        evidence: Evidence::Refuses(write_next, Wrong::SecondWordIsLost),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-THIRD-POS",
        obligation: "OB-NVMC-WRITE-THIRD",
        evidence: Evidence::Keeps(write_third),
    },
    ContractCheck {
        id: "CHK-NVMC-WRITE-THIRD-NEG",
        obligation: "OB-NVMC-WRITE-THIRD",
        evidence: Evidence::Refuses(write_third, Wrong::ThirdWordIsLost),
    },
    ContractCheck {
        id: "CHK-NVMC-NEXT-ERASE-POS",
        obligation: "OB-NVMC-NEXT-ERASE",
        evidence: Evidence::Keeps(next_erase),
    },
    ContractCheck {
        id: "CHK-NVMC-NEXT-ERASE-NEG",
        obligation: "OB-NVMC-NEXT-ERASE",
        evidence: Evidence::Refuses(next_erase, Wrong::NextDuringAnErase),
    },
    ContractCheck {
        id: "CHK-NVMC-WHEN-POS",
        obligation: "OB-NVMC-WHEN",
        evidence: Evidence::Keeps(when),
    },
    ContractCheck {
        id: "CHK-NVMC-WHEN-NEG",
        obligation: "OB-NVMC-WHEN",
        evidence: Evidence::Refuses(when, Wrong::ChangesAtOnce),
    },
    ContractCheck {
        id: "CHK-NVMC-HALT-POS",
        obligation: "OB-NVMC-HALT",
        evidence: Evidence::Keeps(halt),
    },
    ContractCheck {
        id: "CHK-NVMC-HALT-NEG",
        obligation: "OB-NVMC-HALT",
        evidence: Evidence::Refuses(halt, Wrong::NobodyWaits),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-POS",
        obligation: "OB-NVMC-ERASE",
        evidence: Evidence::Keeps(erase),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-NEG",
        obligation: "OB-NVMC-ERASE",
        evidence: Evidence::Refuses(erase, Wrong::ErasesTheNextPage),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-OLD-POS",
        obligation: "OB-NVMC-ERASE-OLD",
        evidence: Evidence::Keeps(erase_old),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-OLD-NEG",
        obligation: "OB-NVMC-ERASE-OLD",
        evidence: Evidence::Refuses(erase_old, Wrong::OldOneDoesNothing),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-INSIDE-POS",
        obligation: "OB-NVMC-ERASE-INSIDE",
        evidence: Evidence::Keeps(erase_inside),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-INSIDE-NEG",
        obligation: "OB-NVMC-ERASE-INSIDE",
        evidence: Evidence::Refuses(erase_inside, Wrong::InsideDoesNothing),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-OUTSIDE-POS",
        obligation: "OB-NVMC-ERASE-OUTSIDE",
        evidence: Evidence::Keeps(erase_outside),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-OUTSIDE-NEG",
        obligation: "OB-NVMC-ERASE-OUTSIDE",
        evidence: Evidence::Refuses(erase_outside, Wrong::OutsideBeginsAnew),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-DISABLED-POS",
        obligation: "OB-NVMC-ERASE-DISABLED",
        evidence: Evidence::Keeps(erase_disabled),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-DISABLED-NEG",
        obligation: "OB-NVMC-ERASE-DISABLED",
        evidence: Evidence::Refuses(erase_disabled, Wrong::ErasesAnyway),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-BUSY-POS",
        obligation: "OB-NVMC-ERASE-BUSY",
        evidence: Evidence::Keeps(erase_busy),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-BUSY-NEG",
        obligation: "OB-NVMC-ERASE-BUSY",
        evidence: Evidence::Refuses(erase_busy, Wrong::SecondEraseReplaces),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-READ-POS",
        obligation: "OB-NVMC-ERASE-READ",
        evidence: Evidence::Keeps(erase_read),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-READ-NEG",
        obligation: "OB-NVMC-ERASE-READ",
        evidence: Evidence::Refuses(erase_read, Wrong::EraseReadsOne),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-ALL-POS",
        obligation: "OB-NVMC-ERASE-ALL",
        evidence: Evidence::Keeps(erase_all),
    },
    ContractCheck {
        id: "CHK-NVMC-ERASE-ALL-NEG",
        obligation: "OB-NVMC-ERASE-ALL",
        evidence: Evidence::Refuses(erase_all, Wrong::AllSparesTheUser),
    },
    ContractCheck {
        id: "CHK-NVMC-USER-ERASE-POS",
        obligation: "OB-NVMC-USER-ERASE",
        evidence: Evidence::Keeps(user_erase),
    },
    ContractCheck {
        id: "CHK-NVMC-USER-ERASE-NEG",
        obligation: "OB-NVMC-USER-ERASE",
        evidence: Evidence::Refuses(user_erase, Wrong::UserEraseTakesPageZero),
    },
    ContractCheck {
        id: "CHK-NVMC-USER-WRITE-POS",
        obligation: "OB-NVMC-USER-WRITE",
        evidence: Evidence::Keeps(user_write),
    },
    ContractCheck {
        id: "CHK-NVMC-USER-WRITE-NEG",
        obligation: "OB-NVMC-USER-WRITE",
        evidence: Evidence::Refuses(user_write, Wrong::UserCannotBeWritten),
    },
    ContractCheck {
        id: "CHK-NVMC-USER-LATE-POS",
        obligation: "OB-NVMC-USER-LATE",
        evidence: Evidence::Keeps(user_late),
    },
    ContractCheck {
        id: "CHK-NVMC-USER-LATE-NEG",
        obligation: "OB-NVMC-USER-LATE",
        evidence: Evidence::Refuses(user_late, Wrong::UserCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-NVMC-PROTECT-POS",
        obligation: "OB-NVMC-PROTECT",
        evidence: Evidence::Keeps(protect),
    },
    ContractCheck {
        id: "CHK-NVMC-PROTECT-NEG",
        obligation: "OB-NVMC-PROTECT",
        evidence: Evidence::Refuses(protect, Wrong::ProtectionBlocksNothing),
    },
    ContractCheck {
        id: "CHK-NVMC-LOW-WRITE-POS",
        obligation: "OB-NVMC-LOW-WRITE",
        evidence: Evidence::Keeps(low_write),
    },
    ContractCheck {
        id: "CHK-NVMC-LOW-WRITE-NEG",
        obligation: "OB-NVMC-LOW-WRITE",
        evidence: Evidence::Refuses(low_write, Wrong::WritesWithALowSupply),
    },
    ContractCheck {
        id: "CHK-NVMC-LOW-ERASE-POS",
        obligation: "OB-NVMC-LOW-ERASE",
        evidence: Evidence::Keeps(low_erase),
    },
    ContractCheck {
        id: "CHK-NVMC-LOW-ERASE-NEG",
        obligation: "OB-NVMC-LOW-ERASE",
        evidence: Evidence::Refuses(low_erase, Wrong::ErasesWithALowSupply),
    },
    ContractCheck {
        id: "CHK-NVMC-LOW-LATE-POS",
        obligation: "OB-NVMC-LOW-LATE",
        evidence: Evidence::Keeps(low_late),
    },
    ContractCheck {
        id: "CHK-NVMC-LOW-LATE-NEG",
        obligation: "OB-NVMC-LOW-LATE",
        evidence: Evidence::Refuses(low_late, Wrong::LowSupplyBreaksOff),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-POS",
        obligation: "OB-NVMC-PART",
        evidence: Evidence::Keeps(part),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-NEG",
        obligation: "OB-NVMC-PART",
        evidence: Evidence::Refuses(part, Wrong::OnePartIsEnough),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-CONTENT-POS",
        obligation: "OB-NVMC-PART-CONTENT",
        evidence: Evidence::Keeps(part_content),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-CONTENT-NEG",
        obligation: "OB-NVMC-PART-CONTENT",
        evidence: Evidence::Refuses(part_content, Wrong::PartLeavesZeros),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-TOTAL-POS",
        obligation: "OB-NVMC-PART-TOTAL",
        evidence: Evidence::Keeps(part_total),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-TOTAL-NEG",
        obligation: "OB-NVMC-PART-TOTAL",
        evidence: Evidence::Refuses(part_total, Wrong::WholeEraseKeepsTheTotal),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-ZERO-POS",
        obligation: "OB-NVMC-PART-ZERO",
        evidence: Evidence::Keeps(part_zero),
    },
    ContractCheck {
        id: "CHK-NVMC-PART-ZERO-NEG",
        obligation: "OB-NVMC-PART-ZERO",
        evidence: Evidence::Refuses(part_zero, Wrong::ZeroIsOneMillisecond),
    },
    ContractCheck {
        id: "CHK-NVMC-CONFIG-THREE-POS",
        obligation: "OB-NVMC-CONFIG-THREE",
        evidence: Evidence::Keeps(config_three),
    },
    ContractCheck {
        id: "CHK-NVMC-CONFIG-THREE-NEG",
        obligation: "OB-NVMC-CONFIG-THREE",
        evidence: Evidence::Refuses(config_three, Wrong::ThreeErases),
    },
    ContractCheck {
        id: "CHK-NVMC-CONFIG-BUSY-POS",
        obligation: "OB-NVMC-CONFIG-BUSY",
        evidence: Evidence::Keeps(config_busy),
    },
    ContractCheck {
        id: "CHK-NVMC-CONFIG-BUSY-NEG",
        obligation: "OB-NVMC-CONFIG-BUSY",
        evidence: Evidence::Refuses(config_busy, Wrong::ConfigBreaksOff),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-POS",
        obligation: "OB-NVMC-CACHE",
        evidence: Evidence::Keeps(cache),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-NEG",
        obligation: "OB-NVMC-CACHE",
        evidence: Evidence::Refuses(cache, Wrong::CacheIsEmpty),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-SHAPE-POS",
        obligation: "OB-NVMC-CACHE-SHAPE",
        evidence: Evidence::Keeps(cache_shape),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-SHAPE-NEG",
        obligation: "OB-NVMC-CACHE-SHAPE",
        evidence: Evidence::Refuses(cache_shape, Wrong::LinesOfEightBytes),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-ENABLE-POS",
        obligation: "OB-NVMC-CACHE-ENABLE",
        evidence: Evidence::Keeps(cache_enable),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-ENABLE-NEG",
        obligation: "OB-NVMC-CACHE-ENABLE",
        evidence: Evidence::Refuses(cache_enable, Wrong::CacheSurvivesAWrite),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-OFF-POS",
        obligation: "OB-NVMC-CACHE-OFF",
        evidence: Evidence::Keeps(cache_off),
    },
    ContractCheck {
        id: "CHK-NVMC-CACHE-OFF-NEG",
        obligation: "OB-NVMC-CACHE-OFF",
        evidence: Evidence::Refuses(cache_off, Wrong::CacheKeepsItsContent),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-POS",
        obligation: "OB-NVMC-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-NEG",
        obligation: "OB-NVMC-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsAlways),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-END-POS",
        obligation: "OB-NVMC-COUNT-END",
        evidence: Evidence::Keeps(count_end),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-END-NEG",
        obligation: "OB-NVMC-COUNT-END",
        evidence: Evidence::Refuses(count_end, Wrong::CountsBeginAnew),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-ZERO-POS",
        obligation: "OB-NVMC-COUNT-ZERO",
        evidence: Evidence::Keeps(count_zero),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-ZERO-NEG",
        obligation: "OB-NVMC-COUNT-ZERO",
        evidence: Evidence::Refuses(count_zero, Wrong::CountsStay),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-WRITE-POS",
        obligation: "OB-NVMC-COUNT-WRITE",
        evidence: Evidence::Keeps(count_write),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-WRITE-NEG",
        obligation: "OB-NVMC-COUNT-WRITE",
        evidence: Evidence::Refuses(count_write, Wrong::TakesAnyCount),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-OFF-POS",
        obligation: "OB-NVMC-COUNT-OFF",
        evidence: Evidence::Keeps(count_off),
    },
    ContractCheck {
        id: "CHK-NVMC-COUNT-OFF-NEG",
        obligation: "OB-NVMC-COUNT-OFF",
        evidence: Evidence::Refuses(count_off, Wrong::CountsWithoutACache),
    },
    ContractCheck {
        id: "CHK-NVMC-RESET-POS",
        obligation: "OB-NVMC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-NVMC-RESET-NEG",
        obligation: "OB-NVMC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::SettingsSurvive),
    },
    ContractCheck {
        id: "CHK-NVMC-RESET-BUSY-POS",
        obligation: "OB-NVMC-RESET-BUSY",
        evidence: Evidence::Keeps(reset_busy),
    },
    ContractCheck {
        id: "CHK-NVMC-RESET-BUSY-NEG",
        obligation: "OB-NVMC-RESET-BUSY",
        evidence: Evidence::Refuses(reset_busy, Wrong::ResetFinishesIt),
    },
];

/// The last page, which has [`OLD`] in each word, and the page before it, which is erased.
const LAST: usize = (PAGES - 1) * PAGE;
const EMPTY: usize = LAST - PAGE;
const OLD: u32 = 0x5A5A_5A5A;
const ONES: u32 = u32::MAX;
/// Longer than any operation.
const LONG: u64 = 3_000_000;

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        bytes[offset..offset + 4]
            .try_into()
            .expect("it is a whole word"),
    )
}

impl Port {
    fn stores(&mut self, area: Area, at: usize, data: u32, wanted: Stored) -> Result<(), String> {
        let found = self.block.program(area, at, W, data);
        held(found == wanted, || {
            format!("a store of {data:#x} at {at:#x}: {found:?}, not {wanted:?}")
        })
    }

    /// What a load finds.
    fn has(&self, area: Area, at: usize, wanted: u32, why: &str) -> Result<(), String> {
        let flash = &self.block.flash;
        let bytes = match area {
            Code => flash.code(),
            User => flash.user(),
        };
        let found = word(bytes, at);
        held(found == wanted, || {
            format!("{why}: {area:?} {at:#x} has {found:#x}, not {wanted:#x}")
        })
    }

    /// The first and the last word of a page.
    fn page_has(&self, page: usize, wanted: u32, why: &str) -> Result<(), String> {
        self.has(Code, page, wanted, why)?;
        self.has(Code, page + PAGE - 4, wanted, why)
    }

    /// The operation is over after so many cycles, and not one earlier.
    fn takes(&mut self, cycles: u64, why: &str) -> Result<(), String> {
        let is_over = |port: &Port| port.block.flash.work.is_none();
        self.block.advance(cycles - 1);
        held(!is_over(self), || format!("{why}: less than {cycles}"))?;
        self.block.advance(1);
        held(is_over(self), || format!("{why}: more than {cycles}"))
    }

    /// A miss and two hits, if the cache works.
    fn fetches_thrice(&mut self) {
        for _ in 0..3 {
            self.block.fetch(0x40);
        }
    }

    fn fetches(&mut self, address: u32, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.fetch(address);
        held(found == wanted, || {
            format!("{why}: {address:#x} is in the cache: {found}")
        })
    }
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_no_reserved_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 0x101)?;
    for _ in 0..3 {
        port.block.fetch(0x100);
    }
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGEPARTIALCFG, 0x33)?;
    for (offset, wanted) in [
        (READY, 1),
        (READYNEXT, 1),
        (CONFIG, 2),
        (ERASEPAGEPARTIALCFG, 0x33),
        (ICACHECNF, 0x101),
        (IHIT, 2),
        (IMISS, 1),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    Ok(())
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    for (at, data) in [(EMPTY, 0x1234_5678), (EMPTY + PAGE - 4, 0x9ABC_DEF0)] {
        port.stores(Code, at, data, Taken)?;
        port.block.advance(LONG);
        port.has(Code, at, data, "it is written")?;
    }
    port.has(Code, EMPTY + 4, ONES, "the word behind it")?;
    port.has(Code, EMPTY - 4, ONES, "the word before it")
}

fn write_zeros(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, LAST, 0x0FF0_FFFF, Taken)?;
    port.block.advance(LONG);
    port.has(Code, LAST, 0x0A50_5A5A, "zeros stay, and more come")
}

/// The choice: nothing.
fn write_disabled(wrong: Option<Wrong>) -> Result<(), String> {
    for config in [0, 2] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.stores(Code, EMPTY, 0, Ignored)?;
        port.block.advance(LONG);
        port.has(Code, EMPTY, ONES, "nothing is written")?;
    }
    Ok(())
}

fn write_width(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    for (at, width) in [(0, B), (0, H), (1, B), (2, H), (2, W), (1, W)] {
        let found = port.block.program(Code, EMPTY + at, width, 0);
        held(found == Faults, || format!("{width:?} at {at}: {found:?}"))?;
    }
    port.block.advance(LONG);
    port.has(Code, EMPTY, ONES, "nothing is written")
}

/// The choice: it is like the first two.
fn write_often(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    for data in [0xFFFF_FFF0, 0xFFFF_FF0F, 0xFFFF_F0FF] {
        port.stores(Code, EMPTY, data, Taken)?;
        port.block.advance(LONG);
    }
    port.has(Code, EMPTY, 0xFFFF_F000, "three writes")
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(READY, 1, "nothing goes on")?;
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0, Taken)?;
    port.reads(READY, 0, "a word is written")?;
    port.block.advance(LONG);
    port.reads(READY, 1, "it is over")?;
    for (offset, data) in [(ERASEPAGE, 0), (ERASEALL, 1), (ERASEUICR, 1)] {
        port.writes(CONFIG, 2)?;
        port.writes(offset, data)?;
        port.reads(READY, 0, "an erase goes on")?;
        port.block.advance(LONG);
        port.reads(READY, 1, "it is over")?;
    }
    Ok(())
}

/// The choice: always the greatest one.
fn times(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0, Taken)?;
    port.takes(680, "a word, 42.5 microseconds")?;
    port.stores(User, 0x80, 0, Taken)?;
    port.takes(680, "a setting of the user")?;
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGEPARTIALCFG, 3)?;
    for (offset, data, cycles) in [
        (ERASEPAGE, 0, 1_400_000),
        (ERASEUICR, 1, 1_400_000),
        (ERASEALL, 1, 2_768_000),
        (ERASEPAGEPARTIAL, 0, 3 * 17_440),
    ] {
        port.writes(offset, data)?;
        port.takes(cycles, &format!("the erase by {offset:#x}"))?;
    }
    Ok(())
}

fn write_next(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.reads(READYNEXT, 1, "nothing goes on")?;
    port.stores(Code, EMPTY, 0x11, Taken)?;
    port.reads(READYNEXT, 1, "one more can be stored")?;
    port.block.advance(100);
    port.stores(Code, EMPTY + 4, 0x22, Taken)?;
    port.reads(READYNEXT, 0, "and no further one")?;
    port.block.advance(580);
    port.has(Code, EMPTY, 0x11, "the first one is done")?;
    port.has(Code, EMPTY + 4, ONES, "the second one has begun")?;
    port.reads(READYNEXT, 1, "there is room again")?;
    port.takes(680, "the second one has its own time")?;
    port.has(Code, EMPTY + 4, 0x22, "the second one is done")
}

/// The choice: the processor waits.
fn write_third(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0x11, Taken)?;
    port.stores(Code, EMPTY + 4, 0x22, Taken)?;
    port.stores(Code, EMPTY + 8, 0x33, Waits)?;
    port.block.advance(680);
    port.stores(Code, EMPTY + 8, 0x33, Taken)?;
    port.block.advance(2 * 680);
    port.has(Code, EMPTY + 4, 0x22, "the second one")?;
    port.has(Code, EMPTY + 8, 0x33, "the third one")
}

/// The choice: 0.
fn next_erase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, 0)?;
    port.reads(READYNEXT, 0, "a page is erased")?;
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0, Waits)
}

/// The choice: at the end of the operation.
fn when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0, Taken)?;
    port.block.advance(679);
    port.has(Code, EMPTY, ONES, "the word is not there yet")?;
    port.block.advance(1);
    port.has(Code, EMPTY, 0, "now it is")?;
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, LAST as u32)?;
    port.block.advance(1_399_999);
    port.page_has(LAST, OLD, "the page is there still")?;
    port.block.advance(1);
    port.page_has(LAST, ONES, "now it is erased")
}

fn halt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let halts = |port: &Port| [0, 0x7_FFFF, 0x8_0000, 0x2000_0000].map(|at| port.block.halts(at));
    held(halts(&port) == [false; 4], || "nothing goes on".into())?;
    port.writes(CONFIG, 1)?;
    port.stores(User, 0x80, 0, Taken)?;
    let found = halts(&port);
    held(found == [true, true, false, false], || {
        format!("a program in the flash waits, and one in the RAM does not: {found:?}")
    })?;
    port.block.advance(680);
    held(halts(&port) == [false; 4], || "it goes on".into())
}

fn erase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, LAST - 4, 0x77, Taken)?;
    port.block.advance(LONG);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, LAST as u32)?;
    port.block.advance(LONG);
    port.page_has(LAST, ONES, "it is erased")?;
    port.has(Code, LAST - 4, 0x77, "the page before it is not")
}

fn erase_old(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPCR0, LAST as u32)?;
    port.takes(1_400_000, "the older register")?;
    port.page_has(LAST, ONES, "it is erased")
}

/// The choice: it stands for its page.
fn erase_inside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, LAST as u32 + 0xFFF)?;
    port.block.advance(LONG);
    port.page_has(LAST, ONES, "the last address of the page")
}

/// The choice: nothing.
fn erase_outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGEPARTIALCFG, 100)?;
    for address in [0x8_0000, 0xF_F000, 0x1000_1000, 0xFFFF_F000] {
        for offset in [ERASEPAGE, ERASEPAGEPARTIAL] {
            port.writes(offset, address)?;
            port.reads(READY, 1, &format!("{address:#x} is no page"))?;
        }
    }
    port.page_has(LAST, OLD, "nothing is erased")
}

/// The choice: nothing.
fn erase_disabled(wrong: Option<Wrong>) -> Result<(), String> {
    for config in [0, 1] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        for (offset, data) in [
            (ERASEPAGE, LAST as u32),
            (ERASEPCR0, LAST as u32),
            (ERASEALL, 1),
            (ERASEUICR, 1),
            (ERASEPAGEPARTIAL, LAST as u32),
        ] {
            port.writes(offset, data)?;
            port.reads(READY, 1, "it is not enabled")?;
        }
    }
    Ok(())
}

/// The choice: nothing.
fn erase_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, 0)?;
    port.block.advance(1000);
    port.writes(ERASEPAGE, LAST as u32)?;
    port.takes(1_399_000, "the first one goes on")?;
    port.page_has(LAST, OLD, "the second one never began")
}

/// The choice: 0.
fn erase_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [ERASEPAGE, ERASEALL, ERASEPCR0, ERASEUICR, ERASEPAGEPARTIAL] {
        port.reads(offset, 0, "it can only be written")?;
    }
    Ok(())
}

fn erase_all(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, 0, 0, Taken)?;
    port.block.advance(LONG);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEALL, 0)?;
    port.reads(READY, 1, "a 0 is no operation")?;
    port.writes(ERASEALL, 1)?;
    port.block.advance(LONG);
    port.has(Code, 0, ONES, "the first page")?;
    port.page_has(LAST, ONES, "the last page")?;
    port.has(User, 0, ONES, "the settings of the user")
}

fn user_erase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEUICR, 0)?;
    port.reads(READY, 1, "a 0 is no operation")?;
    port.writes(ERASEUICR, 1)?;
    port.block.advance(LONG);
    port.has(User, 0, ONES, "the settings of the user")?;
    port.page_has(LAST, OLD, "the pages for programs stay")
}

fn user_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(User, 0x304, 0xFFFF_FFFD, Taken)?;
    port.stores(User, 0, 0x0F0F_0F0F, Taken)?;
    port.block.advance(LONG);
    port.has(User, 0x304, 0xFFFF_FFFD, "the last one")?;
    port.has(User, 0, OLD & 0x0F0F_0F0F, "only zeros are written")?;
    port.stores(User, USER, 0, Ignored)?;
    port.stores(Code, PAGES * PAGE, 0, Ignored)
}

fn user_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(User, 0x20C, 0xFFFF_FFFE, Taken)?;
    port.block.advance(LONG);
    let found = word(port.block.settings(), 0x20C);
    held(found == ONES, || format!("{found:#x} before the reset"))?;
    port.block.reset();
    let found = word(port.block.settings(), 0x20C);
    held(found == 0xFFFF_FFFE, || format!("{found:#x} after it"))
}

fn protect(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.protect();
    port.writes(CONFIG, 2)?;
    port.writes(ERASEUICR, 1)?;
    port.reads(READY, 1, "it is blocked")?;
    for (offset, data) in [
        (ERASEPAGE, 0),
        (ERASEPCR0, 0),
        (ERASEPAGEPARTIAL, 0),
        (ERASEALL, 1),
    ] {
        port.writes(offset, data)?;
        port.reads(READY, 0, &format!("{offset:#x} is allowed"))?;
        port.block.advance(LONG);
    }
    Ok(())
}

fn low_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.supply_is_low(true);
    port.stores(Code, EMPTY, 0, Ignored)?;
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0, Faults)?;
    port.stores(User, 0x80, 0, Faults)?;
    port.block.supply_is_low(false);
    port.stores(Code, EMPTY, 0, Taken)
}

fn low_erase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.supply_is_low(true);
    port.writes(CONFIG, 2)?;
    for (offset, data) in [
        (ERASEPAGE, 0),
        (ERASEPAGEPARTIAL, 0),
        (ERASEALL, 1),
        (ERASEUICR, 1),
    ] {
        port.writes(offset, data)?;
        port.reads(READY, 1, &format!("{offset:#x} is ignored"))?;
    }
    port.block.supply_is_low(false);
    port.writes(ERASEPAGE, 0)?;
    port.reads(READY, 0, "the supply is good again")
}

/// The choice: it goes on.
fn low_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0x11, Taken)?;
    port.stores(Code, EMPTY + 4, 0x22, Taken)?;
    port.block.supply_is_low(true);
    port.block.advance(LONG);
    port.has(Code, EMPTY, 0x11, "the word that was written")?;
    port.has(Code, EMPTY + 4, 0x22, "and the one that was kept")
}

fn part(wrong: Option<Wrong>) -> Result<(), String> {
    for (length, count) in [(1, 88), (44, 2), (87, 2), (88, 1), (127, 1)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, 2)?;
        port.writes(ERASEPAGEPARTIALCFG, length)?;
        for number in 1..=count {
            // Another page has a sum of its own.
            port.writes(ERASEPAGEPARTIAL, EMPTY as u32)?;
            port.block.advance(LONG);
            port.writes(ERASEPAGEPARTIAL, LAST as u32)?;
            port.block.advance(LONG);
            let is_erased = word(port.block.flash.code(), LAST) == ONES;
            held(is_erased == (number == count), || {
                format!("{number} parts of {length} ms: erased {is_erased}")
            })?;
        }
        port.page_has(LAST, ONES, "the whole page")?;
    }
    Ok(())
}

/// The choice: it reads as before.
fn part_content(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGEPARTIAL, LAST as u32)?;
    port.block.advance(LONG);
    port.page_has(LAST, OLD, "10 ms of 87.5")
}

/// The choice: a complete erase sets it to 0, and nothing else does.
fn part_total(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let half = |port: &mut Port, wanted: u32, why: &str| {
        port.writes(CONFIG, 1)?;
        port.stores(Code, LAST, 0x55, Taken)?;
        port.block.advance(LONG);
        port.writes(CONFIG, 2)?;
        port.writes(ERASEPAGEPARTIALCFG, 44)?;
        port.writes(ERASEPAGEPARTIAL, LAST as u32)?;
        port.block.advance(LONG);
        port.has(Code, LAST, wanted, why)
    };
    half(&mut port, OLD & 0x55, "the first half")?;
    half(&mut port, ONES, "the second half")?;
    half(&mut port, 0x55, "the first half once more")?;
    port.block.reset();
    half(&mut port, ONES, "a reset changes nothing")?;
    half(&mut port, 0x55, "again a first half")?;
    port.writes(ERASEPAGE, LAST as u32)?;
    port.block.advance(LONG);
    half(&mut port, 0x55, "a first half after a whole erase")
}

/// The choice: nothing.
fn part_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGEPARTIALCFG, 0)?;
    port.writes(ERASEPAGEPARTIAL, LAST as u32)?;
    port.reads(READY, 1, "nothing begins")
}

/// The choice: nothing is enabled.
fn config_three(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 1)?;
    port.writes(CONFIG, 3)?;
    port.stores(Code, EMPTY, 0, Ignored)?;
    port.writes(ERASEPAGE, LAST as u32)?;
    port.reads(READY, 1, "no erase")?;
    port.fetches(0, false, "the first time")?;
    port.fetches(0, true, "the cache works")
}

/// The choice: it goes on.
fn config_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, LAST as u32)?;
    port.writes(CONFIG, 0)?;
    port.reads(READY, 0, "the page is still being erased")?;
    port.block.advance(LONG);
    port.page_has(LAST, ONES, "it is erased")
}

fn cache(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.fetches(0x40, false, "the cache is disabled")?;
    port.fetches(0x40, false, "it still is")?;
    port.writes(ICACHECNF, 1)?;
    port.fetches(0x40, false, "the first time")?;
    port.fetches(0x40, true, "the second time")
}

/// The choice: 128 lines of 16 bytes, by the address.
fn cache_shape(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 1)?;
    port.fetches(0x40, false, "the first time")?;
    port.fetches(0x4E, true, "the same line")?;
    port.fetches(0x50, false, "the next line")?;
    port.fetches(0x830, false, "the last line of 2 KiB from 0x40 on")?;
    port.fetches(0x40, true, "it is there still")?;
    port.fetches(0x840, false, "2 KiB behind it")?;
    port.fetches(0x40, false, "that one took its place")
}

fn cache_enable(wrong: Option<Wrong>) -> Result<(), String> {
    for config in [1, 2] {
        let mut port = Port::started(wrong);
        port.writes(ICACHECNF, 1)?;
        port.block.fetch(0x40);
        port.writes(CONFIG, config)?;
        port.fetches(0x40, false, "it is empty")?;
        port.fetches(0x40, false, "and stays so")?;
        port.writes(CONFIG, 0)?;
        port.fetches(0x40, false, "nothing came in the meantime")?;
        port.fetches(0x40, true, "now it does")?;
    }
    Ok(())
}

fn cache_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 1)?;
    port.block.fetch(0x40);
    port.writes(ICACHECNF, 0)?;
    port.writes(ICACHECNF, 1)?;
    port.fetches(0x40, false, "it has lost its content")?;
    port.writes(ICACHECNF, 0x101)?;
    port.fetches(0x40, true, "counting does not empty it")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 1)?;
    port.block.fetch(0x40);
    port.block.fetch(0x40);
    port.reads(IHIT, 0, "nobody counts")?;
    port.reads(IMISS, 0, "nobody counts")?;
    port.writes(ICACHECNF, 0x101)?;
    for address in [0x40, 0x80, 0x40, 0x80, 0x84] {
        port.block.fetch(address);
    }
    port.reads(IHIT, 4, "found")?;
    port.reads(IMISS, 1, "not found")
}

fn count_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 0x101)?;
    port.block.fetch(0x40);
    let flash = &mut port.block.flash;
    (flash.hits, flash.misses) = (u32::MAX - 1, u32::MAX);
    for _ in 0..3 {
        port.block.fetch(0x40);
        port.reads(IHIT, u32::MAX, "it has reached its end")?;
    }
    port.block.fetch(0x80);
    port.reads(IMISS, u32::MAX, "and so has the other one")
}

fn count_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 0x101)?;
    port.fetches_thrice();
    port.writes(IMISS, 0)?;
    port.reads(IMISS, 0, "it is cleared")?;
    port.reads(IHIT, 2, "the other one is not")?;
    port.writes(IHIT, 0)?;
    port.reads(IHIT, 0, "now it is")
}

/// The choice: nothing.
fn count_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 0x101)?;
    port.fetches_thrice();
    port.writes(IHIT, 0x100)?;
    port.writes(IMISS, 0x100)?;
    port.reads(IHIT, 2, "it only takes 0")?;
    port.reads(IMISS, 1, "it only takes 0")
}

/// The choice: nothing.
fn count_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 0x100)?;
    port.fetches_thrice();
    port.reads(IHIT, 0, "there is no cache")?;
    port.reads(IMISS, 0, "there is no cache")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ICACHECNF, 0x101)?;
    port.fetches_thrice();
    port.writes(ERASEPAGEPARTIALCFG, 0x7F)?;
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0x11, Taken)?;
    port.stores(Code, EMPTY + 4, 0x22, Taken)?;
    port.block.advance(680);
    port.block.reset();
    for (offset, wanted) in [
        (READY, 1),
        (READYNEXT, 1),
        (CONFIG, 0),
        (ERASEPAGEPARTIALCFG, 10),
        (ICACHECNF, 0),
        (IHIT, 0),
        (IMISS, 0),
    ] {
        port.reads(offset, wanted, "after a reset")?;
    }
    port.has(Code, EMPTY, 0x11, "what is written stays")?;
    port.page_has(LAST, OLD, "and so does the rest")?;
    port.has(User, 0, OLD, "and the settings of the user")?;
    port.writes(ICACHECNF, 1)?;
    port.fetches(0x40, false, "the cache is empty")
}

/// The choice: it stays as it was.
fn reset_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.stores(Code, EMPTY, 0x11, Taken)?;
    port.stores(Code, EMPTY + 4, 0x22, Taken)?;
    port.block.advance(679);
    port.block.reset();
    port.block.advance(LONG);
    port.has(Code, EMPTY, ONES, "the word was not finished")?;
    port.has(Code, EMPTY + 4, ONES, "nor the next one")?;
    port.writes(CONFIG, 2)?;
    port.writes(ERASEPAGE, LAST as u32)?;
    port.block.advance(1_399_999);
    port.block.reset();
    port.block.advance(LONG);
    port.page_has(LAST, OLD, "the page was not finished")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-nvmc-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
