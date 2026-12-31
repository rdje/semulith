//! The ring oscillator's contract checks, realized (`MCU-RP2350.2`).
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
use semulith_core::env::AccessWidth::W;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-ROSC-MAP-POS",
        obligation: "OB-ROSC-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-ROSC-MAP-NEG",
        obligation: "OB-ROSC-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-ROSC-ALIAS-POS",
        obligation: "OB-ROSC-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-ROSC-ALIAS-NEG",
        obligation: "OB-ROSC-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-ROSC-ALIAS-READ-POS",
        obligation: "OB-ROSC-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-ROSC-ALIAS-READ-NEG",
        obligation: "OB-ROSC-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-ROSC-NARROW-WRITE-POS",
        obligation: "OB-ROSC-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-ROSC-NARROW-WRITE-NEG",
        obligation: "OB-ROSC-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-ROSC-NARROW-READ-POS",
        obligation: "OB-ROSC-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-ROSC-NARROW-READ-NEG",
        obligation: "OB-ROSC-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-ROSC-ACCESS-OTHER-POS",
        obligation: "OB-ROSC-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-ROSC-ACCESS-OTHER-NEG",
        obligation: "OB-ROSC-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-ROSC-RESERVED-POS",
        obligation: "OB-ROSC-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-ROSC-RESERVED-NEG",
        obligation: "OB-ROSC-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-ROSC-RESERVED-BITS-POS",
        obligation: "OB-ROSC-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-ROSC-RESERVED-BITS-NEG",
        obligation: "OB-ROSC-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-ROSC-READ-ONLY-POS",
        obligation: "OB-ROSC-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-ROSC-READ-ONLY-NEG",
        obligation: "OB-ROSC-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-ROSC-ENABLE-POS",
        obligation: "OB-ROSC-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-ROSC-ENABLE-NEG",
        obligation: "OB-ROSC-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::CodesExchanged),
    },
    ContractCheck {
        id: "CHK-ROSC-ENABLE-INVALID-POS",
        obligation: "OB-ROSC-ENABLE-INVALID",
        evidence: Evidence::Keeps(enable_invalid),
    },
    ContractCheck {
        id: "CHK-ROSC-ENABLE-INVALID-NEG",
        obligation: "OB-ROSC-ENABLE-INVALID",
        evidence: Evidence::Refuses(enable_invalid, Wrong::InvalidStops),
    },
    ContractCheck {
        id: "CHK-ROSC-CTRL-READ-POS",
        obligation: "OB-ROSC-CTRL-READ",
        evidence: Evidence::Keeps(ctrl_read),
    },
    ContractCheck {
        id: "CHK-ROSC-CTRL-READ-NEG",
        obligation: "OB-ROSC-CTRL-READ",
        evidence: Evidence::Refuses(ctrl_read, Wrong::CtrlReadsItsEffect),
    },
    ContractCheck {
        id: "CHK-ROSC-BAD-WRITE-POS",
        obligation: "OB-ROSC-BAD-WRITE",
        evidence: Evidence::Keeps(bad_write),
    },
    ContractCheck {
        id: "CHK-ROSC-BAD-WRITE-NEG",
        obligation: "OB-ROSC-BAD-WRITE",
        evidence: Evidence::Refuses(bad_write, Wrong::BadWriteUnnoticed),
    },
    ContractCheck {
        id: "CHK-ROSC-RANGE-RESET-POS",
        obligation: "OB-ROSC-RANGE-RESET",
        evidence: Evidence::Keeps(range_reset),
    },
    ContractCheck {
        id: "CHK-ROSC-RANGE-RESET-NEG",
        obligation: "OB-ROSC-RANGE-RESET",
        evidence: Evidence::Refuses(range_reset, Wrong::UnsetRangeIsBad),
    },
    ContractCheck {
        id: "CHK-ROSC-FLAG-CLEAR-POS",
        obligation: "OB-ROSC-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-ROSC-FLAG-CLEAR-NEG",
        obligation: "OB-ROSC-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-ROSC-FLAG-PLACE-POS",
        obligation: "OB-ROSC-FLAG-PLACE",
        evidence: Evidence::Keeps(flag_place),
    },
    ContractCheck {
        id: "CHK-ROSC-FLAG-PLACE-NEG",
        obligation: "OB-ROSC-FLAG-PLACE",
        evidence: Evidence::Refuses(flag_place, Wrong::OnePlaceClears),
    },
    ContractCheck {
        id: "CHK-ROSC-RING-RATE-POS",
        obligation: "OB-ROSC-RING-RATE",
        evidence: Evidence::Keeps(ring_rate),
    },
    ContractCheck {
        id: "CHK-ROSC-RING-RATE-NEG",
        obligation: "OB-ROSC-RING-RATE",
        evidence: Evidence::Refuses(ring_rate, Wrong::RingIsFixed),
    },
    ContractCheck {
        id: "CHK-ROSC-RANGE-POS",
        obligation: "OB-ROSC-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-ROSC-RANGE-NEG",
        obligation: "OB-ROSC-RANGE",
        evidence: Evidence::Refuses(range, Wrong::HighAndTooHighExchanged),
    },
    ContractCheck {
        id: "CHK-ROSC-RANGE-INVALID-POS",
        obligation: "OB-ROSC-RANGE-INVALID",
        evidence: Evidence::Keeps(range_invalid),
    },
    ContractCheck {
        id: "CHK-ROSC-RANGE-INVALID-NEG",
        obligation: "OB-ROSC-RANGE-INVALID",
        evidence: Evidence::Refuses(range_invalid, Wrong::UnknownRangeIsMedium),
    },
    ContractCheck {
        id: "CHK-ROSC-DRIVE-POS",
        obligation: "OB-ROSC-DRIVE",
        evidence: Evidence::Keeps(drive),
    },
    ContractCheck {
        id: "CHK-ROSC-DRIVE-NEG",
        obligation: "OB-ROSC-DRIVE",
        evidence: Evidence::Refuses(drive, Wrong::DriveSlows),
    },
    ContractCheck {
        id: "CHK-ROSC-DRIVE-CURVE-POS",
        obligation: "OB-ROSC-DRIVE-CURVE",
        evidence: Evidence::Keeps(drive_curve),
    },
    ContractCheck {
        id: "CHK-ROSC-DRIVE-CURVE-NEG",
        obligation: "OB-ROSC-DRIVE-CURVE",
        evidence: Evidence::Refuses(drive_curve, Wrong::HalfTheDelayIsFixed),
    },
    ContractCheck {
        id: "CHK-ROSC-DRIVE-OUTSIDE-POS",
        obligation: "OB-ROSC-DRIVE-OUTSIDE",
        evidence: Evidence::Keeps(drive_outside),
    },
    ContractCheck {
        id: "CHK-ROSC-DRIVE-OUTSIDE-NEG",
        obligation: "OB-ROSC-DRIVE-OUTSIDE",
        evidence: Evidence::Refuses(drive_outside, Wrong::AllStagesCount),
    },
    ContractCheck {
        id: "CHK-ROSC-PASSWORD-POS",
        obligation: "OB-ROSC-PASSWORD",
        evidence: Evidence::Keeps(password),
    },
    ContractCheck {
        id: "CHK-ROSC-PASSWORD-NEG",
        obligation: "OB-ROSC-PASSWORD",
        evidence: Evidence::Refuses(password, Wrong::AnyWordApplies),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-DRIVES-POS",
        obligation: "OB-ROSC-RANDOM-DRIVES",
        evidence: Evidence::Keeps(random_drives),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-DRIVES-NEG",
        obligation: "OB-ROSC-RANDOM-DRIVES",
        evidence: Evidence::Refuses(random_drives, Wrong::RandomIgnored),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-DRIVE-POS",
        obligation: "OB-ROSC-RANDOM-DRIVE",
        evidence: Evidence::Keeps(random_drive),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-DRIVE-NEG",
        obligation: "OB-ROSC-RANDOM-DRIVE",
        evidence: Evidence::Refuses(random_drive, Wrong::RandomIsTheFastest),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-WORD-POS",
        obligation: "OB-ROSC-RANDOM-WORD",
        evidence: Evidence::Keeps(random_word),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-WORD-NEG",
        obligation: "OB-ROSC-RANDOM-WORD",
        evidence: Evidence::Refuses(random_word, Wrong::RandomNeedsTheWord),
    },
    ContractCheck {
        id: "CHK-ROSC-SEED-POS",
        obligation: "OB-ROSC-SEED",
        evidence: Evidence::Keeps(seed),
    },
    ContractCheck {
        id: "CHK-ROSC-SEED-NEG",
        obligation: "OB-ROSC-SEED",
        evidence: Evidence::Refuses(seed, Wrong::SeedIsLost),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-POS",
        obligation: "OB-ROSC-DIV",
        evidence: Evidence::Keeps(div),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-NEG",
        obligation: "OB-ROSC-DIV",
        evidence: Evidence::Refuses(div, Wrong::NoDividerIsOne),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-INVALID-POS",
        obligation: "OB-ROSC-DIV-INVALID",
        evidence: Evidence::Keeps(div_invalid),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-INVALID-NEG",
        obligation: "OB-ROSC-DIV-INVALID",
        evidence: Evidence::Refuses(div_invalid, Wrong::InvalidDividerIsOne),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-START-POS",
        obligation: "OB-ROSC-DIV-START",
        evidence: Evidence::Keeps(div_start),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-START-NEG",
        obligation: "OB-ROSC-DIV-START",
        evidence: Evidence::Refuses(div_start, Wrong::DividerStartsAt32),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-READ-POS",
        obligation: "OB-ROSC-DIV-READ",
        evidence: Evidence::Keeps(div_read),
    },
    ContractCheck {
        id: "CHK-ROSC-DIV-READ-NEG",
        obligation: "OB-ROSC-DIV-READ",
        evidence: Evidence::Refuses(div_read, Wrong::DivReadsTheNumber),
    },
    ContractCheck {
        id: "CHK-ROSC-PHASE-POS",
        obligation: "OB-ROSC-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-ROSC-PHASE-NEG",
        obligation: "OB-ROSC-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::SecondOutputAlwaysOn),
    },
    ContractCheck {
        id: "CHK-ROSC-RUNNING-POS",
        obligation: "OB-ROSC-RUNNING",
        evidence: Evidence::Keeps(running),
    },
    ContractCheck {
        id: "CHK-ROSC-RUNNING-NEG",
        obligation: "OB-ROSC-RUNNING",
        evidence: Evidence::Refuses(running, Wrong::DividerNeverRuns),
    },
    ContractCheck {
        id: "CHK-ROSC-START-DELAY-POS",
        obligation: "OB-ROSC-START-DELAY",
        evidence: Evidence::Keeps(start_delay),
    },
    ContractCheck {
        id: "CHK-ROSC-START-DELAY-NEG",
        obligation: "OB-ROSC-START-DELAY",
        evidence: Evidence::Refuses(start_delay, Wrong::StableLater),
    },
    ContractCheck {
        id: "CHK-ROSC-ENABLED-PAUSED-POS",
        obligation: "OB-ROSC-ENABLED-PAUSED",
        evidence: Evidence::Keeps(enabled_paused),
    },
    ContractCheck {
        id: "CHK-ROSC-ENABLED-PAUSED-NEG",
        obligation: "OB-ROSC-ENABLED-PAUSED",
        evidence: Evidence::Refuses(enabled_paused, Wrong::EnabledFallsInAPause),
    },
    ContractCheck {
        id: "CHK-ROSC-PAUSE-POS",
        obligation: "OB-ROSC-PAUSE",
        evidence: Evidence::Keeps(pause),
    },
    ContractCheck {
        id: "CHK-ROSC-PAUSE-NEG",
        obligation: "OB-ROSC-PAUSE",
        evidence: Evidence::Refuses(pause, Wrong::PauseIgnored),
    },
    ContractCheck {
        id: "CHK-ROSC-WAKE-POS",
        obligation: "OB-ROSC-WAKE",
        evidence: Evidence::Keeps(wake),
    },
    ContractCheck {
        id: "CHK-ROSC-WAKE-NEG",
        obligation: "OB-ROSC-WAKE",
        evidence: Evidence::Refuses(wake, Wrong::NeverWakes),
    },
    ContractCheck {
        id: "CHK-ROSC-PAUSE-INVALID-POS",
        obligation: "OB-ROSC-PAUSE-INVALID",
        evidence: Evidence::Keeps(pause_invalid),
    },
    ContractCheck {
        id: "CHK-ROSC-PAUSE-INVALID-NEG",
        obligation: "OB-ROSC-PAUSE-INVALID",
        evidence: Evidence::Refuses(pause_invalid, Wrong::InvalidKeepsThePause),
    },
    ContractCheck {
        id: "CHK-ROSC-WAKE-READ-POS",
        obligation: "OB-ROSC-WAKE-READ",
        evidence: Evidence::Keeps(wake_read),
    },
    ContractCheck {
        id: "CHK-ROSC-WAKE-READ-NEG",
        obligation: "OB-ROSC-WAKE-READ",
        evidence: Evidence::Refuses(wake_read, Wrong::ReadsTheLastPause),
    },
    ContractCheck {
        id: "CHK-ROSC-PAUSE-KEEPS-POS",
        obligation: "OB-ROSC-PAUSE-KEEPS",
        evidence: Evidence::Keeps(pause_keeps),
    },
    ContractCheck {
        id: "CHK-ROSC-PAUSE-KEEPS-NEG",
        obligation: "OB-ROSC-PAUSE-KEEPS",
        evidence: Evidence::Refuses(pause_keeps, Wrong::ForgetsInAPause),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-POS",
        obligation: "OB-ROSC-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-NEG",
        obligation: "OB-ROSC-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountWraps),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-RATE-POS",
        obligation: "OB-ROSC-COUNT-RATE",
        evidence: Evidence::Keeps(count_rate),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-RATE-NEG",
        obligation: "OB-ROSC-COUNT-RATE",
        evidence: Evidence::Refuses(count_rate, Wrong::CountsTheRing),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-STOPPED-POS",
        obligation: "OB-ROSC-COUNT-STOPPED",
        evidence: Evidence::Keeps(count_stopped),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-STOPPED-NEG",
        obligation: "OB-ROSC-COUNT-STOPPED",
        evidence: Evidence::Refuses(count_stopped, Wrong::CountsWithoutAClock),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-NEW-POS",
        obligation: "OB-ROSC-COUNT-NEW",
        evidence: Evidence::Keeps(count_new),
    },
    ContractCheck {
        id: "CHK-ROSC-COUNT-NEW-NEG",
        obligation: "OB-ROSC-COUNT-NEW",
        evidence: Evidence::Refuses(count_new, Wrong::CountKeepsRunning),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-POS",
        obligation: "OB-ROSC-RANDOM",
        evidence: Evidence::Keeps(random),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-NEG",
        obligation: "OB-ROSC-RANDOM",
        evidence: Evidence::Refuses(random, Wrong::AlwaysOne),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-SEQUENCE-POS",
        obligation: "OB-ROSC-RANDOM-SEQUENCE",
        evidence: Evidence::Keeps(random_sequence),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-SEQUENCE-NEG",
        obligation: "OB-ROSC-RANDOM-SEQUENCE",
        evidence: Evidence::Refuses(random_sequence, Wrong::TimeMovesTheSequence),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-STOPPED-POS",
        obligation: "OB-ROSC-RANDOM-STOPPED",
        evidence: Evidence::Keeps(random_stopped),
    },
    ContractCheck {
        id: "CHK-ROSC-RANDOM-STOPPED-NEG",
        obligation: "OB-ROSC-RANDOM-STOPPED",
        evidence: Evidence::Refuses(random_stopped, Wrong::ChangesWithoutAClock),
    },
    ContractCheck {
        id: "CHK-ROSC-RESET-POS",
        obligation: "OB-ROSC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-ROSC-RESET-NEG",
        obligation: "OB-ROSC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsOff),
    },
];

