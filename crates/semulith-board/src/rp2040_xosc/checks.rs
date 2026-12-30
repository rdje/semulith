//! The crystal oscillator's contract checks, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the oscillators that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_bus::PLACE;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-XOSC-MAP-POS",
        obligation: "OB-XOSC-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-XOSC-MAP-NEG",
        obligation: "OB-XOSC-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-XOSC-ALIAS-POS",
        obligation: "OB-XOSC-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-XOSC-ALIAS-NEG",
        obligation: "OB-XOSC-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-XOSC-ALIAS-READ-POS",
        obligation: "OB-XOSC-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-XOSC-ALIAS-READ-NEG",
        obligation: "OB-XOSC-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-XOSC-NARROW-WRITE-POS",
        obligation: "OB-XOSC-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-XOSC-NARROW-WRITE-NEG",
        obligation: "OB-XOSC-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-XOSC-NARROW-READ-POS",
        obligation: "OB-XOSC-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-XOSC-NARROW-READ-NEG",
        obligation: "OB-XOSC-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-XOSC-ACCESS-OTHER-POS",
        obligation: "OB-XOSC-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-XOSC-ACCESS-OTHER-NEG",
        obligation: "OB-XOSC-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-XOSC-RESERVED-POS",
        obligation: "OB-XOSC-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-XOSC-RESERVED-NEG",
        obligation: "OB-XOSC-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-XOSC-RESERVED-BITS-POS",
        obligation: "OB-XOSC-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-XOSC-RESERVED-BITS-NEG",
        obligation: "OB-XOSC-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-XOSC-READ-ONLY-POS",
        obligation: "OB-XOSC-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-XOSC-READ-ONLY-NEG",
        obligation: "OB-XOSC-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLE-POS",
        obligation: "OB-XOSC-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLE-NEG",
        obligation: "OB-XOSC-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::CodesExchanged),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLE-INVALID-POS",
        obligation: "OB-XOSC-ENABLE-INVALID",
        evidence: Evidence::Keeps(enable_invalid),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLE-INVALID-NEG",
        obligation: "OB-XOSC-ENABLE-INVALID",
        evidence: Evidence::Refuses(enable_invalid, Wrong::InvalidStops),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLE-READ-POS",
        obligation: "OB-XOSC-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLE-READ-NEG",
        obligation: "OB-XOSC-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::EnableReadsItsEffect),
    },
    ContractCheck {
        id: "CHK-XOSC-BAD-WRITE-POS",
        obligation: "OB-XOSC-BAD-WRITE",
        evidence: Evidence::Keeps(bad_write),
    },
    ContractCheck {
        id: "CHK-XOSC-BAD-WRITE-NEG",
        obligation: "OB-XOSC-BAD-WRITE",
        evidence: Evidence::Refuses(bad_write, Wrong::BadWriteUnnoticed),
    },
    ContractCheck {
        id: "CHK-XOSC-FLAG-CLEAR-POS",
        obligation: "OB-XOSC-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-XOSC-FLAG-CLEAR-NEG",
        obligation: "OB-XOSC-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-XOSC-FLAG-PLACE-POS",
        obligation: "OB-XOSC-FLAG-PLACE",
        evidence: Evidence::Keeps(flag_place),
    },
    ContractCheck {
        id: "CHK-XOSC-FLAG-PLACE-NEG",
        obligation: "OB-XOSC-FLAG-PLACE",
        evidence: Evidence::Refuses(flag_place, Wrong::OnePlaceClears),
    },
    ContractCheck {
        id: "CHK-XOSC-RANGE-POS",
        obligation: "OB-XOSC-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-XOSC-RANGE-NEG",
        obligation: "OB-XOSC-RANGE",
        evidence: Evidence::Refuses(range, Wrong::RangeCanBeWritten),
    },
    ContractCheck {
        id: "CHK-XOSC-RANGE-RESERVED-POS",
        obligation: "OB-XOSC-RANGE-RESERVED",
        evidence: Evidence::Keeps(range_reserved),
    },
    ContractCheck {
        id: "CHK-XOSC-RANGE-RESERVED-NEG",
        obligation: "OB-XOSC-RANGE-RESERVED",
        evidence: Evidence::Refuses(range_reserved, Wrong::ReservedRangesAreValid),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLED-POS",
        obligation: "OB-XOSC-ENABLED",
        evidence: Evidence::Keeps(enabled),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLED-NEG",
        obligation: "OB-XOSC-ENABLED",
        evidence: Evidence::Refuses(enabled, Wrong::EnabledMeansStable),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLED-PAUSED-POS",
        obligation: "OB-XOSC-ENABLED-PAUSED",
        evidence: Evidence::Keeps(enabled_paused),
    },
    ContractCheck {
        id: "CHK-XOSC-ENABLED-PAUSED-NEG",
        obligation: "OB-XOSC-ENABLED-PAUSED",
        evidence: Evidence::Refuses(enabled_paused, Wrong::EnabledFallsInAPause),
    },
    ContractCheck {
        id: "CHK-XOSC-DELAY-POS",
        obligation: "OB-XOSC-DELAY",
        evidence: Evidence::Keeps(delay),
    },
    ContractCheck {
        id: "CHK-XOSC-DELAY-NEG",
        obligation: "OB-XOSC-DELAY",
        evidence: Evidence::Refuses(delay, Wrong::DelayTooShort),
    },
    ContractCheck {
        id: "CHK-XOSC-DELAY-X4-POS",
        obligation: "OB-XOSC-DELAY-X4",
        evidence: Evidence::Keeps(delay_x4),
    },
    ContractCheck {
        id: "CHK-XOSC-DELAY-X4-NEG",
        obligation: "OB-XOSC-DELAY-X4",
        evidence: Evidence::Refuses(delay_x4, Wrong::FactorIgnored),
    },
    ContractCheck {
        id: "CHK-XOSC-DELAY-CHANGED-POS",
        obligation: "OB-XOSC-DELAY-CHANGED",
        evidence: Evidence::Keeps(delay_changed),
    },
    ContractCheck {
        id: "CHK-XOSC-DELAY-CHANGED-NEG",
        obligation: "OB-XOSC-DELAY-CHANGED",
        evidence: Evidence::Refuses(delay_changed, Wrong::DelayTakenAtTheStart),
    },
    ContractCheck {
        id: "CHK-XOSC-OUTPUT-EARLY-POS",
        obligation: "OB-XOSC-OUTPUT-EARLY",
        evidence: Evidence::Keeps(output_early),
    },
    ContractCheck {
        id: "CHK-XOSC-OUTPUT-EARLY-NEG",
        obligation: "OB-XOSC-OUTPUT-EARLY",
        evidence: Evidence::Refuses(output_early, Wrong::ComesOutAtOnce),
    },
    ContractCheck {
        id: "CHK-XOSC-START-AGAIN-POS",
        obligation: "OB-XOSC-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-XOSC-START-AGAIN-NEG",
        obligation: "OB-XOSC-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::EachStartBeginsAgain),
    },
    ContractCheck {
        id: "CHK-XOSC-STOP-POS",
        obligation: "OB-XOSC-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-XOSC-STOP-NEG",
        obligation: "OB-XOSC-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StaysStable),
    },
    ContractCheck {
        id: "CHK-XOSC-PAUSE-POS",
        obligation: "OB-XOSC-PAUSE",
        evidence: Evidence::Keeps(pause),
    },
    ContractCheck {
        id: "CHK-XOSC-PAUSE-NEG",
        obligation: "OB-XOSC-PAUSE",
        evidence: Evidence::Refuses(pause, Wrong::PauseIgnored),
    },
    ContractCheck {
        id: "CHK-XOSC-WAKE-POS",
        obligation: "OB-XOSC-WAKE",
        evidence: Evidence::Keeps(wake),
    },
    ContractCheck {
        id: "CHK-XOSC-WAKE-NEG",
        obligation: "OB-XOSC-WAKE",
        evidence: Evidence::Refuses(wake, Wrong::WakesAtOnce),
    },
    ContractCheck {
        id: "CHK-XOSC-PAUSE-INVALID-POS",
        obligation: "OB-XOSC-PAUSE-INVALID",
        evidence: Evidence::Keeps(pause_invalid),
    },
    ContractCheck {
        id: "CHK-XOSC-PAUSE-INVALID-NEG",
        obligation: "OB-XOSC-PAUSE-INVALID",
        evidence: Evidence::Refuses(pause_invalid, Wrong::InvalidKeepsThePause),
    },
    ContractCheck {
        id: "CHK-XOSC-WAKE-READ-POS",
        obligation: "OB-XOSC-WAKE-READ",
        evidence: Evidence::Keeps(wake_read),
    },
    ContractCheck {
        id: "CHK-XOSC-WAKE-READ-NEG",
        obligation: "OB-XOSC-WAKE-READ",
        evidence: Evidence::Refuses(wake_read, Wrong::ReadsTheLastPause),
    },
    ContractCheck {
        id: "CHK-XOSC-COUNT-POS",
        obligation: "OB-XOSC-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-XOSC-COUNT-NEG",
        obligation: "OB-XOSC-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountWraps),
    },
    ContractCheck {
        id: "CHK-XOSC-COUNT-UNSTABLE-POS",
        obligation: "OB-XOSC-COUNT-UNSTABLE",
        evidence: Evidence::Keeps(count_unstable),
    },
    ContractCheck {
        id: "CHK-XOSC-COUNT-UNSTABLE-NEG",
        obligation: "OB-XOSC-COUNT-UNSTABLE",
        evidence: Evidence::Refuses(count_unstable, Wrong::CountWaits),
    },
    ContractCheck {
        id: "CHK-XOSC-COUNT-NEW-POS",
        obligation: "OB-XOSC-COUNT-NEW",
        evidence: Evidence::Keeps(count_new),
    },
    ContractCheck {
        id: "CHK-XOSC-COUNT-NEW-NEG",
        obligation: "OB-XOSC-COUNT-NEW",
        evidence: Evidence::Refuses(count_new, Wrong::CountKeepsRunning),
    },
    ContractCheck {
        id: "CHK-XOSC-RESET-POS",
        obligation: "OB-XOSC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-XOSC-RESET-NEG",
        obligation: "OB-XOSC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsRunning),
    },
];

