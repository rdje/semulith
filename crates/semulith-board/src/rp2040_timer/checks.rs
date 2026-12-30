//! The timer's contract checks, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the timers that each break one of the contract's obligations.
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
        id: "CHK-TIMER-MAP-POS",
        obligation: "OB-TIMER-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TIMER-MAP-NEG",
        obligation: "OB-TIMER-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER-ALIAS-POS",
        obligation: "OB-TIMER-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-TIMER-ALIAS-NEG",
        obligation: "OB-TIMER-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-TIMER-ALIAS-READ-POS",
        obligation: "OB-TIMER-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-TIMER-ALIAS-READ-NEG",
        obligation: "OB-TIMER-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-TIMER-NARROW-WRITE-POS",
        obligation: "OB-TIMER-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-TIMER-NARROW-WRITE-NEG",
        obligation: "OB-TIMER-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-TIMER-NARROW-READ-POS",
        obligation: "OB-TIMER-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-TIMER-NARROW-READ-NEG",
        obligation: "OB-TIMER-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-TIMER-ACCESS-OTHER-POS",
        obligation: "OB-TIMER-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-TIMER-ACCESS-OTHER-NEG",
        obligation: "OB-TIMER-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-TIMER-RESERVED-POS",
        obligation: "OB-TIMER-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-TIMER-RESERVED-NEG",
        obligation: "OB-TIMER-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-TIMER-RESERVED-BITS-POS",
        obligation: "OB-TIMER-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-TIMER-RESERVED-BITS-NEG",
        obligation: "OB-TIMER-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-TIMER-READ-ONLY-POS",
        obligation: "OB-TIMER-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-TIMER-READ-ONLY-NEG",
        obligation: "OB-TIMER-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-TIMER-COUNT-POS",
        obligation: "OB-TIMER-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-TIMER-COUNT-NEG",
        obligation: "OB-TIMER-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsTwice),
    },
    ContractCheck {
        id: "CHK-TIMER-OVERFLOW-POS",
        obligation: "OB-TIMER-OVERFLOW",
        evidence: Evidence::Keeps(overflow),
    },
    ContractCheck {
        id: "CHK-TIMER-OVERFLOW-NEG",
        obligation: "OB-TIMER-OVERFLOW",
        evidence: Evidence::Refuses(overflow, Wrong::StopsAtTheEnd),
    },
    ContractCheck {
        id: "CHK-TIMER-RAW-POS",
        obligation: "OB-TIMER-RAW",
        evidence: Evidence::Keeps(raw),
    },
    ContractCheck {
        id: "CHK-TIMER-RAW-NEG",
        obligation: "OB-TIMER-RAW",
        evidence: Evidence::Refuses(raw, Wrong::RawLatches),
    },
    ContractCheck {
        id: "CHK-TIMER-LATCH-POS",
        obligation: "OB-TIMER-LATCH",
        evidence: Evidence::Keeps(latch),
    },
    ContractCheck {
        id: "CHK-TIMER-LATCH-NEG",
        obligation: "OB-TIMER-LATCH",
        evidence: Evidence::Refuses(latch, Wrong::HighIsLive),
    },
    ContractCheck {
        id: "CHK-TIMER-LATCH-END-POS",
        obligation: "OB-TIMER-LATCH-END",
        evidence: Evidence::Keeps(latch_end),
    },
    ContractCheck {
        id: "CHK-TIMER-LATCH-END-NEG",
        obligation: "OB-TIMER-LATCH-END",
        evidence: Evidence::Refuses(latch_end, Wrong::LatchStays),
    },
    ContractCheck {
        id: "CHK-TIMER-LATCH-AGAIN-POS",
        obligation: "OB-TIMER-LATCH-AGAIN",
        evidence: Evidence::Keeps(latch_again),
    },
    ContractCheck {
        id: "CHK-TIMER-LATCH-AGAIN-NEG",
        obligation: "OB-TIMER-LATCH-AGAIN",
        evidence: Evidence::Refuses(latch_again, Wrong::FirstLatchStays),
    },
    ContractCheck {
        id: "CHK-TIMER-SET-POS",
        obligation: "OB-TIMER-SET",
        evidence: Evidence::Keeps(set),
    },
    ContractCheck {
        id: "CHK-TIMER-SET-NEG",
        obligation: "OB-TIMER-SET",
        evidence: Evidence::Refuses(set, Wrong::LowAtOnce),
    },
    ContractCheck {
        id: "CHK-TIMER-SET-ALONE-POS",
        obligation: "OB-TIMER-SET-ALONE",
        evidence: Evidence::Keeps(set_alone),
    },
    ContractCheck {
        id: "CHK-TIMER-SET-ALONE-NEG",
        obligation: "OB-TIMER-SET-ALONE",
        evidence: Evidence::Refuses(set_alone, Wrong::LowIsLost),
    },
    ContractCheck {
        id: "CHK-TIMER-WRITE-ONLY-POS",
        obligation: "OB-TIMER-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-TIMER-WRITE-ONLY-NEG",
        obligation: "OB-TIMER-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::WriteOnlyReadsTime),
    },
    ContractCheck {
        id: "CHK-TIMER-WRITE-PLACE-POS",
        obligation: "OB-TIMER-WRITE-PLACE",
        evidence: Evidence::Keeps(write_place),
    },
    ContractCheck {
        id: "CHK-TIMER-WRITE-PLACE-NEG",
        obligation: "OB-TIMER-WRITE-PLACE",
        evidence: Evidence::Refuses(write_place, Wrong::OtherPlacesIgnored),
    },
    ContractCheck {
        id: "CHK-TIMER-ARM-POS",
        obligation: "OB-TIMER-ARM",
        evidence: Evidence::Keeps(arm),
    },
    ContractCheck {
        id: "CHK-TIMER-ARM-NEG",
        obligation: "OB-TIMER-ARM",
        evidence: Evidence::Refuses(arm, Wrong::ArmsNothing),
    },
    ContractCheck {
        id: "CHK-TIMER-FIRE-POS",
        obligation: "OB-TIMER-FIRE",
        evidence: Evidence::Keeps(fire),
    },
    ContractCheck {
        id: "CHK-TIMER-FIRE-NEG",
        obligation: "OB-TIMER-FIRE",
        evidence: Evidence::Refuses(fire, Wrong::FiresWhenPast),
    },
    ContractCheck {
        id: "CHK-TIMER-FIRE-NOW-POS",
        obligation: "OB-TIMER-FIRE-NOW",
        evidence: Evidence::Keeps(fire_now),
    },
    ContractCheck {
        id: "CHK-TIMER-FIRE-NOW-NEG",
        obligation: "OB-TIMER-FIRE-NOW",
        evidence: Evidence::Refuses(fire_now, Wrong::NeedsATick),
    },
    ContractCheck {
        id: "CHK-TIMER-FIRE-ONCE-POS",
        obligation: "OB-TIMER-FIRE-ONCE",
        evidence: Evidence::Keeps(fire_once),
    },
    ContractCheck {
        id: "CHK-TIMER-FIRE-ONCE-NEG",
        obligation: "OB-TIMER-FIRE-ONCE",
        evidence: Evidence::Refuses(fire_once, Wrong::StaysArmed),
    },
    ContractCheck {
        id: "CHK-TIMER-DISARM-POS",
        obligation: "OB-TIMER-DISARM",
        evidence: Evidence::Keeps(disarm),
    },
    ContractCheck {
        id: "CHK-TIMER-DISARM-NEG",
        obligation: "OB-TIMER-DISARM",
        evidence: Evidence::Refuses(disarm, Wrong::DisarmIgnored),
    },
    ContractCheck {
        id: "CHK-TIMER-RAISE-POS",
        obligation: "OB-TIMER-RAISE",
        evidence: Evidence::Keeps(raise),
    },
    ContractCheck {
        id: "CHK-TIMER-RAISE-NEG",
        obligation: "OB-TIMER-RAISE",
        evidence: Evidence::Refuses(raise, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-TIMER-CLEAR-PLACE-POS",
        obligation: "OB-TIMER-CLEAR-PLACE",
        evidence: Evidence::Keeps(clear_place),
    },
    ContractCheck {
        id: "CHK-TIMER-CLEAR-PLACE-NEG",
        obligation: "OB-TIMER-CLEAR-PLACE",
        evidence: Evidence::Refuses(clear_place, Wrong::ClearPlaceKeeps),
    },
    ContractCheck {
        id: "CHK-TIMER-FLAG-PLACE-POS",
        obligation: "OB-TIMER-FLAG-PLACE",
        evidence: Evidence::Keeps(flag_place),
    },
    ContractCheck {
        id: "CHK-TIMER-FLAG-PLACE-NEG",
        obligation: "OB-TIMER-FLAG-PLACE",
        evidence: Evidence::Refuses(flag_place, Wrong::FlagsNeedTheirPlace),
    },
    ContractCheck {
        id: "CHK-TIMER-INTERRUPT-POS",
        obligation: "OB-TIMER-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TIMER-INTERRUPT-NEG",
        obligation: "OB-TIMER-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::ForceIsMasked),
    },
    ContractCheck {
        id: "CHK-TIMER-LINES-POS",
        obligation: "OB-TIMER-LINES",
        evidence: Evidence::Keeps(lines),
    },
    ContractCheck {
        id: "CHK-TIMER-LINES-NEG",
        obligation: "OB-TIMER-LINES",
        evidence: Evidence::Refuses(lines, Wrong::OneLine),
    },
    ContractCheck {
        id: "CHK-TIMER-PAUSE-POS",
        obligation: "OB-TIMER-PAUSE",
        evidence: Evidence::Keeps(pause),
    },
    ContractCheck {
        id: "CHK-TIMER-PAUSE-NEG",
        obligation: "OB-TIMER-PAUSE",
        evidence: Evidence::Refuses(pause, Wrong::PauseIgnored),
    },
    ContractCheck {
        id: "CHK-TIMER-PAUSE-DEBUG-POS",
        obligation: "OB-TIMER-PAUSE-DEBUG",
        evidence: Evidence::Keeps(pause_debug),
    },
    ContractCheck {
        id: "CHK-TIMER-PAUSE-DEBUG-NEG",
        obligation: "OB-TIMER-PAUSE-DEBUG",
        evidence: Evidence::Refuses(pause_debug, Wrong::DebugExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER-RESET-POS",
        obligation: "OB-TIMER-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TIMER-RESET-NEG",
        obligation: "OB-TIMER-RESET",
        evidence: Evidence::Refuses(reset, Wrong::TimeSurvives),
    },
];

impl Port {
    fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            self.block.tick();
        }
    }

    /// Set the time as the data sheet says.
    fn set(&mut self, high: u32, low: u32) -> Result<(), String> {
        self.writes(TIMELW, low)?;
        self.writes(TIMEHW, high)
    }

    /// Hold the time as it is to one answer.
    fn is_at(&mut self, high: u32, low: u32, why: &str) -> Result<(), String> {
        self.reads(TIMERAWH, high, why)?;
        self.reads(TIMERAWL, low, why)
    }

    fn requests(&self, wanted: [bool; 4], why: &str) -> Result<(), String> {
        let found = [0, 1, 2, 3].map(|alarm| self.block.is_requested(alarm));
        held(found == wanted, || {
            format!("{why}: the lines are {found:?}")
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
    port.set(0x12, 0x3456_0000)?;
    port.is_at(0x12, 0x3456_0000, "the time as it is")?;
    port.reads(TIMELR, 0x3456_0000, "its lower half")?;
    port.reads(TIMEHR, 0x12, "its upper half")?;
    for alarm in 0..4 {
        port.writes(ALARM0 + 4 * alarm, 0x100 + alarm as u32)?;
        port.reads(ARMED, (2 << alarm) - 1, "one more alarm")?;
    }
    for alarm in 0..4 {
        port.reads(ALARM0 + 4 * alarm, 0x100 + alarm as u32, "its own time")?;
    }
    port.writes(INTF, 5)?;
    port.reads(INTS, 5, "two are forced")?;
    port.reads(INTR, 0, "none has fired")?;
    port.reads(INTE, 0, "none is enabled")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.ticks(1);
    port.is_at(0, 1, "a tick")?;
    port.set(0, u32::MAX)?;
    port.ticks(1);
    port.is_at(1, 0, "into the upper half")?;
    port.ticks(5);
    port.is_at(1, 5, "five more")
}

/// The choice: after the last number comes 0.
fn overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(u32::MAX, u32::MAX)?;
    port.ticks(1);
    port.is_at(0, 0, "after the last number")
}

fn raw(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(7, u32::MAX)?;
    port.is_at(7, u32::MAX, "the time")?;
    port.ticks(1);
    port.reads(TIMEHR, 8, "nothing was kept")?;
    port.is_at(8, 0, "the next one")
}

fn latch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(7, u32::MAX)?;
    port.reads(TIMELR, u32::MAX, "the lower half")?;
    port.ticks(3);
    port.reads(TIMEHR, 7, "the upper half that belongs to it")
}