/// A ring of 88 MHz, whose eighth is the nominal 11 MHz.
pub(super) const RING: u64 = 88_000_000;
/// The clock of the chip after a power-up: two stages of a random drive, which take 45 parts instead of 96.
const FIRST: u64 = RING * 768 / (666 * 8);

/// `CTRL` with the code that starts the oscillator and eight stages, and with the one that stops it.
const ON: u32 = 0x00FA_BFA4;
const OFF: u32 = 0x00D1_EFA4;

impl Port {
    fn gives(&self, wanted: Option<u64>, why: &str) -> Result<(), String> {
        let found = self.block.output();
        held(found == wanted, || {
            format!("{why}: {found:?} Hz, not {wanted:?}")
        })
    }

    /// The clock stands or not.
    fn runs(&self, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.output();
        held(found.is_some() == wanted, || format!("{why}: {found:?} Hz"))
    }

    fn flags(&mut self, bits: u32, wanted: u32, why: &str) -> Result<(), String> {
        let status = self.load(STATUS, W);
        let found = status.map(|status| status as u32 & bits);
        held(found == Ok(wanted), || {
            format!("{why}: STATUS is {status:x?}, the bits {bits:#x} are not {wanted:#x}")
        })
    }

    /// A port whose divider divides by 1, and with no random drive, so that its clock is the ring's.
    fn undivided(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.writes(DIV, 0xAA01)?;
        port.writes(FREQA, 0x9696_0000)?;
        Ok(port)
    }