/// `CTRL` with the code that starts the oscillator, and with the one that stops it.
const ON: u32 = 0x00FA_BAA0;
const OFF: u32 = 0x00D1_EAA0;

impl Port {
    fn runs(&self, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.is_running();
        held(found == wanted, || format!("{why}: it runs is {found}"))
    }

    fn flag(&mut self, bit: u32, wanted: bool, why: &str) -> Result<(), String> {
        let status = self.load(STATUS, semulith_core::env::AccessWidth::W);
        let found = status.map(|status| status as u32 & bit != 0);
        held(found == Ok(wanted), || {
            format!("{why}: STATUS is {status:x?}, bit {bit:#x}")
        })
    }

    /// Start with a delay of `delay` times 256 swings.
    fn starts(&mut self, delay: u32) -> Result<(), String> {
        self.writes(STARTUP, delay)?;
        self.writes(CTRL, ON)
    }

    /// The clock is stable at the swing `swings` from now, and at none before.
    fn is_stable_after(&mut self, swings: u64, why: &str) -> Result<(), String> {
        self.flag(STABLE, false, why)?;
        self.block.advance(swings - 1);
        self.flag(STABLE, false, why)?;
        self.block.advance(1);
        self.flag(STABLE, true, why)?;
        held(self.block.is_stable(), || format!("{why}: no clock"))
    }
}