fn latch_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(7, u32::MAX)?;
    port.reads(TIMELR, u32::MAX, "the lower half")?;
    port.ticks(3);
    port.reads(TIMEHR, 7, "the upper half that belongs to it")?;
    port.reads(TIMEHR, 8, "the upper half as it is")
}

/// The choice: the second read keeps the upper half anew.
fn latch_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(7, u32::MAX)?;
    port.reads(TIMELR, u32::MAX, "one processor")?;
    port.ticks(3);
    port.reads(TIMELR, 2, "the other one")?;
    port.reads(TIMEHR, 8, "that of the second read")
}

fn set(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(3, 4)?;
    port.writes(TIMELW, 0x1000)?;
    port.is_at(3, 4, "not yet")?;
    port.ticks(1);
    port.is_at(3, 5, "it goes on")?;
    port.writes(TIMEHW, 9)?;
    port.is_at(9, 0x1000, "both at once")
}

/// The choice: the lower half that was written last.
fn set_alone(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(3, 0x1000)?;
    port.ticks(2);
    port.writes(TIMEHW, 9)?;
    port.is_at(9, 0x1000, "the lower half from before")
}

/// The choice: 0.
fn write_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(3, 4)?;
    port.reads(TIMEHW, 0, "it can only be written")?;
    port.reads(TIMELW, 0, "it can only be written")
}