    /// The next `n` random bits, the first one highest.
    fn random(&mut self, n: u32) -> u64 {
        (0..n).fold(0, |bits, _| bits << 1 | self.load(RANDOMBIT, W).unwrap())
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
    port.writes(0x04, 0x9696_1234)?;
    port.writes(0x08, 0x9696_4321)?;
    port.writes(0x0C, 0x1234_5678)?;
    port.writes(0x14, 0xAA05)?;
    port.writes(0x18, 0xAAA)?;
    port.writes(0x24, 0x5A5A)?;
    port.reads(0x00, 0x00FA_BAA0, "CTRL")?;
    port.reads(0x04, 0x9696_1234, "FREQA")?;
    port.reads(0x08, 0x9696_4321, "FREQB")?;
    port.reads(0x0C, 0x1234_5678, "RANDOM")?;
    port.reads(0x10, 0x7761_6B65, "DORMANT")?;
    port.reads(0x14, 0xAA05, "DIV")?;
    port.reads(0x18, 0xAAA, "PHASE")?;
    port.reads(0x1C, 0x8001_1000, "STATUS")?;
    port.reads(0x20, 1, "RANDOMBIT")?;
    port.reads(0x24, 0x5A5A, "COUNT")?;
    // Two registers that are alike to a reader: only the stages 0 to 3 are in the ring now.
    port.writes(0x00, 0x00FA_BFA7)?;
    port.writes(0x14, 0xAA01)?;
    port.writes(0x04, 0x9696_0000)?;
    port.gives(Some(176_000_000), "FREQB does not drive them")?;
    port.writes(0x04, 0x9696_3333)?;
    port.gives(Some(528_000_000), "FREQA does")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.writes(CTRL, OFF)?;
        port.runs(false, "0xD1E stops it")?;
        port.writes(CTRL, ON)?;
        port.runs(true, "0xFAB starts it")?;
    }
    Ok(())
}