fn alias(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).changes_single_bits()
}

/// The choice: an ordinary load.
fn alias_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_at_every_place()
}

fn narrow_write(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_a_narrow_store_whole()
}

fn narrow_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).gives_a_narrow_load_its_part()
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
    port.writes(0x0C, 0x0010_2345)?;
    port.writes(0x1C, 0x5A)?;
    port.reads(0x00, OFF, "CTRL")?;
    port.reads(0x04, 0, "STATUS")?;
    port.reads(0x08, 0x7761_6B65, "DORMANT")?;
    port.reads(0x0C, 0x0010_2345, "STARTUP")?;
    port.reads(0x1C, 0x5A, "COUNT")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.writes(CTRL, ON)?;
        port.runs(true, "0xFAB starts it")?;
        port.writes(CTRL, OFF)?;
        port.runs(false, "0xD1E stops it")?;
    }
    Ok(())
}

fn enable_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for code in [0, 0xFFF, 0xD1F, 0xFAA, 0x5E1] {
        port.writes(CTRL, OFF)?;
        port.writes(CTRL, code << 12 | 0xAA0)?;
        port.runs(true, "an invalid setting starts it")?;
    }
    Ok(())
}

/// The choice: the bits as they were written.
fn enable_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, 0x0000_0AA0)?;
    port.reads(CTRL, 0x0000_0AA0, "nothing in the field")?;
    port.writes(CTRL + 2 * PLACE, 0x00FA_B000)?;
    port.reads(CTRL, ON, "and the code set in it")
}

