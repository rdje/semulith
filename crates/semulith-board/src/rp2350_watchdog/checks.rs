//! The watchdog's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the watchdogs that each break one of the contract's obligations.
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
        id: "CHK-WATCHDOG2-MAP-POS",
        obligation: "OB-WATCHDOG2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-MAP-NEG",
        obligation: "OB-WATCHDOG2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ALIAS-POS",
        obligation: "OB-WATCHDOG2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ALIAS-NEG",
        obligation: "OB-WATCHDOG2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ALIAS-READ-POS",
        obligation: "OB-WATCHDOG2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ALIAS-READ-NEG",
        obligation: "OB-WATCHDOG2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-NARROW-WRITE-POS",
        obligation: "OB-WATCHDOG2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-NARROW-WRITE-NEG",
        obligation: "OB-WATCHDOG2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-NARROW-READ-POS",
        obligation: "OB-WATCHDOG2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-NARROW-READ-NEG",
        obligation: "OB-WATCHDOG2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ACCESS-OTHER-POS",
        obligation: "OB-WATCHDOG2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ACCESS-OTHER-NEG",
        obligation: "OB-WATCHDOG2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-RESERVED-POS",
        obligation: "OB-WATCHDOG2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-RESERVED-NEG",
        obligation: "OB-WATCHDOG2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-RESERVED-BITS-POS",
        obligation: "OB-WATCHDOG2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-RESERVED-BITS-NEG",
        obligation: "OB-WATCHDOG2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-READ-ONLY-POS",
        obligation: "OB-WATCHDOG2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-READ-ONLY-NEG",
        obligation: "OB-WATCHDOG2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-LOAD-POS",
        obligation: "OB-WATCHDOG2-LOAD",
        evidence: Evidence::Keeps(load),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-LOAD-NEG",
        obligation: "OB-WATCHDOG2-LOAD",
        evidence: Evidence::Refuses(load, Wrong::LoadNeedsEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-WRITE-ONLY-POS",
        obligation: "OB-WATCHDOG2-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-WRITE-ONLY-NEG",
        obligation: "OB-WATCHDOG2-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::LoadReadsTheCounter),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-WRITE-PLACE-POS",
        obligation: "OB-WATCHDOG2-WRITE-PLACE",
        evidence: Evidence::Keeps(write_place),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-WRITE-PLACE-NEG",
        obligation: "OB-WATCHDOG2-WRITE-PLACE",
        evidence: Evidence::Refuses(write_place, Wrong::OtherPlacesIgnored),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-COUNT-POS",
        obligation: "OB-WATCHDOG2-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-COUNT-NEG",
        obligation: "OB-WATCHDOG2-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsTwice),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-TIME-POS",
        obligation: "OB-WATCHDOG2-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-TIME-NEG",
        obligation: "OB-WATCHDOG2-TIME",
        evidence: Evidence::Refuses(time, Wrong::TimeIsLate),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ENABLE-POS",
        obligation: "OB-WATCHDOG2-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-ENABLE-NEG",
        obligation: "OB-WATCHDOG2-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::RunsWithoutEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-FIRE-POS",
        obligation: "OB-WATCHDOG2-FIRE",
        evidence: Evidence::Keeps(fire),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-FIRE-NEG",
        obligation: "OB-WATCHDOG2-FIRE",
        evidence: Evidence::Refuses(fire, Wrong::FiresATickLate),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-FIRE-ZERO-POS",
        obligation: "OB-WATCHDOG2-FIRE-ZERO",
        evidence: Evidence::Keeps(fire_zero),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-FIRE-ZERO-NEG",
        obligation: "OB-WATCHDOG2-FIRE-ZERO",
        evidence: Evidence::Refuses(fire_zero, Wrong::ZeroFiresAtOnce),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-PAUSE-DEBUG-POS",
        obligation: "OB-WATCHDOG2-PAUSE-DEBUG",
        evidence: Evidence::Keeps(pause_debug),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-PAUSE-DEBUG-NEG",
        obligation: "OB-WATCHDOG2-PAUSE-DEBUG",
        evidence: Evidence::Refuses(pause_debug, Wrong::DebugExchanged),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-PAUSE-JTAG-POS",
        obligation: "OB-WATCHDOG2-PAUSE-JTAG",
        evidence: Evidence::Keeps(pause_jtag),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-PAUSE-JTAG-NEG",
        obligation: "OB-WATCHDOG2-PAUSE-JTAG",
        evidence: Evidence::Refuses(pause_jtag, Wrong::JtagIgnored),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-TRIGGER-POS",
        obligation: "OB-WATCHDOG2-TRIGGER",
        evidence: Evidence::Keeps(trigger),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-TRIGGER-NEG",
        obligation: "OB-WATCHDOG2-TRIGGER",
        evidence: Evidence::Refuses(trigger, Wrong::TriggerNeedsEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-TRIGGER-READ-POS",
        obligation: "OB-WATCHDOG2-TRIGGER-READ",
        evidence: Evidence::Keeps(trigger_read),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-TRIGGER-READ-NEG",
        obligation: "OB-WATCHDOG2-TRIGGER-READ",
        evidence: Evidence::Refuses(trigger_read, Wrong::TriggerStays),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-REASON-POS",
        obligation: "OB-WATCHDOG2-REASON",
        evidence: Evidence::Keeps(reason),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-REASON-NEG",
        obligation: "OB-WATCHDOG2-REASON",
        evidence: Evidence::Refuses(reason, Wrong::ReasonsExchanged),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-REASON-DEBUG-POS",
        obligation: "OB-WATCHDOG2-REASON-DEBUG",
        evidence: Evidence::Keeps(reason_debug),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-REASON-DEBUG-NEG",
        obligation: "OB-WATCHDOG2-REASON-DEBUG",
        evidence: Evidence::Refuses(reason_debug, Wrong::DebuggerIsUnnoticed),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-REASON-CHIP-POS",
        obligation: "OB-WATCHDOG2-REASON-CHIP",
        evidence: Evidence::Keeps(reason_chip),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-REASON-CHIP-NEG",
        obligation: "OB-WATCHDOG2-REASON-CHIP",
        evidence: Evidence::Refuses(reason_chip, Wrong::ReasonSurvivesTheChip),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-SCRATCH-POS",
        obligation: "OB-WATCHDOG2-SCRATCH",
        evidence: Evidence::Keeps(scratch),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-SCRATCH-NEG",
        obligation: "OB-WATCHDOG2-SCRATCH",
        evidence: Evidence::Refuses(scratch, Wrong::ScratchIsLost),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-AFTER-POS",
        obligation: "OB-WATCHDOG2-AFTER",
        evidence: Evidence::Keeps(after),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-AFTER-NEG",
        obligation: "OB-WATCHDOG2-AFTER",
        evidence: Evidence::Refuses(after, Wrong::StaysEnabled),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-RESET-POS",
        obligation: "OB-WATCHDOG2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-WATCHDOG2-RESET-NEG",
        obligation: "OB-WATCHDOG2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ScratchSurvivesTheChip),
    },
];