fn enable_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for code in [0, 0xFFF, 0xD1F, 0xFAA, 0x5E1] {
        port.writes(CTRL, OFF)?;
        port.writes(CTRL, code << 12 | LOW)?;
        port.runs(true, "an invalid setting starts it")?;
    }
    Ok(())
}

/// The choice: the bits as they were written.
fn ctrl_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, 0xFF12_3456)?;
    port.reads(CTRL, 0x0012_3456, "neither field is valid")
}

fn bad_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, good, bad) in [
        (CTRL, ON, 0x00FA_CFA4),
        (CTRL, OFF, 0x00D1_E000),
        (CTRL, 0x00FA_BFA7, 0x00FA_BFA8),
        (FREQA, 0x9696_7777, 0x9695_0000),
        (FREQB, 0x9696_0000, 0x0000_0000),
        (DORMANT, RESUME, 0x7761_6B64),
        (DIV, 0xAA00, 0xAA80),
        (DIV, 0xAA7F, 0x0010),
        (PHASE, 0xAA0, 0xAB0),
    ] {
        port.writes(offset, good)?;
        port.flags(BADWRITE, 0, "a valid value")?;
        port.writes(offset, bad)?;
        port.flags(BADWRITE, BADWRITE, "an invalid value")?;
        port.writes(offset, good)?;
        port.flags(BADWRITE, BADWRITE, "it stays")?;
        port.writes(STATUS, BADWRITE)?;
    }
    Ok(())
}

