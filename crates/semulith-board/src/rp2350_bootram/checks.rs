//! The boot RAM's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the boot RAMs that each break one of the contract's obligations.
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
        id: "CHK-BOOTRAM-MAP-POS",
        obligation: "OB-BOOTRAM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MAP-NEG",
        obligation: "OB-BOOTRAM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ALIAS-POS",
        obligation: "OB-BOOTRAM-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ALIAS-NEG",
        obligation: "OB-BOOTRAM-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ALIAS-READ-POS",
        obligation: "OB-BOOTRAM-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ALIAS-READ-NEG",
        obligation: "OB-BOOTRAM-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-NARROW-WRITE-POS",
        obligation: "OB-BOOTRAM-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-NARROW-WRITE-NEG",
        obligation: "OB-BOOTRAM-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-NARROW-READ-POS",
        obligation: "OB-BOOTRAM-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-NARROW-READ-NEG",
        obligation: "OB-BOOTRAM-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ACCESS-OTHER-POS",
        obligation: "OB-BOOTRAM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ACCESS-OTHER-NEG",
        obligation: "OB-BOOTRAM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-RESERVED-POS",
        obligation: "OB-BOOTRAM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-RESERVED-NEG",
        obligation: "OB-BOOTRAM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-RESERVED-BITS-POS",
        obligation: "OB-BOOTRAM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-RESERVED-BITS-NEG",
        obligation: "OB-BOOTRAM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MEMORY-POS",
        obligation: "OB-BOOTRAM-MEMORY",
        evidence: Evidence::Keeps(memory),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MEMORY-NEG",
        obligation: "OB-BOOTRAM-MEMORY",
        evidence: Evidence::Refuses(memory, Wrong::HalfTheMemory),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MEMORY-NARROW-POS",
        obligation: "OB-BOOTRAM-MEMORY-NARROW",
        evidence: Evidence::Keeps(memory_narrow),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MEMORY-NARROW-NEG",
        obligation: "OB-BOOTRAM-MEMORY-NARROW",
        evidence: Evidence::Refuses(memory_narrow, Wrong::MemoryIsWrittenWhole),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MEMORY-START-POS",
        obligation: "OB-BOOTRAM-MEMORY-START",
        evidence: Evidence::Keeps(memory_start),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-MEMORY-START-NEG",
        obligation: "OB-BOOTRAM-MEMORY-START",
        evidence: Evidence::Refuses(memory_start, Wrong::MemoryIsCleared),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-WRITE-ONCE-POS",
        obligation: "OB-BOOTRAM-WRITE-ONCE",
        evidence: Evidence::Keeps(write_once),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-WRITE-ONCE-NEG",
        obligation: "OB-BOOTRAM-WRITE-ONCE",
        evidence: Evidence::Refuses(write_once, Wrong::OnceIsWritten),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ONCE-PLACE-POS",
        obligation: "OB-BOOTRAM-ONCE-PLACE",
        evidence: Evidence::Keeps(once_place),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-ONCE-PLACE-NEG",
        obligation: "OB-BOOTRAM-ONCE-PLACE",
        evidence: Evidence::Refuses(once_place, Wrong::EveryPlaceSets),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-POS",
        obligation: "OB-BOOTRAM-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-NEG",
        obligation: "OB-BOOTRAM-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::LockIsNeverTaken),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-VALUE-POS",
        obligation: "OB-BOOTRAM-LOCK-VALUE",
        evidence: Evidence::Keeps(lock_value),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-VALUE-NEG",
        obligation: "OB-BOOTRAM-LOCK-VALUE",
        evidence: Evidence::Refuses(lock_value, Wrong::LockGivesOne),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-RELEASE-POS",
        obligation: "OB-BOOTRAM-LOCK-RELEASE",
        evidence: Evidence::Keeps(lock_release),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-RELEASE-NEG",
        obligation: "OB-BOOTRAM-LOCK-RELEASE",
        evidence: Evidence::Refuses(lock_release, Wrong::ZeroReleasesNothing),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-PLACE-POS",
        obligation: "OB-BOOTRAM-LOCK-PLACE",
        evidence: Evidence::Keeps(lock_place),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-LOCK-PLACE-NEG",
        obligation: "OB-BOOTRAM-LOCK-PLACE",
        evidence: Evidence::Refuses(lock_place, Wrong::OtherPlacesReleaseNothing),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-STATUS-POS",
        obligation: "OB-BOOTRAM-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-STATUS-NEG",
        obligation: "OB-BOOTRAM-STATUS",
        evidence: Evidence::Refuses(status, Wrong::StatusReadsTaken),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-STATUS-WRITE-POS",
        obligation: "OB-BOOTRAM-STATUS-WRITE",
        evidence: Evidence::Keeps(status_write),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-STATUS-WRITE-NEG",
        obligation: "OB-BOOTRAM-STATUS-WRITE",
        evidence: Evidence::Refuses(status_write, Wrong::StatusOnlyReleases),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-RESET-POS",
        obligation: "OB-BOOTRAM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-BOOTRAM-RESET-NEG",
        obligation: "OB-BOOTRAM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::OnceSurvivesAReset),
    },
];