fn bad_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, good, bad) in [
        (CTRL, ON, 0x00FA_CAA0),
        (CTRL, OFF, 0x00D1_E000),
        (DORMANT, PAUSE, 0),
        (DORMANT, RESUME, 0x7761_6B64),
    ] {
        port.writes(offset, good)?;
        port.flag(BADWRITE, false, "a valid value")?;
        port.writes(offset, bad)?;
        port.flag(BADWRITE, true, "an invalid value")?;
        port.writes(offset, good)?;
        port.flag(BADWRITE, true, "it stays")?;
        port.writes(STATUS, BADWRITE)?;
    }
    Ok(())
}

fn flag_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DORMANT, 0)?;
    port.writes(STATUS, !BADWRITE)?;
    port.flag(BADWRITE, true, "a 0 leaves it")?;
    port.writes(STATUS, BADWRITE)?;
    port.flag(BADWRITE, false, "a 1 clears it")
}

/// The choice: at each of them.
fn flag_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for place in 0..4 {
        port.writes(DORMANT, 0)?;
        port.writes(STATUS + place * PLACE, 0)?;
        port.flag(BADWRITE, true, "a 0 leaves it")?;
        port.writes(STATUS + place * PLACE, BADWRITE)?;
        port.flag(BADWRITE, false, "a 1 clears it")?;
    }
    Ok(())
}

fn range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for range in [0xAA1, 0x000, 0xFFF] {
        port.writes(CTRL, 0x00D1_E000 | range)?;
        port.reads(CTRL, OFF, "the range cannot be changed")?;
        port.flag(3, false, "and its number is 0")?;
    }
    Ok(())
}

/// The choice: they are invalid.
fn range_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for range in [0xAA1, 0xAA2, 0xAA3] {
        port.writes(CTRL, 0x00FA_B000 | range)?;
        port.flag(BADWRITE, true, "a reserved range")?;
        port.writes(STATUS, BADWRITE)?;
    }
    Ok(())
}

fn enabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.flag(ENABLED, true, "enabled, and not stable yet")?;
    port.flag(STABLE, false, "enabled, and not stable yet")?;
    port.writes(CTRL, OFF)?;
    port.flag(ENABLED, false, "stopped")
}

/// The choice: it stays.
fn enabled_paused(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.writes(DORMANT, PAUSE)?;
    port.flag(ENABLED, true, "in a pause")
}

fn delay(wrong: Option<Wrong>) -> Result<(), String> {
    for (delay, swings) in [(1, 256), (47, 12_032), (0x3FFF, 4_194_048)] {
        let mut port = Port::started(wrong);
        port.starts(delay)?;
        port.is_stable_after(swings, "256 swings for each")?;
    }
    Ok(())
}

fn delay_x4(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(X4 | 3)?;
    port.is_stable_after(3_072, "four times 768 swings")
}