/// The choice: it is as good as one of the four.
fn range_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, 0x00FA_BAA0)?;
    port.flags(BADWRITE, 0, "the range after a reset")?;
    port.writes(CTRL, 0x00FA_BAA1)?;
    port.flags(BADWRITE, BADWRITE, "the next one")
}

fn flag_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DIV, 0)?;
    port.writes(STATUS, !BADWRITE)?;
    port.flags(BADWRITE, BADWRITE, "a 0 leaves it")?;
    port.writes(STATUS, BADWRITE)?;
    port.flags(BADWRITE, 0, "a 1 clears it")
}

/// The choice: at each of them.
fn flag_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for place in 0..4 {
        port.writes(DIV, 0)?;
        port.writes(STATUS + place * PLACE, 0)?;
        port.flags(BADWRITE, BADWRITE, "a 0 leaves it")?;
        port.writes(STATUS + place * PLACE, BADWRITE)?;
        port.flags(BADWRITE, 0, "a 1 clears it")?;
    }
    Ok(())
}

/// The choice: what the board says.
fn ring_rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (ring, wanted) in [
        (RING, 11_000_000),
        (36_800_000, 4_600_000),
        (156_800_000, 19_600_000),
    ] {
        let mut port = Port::with_ring(wrong, ring);
        port.writes(FREQA, 0x9696_0000)?;
        port.gives(Some(wanted), "an eighth of the ring")?;
    }
    Ok(())
}