/// The choice: the data is taken as it is.
fn write_place(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 1..4 {
        let mut port = Port::started(wrong);
        port.set(0xF0, 0xF)?;
        port.writes(TIMELW + place * PLACE, 0x33)?;
        port.writes(TIMEHW + place * PLACE, 0x55)?;
        port.is_at(0x55, 0x33, "at another place")?;
    }
    Ok(())
}

fn arm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for alarm in [1, 3, 0, 2] {
        let before = port.block.armed;
        port.writes(ALARM0 + 4 * alarm, 50)?;
        port.reads(ARMED, before | 1 << alarm, "the write arms it")?;
    }
    Ok(())
}

fn fire(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(5, 100)?;
    port.writes(ALARM0, 99)?;
    port.writes(ALARM0 + 4, 102)?;
    port.reads(INTR, 0, "neither time is there")?;
    port.ticks(1);
    port.reads(INTR, 0, "101")?;
    port.ticks(1);
    port.reads(INTR, 2, "102, whatever the upper half is")?;
    port.set(5, 98)?;
    port.ticks(1);
    port.reads(INTR, 3, "99")
}

/// The choice: it fires at once.
fn fire_now(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(0, 100)?;
    port.writes(ALARM0, 100)?;
    port.reads(INTR, 1, "its time is there")?;
    port.writes(ALARM0 + 4, 200)?;
    port.set(0, 200)?;
    port.reads(INTR, 3, "its time was written")?;
    port.reads(ARMED, 0, "both have fired")
}

