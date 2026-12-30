//! The watchdog's contract checks, realized (`MCU-RP2040.2`).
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
        id: "CHK-WATCHDOG-MAP-POS",
        obligation: "OB-WATCHDOG-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-MAP-NEG",
        obligation: "OB-WATCHDOG-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ALIAS-POS",
        obligation: "OB-WATCHDOG-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ALIAS-NEG",
        obligation: "OB-WATCHDOG-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ALIAS-READ-POS",
        obligation: "OB-WATCHDOG-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ALIAS-READ-NEG",
        obligation: "OB-WATCHDOG-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-NARROW-WRITE-POS",
        obligation: "OB-WATCHDOG-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-NARROW-WRITE-NEG",
        obligation: "OB-WATCHDOG-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-NARROW-READ-POS",
        obligation: "OB-WATCHDOG-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-NARROW-READ-NEG",
        obligation: "OB-WATCHDOG-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ACCESS-OTHER-POS",
        obligation: "OB-WATCHDOG-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ACCESS-OTHER-NEG",
        obligation: "OB-WATCHDOG-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RESERVED-POS",
        obligation: "OB-WATCHDOG-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RESERVED-NEG",
        obligation: "OB-WATCHDOG-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RESERVED-BITS-POS",
        obligation: "OB-WATCHDOG-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RESERVED-BITS-NEG",
        obligation: "OB-WATCHDOG-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-READ-ONLY-POS",
        obligation: "OB-WATCHDOG-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-READ-ONLY-NEG",
        obligation: "OB-WATCHDOG-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-POS",
        obligation: "OB-WATCHDOG-TICK",
        evidence: Evidence::Keeps(tick),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-NEG",
        obligation: "OB-WATCHDOG-TICK",
        evidence: Evidence::Refuses(tick, Wrong::TickIsOneLonger),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-COUNT-POS",
        obligation: "OB-WATCHDOG-TICK-COUNT",
        evidence: Evidence::Keeps(tick_count),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-COUNT-NEG",
        obligation: "OB-WATCHDOG-TICK-COUNT",
        evidence: Evidence::Refuses(tick_count, Wrong::CountsUp),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-ZERO-POS",
        obligation: "OB-WATCHDOG-TICK-ZERO",
        evidence: Evidence::Keeps(tick_zero),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-ZERO-NEG",
        obligation: "OB-WATCHDOG-TICK-ZERO",
        evidence: Evidence::Refuses(tick_zero, Wrong::ZeroIsOne),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-CHANGE-POS",
        obligation: "OB-WATCHDOG-TICK-CHANGE",
        evidence: Evidence::Keeps(tick_change),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-CHANGE-NEG",
        obligation: "OB-WATCHDOG-TICK-CHANGE",
        evidence: Evidence::Refuses(tick_change, Wrong::IntervalGoesOn),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-STOPPED-POS",
        obligation: "OB-WATCHDOG-TICK-STOPPED",
        evidence: Evidence::Keeps(tick_stopped),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-STOPPED-NEG",
        obligation: "OB-WATCHDOG-TICK-STOPPED",
        evidence: Evidence::Refuses(tick_stopped, Wrong::CountStays),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RUNNING-POS",
        obligation: "OB-WATCHDOG-RUNNING",
        evidence: Evidence::Keeps(running),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RUNNING-NEG",
        obligation: "OB-WATCHDOG-RUNNING",
        evidence: Evidence::Refuses(running, Wrong::RunningIsEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-ALONE-POS",
        obligation: "OB-WATCHDOG-TICK-ALONE",
        evidence: Evidence::Keeps(tick_alone),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TICK-ALONE-NEG",
        obligation: "OB-WATCHDOG-TICK-ALONE",
        evidence: Evidence::Refuses(tick_alone, Wrong::TickNeedsEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-LOAD-POS",
        obligation: "OB-WATCHDOG-LOAD",
        evidence: Evidence::Keeps(load),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-LOAD-NEG",
        obligation: "OB-WATCHDOG-LOAD",
        evidence: Evidence::Refuses(load, Wrong::LoadNeedsEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-WRITE-ONLY-POS",
        obligation: "OB-WATCHDOG-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-WRITE-ONLY-NEG",
        obligation: "OB-WATCHDOG-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::LoadReadsTheCounter),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-WRITE-PLACE-POS",
        obligation: "OB-WATCHDOG-WRITE-PLACE",
        evidence: Evidence::Keeps(write_place),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-WRITE-PLACE-NEG",
        obligation: "OB-WATCHDOG-WRITE-PLACE",
        evidence: Evidence::Refuses(write_place, Wrong::OtherPlacesIgnored),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TIME-POS",
        obligation: "OB-WATCHDOG-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TIME-NEG",
        obligation: "OB-WATCHDOG-TIME",
        evidence: Evidence::Refuses(time, Wrong::TimeIsInTicks),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-COUNT-POS",
        obligation: "OB-WATCHDOG-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-COUNT-NEG",
        obligation: "OB-WATCHDOG-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsOnce),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ENABLE-POS",
        obligation: "OB-WATCHDOG-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-ENABLE-NEG",
        obligation: "OB-WATCHDOG-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::RunsWithoutEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-FIRE-POS",
        obligation: "OB-WATCHDOG-FIRE",
        evidence: Evidence::Keeps(fire),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-FIRE-NEG",
        obligation: "OB-WATCHDOG-FIRE",
        evidence: Evidence::Refuses(fire, Wrong::FiresATickLate),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-FIRE-ZERO-POS",
        obligation: "OB-WATCHDOG-FIRE-ZERO",
        evidence: Evidence::Keeps(fire_zero),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-FIRE-ZERO-NEG",
        obligation: "OB-WATCHDOG-FIRE-ZERO",
        evidence: Evidence::Refuses(fire_zero, Wrong::ZeroFiresAtOnce),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-PAUSE-DEBUG-POS",
        obligation: "OB-WATCHDOG-PAUSE-DEBUG",
        evidence: Evidence::Keeps(pause_debug),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-PAUSE-DEBUG-NEG",
        obligation: "OB-WATCHDOG-PAUSE-DEBUG",
        evidence: Evidence::Refuses(pause_debug, Wrong::DebugExchanged),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-PAUSE-JTAG-POS",
        obligation: "OB-WATCHDOG-PAUSE-JTAG",
        evidence: Evidence::Keeps(pause_jtag),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-PAUSE-JTAG-NEG",
        obligation: "OB-WATCHDOG-PAUSE-JTAG",
        evidence: Evidence::Refuses(pause_jtag, Wrong::JtagIgnored),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TRIGGER-POS",
        obligation: "OB-WATCHDOG-TRIGGER",
        evidence: Evidence::Keeps(trigger),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TRIGGER-NEG",
        obligation: "OB-WATCHDOG-TRIGGER",
        evidence: Evidence::Refuses(trigger, Wrong::TriggerNeedsEnable),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TRIGGER-READ-POS",
        obligation: "OB-WATCHDOG-TRIGGER-READ",
        evidence: Evidence::Keeps(trigger_read),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-TRIGGER-READ-NEG",
        obligation: "OB-WATCHDOG-TRIGGER-READ",
        evidence: Evidence::Refuses(trigger_read, Wrong::TriggerStays),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-REASON-POS",
        obligation: "OB-WATCHDOG-REASON",
        evidence: Evidence::Keeps(reason),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-REASON-NEG",
        obligation: "OB-WATCHDOG-REASON",
        evidence: Evidence::Refuses(reason, Wrong::ReasonsExchanged),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-SCRATCH-POS",
        obligation: "OB-WATCHDOG-SCRATCH",
        evidence: Evidence::Keeps(scratch),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-SCRATCH-NEG",
        obligation: "OB-WATCHDOG-SCRATCH",
        evidence: Evidence::Refuses(scratch, Wrong::ScratchIsLost),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-AFTER-POS",
        obligation: "OB-WATCHDOG-AFTER",
        evidence: Evidence::Keeps(after),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-AFTER-NEG",
        obligation: "OB-WATCHDOG-AFTER",
        evidence: Evidence::Refuses(after, Wrong::StaysEnabled),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RESET-POS",
        obligation: "OB-WATCHDOG-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-WATCHDOG-RESET-NEG",
        obligation: "OB-WATCHDOG-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ScratchSurvivesRun),
    },
];

/// What sets single bits.
const SET: u64 = 2 * PLACE;
/// And what clears them.
const CLEAR: u64 = 3 * PLACE;

impl Port {
    /// Let `count` cycles pass, and count the ticks.
    fn cycles(&mut self, count: u32) -> u32 {
        (0..count).map(|_| u32::from(self.block.cycle())).sum()
    }

    /// A tick in each cycle, and a counter at `counter` that runs.
    fn runs(&mut self, counter: u32) -> Result<(), String> {
        self.writes(TICK, TICKS | 1)?;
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
    port.reads(CTRL, 0x0700_1234, "the counter")?;
    port.reads(TICK, 0x200, "the tick")
}

fn tick(wrong: Option<Wrong>) -> Result<(), String> {
    for (length, count) in [(1, 7), (12, 5), (511, 3)] {
        let mut port = Port::started(wrong);
        port.writes(TICK, TICKS | length)?;
        for number in 0..count {
            let early = port.cycles(length - 1);
            let last = port.cycles(1);
            held((early, last) == (0, 1), || {
                format!(
                    "{length} cycles, tick {number}: {early} before the last one, {last} with it"
                )
            })?;
        }
    }
    let mut port = Port::started(wrong);
    port.writes(TICK, 12)?;
    held(port.cycles(100) == 0, || "a tick without ENABLE".to_owned())
}

fn tick_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TICK, TICKS | 5)?;
    for left in [5, 4, 3, 2, 1, 5, 4] {
        port.reads(TICK, left << COUNT | RUNNING | TICKS | 5, "what remains")?;
        port.cycles(1);
    }
    Ok(())
}