fn range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for (range, hz) in [
        (0xFA4, 88_000_000),
        (0xFA5, 117_333_333),
        (0xFA7, 176_000_000),
        (0xFA6, 352_000_000),
    ] {
        port.writes(CTRL, 0x00FA_B000 | range)?;
        port.gives(Some(hz), &format!("the range {range:#x}"))?;
    }
    Ok(())
}

/// The choice: eight stages.
fn range_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for range in [0xAA0, 0x000, 0xFA0, 0xFFF] {
        port.writes(CTRL, 0x00FA_B000 | range)?;
        port.gives(Some(RING), &format!("the range {range:#x}"))?;
    }
    Ok(())
}

fn drive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    let mut last = RING;
    for (offset, drives) in [
        (FREQA, 0x0001),
        (FREQA, 0x0011),
        (FREQA, 0x7711),
        (FREQB, 0x4000),
        (FREQB, 0x5000),
        (FREQB, 0x7777),
    ] {
        port.writes(offset, 0x9696_0000 | drives)?;
        let hz = port.block.output().unwrap_or(0);
        held(hz > last, || format!("{drives:#x}: {hz} Hz after {last}"))?;
        last = hz;
    }
    Ok(())
}

/// The choice: 96 parts without a bit, then 48, 32 and 24.
fn drive_curve(wrong: Option<Wrong>) -> Result<(), String> {
    for (drives, hz) in [
        (0x0000, 88_000_000),
        (0x1111, 176_000_000),
        (0x2222, 176_000_000),
        (0x3333, 264_000_000),
        (0x5555, 264_000_000),
        (0x7777, 352_000_000),
    ] {
        let mut port = Port::undivided(wrong)?;
        port.writes(FREQA, 0x9696_0000 | drives)?;
        port.writes(FREQB, 0x9696_0000 | drives)?;
        port.gives(Some(hz), &format!("every drive {drives:#x}"))?;
    }
    Ok(())
}

fn drive_outside(wrong: Option<Wrong>) -> Result<(), String> {
    for (range, freqa, freqb, hz) in [
        (MEDIUM, 0x0000, 0x7700, 117_333_333),
        (HIGH, 0x0000, 0x7777, 176_000_000),
        (TOO_HIGH, 0x7700, 0x7777, 352_000_000),
    ] {
        let mut port = Port::undivided(wrong)?;
        port.writes(CTRL, 0x00FA_B000 | range)?;
        port.writes(FREQA, 0x9696_0000 | freqa)?;
        port.writes(FREQB, 0x9696_0000 | freqb)?;
        port.gives(Some(hz), "stages outside of the ring")?;
    }
    Ok(())
}

fn password(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for offset in [FREQA, FREQB] {
        port.writes(offset, 0x9696_7777)?;
        let hz = port.block.output();
        held(hz > Some(RING), || format!("with the word: {hz:?} Hz"))?;
        for word in [0x0000_7777, 0x9697_7777] {
            port.writes(offset, word)?;
            port.gives(Some(RING), "without the word every drive is 0")?;
        }
    }
    Ok(())
}