/// What toggles single bits, what sets them, and what clears them.
const TOGGLE: u64 = PLACE;
const SET: u64 = 2 * PLACE;
const CLEAR: u64 = 3 * PLACE;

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
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(WRITE_ONCE0, 0x11)?;
    port.writes(WRITE_ONCE0 + 4, 0x22)?;
    port.reads(WRITE_ONCE0, 0x11, "the first word")?;
    port.reads(WRITE_ONCE0 + 4, 0x22, "the second word")?;
    port.writes(BOOTLOCK_STAT, 0x5A)?;
    port.reads(BOOTLOCK_STAT, 0x5A, "the free locks")?;
    for lock in 0..8 {
        let bit = 1 << lock;
        port.reads(BOOTLOCK0 + 4 * lock, 0x5A & bit, "a lock")?;
    }
    port.reads(BOOTLOCK_STAT, 0, "all are taken")
}

fn memory(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let value = |at: u64| (at as u32 + 1).wrapping_mul(0x0101_0204);
    for at in (0..MEMORY).step_by(4) {
        port.writes(at, value(at))?;
    }
    for at in (0..MEMORY).step_by(4) {
        port.reads(at, value(at), "a word")?;
    }
    port.writes(0x3FC, 0x3333_3333)?;
    port.writes(0x3FC + TOGGLE, 0x5555_5555)?;
    port.reads(0x3FC, 0x6666_6666, "toggled")?;
    port.writes(0x3FC + SET, 0xF)?;
    port.reads(0x3FC, 0x6666_666F, "set")?;
    port.writes(0x3FC + CLEAR, 0xF000_0000)?;
    port.reads(0x3FC, 0x0666_666F, "cleared")
}

/// The choice: only the bytes that the write names.
fn memory_narrow(wrong: Option<Wrong>) -> Result<(), String> {
    use semulith_core::env::AccessWidth::{B, H};
    let mut port = Port::started(wrong);
    port.writes(0x40, 0x1122_3344)?;
    for (offset, width, data, wanted) in [
        (0x41, B, 0xFFFF_FFAA, 0x1122_AA44),
        (0x42, H, 0xBBCC, 0xBBCC_AA44),
        (0x40 + SET, B, 0x03, 0xBBCC_AA47),
        (0x43 + CLEAR, B, 0x0B, 0xB0CC_AA47),
        (0x40 + TOGGLE, H, 0xFF00, 0xB0CC_5547),
    ] {
        let answer = port.store(offset, width, data);
        held(answer == Ok(()), || {
            format!("a write at {offset:#x}: {answer:?}")
        })?;
        port.reads(0x40, wanted, "the other bytes stay")?;
    }
    Ok(())
}

/// The choice: 0 after a power-up, and a reset leaves it.
fn memory_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in (0..MEMORY).step_by(4) {
        port.reads(at, 0, "a power-up")?;
    }
    port.writes(0x100, 0x5EED)?;
    port.block.reset();
    port.reads(0x100, 0x5EED, "a reset")
}