/// The choice: none comes.
fn tick_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let count = port.cycles(2_000);
    held(count == 0, || format!("{count} ticks after a power-up"))
}

/// The choice: a new interval begins.
fn tick_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TICK, TICKS | 10)?;
    port.cycles(7);
    port.writes(TICK, TICKS | 6)?;
    let (early, last) = (port.cycles(5), port.cycles(1));
    held((early, last) == (0, 1), || {
        format!("{early} ticks before the sixth cycle, {last} with it")
    })
}

/// The choice: 0.
fn tick_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TICK, TICKS | 10)?;
    port.cycles(3);
    port.writes(TICK + CLEAR, TICKS)?;
    port.reads(TICK, 10, "the ticks are stopped")
}

fn running(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, wanted) in [
        (TICKS | 1, RUNNING),
        (1, 0),
        (TICKS, 0),
        (TICKS | CYCLES, RUNNING),
    ] {
        port.writes(TICK, value)?;
        let found = port.block.read(TICK).map(|word| word & RUNNING);
        held(found == Some(wanted), || {
            format!("{value:#x}: RUNNING is {found:x?}")
        })?;
    }
    Ok(())
}

fn tick_alone(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TICK, TICKS | 3)?;
    held(port.cycles(30) == 10, || {
        "the watchdog is not enabled".to_owned()
    })?;
    port.writes(LOAD, 100)?;
    port.writes(CTRL + SET, ENABLE)?;
    port.block.set_debugged(1, true);
    held(port.cycles(30) == 10, || {
        "it stands for a debugger".to_owned()
    })
}

