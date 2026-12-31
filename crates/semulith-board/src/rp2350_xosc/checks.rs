//! The crystal oscillator's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the RP2040
//! and the RP2350 share, and [`wrong`] has the oscillators that each break one of the contract's obligations.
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
        id: "CHK-XOSC2-MAP-POS",
        obligation: "OB-XOSC2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-XOSC2-MAP-NEG",
        obligation: "OB-XOSC2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-XOSC2-ALIAS-POS",
        obligation: "OB-XOSC2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-XOSC2-ALIAS-NEG",
        obligation: "OB-XOSC2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-XOSC2-ALIAS-READ-POS",
        obligation: "OB-XOSC2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-XOSC2-ALIAS-READ-NEG",
        obligation: "OB-XOSC2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-XOSC2-NARROW-WRITE-POS",
        obligation: "OB-XOSC2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-XOSC2-NARROW-WRITE-NEG",
        obligation: "OB-XOSC2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-XOSC2-NARROW-READ-POS",
        obligation: "OB-XOSC2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-XOSC2-NARROW-READ-NEG",
        obligation: "OB-XOSC2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-XOSC2-ACCESS-OTHER-POS",
        obligation: "OB-XOSC2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-XOSC2-ACCESS-OTHER-NEG",
        obligation: "OB-XOSC2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-XOSC2-RESERVED-POS",
        obligation: "OB-XOSC2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-XOSC2-RESERVED-NEG",
        obligation: "OB-XOSC2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-XOSC2-RESERVED-BITS-POS",
        obligation: "OB-XOSC2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-XOSC2-RESERVED-BITS-NEG",
        obligation: "OB-XOSC2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-XOSC2-READ-ONLY-POS",
        obligation: "OB-XOSC2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-XOSC2-READ-ONLY-NEG",
        obligation: "OB-XOSC2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLE-POS",
        obligation: "OB-XOSC2-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLE-NEG",
        obligation: "OB-XOSC2-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::CodesExchanged),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLE-INVALID-POS",
        obligation: "OB-XOSC2-ENABLE-INVALID",
        evidence: Evidence::Keeps(enable_invalid),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLE-INVALID-NEG",
        obligation: "OB-XOSC2-ENABLE-INVALID",
        evidence: Evidence::Refuses(enable_invalid, Wrong::InvalidStarts),
    },
    ContractCheck {
        id: "CHK-XOSC2-CTRL-READ-POS",
        obligation: "OB-XOSC2-CTRL-READ",
        evidence: Evidence::Keeps(ctrl_read),
    },
    ContractCheck {
        id: "CHK-XOSC2-CTRL-READ-NEG",
        obligation: "OB-XOSC2-CTRL-READ",
        evidence: Evidence::Refuses(ctrl_read, Wrong::CtrlReadsItsEffect),
    },
    ContractCheck {
        id: "CHK-XOSC2-BAD-WRITE-POS",
        obligation: "OB-XOSC2-BAD-WRITE",
        evidence: Evidence::Keeps(bad_write),
    },
    ContractCheck {
        id: "CHK-XOSC2-BAD-WRITE-NEG",
        obligation: "OB-XOSC2-BAD-WRITE",
        evidence: Evidence::Refuses(bad_write, Wrong::BadWriteUnnoticed),
    },
    ContractCheck {
        id: "CHK-XOSC2-FLAG-CLEAR-POS",
        obligation: "OB-XOSC2-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-XOSC2-FLAG-CLEAR-NEG",
        obligation: "OB-XOSC2-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-XOSC2-FLAG-PLACE-POS",
        obligation: "OB-XOSC2-FLAG-PLACE",
        evidence: Evidence::Keeps(flag_place),
    },
    ContractCheck {
        id: "CHK-XOSC2-FLAG-PLACE-NEG",
        obligation: "OB-XOSC2-FLAG-PLACE",
        evidence: Evidence::Refuses(flag_place, Wrong::OnePlaceClears),
    },
    ContractCheck {
        id: "CHK-XOSC2-RANGE-POS",
        obligation: "OB-XOSC2-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-XOSC2-RANGE-NEG",
        obligation: "OB-XOSC2-RANGE",
        evidence: Evidence::Refuses(range, Wrong::RangeNotShown),
    },
    ContractCheck {
        id: "CHK-XOSC2-RANGE-INVALID-POS",
        obligation: "OB-XOSC2-RANGE-INVALID",
        evidence: Evidence::Keeps(range_invalid),
    },
    ContractCheck {
        id: "CHK-XOSC2-RANGE-INVALID-NEG",
        obligation: "OB-XOSC2-RANGE-INVALID",
        evidence: Evidence::Refuses(range_invalid, Wrong::InvalidRangeIsTaken),
    },
    ContractCheck {
        id: "CHK-XOSC2-RANGE-START-POS",
        obligation: "OB-XOSC2-RANGE-START",
        evidence: Evidence::Keeps(range_start),
    },
    ContractCheck {
        id: "CHK-XOSC2-RANGE-START-NEG",
        obligation: "OB-XOSC2-RANGE-START",
        evidence: Evidence::Refuses(range_start, Wrong::StartsInTheLastRange),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLED-POS",
        obligation: "OB-XOSC2-ENABLED",
        evidence: Evidence::Keeps(enabled),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLED-NEG",
        obligation: "OB-XOSC2-ENABLED",
        evidence: Evidence::Refuses(enabled, Wrong::EnabledMeansStable),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLED-PAUSED-POS",
        obligation: "OB-XOSC2-ENABLED-PAUSED",
        evidence: Evidence::Keeps(enabled_paused),
    },
    ContractCheck {
        id: "CHK-XOSC2-ENABLED-PAUSED-NEG",
        obligation: "OB-XOSC2-ENABLED-PAUSED",
        evidence: Evidence::Refuses(enabled_paused, Wrong::EnabledFallsInAPause),
    },
    ContractCheck {
        id: "CHK-XOSC2-DELAY-POS",
        obligation: "OB-XOSC2-DELAY",
        evidence: Evidence::Keeps(delay),
    },
    ContractCheck {
        id: "CHK-XOSC2-DELAY-NEG",
        obligation: "OB-XOSC2-DELAY",
        evidence: Evidence::Refuses(delay, Wrong::DelayTooShort),
    },
    ContractCheck {
        id: "CHK-XOSC2-DELAY-X4-POS",
        obligation: "OB-XOSC2-DELAY-X4",
        evidence: Evidence::Keeps(delay_x4),
    },
    ContractCheck {
        id: "CHK-XOSC2-DELAY-X4-NEG",
        obligation: "OB-XOSC2-DELAY-X4",
        evidence: Evidence::Refuses(delay_x4, Wrong::FactorIgnored),
    },
    ContractCheck {
        id: "CHK-XOSC2-DELAY-CHANGED-POS",
        obligation: "OB-XOSC2-DELAY-CHANGED",
        evidence: Evidence::Keeps(delay_changed),
    },
    ContractCheck {
        id: "CHK-XOSC2-DELAY-CHANGED-NEG",
        obligation: "OB-XOSC2-DELAY-CHANGED",
        evidence: Evidence::Refuses(delay_changed, Wrong::DelayTakenAtTheStart),
    },
    ContractCheck {
        id: "CHK-XOSC2-OUTPUT-EARLY-POS",
        obligation: "OB-XOSC2-OUTPUT-EARLY",
        evidence: Evidence::Keeps(output_early),
    },
    ContractCheck {
        id: "CHK-XOSC2-OUTPUT-EARLY-NEG",
        obligation: "OB-XOSC2-OUTPUT-EARLY",
        evidence: Evidence::Refuses(output_early, Wrong::ComesOutAtOnce),
    },
    ContractCheck {
        id: "CHK-XOSC2-START-AGAIN-POS",
        obligation: "OB-XOSC2-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-XOSC2-START-AGAIN-NEG",
        obligation: "OB-XOSC2-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::EachStartBeginsAgain),
    },
    ContractCheck {
        id: "CHK-XOSC2-STOP-POS",
        obligation: "OB-XOSC2-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-XOSC2-STOP-NEG",
        obligation: "OB-XOSC2-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StaysStable),
    },
    ContractCheck {
        id: "CHK-XOSC2-PAUSE-POS",
        obligation: "OB-XOSC2-PAUSE",
        evidence: Evidence::Keeps(pause),
    },
    ContractCheck {
        id: "CHK-XOSC2-PAUSE-NEG",
        obligation: "OB-XOSC2-PAUSE",
        evidence: Evidence::Refuses(pause, Wrong::PauseIgnored),
    },
    ContractCheck {
        id: "CHK-XOSC2-WAKE-POS",
        obligation: "OB-XOSC2-WAKE",
        evidence: Evidence::Keeps(wake),
    },
    ContractCheck {
        id: "CHK-XOSC2-WAKE-NEG",
        obligation: "OB-XOSC2-WAKE",
        evidence: Evidence::Refuses(wake, Wrong::WakesAtOnce),
    },
    ContractCheck {
        id: "CHK-XOSC2-PAUSE-INVALID-POS",
        obligation: "OB-XOSC2-PAUSE-INVALID",
        evidence: Evidence::Keeps(pause_invalid),
    },
    ContractCheck {
        id: "CHK-XOSC2-PAUSE-INVALID-NEG",
        obligation: "OB-XOSC2-PAUSE-INVALID",
        evidence: Evidence::Refuses(pause_invalid, Wrong::InvalidKeepsThePause),
    },
    ContractCheck {
        id: "CHK-XOSC2-WAKE-READ-POS",
        obligation: "OB-XOSC2-WAKE-READ",
        evidence: Evidence::Keeps(wake_read),
    },
    ContractCheck {
        id: "CHK-XOSC2-WAKE-READ-NEG",
        obligation: "OB-XOSC2-WAKE-READ",
        evidence: Evidence::Refuses(wake_read, Wrong::ReadsTheLastPause),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-POS",
        obligation: "OB-XOSC2-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-NEG",
        obligation: "OB-XOSC2-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountIsOneLonger),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-READ-POS",
        obligation: "OB-XOSC2-COUNT-READ",
        evidence: Evidence::Keeps(count_read),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-READ-NEG",
        obligation: "OB-XOSC2-COUNT-READ",
        evidence: Evidence::Refuses(count_read, Wrong::CountReadsTheNumber),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-LEAST-POS",
        obligation: "OB-XOSC2-COUNT-LEAST",
        evidence: Evidence::Keeps(count_least),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-LEAST-NEG",
        obligation: "OB-XOSC2-COUNT-LEAST",
        evidence: Evidence::Refuses(count_least, Wrong::SmallCountsAreTaken),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-UNSTABLE-POS",
        obligation: "OB-XOSC2-COUNT-UNSTABLE",
        evidence: Evidence::Keeps(count_unstable),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-UNSTABLE-NEG",
        obligation: "OB-XOSC2-COUNT-UNSTABLE",
        evidence: Evidence::Refuses(count_unstable, Wrong::CountWaits),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-NEW-POS",
        obligation: "OB-XOSC2-COUNT-NEW",
        evidence: Evidence::Keeps(count_new),
    },
    ContractCheck {
        id: "CHK-XOSC2-COUNT-NEW-NEG",
        obligation: "OB-XOSC2-COUNT-NEW",
        evidence: Evidence::Refuses(count_new, Wrong::CountKeepsRunning),
    },
    ContractCheck {
        id: "CHK-XOSC2-RESET-POS",
        obligation: "OB-XOSC2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-XOSC2-RESET-NEG",
        obligation: "OB-XOSC2-RESET",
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
    port.writes(0x10, 0x5A)?;
    port.reads(0x00, OFF, "CTRL")?;
    port.reads(0x04, 0, "STATUS")?;
    port.reads(0x08, 0x7761_6B65, "DORMANT")?;
    port.reads(0x0C, 0x0010_2345, "STARTUP")?;
    port.reads(0x10, 1, "COUNT")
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
    for (code, is_on) in [(OFF, false), (ON, true)] {
        for invalid in [0, 0xFFF, 0xD1F, 0xFAA, 0xFBF] {
            port.writes(CTRL, code)?;
            port.writes(CTRL, invalid << 12 | 0xAA0)?;
            port.runs(is_on, "a code that is not known leaves it")?;
            port.flag(ENABLED, is_on, "a code that is not known leaves it")?;
        }
    }
    Ok(())
}