/// The choice: the swings since the start against the delay as it stands, and no effect on a stable clock.
fn delay_changed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(4)?;
    port.block.advance(300);
    port.writes(STARTUP, 2)?;
    port.is_stable_after(212, "512 swings since the start")?;
    port.writes(STARTUP, 0x3FFF)?;
    port.block.advance(1);
    port.flag(STABLE, true, "a stable clock stays")
}

/// The choice: there is none.
fn output_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    for (swings, wanted) in [(0, false), (255, false), (1, true)] {
        port.block.advance(swings);
        let found = port.block.has_output();
        held(found == wanted, || {
            format!("{swings} swings later: {found}")
        })?;
    }
    port.writes(DORMANT, PAUSE)?;
    held(!port.block.has_output(), || "a clock in a pause".to_owned())
}

/// The choice: nothing.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.block.advance(100);
    port.writes(CTRL, ON)?;
    port.writes(DORMANT, RESUME)?;
    port.is_stable_after(156, "256 swings since the first start")?;
    port.writes(CTRL, ON)?;
    port.flag(STABLE, true, "a stable clock stays")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.block.advance(256);
    port.writes(CTRL, OFF)?;
    port.flag(STABLE, false, "a stopped oscillator is not stable")?;
    port.writes(CTRL, ON)?;
    port.is_stable_after(256, "the whole delay again")
}

fn pause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.block.advance(256);
    port.writes(DORMANT, 0x636F_6D61)?;
    port.runs(false, "paused")?;
    port.flag(STABLE, false, "paused")?;
    port.writes(DORMANT, 0x7761_6B65)?;
    port.runs(true, "awake")
}

fn wake(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(2)?;
    port.block.advance(512);
    port.writes(DORMANT, PAUSE)?;
    port.block.advance(10_000);
    port.runs(false, "nothing wakes it but an interrupt")?;
    port.block.wake();
    port.runs(true, "an interrupt")?;
    port.is_stable_after(512, "the whole delay again")
}

fn pause_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    for word in [0, 0x636F_6D60, u32::MAX] {
        port.writes(DORMANT, PAUSE)?;
        port.writes(DORMANT, word)?;
        port.runs(true, "an invalid word selects WAKE")?;
        port.reads(DORMANT, RESUME, "an invalid word selects WAKE")?;
    }
    Ok(())
}

/// The choice: `WAKE`.
fn wake_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DORMANT, PAUSE)?;
    port.reads(DORMANT, PAUSE, "in the pause")?;
    port.block.wake();
    port.reads(DORMANT, RESUME, "after it")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(0)?;
    port.block.advance(1);
    port.writes(COUNT, 200)?;
    port.block.advance(50);
    port.reads(COUNT, 150, "50 swings later")?;
    port.block.advance(149);
    port.reads(COUNT, 1, "one before the end")?;
    port.block.advance(1);
    port.reads(COUNT, 0, "at the end")?;
    port.block.advance(77);
    port.reads(COUNT, 0, "it stops there")
}

/// The choice: it counts the swings, before the clock is stable too, and stands without one.
fn count_unstable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(COUNT, 100)?;
    port.block.advance(10);
    port.reads(COUNT, 100, "the oscillator is off")?;
    port.starts(1)?;
    port.block.advance(10);
    port.reads(COUNT, 90, "it swings, and is not stable yet")
}

/// The choice: the new value counts.
fn count_new(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.writes(COUNT, 100)?;
    port.block.advance(30);
    port.writes(COUNT, 20)?;
    port.reads(COUNT, 20, "a new count")?;
    port.writes(COUNT, 0)?;
    port.reads(COUNT, 0, "and none")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.runs(false, why)?;
        port.reads(CTRL, OFF, why)?;
        port.reads(STATUS, 0, why)?;
        port.reads(DORMANT, RESUME, why)?;
        port.reads(STARTUP, 0xC4, why)?;
        port.reads(COUNT, 0, why)?;
        port.starts(0x0010_0000)?;
        port.block.advance(1);
        port.writes(CTRL, 0)?;
        port.writes(COUNT, 9)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-xosc-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