/// What sets single bits.
const SET: u64 = 2 * PLACE;
/// And what clears them.
const CLEAR: u64 = 3 * PLACE;

impl Port {
    /// A counter at `counter` that runs.
    fn runs(&mut self, counter: u32) -> Result<(), String> {
        self.writes(LOAD, counter)?;
        self.writes(CTRL + SET, ENABLE)
    }

    fn is_reset(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.takes_reset();
        held(found == wanted, || format!("{why}: a reset is {found}"))
    }

    /// Hold the counter to one value.
    fn counts(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        let found = self.block.read(CTRL).map(|word| word & TIME);
        held(found == Some(wanted), || {
            format!("{why}: the counter is {found:?}, not {wanted}")
        })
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
    for word in 0..8 {
        port.writes(SCRATCH0 + 4 * word, 0x100 + word as u32)?;
    }
    for word in 0..8 {
        port.reads(SCRATCH0 + 4 * word, 0x100 + word as u32, "its own word")?;
    }
    port.reads(REASON, 0, "no reset yet")?;
    port.writes(LOAD, 0x1234)?;
    port.reads(CTRL, 0x0700_1234, "the counter")
}

fn load(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOAD, 0xFF12_3456)?;
    port.counts(0x12_3456, "before it is enabled")?;
    port.runs(50)?;
    port.block.advance(3);
    port.writes(LOAD, 60)?;
    port.counts(60, "while it runs")
}

/// The choice: 0.
fn write_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOAD, 50)?;
    port.reads(LOAD, 0, "it can only be written")
}

/// The choice: the data is taken as it is.
fn write_place(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 1..4 {
        let mut port = Port::started(wrong);
        port.writes(LOAD, 0xF0)?;
        port.writes(LOAD + place * PLACE, 0x33)?;
        port.counts(0x33, "at another place")?;
    }
    Ok(())
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    port.block.advance(10);
    port.writes(CTRL + CLEAR, ENABLE)?;
    port.block.advance(100);
    port.counts(40, "it stands")?;
    port.is_reset(false, "it stands")?;
    port.writes(CTRL + SET, ENABLE)?;
    port.block.advance(10);
    port.counts(30, "it goes on")
}

fn pause_debug(wrong: Option<Wrong>) -> Result<(), String> {
    for processor in 0..2 {
        let mut port = Port::started(wrong);
        port.runs(50)?;
        port.block.set_debugged(processor, true);
        port.block.advance(5);
        port.counts(50, "it stands with a processor")?;
        port.writes(CTRL + CLEAR, PAUSE_DBG0 << processor)?;
        port.block.advance(10);
        port.counts(40, "only the other one matters")?;
        port.writes(CTRL + SET, PAUSE_DBG0 << processor)?;
        port.block.advance(5);
        port.counts(40, "this one does")?;
        port.block.set_debugged(processor, false);
        port.block.advance(10);
        port.counts(30, "it is not debugged any more")?;
    }
    Ok(())
}