/// The choice: the bits as they were written.
fn ctrl_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, 0x0000_0AA0)?;
    port.reads(CTRL, 0x0000_0AA0, "nothing in the field")?;
    port.writes(CTRL + 2 * PLACE, 0x00FA_B000)?;
    port.reads(CTRL, ON, "and the code set in it")?;
    port.writes(CTRL, 0x00D1_E123)?;
    port.reads(CTRL, 0x00D1_E123, "a range that is not known")
}

fn bad_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, good, bad) in [
        (CTRL, ON, 0x00FA_CAA0),
        (CTRL, OFF | 3, 0x00D1_EAA4),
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
    for number in [1, 3, 2, 0] {
        port.writes(CTRL, OFF | number)?;
        port.reads(CTRL, OFF | number, "the code of a range")?;
        port.reads(STATUS, number, "and its number")?;
    }
    Ok(())
}

fn range_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for number in [2, 1] {
        port.writes(CTRL, OFF | number)?;
        for invalid in [0x000, 0xFFF, 0xAA4, 0xA9F] {
            port.writes(CTRL, 0x00D1_E000 | invalid)?;
            port.reads(
                STATUS,
                BADWRITE | number,
                "a range that is not known leaves it",
            )?;
        }
        port.writes(STATUS, BADWRITE)?;
    }
    Ok(())
}