fn load(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOAD, 0xFF12_3456)?;
    port.counts(0x12_3456, "before it is enabled")?;
    port.runs(50)?;
    port.cycles(3);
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

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    port.reads(CTRL, PAUSES | ENABLE | 50, "what was loaded")?;
    port.cycles(5);
    port.reads(CTRL, PAUSES | ENABLE | 40, "after five ticks")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    for ticks in 1..25 {
        port.cycles(1);
        port.counts(50 - 2 * ticks, "two in a tick")?;
    }
    port.writes(TICK, TICKS | 7)?;
    port.writes(LOAD, 50)?;
    port.cycles(6);
    port.counts(50, "the tick has not come")?;
    port.cycles(1);
    port.counts(48, "it has")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    port.cycles(5);
    port.writes(CTRL + CLEAR, ENABLE)?;
    port.cycles(100);
    port.counts(40, "it stands")?;
    port.is_reset(false, "it stands")?;
    port.writes(CTRL + SET, ENABLE)?;
    port.cycles(5);
    port.counts(30, "it goes on")
}

fn fire(wrong: Option<Wrong>) -> Result<(), String> {
    for (counter, ticks) in [(2, 1), (7, 4), (8, 4), (101, 51)] {
        let mut port = Port::started(wrong);
        port.runs(counter)?;
        port.cycles(ticks - 1);
        port.is_reset(false, "before the last tick")?;
        port.cycles(1);
        port.is_reset(true, "with the last tick")?;
        port.is_reset(false, "it is told once")?;
    }
    Ok(())
}