fn pause_jtag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    port.block.set_jtag(true);
    port.block.advance(5);
    port.counts(50, "JTAG is on the bus")?;
    port.writes(CTRL + CLEAR, PAUSE_JTAG)?;
    port.block.advance(10);
    port.counts(40, "which does not matter")
}

fn trigger(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, data) in [
        (CTRL + SET, TRIGGER),
        (CTRL + PLACE, TRIGGER),
        (CTRL, TRIGGER | ENABLE),
    ] {
        let mut port = Port::started(wrong);
        port.writes(offset, data)?;
        port.is_reset(true, "it is asked for")?;
    }
    Ok(())
}

fn trigger_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL + SET, TRIGGER)?;
    let word = port.block.read(CTRL);
    held(word.is_some_and(|word| word & TRIGGER == 0), || {
        format!("CTRL is {word:x?}")
    })?;
    port.is_reset(true, "it was asked for")?;
    port.writes(CTRL, PAUSES)?;
    port.writes(CTRL + CLEAR, TRIGGER)?;
    port.is_reset(false, "a 0, and a place that clears")
}

fn scratch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for word in 0..8 {
        port.writes(SCRATCH0 + 4 * word, !0x100 - word as u32)?;
    }
    for by_program in [false, true] {
        port.runs(2)?;
        if by_program {
            port.writes(CTRL + SET, TRIGGER)?;
        } else {
            port.block.advance(2);
        }
        port.is_reset(true, "a reset")?;
        for word in 0..8 {
            port.reads(
                SCRATCH0 + 4 * word,
                !0x100 - word as u32,
                "it is still there",
            )?;
        }
    }
    Ok(())
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    for ticks in 1..20 {
        port.block.advance(1);
        port.counts(50 - ticks, "one in a tick")?;
    }
    port.block.advance(0);
    port.counts(31, "no tick")?;
    port.block.advance(30);
    port.counts(1, "thirty at once")
}

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    port.reads(CTRL, PAUSES | ENABLE | 50, "what was loaded")?;
    port.block.advance(5);
    port.reads(CTRL, PAUSES | ENABLE | 45, "after five ticks")
}

fn fire(wrong: Option<Wrong>) -> Result<(), String> {
    for counter in [1, 2, 7, 100] {
        let mut port = Port::started(wrong);
        port.runs(counter)?;
        port.block.advance(u64::from(counter) - 1);
        port.is_reset(false, "before the last tick")?;
        port.block.advance(1);
        port.is_reset(true, "with the last tick")?;
        port.is_reset(false, "it is told once")?;
    }
    Ok(())
}

/// The choice: the next tick does it.
fn fire_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL + SET, ENABLE)?;
    port.is_reset(false, "at once")?;
    port.block.advance(0);
    port.is_reset(false, "before the tick")?;
    port.block.advance(1);
    port.is_reset(true, "with the tick")
}

fn reason(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(REASON, 0, "a power-up")?;
    port.runs(2)?;
    port.block.advance(2);
    port.reads(REASON, 1, "the counter")?;
    port.writes(CTRL + SET, TRIGGER)?;
    port.reads(REASON, 2, "a program")?;
    port.runs(2)?;
    port.block.advance(2);
    port.reads(REASON, 1, "the counter, which is the last one")
}

fn reason_debug(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SCRATCH0, 5)?;
    for by_program in [false, true] {
        port.runs(9)?;
        if by_program {
            port.writes(CTRL + SET, TRIGGER)?;
        } else {
            port.block.advance(9);
        }
        port.runs(9)?;
        port.block.reset_by_debugger();
        port.reads(REASON, 0, "a debugger has reset a processor")?;
        port.reads(SCRATCH0, 5, "nothing else has changed")?;
        port.reads(CTRL, PAUSES | ENABLE | 9, "nothing else has changed")?;
    }
    Ok(())
}

/// The choice: it is lost.
fn reason_chip(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(2)?;
    port.block.advance(2);
    port.is_reset(true, "the counter is 0")?;
    port.block.reset();
    port.reads(REASON, 0, "the whole chip")
}

/// The choice: what a power-up leaves in it.
fn after(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(2)?;
    port.block.advance(2);
    port.is_reset(true, "the counter is 0")?;
    port.reads(CTRL, PAUSES, "it is no longer enabled")?;
    port.block.advance(100);
    port.is_reset(false, "nothing follows")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset of the chip"] {
        port.reads(CTRL, 0x0700_0000, why)?;
        for offset in (REASON..=SCRATCH7).step_by(4) {
            port.reads(offset, 0, why)?;
        }
        port.is_reset(false, why)?;
        for word in 0..8 {
            port.writes(SCRATCH0 + 4 * word, u32::MAX)?;
        }
        port.writes(CTRL, ENABLE)?;
        port.writes(LOAD, 77)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-watchdog-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