/// The choice: the first one.
fn range_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(CTRL, OFF, "after a power-up")?;
    port.reads(STATUS, 0, "after a power-up")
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
    port.runs(false, "nothing wakes it but an event")?;
    port.block.wake();
    port.runs(true, "an event")?;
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
    for (value, swings) in [(200, 200), (0xFFFF_FFFF, 65_535)] {
        let mut port = Port::started(wrong);
        port.starts(0)?;
        port.block.advance(1);
        port.writes(COUNT, value)?;
        port.block.advance(swings - 1);
        port.reads(COUNT, 1, "one before the end")?;
        port.block.advance(1);
        port.reads(COUNT, 0, "at the end")?;
        port.block.advance(77);
        port.reads(COUNT, 0, "it stops there")?;
    }
    Ok(())
}

fn count_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(0)?;
    port.reads(COUNT, 0, "it stands")?;
    port.writes(COUNT, 500)?;
    for _ in 0..4 {
        port.reads(COUNT, 1, "it runs")?;
        port.block.advance(100);
    }
    Ok(())
}

fn count_least(wrong: Option<Wrong>) -> Result<(), String> {
    for value in [1, 2, 3, 4] {
        let mut port = Port::started(wrong);
        port.starts(0)?;
        port.writes(COUNT, value)?;
        port.block.advance(3);
        port.reads(COUNT, 1, "three swings are too few")?;
        port.block.advance(1);
        port.reads(COUNT, 0, "four are enough")?;
    }
    Ok(())
}

/// The choice: it counts the swings, before the clock is stable too, and stands without one.
fn count_unstable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(COUNT, 100)?;
    port.block.advance(200);
    port.reads(COUNT, 1, "the oscillator is off")?;
    port.starts(1)?;
    port.block.advance(99);
    port.reads(COUNT, 1, "it swings, and is not stable yet")?;
    port.block.advance(1);
    port.reads(COUNT, 0, "a hundred swings")
}

/// The choice: the new value counts, and 0 ends it.
fn count_new(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(1)?;
    port.writes(COUNT, 100)?;
    port.block.advance(30);
    port.writes(COUNT, 20)?;
    port.block.advance(20);
    port.reads(COUNT, 0, "a new count")?;
    port.writes(COUNT, 100)?;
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
        include_str!("../../../../profiles/rp2350-xosc-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