fn fire_once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ALARM0 + 8, 2)?;
    port.ticks(2);
    port.reads(INTR, 4, "it fires")?;
    port.reads(ARMED, 0, "and is no longer armed")?;
    port.writes(INTR, 4)?;
    port.set(1, 1)?;
    port.ticks(1);
    port.reads(INTR, 0, "the same time comes again")
}

fn disarm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for alarm in 0..4 {
        port.writes(ALARM0 + 4 * alarm, 3)?;
    }
    port.writes(ARMED, 0b0101)?;
    port.reads(ARMED, 0b1010, "two are disarmed")?;
    port.writes(ARMED, 0)?;
    port.reads(ARMED, 0b1010, "a 0 does nothing")?;
    port.ticks(3);
    port.reads(INTR, 0b1010, "the other two fire")
}

fn raise(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for alarm in 0..4 {
        port.writes(ALARM0 + 4 * alarm, 3)?;
    }
    port.ticks(3);
    port.reads(INTR, 0b1111, "all have fired")?;
    port.ticks(3);
    port.reads(INTR, 0b1111, "they stay")?;
    port.writes(INTR, 0b0110)?;
    port.reads(INTR, 0b1001, "two are cleared")?;
    port.writes(INTR, 0)?;
    port.reads(INTR, 0b1001, "a 0 does nothing")
}