/// The choice: the next tick does it.
fn fire_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TICK, TICKS | 3)?;
    port.writes(CTRL + SET, ENABLE)?;
    port.is_reset(false, "at once")?;
    port.cycles(2);
    port.is_reset(false, "before the tick")?;
    port.cycles(1);
    port.is_reset(true, "with the tick")
}

fn pause_debug(wrong: Option<Wrong>) -> Result<(), String> {
    for processor in 0..2 {
        let mut port = Port::started(wrong);
        port.runs(50)?;
        port.block.set_debugged(processor, true);
        port.cycles(5);
        port.counts(50, "it stands with a processor")?;
        port.writes(CTRL + CLEAR, PAUSE_DBG0 << processor)?;
        port.cycles(5);
        port.counts(40, "only the other one matters")?;
        port.writes(CTRL + SET, PAUSE_DBG0 << processor)?;
        port.cycles(5);
        port.counts(40, "this one does")?;
        port.block.set_debugged(processor, false);
        port.cycles(5);
        port.counts(30, "it is not debugged any more")?;
    }
    Ok(())
}

fn pause_jtag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(50)?;
    port.block.set_jtag(true);
    port.cycles(5);
    port.counts(50, "JTAG is on the bus")?;
    port.writes(CTRL + CLEAR, PAUSE_JTAG)?;
    port.cycles(5);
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

fn reason(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(REASON, 0, "a power-up")?;
    port.runs(2)?;
    port.cycles(1);
    port.reads(REASON, 1, "the counter")?;
    port.writes(CTRL + SET, TRIGGER)?;
    port.reads(REASON, 2, "a program")?;
    port.runs(2)?;
    port.cycles(1);
    port.reads(REASON, 1, "the counter, which is the last one")?;
    port.block.reset();
    port.reads(REASON, 0, "the pin RUN")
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
            port.cycles(1);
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

/// The choice: what a power-up leaves in them.
fn after(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(2)?;
    port.cycles(1);
    port.is_reset(true, "the counter is 0")?;
    port.reads(CTRL, PAUSES, "it is no longer enabled")?;
    port.reads(TICK, TICKS, "no tick is set")?;
    port.cycles(100);
    port.is_reset(false, "nothing follows")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after the pin RUN"] {
        port.reads(CTRL, 0x0700_0000, why)?;
        port.reads(TICK, 0x200, why)?;
        for offset in (REASON..=SCRATCH7).step_by(4) {
            port.reads(offset, 0, why)?;
        }
        port.is_reset(false, why)?;
        for word in 0..8 {
            port.writes(SCRATCH0 + 4 * word, u32::MAX)?;
        }
        port.writes(CTRL, ENABLE)?;
        port.writes(LOAD, 77)?;
        port.writes(TICK, 77)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-watchdog-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