fn random_drives(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    let mut both = 0;
    for (drives, most) in [(0x08, 112), (0x80, 112), (0x88, 122)] {
        port.writes(FREQA, 0x9696_0000 | drives)?;
        let hz = port.block.output().unwrap_or(0);
        held(hz > RING && hz <= RING * most / 100, || {
            format!("{drives:#x}: {hz} Hz")
        })?;
        held(hz > both || most == 112, || {
            format!("both: {hz} Hz, and one: {both}")
        })?;
        both = hz;
    }
    for range in [MEDIUM, HIGH, TOO_HIGH] {
        port.writes(CTRL, START << 12 | range)?;
        port.writes(FREQA, 0x9696_0000)?;
        let without = port.block.output();
        port.writes(FREQA, 0x9696_0088)?;
        held(port.block.output() > without, || {
            format!("the range {range:#x} has both stages")
        })?;
    }
    Ok(())
}

/// The choice: the mean delay of its eight settings, whatever its own three bits are.
fn random_drive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for (drives, delay) in [
        (0x08, 717),
        (0x80, 717),
        (0x88, 666),
        (0x0F, 717),
        (0xFF, 666),
        (0x78, 645),
    ] {
        port.writes(FREQA, 0x9696_0000 | drives)?;
        port.gives(Some(RING * 768 / delay), &format!("the drives {drives:#x}"))?;
    }
    Ok(())
}

/// The choice: they need none.
fn random_word(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for word in [0, 0x9696, 0xFFFF] {
        port.writes(FREQA, word << 16 | 0x88)?;
        port.gives(Some(RING * 768 / 666), &format!("the word {word:#x}"))?;
    }
    Ok(())
}

/// The choice: it reads what was written, and the clock is as before.
fn seed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for seed in [1, 0xFFFF_FFFF, 0] {
        port.writes(RANDOM, seed)?;
        port.block.advance(100);
        port.reads(RANDOM, seed, "what was written")?;
        port.gives(Some(FIRST), "the same clock")?;
        port.flags(BADWRITE, 0, "every word is valid")?;
    }
    Ok(())
}

fn div(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for (div, hz) in [
        (0xAA00, 687_500),
        (0xAA01, 88_000_000),
        (0xAA02, 44_000_000),
        (0xAA0B, 8_000_000),
        (0xAA7F, 692_913),
    ] {
        port.writes(DIV, div)?;
        port.gives(Some(hz), &format!("DIV is {div:#x}"))?;
    }
    // Four stages of 96 parts and two of 32, by 127: it is rounded once.
    port.writes(CTRL, 0x00FA_BFA5)?;
    port.writes(FREQA, 0x9696_3300)?;
    port.gives(Some(1_187_851), "rounded at the end")
}

fn div_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    for div in [0x0000, 0x0010, 0xA9FF, 0xAA80, 0xAAFF, 0xFFFF] {
        port.writes(DIV, div)?;
        port.gives(Some(687_500), &format!("DIV is {div:#x}"))?;
    }
    Ok(())
}

/// The choice: 8.
fn div_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.reads(DIV, 0xAA08, why)?;
        port.gives(Some(FIRST), why)?;
        port.writes(DIV, 0xAA01)?;
        port.block.reset();
    }
    Ok(())
}

/// The choice: what was written.
fn div_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DIV, 0xAA05)?;
    port.reads(DIV, 0xAA05, "a valid value")?;
    port.writes(DIV, 0x1234)?;
    port.reads(DIV, 0x1234, "an invalid value")
}

fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (phase, is_on) in [
        (0xAA8, true),
        (0xAAF, true),
        (0xAA0, false),
        (0xAA7, false),
        (0x000, true),
    ] {
        port.writes(PHASE, phase)?;
        let (first, second) = (port.block.output(), port.block.second_output());
        held(second == first.filter(|_| is_on), || {
            format!("PHASE is {phase:#x}: {first:?} and {second:?}")
        })?;
    }
    Ok(())
}

fn running(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let all = STABLE | DIV_RUNNING | ENABLED;
    port.load(STATUS, W).ok();
    port.flags(all, all, "it runs")?;
    port.writes(CTRL, OFF)?;
    port.flags(all, 0, "it stands")
}