fn clear_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ALARM0, 1)?;
    port.writes(ALARM0 + 4, 1)?;
    port.ticks(1);
    port.writes(INTR + 3 * PLACE, 1)?;
    port.reads(INTR, 2, "the one that was named")
}

/// The choice: a 1 clears it there too.
fn flag_place(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 1..4 {
        let mut port = Port::started(wrong);
        for alarm in 0..4 {
            port.writes(ALARM0 + 4 * alarm, 3 + (alarm as u32 & 1))?;
        }
        port.ticks(3);
        port.reads(INTR, 0b0101, "two have fired")?;
        port.writes(INTR + place * PLACE, 0b0100)?;
        port.reads(INTR, 0b0001, "one is cleared")?;
        port.writes(ARMED + place * PLACE, 0b1000)?;
        port.reads(ARMED, 0b0010, "one is disarmed")?;
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ALARM0, 1)?;
    port.writes(ALARM0 + 4, 1)?;
    port.ticks(1);
    port.writes(INTE, 0b0101)?;
    port.reads(INTS, 0b0001, "it has fired, and is enabled")?;
    port.writes(INTF, 0b1100)?;
    port.reads(INTS, 0b1101, "two are forced")?;
    port.reads(INTR, 0b0011, "which is no alarm")?;
    port.writes(INTF, 0)?;
    port.reads(INTS, 0b0001, "they are no longer")
}

fn lines(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(INTE, 0b1111)?;
    for alarm in 0..4 {
        port.writes(ALARM0 + 4 * alarm, alarm as u32 + 1)?;
    }
    for alarm in 0..4 {
        port.ticks(1);
        port.requests(
            [0, 1, 2, 3].map(|line| line == alarm),
            "one after the other",
        )?;
        port.writes(INTR, 1 << alarm)?;
    }
    port.requests([false; 4], "all are cleared")
}

fn pause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.ticks(3);
    port.writes(PAUSE, 1)?;
    port.ticks(3);
    port.is_at(0, 3, "it stands")?;
    port.writes(PAUSE, 0)?;
    port.ticks(3);
    port.is_at(0, 6, "it goes on")
}

fn pause_debug(wrong: Option<Wrong>) -> Result<(), String> {
    for processor in 0..2 {
        let mut port = Port::started(wrong);
        port.block.set_debugged(processor, true);
        port.ticks(3);
        port.is_at(0, 0, "it stands with a processor")?;
        port.writes(DBGPAUSE, 4 >> processor)?;
        port.ticks(3);
        port.is_at(0, 3, "only the other one matters")?;
        port.writes(DBGPAUSE, 2 << processor)?;
        port.ticks(3);
        port.is_at(0, 3, "this one does")?;
        port.block.set_debugged(processor, false);
        port.ticks(3);
        port.is_at(0, 6, "it is not debugged any more")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        for offset in (TIMEHR..=INTS).step_by(4) {
            port.reads(offset, if offset == DBGPAUSE { 6 } else { 0 }, why)?;
        }
        port.requests([false; 4], why)?;
        port.set(1, 7)?;
        for (offset, data) in [
            (ALARM0, 7),
            (ALARM0 + 12, 9),
            (DBGPAUSE, 0),
            (INTE, 15),
            (INTF, 2),
        ] {
            port.writes(offset, data)?;
        }
        port.reads(TIMELR, 7, "it keeps the upper half")?;
        port.writes(PAUSE, 1)?;
        port.writes(TIMELW, 5)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-timer-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