fn write_once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [WRITE_ONCE0, WRITE_ONCE0 + 4] {
        port.writes(at, 0x8000_0005)?;
        port.reads(at, 0x8000_0005, "three bits")?;
        port.writes(at, 2)?;
        port.reads(at, 0x8000_0007, "a fourth one")?;
        for place in 0..4 {
            port.writes(at + place * PLACE, 0)?;
            port.reads(at, 0x8000_0007, "none is cleared")?;
        }
        port.writes(at + CLEAR, u32::MAX)?;
        port.reads(at, 0x8000_0007, "not even by the place that clears")?;
        port.writes(at + SET, 8)?;
        port.reads(at, 0x8000_000F, "a fifth one")?;
    }
    Ok(())
}

/// The choice: at the place that toggles a 1 sets a bit, and at the one that clears nothing changes.
fn once_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(WRITE_ONCE0, 1)?;
    port.writes(WRITE_ONCE0 + TOGGLE, 3)?;
    port.reads(WRITE_ONCE0, 3, "one was set, and one is new")?;
    port.writes(WRITE_ONCE0 + CLEAR, 0xC)?;
    port.reads(WRITE_ONCE0, 3, "nothing changes")
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for lock in 0..8 {
        let at = BOOTLOCK0 + 4 * lock;
        let first = port.load(at, semulith_core::env::AccessWidth::W);
        held(first.is_ok_and(|word| word != 0), || {
            format!("the lock {lock} was free: {first:?}")
        })?;
        port.reads(at, 0, "it is taken")?;
        port.reads(at, 0, "it stays so")?;
    }
    Ok(())
}

fn lock_value(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for lock in 0..8 {
        port.reads(BOOTLOCK0 + 4 * lock, 1 << lock, "its number")?;
    }
    Ok(())
}

fn lock_release(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for data in [0, 1, u32::MAX] {
        port.reads(BOOTLOCK0 + 12, 8, "it is free")?;
        port.reads(BOOTLOCK0 + 16, 16, "and its neighbour")?;
        port.writes(BOOTLOCK0 + 12, data)?;
        port.reads(BOOTLOCK_STAT, 0xEF, "this one alone")?;
        port.writes(BOOTLOCK0 + 16, data)?;
        port.reads(BOOTLOCK_STAT, 0xFF, "both")?;
    }
    port.writes(BOOTLOCK0, 0)?;
    port.reads(BOOTLOCK_STAT, 0xFF, "a free one stays free")
}

/// The choice: every place does what the first one does.
fn lock_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for place in 1..4 {
        port.reads(BOOTLOCK0 + 20 + place * PLACE, 32, "a read takes it")?;
        port.reads(BOOTLOCK0 + 20, 0, "it is taken")?;
        port.writes(BOOTLOCK0 + 20 + place * PLACE, 0)?;
        port.reads(BOOTLOCK_STAT, 0xFF, "a write releases it")?;
    }
    Ok(())
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(BOOTLOCK_STAT, 0xFF, "all are free")?;
    port.reads(BOOTLOCK0 + 4, 2, "one is taken")?;
    port.reads(BOOTLOCK_STAT, 0xFD, "its bit is 0")?;
    port.reads(BOOTLOCK_STAT, 0xFD, "the read took none")
}

fn status_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(BOOTLOCK_STAT, 0x0F)?;
    port.reads(BOOTLOCK0 + 16, 0, "it is taken")?;
    port.reads(BOOTLOCK0 + 12, 8, "it is free")?;
    port.writes(BOOTLOCK_STAT + SET, 0xF0)?;
    port.reads(BOOTLOCK_STAT, 0xF7, "four more are free")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.reads(WRITE_ONCE0, 0, why)?;
        port.reads(WRITE_ONCE0 + 4, 0, why)?;
        port.reads(BOOTLOCK_STAT, 0xFF, why)?;
        port.writes(WRITE_ONCE0, u32::MAX)?;
        port.writes(WRITE_ONCE0 + 4, u32::MAX)?;
        port.writes(BOOTLOCK_STAT, 0)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-bootram-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