/// The choice: none.
fn start_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, OFF)?;
    port.writes(CTRL, ON)?;
    port.flags(STABLE, STABLE, "at the first look")
}

/// The choice: it stays, and the other two fall.
fn enabled_paused(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DORMANT, PAUSE)?;
    port.flags(ENABLED, ENABLED, "in a pause")
}

fn pause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DORMANT, 0x636F_6D61)?;
    port.runs(false, "paused")?;
    port.flags(STABLE | DIV_RUNNING, 0, "paused")?;
    port.writes(DORMANT, 0x7761_6B65)?;
    port.runs(true, "awake")
}

fn wake(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DORMANT, PAUSE)?;
    port.block.advance(10_000);
    port.runs(false, "nothing wakes it but an interrupt")?;
    port.block.wake();
    port.runs(true, "an interrupt")
}

fn pause_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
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

fn pause_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, 0x00FA_BFA5)?;
    port.writes(FREQB, 0x9696_1111)?;
    port.writes(DIV, 0xAA04)?;
    port.writes(PHASE, 0xAA9)?;
    let hz = port.block.output();
    port.writes(DORMANT, PAUSE)?;
    port.block.wake();
    port.gives(hz, "the same frequency after the pause")?;
    port.reads(FREQB, 0x9696_1111, "and the same settings")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::undivided(wrong)?;
    port.writes(COUNT, 1_200)?;
    port.block.advance(50);
    port.reads(COUNT, 1_150, "50 cycles later")?;
    port.block.advance(1_149);
    port.reads(COUNT, 1, "one before the end")?;
    port.block.advance(1);
    port.reads(COUNT, 0, "at the end")?;
    port.block.advance(77);
    port.reads(COUNT, 0, "it stops there")
}

/// The choice: the cycles of the divided clock.
fn count_rate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(COUNT, 100)?;
    port.block.advance(3);
    port.reads(COUNT, 97, "three cycles behind a divider of 8")
}

/// The choice: it stands.
fn count_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(COUNT, 100)?;
    port.writes(DORMANT, PAUSE)?;
    port.block.advance(10);
    port.reads(COUNT, 100, "paused")?;
    port.writes(DORMANT, RESUME)?;
    port.writes(CTRL, OFF)?;
    port.block.advance(10);
    port.reads(COUNT, 100, "stopped")
}

/// The choice: the new value counts.
fn count_new(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(COUNT, 100)?;
    port.block.advance(30);
    port.writes(COUNT, 20)?;
    port.reads(COUNT, 20, "a new count")
}

fn random(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ones: u32 = (0..100).map(|_| port.random(10).count_ones()).sum();
    held((400..=600).contains(&ones), || {
        format!("{ones} ones among 1,000 bits")
    })
}

/// The choice: one step for each read, from the same beginning.
fn random_sequence(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut slow, mut fast) = (Port::started(wrong), Port::started(wrong));
    fast.block.advance(12_345);
    let (one, other) = (slow.random(64), fast.random(64));
    held(one == other, || format!("{one:#x} and {other:#x}"))
}

/// The choice: the same bit again.
fn random_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..8 {
        port.writes(CTRL, OFF)?;
        let bits = port.random(64);
        held(bits == 0 || bits == u64::MAX, || {
            format!("{bits:#x} without a clock")
        })?;
        port.writes(CTRL, ON)?;
        port.random(1);
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.runs(true, why)?;
        port.reads(CTRL, 0x00FA_BAA0, why)?;
        port.reads(FREQA, 0x88, why)?;
        port.reads(FREQB, 0, why)?;
        port.reads(RANDOM, 0x3F04_B16D, why)?;
        port.reads(DORMANT, RESUME, why)?;
        port.reads(PHASE, 0x8, why)?;
        port.reads(STATUS, 0x8001_1000, why)?;
        port.reads(COUNT, 0, why)?;
        for (offset, word) in [
            (FREQA, 0x9696_7777),
            (FREQB, 0x9696_7777),
            (RANDOM, 1),
            (PHASE, 0),
            (DIV, 0),
            (COUNT, 9),
            (CTRL, OFF),
        ] {
            port.writes(offset, word)?;
        }
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-rosc-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
