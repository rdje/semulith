//! The goldfish clock's contract checks, realized (`BOARD-COMPOSE.7`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the clocks that each break one of the
//! contract's 29 obligations.
//!
//! Six obligations record what the source leaves open. Their examinations hold the model to its own
//! choice, which is not a fact about the device: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-RTC-MAP-POS",
        obligation: "OB-RTC-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-RTC-MAP-NEG",
        obligation: "OB-RTC-MAP",
        evidence: Evidence::Refuses(map, Wrong::OlderMap),
    },
    ContractCheck {
        id: "CHK-RTC-SIZE-POS",
        obligation: "OB-RTC-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-RTC-SIZE-NEG",
        obligation: "OB-RTC-SIZE",
        evidence: Evidence::Refuses(size, Wrong::AnswersBehindItsEnd),
    },
    ContractCheck {
        id: "CHK-RTC-OFFSET-OTHER-POS",
        obligation: "OB-RTC-OFFSET-OTHER",
        evidence: Evidence::Keeps(offset_other),
    },
    ContractCheck {
        id: "CHK-RTC-OFFSET-OTHER-NEG",
        obligation: "OB-RTC-OFFSET-OTHER",
        evidence: Evidence::Refuses(offset_other, Wrong::OnesInTheGap),
    },
    ContractCheck {
        id: "CHK-RTC-ONE-WAY-POS",
        obligation: "OB-RTC-ONE-WAY",
        evidence: Evidence::Keeps(one_way),
    },
    ContractCheck {
        id: "CHK-RTC-ONE-WAY-NEG",
        obligation: "OB-RTC-ONE-WAY",
        evidence: Evidence::Refuses(one_way, Wrong::StatusCanBeWritten),
    },
    ContractCheck {
        id: "CHK-RTC-WIDTH-OTHER-POS",
        obligation: "OB-RTC-WIDTH-OTHER",
        evidence: Evidence::Keeps(width_other),
    },
    ContractCheck {
        id: "CHK-RTC-WIDTH-OTHER-NEG",
        obligation: "OB-RTC-WIDTH-OTHER",
        evidence: Evidence::Refuses(width_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-RTC-TIME-POS",
        obligation: "OB-RTC-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-RTC-TIME-NEG",
        obligation: "OB-RTC-TIME",
        evidence: Evidence::Refuses(time, Wrong::CountsMicroseconds),
    },
    ContractCheck {
        id: "CHK-RTC-GRAIN-POS",
        obligation: "OB-RTC-GRAIN",
        evidence: Evidence::Keeps(grain),
    },
    ContractCheck {
        id: "CHK-RTC-GRAIN-NEG",
        obligation: "OB-RTC-GRAIN",
        evidence: Evidence::Refuses(grain, Wrong::MovesByTheMicrosecond),
    },
    ContractCheck {
        id: "CHK-RTC-START-POS",
        obligation: "OB-RTC-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-RTC-START-NEG",
        obligation: "OB-RTC-START",
        evidence: Evidence::Refuses(start, Wrong::BeginsWithZero),
    },
    ContractCheck {
        id: "CHK-RTC-READ-TIME-POS",
        obligation: "OB-RTC-READ-TIME",
        evidence: Evidence::Keeps(read_time),
    },
    ContractCheck {
        id: "CHK-RTC-READ-TIME-NEG",
        obligation: "OB-RTC-READ-TIME",
        evidence: Evidence::Refuses(read_time, Wrong::HighHalfOfNow),
    },
    ContractCheck {
        id: "CHK-RTC-READ-HIGH-FIRST-POS",
        obligation: "OB-RTC-READ-HIGH-FIRST",
        evidence: Evidence::Keeps(read_high_first),
    },
    ContractCheck {
        id: "CHK-RTC-READ-HIGH-FIRST-NEG",
        obligation: "OB-RTC-READ-HIGH-FIRST",
        evidence: Evidence::Refuses(read_high_first, Wrong::KeepsTheStart),
    },
    ContractCheck {
        id: "CHK-RTC-WRITE-TIME-POS",
        obligation: "OB-RTC-WRITE-TIME",
        evidence: Evidence::Keeps(write_time),
    },
    ContractCheck {
        id: "CHK-RTC-WRITE-TIME-NEG",
        obligation: "OB-RTC-WRITE-TIME",
        evidence: Evidence::Refuses(write_time, Wrong::ClearsTheOtherHalf),
    },
    ContractCheck {
        id: "CHK-RTC-WRITE-TIME-ALARM-POS",
        obligation: "OB-RTC-WRITE-TIME-ALARM",
        evidence: Evidence::Keeps(write_time_alarm),
    },
    ContractCheck {
        id: "CHK-RTC-WRITE-TIME-ALARM-NEG",
        obligation: "OB-RTC-WRITE-TIME-ALARM",
        evidence: Evidence::Refuses(write_time_alarm, Wrong::AlarmFollowsTheTime),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-HIGH-POS",
        obligation: "OB-RTC-ALARM-HIGH",
        evidence: Evidence::Keeps(alarm_high),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-HIGH-NEG",
        obligation: "OB-RTC-ALARM-HIGH",
        evidence: Evidence::Refuses(alarm_high, Wrong::HighHalfSets),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-LOW-POS",
        obligation: "OB-RTC-ALARM-LOW",
        evidence: Evidence::Keeps(alarm_low),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-LOW-NEG",
        obligation: "OB-RTC-ALARM-LOW",
        evidence: Evidence::Refuses(alarm_low, Wrong::LowHalfDoesNotSet),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-WAITS-POS",
        obligation: "OB-RTC-ALARM-WAITS",
        evidence: Evidence::Keeps(alarm_waits),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-WAITS-NEG",
        obligation: "OB-RTC-ALARM-WAITS",
        evidence: Evidence::Refuses(alarm_waits, Wrong::RingsOneLater),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-PAST-POS",
        obligation: "OB-RTC-ALARM-PAST",
        evidence: Evidence::Keeps(alarm_past),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-PAST-NEG",
        obligation: "OB-RTC-ALARM-PAST",
        evidence: Evidence::Refuses(alarm_past, Wrong::NeverRingsForThePast),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-UNSIGNED-POS",
        obligation: "OB-RTC-ALARM-UNSIGNED",
        evidence: Evidence::Keeps(alarm_unsigned),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-UNSIGNED-NEG",
        obligation: "OB-RTC-ALARM-UNSIGNED",
        evidence: Evidence::Refuses(alarm_unsigned, Wrong::ComparesSigned),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-FAR-POS",
        obligation: "OB-RTC-ALARM-FAR",
        evidence: Evidence::Keeps(alarm_far),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-FAR-NEG",
        obligation: "OB-RTC-ALARM-FAR",
        evidence: Evidence::Refuses(alarm_far, Wrong::RingsWhenFar),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-ONE-POS",
        obligation: "OB-RTC-ALARM-ONE",
        evidence: Evidence::Keeps(alarm_one),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-ONE-NEG",
        obligation: "OB-RTC-ALARM-ONE",
        evidence: Evidence::Refuses(alarm_one, Wrong::SettingClearsTheRequest),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-READ-POS",
        obligation: "OB-RTC-ALARM-READ",
        evidence: Evidence::Keeps(alarm_read),
    },
    ContractCheck {
        id: "CHK-RTC-ALARM-READ-NEG",
        obligation: "OB-RTC-ALARM-READ",
        evidence: Evidence::Refuses(alarm_read, Wrong::ForgetsWhatRang),
    },
    ContractCheck {
        id: "CHK-RTC-RING-POS",
        obligation: "OB-RTC-RING",
        evidence: Evidence::Keeps(ring),
    },
    ContractCheck {
        id: "CHK-RTC-RING-NEG",
        obligation: "OB-RTC-RING",
        evidence: Evidence::Refuses(ring, Wrong::StatusStays),
    },
    ContractCheck {
        id: "CHK-RTC-RING-DELAY-POS",
        obligation: "OB-RTC-RING-DELAY",
        evidence: Evidence::Keeps(ring_delay),
    },
    ContractCheck {
        id: "CHK-RTC-RING-DELAY-NEG",
        obligation: "OB-RTC-RING-DELAY",
        evidence: Evidence::Refuses(ring_delay, Wrong::RingsWhenRead),
    },
    ContractCheck {
        id: "CHK-RTC-LINE-POS",
        obligation: "OB-RTC-LINE",
        evidence: Evidence::Keeps(line),
    },
    ContractCheck {
        id: "CHK-RTC-LINE-NEG",
        obligation: "OB-RTC-LINE",
        evidence: Evidence::Refuses(line, Wrong::IgnoresTheEnable),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-POS",
        obligation: "OB-RTC-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-NEG",
        obligation: "OB-RTC-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::KeepsEveryBit),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-LATER-POS",
        obligation: "OB-RTC-ENABLE-LATER",
        evidence: Evidence::Keeps(enable_later),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-LATER-NEG",
        obligation: "OB-RTC-ENABLE-LATER",
        evidence: Evidence::Refuses(enable_later, Wrong::ForgetsWhileDisabled),
    },
    ContractCheck {
        id: "CHK-RTC-CLEAR-ALARM-POS",
        obligation: "OB-RTC-CLEAR-ALARM",
        evidence: Evidence::Keeps(clear_alarm),
    },
    ContractCheck {
        id: "CHK-RTC-CLEAR-ALARM-NEG",
        obligation: "OB-RTC-CLEAR-ALARM",
        evidence: Evidence::Refuses(clear_alarm, Wrong::StopEndsTheRequest),
    },
    ContractCheck {
        id: "CHK-RTC-CLEAR-INTERRUPT-POS",
        obligation: "OB-RTC-CLEAR-INTERRUPT",
        evidence: Evidence::Keeps(clear_interrupt),
    },
    ContractCheck {
        id: "CHK-RTC-CLEAR-INTERRUPT-NEG",
        obligation: "OB-RTC-CLEAR-INTERRUPT",
        evidence: Evidence::Refuses(clear_interrupt, Wrong::ClearsWithAOneOnly),
    },
    ContractCheck {
        id: "CHK-RTC-RESET-POS",
        obligation: "OB-RTC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-RTC-RESET-NEG",
        obligation: "OB-RTC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::AlarmOutlivesTheReset),
    },
    ContractCheck {
        id: "CHK-RTC-RESET-TIME-POS",
        obligation: "OB-RTC-RESET-TIME",
        evidence: Evidence::Keeps(reset_time),
    },
    ContractCheck {
        id: "CHK-RTC-RESET-TIME-NEG",
        obligation: "OB-RTC-RESET-TIME",
        evidence: Evidence::Refuses(reset_time, Wrong::ResetStartsTheTime),
    },
];

/// A day in December 2025, a thousand nanoseconds before the low half of its time overflows.
const DATE: u64 = 0x1884_7A2B_FFFF_FC18;

impl Port {
    fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold a load of 32 bits to one answer.
    fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    /// Hold the time to one value, read as a program reads it.
    fn says(&mut self, wanted: u64, why: &str) -> Result<(), String> {
        self.reads(TIME_LOW, wanted as u32, why)?;
        self.reads(TIME_HIGH, (wanted >> 32) as u32, why)
    }

    /// Set the alarm as a program does: the high half first.
    fn sets(&mut self, alarm: u64) -> Result<(), String> {
        self.writes(ALARM_HIGH, (alarm >> 32) as u32)?;
        self.writes(ALARM_LOW, alarm as u32)
    }

    /// Hold the interrupt line to one level.
    fn has(&self, line: bool, why: &str) -> Result<(), String> {
        held(self.line() == line, || {
            format!("{why}: the line is {}", self.line())
        })
    }

    /// Whether an alarm waits.
    fn waits(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        self.reads(ALARM_STATUS, wanted.into(), why)
    }
}

/// A clock at [`DATE`] whose interrupts are enabled.
fn enabled(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::new(DATE, wrong);
    port.writes(IRQ_ENABLED, 1)?;
    Ok(port)
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.says(DATE, "the time")?;
    port.sets(DATE + 10)?;
    port.reads(0x08, (DATE + 10) as u32, "the low half of the alarm")?;
    port.reads(0x0C, 0x1884_7A2B, "the high half of the alarm")?;
    port.reads(0x18, 1, "an alarm waits")?;
    port.writes(0x14, 1)?;
    port.reads(0x18, 0, "it was stopped")?;
    port.sets(DATE)?;
    port.writes(0x10, 1)?;
    port.reads(0x10, 1, "interrupts are enabled")?;
    port.has(true, "a request")?;
    port.writes(0x1C, 1)?;
    port.has(false, "the request is over")
}

fn size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.reads(0x20, 0, "the last word of the block")?;
    for offset in [0x24, 0x28, 0xFFC] {
        let answers = (port.load(offset, W), port.store(offset, W, 0));
        let refused = (Err(Failure::AccessFault), Err(Failure::AccessFault));
        held(answers == refused, || {
            format!("at {offset:#x}: {answers:x?}")
        })?;
    }
    Ok(())
}

fn offset_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    let before = port.part.clone();
    port.writes(0x20, u32::MAX)?;
    port.reads(0x20, 0, "there is no register")?;
    let count = port.part.off_map();
    held(count == 2, || format!("{count} accesses noted"))?;
    let same = Goldfish {
        off_map: 0,
        ..port.part.clone()
    } == before;
    held(same, || "the access has changed something".into())
}

fn one_way(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.sets(DATE + 10)?;
    port.writes(ALARM_STATUS, 0)?;
    port.waits(true, "the status is not written")?;
    port.reads(CLEAR_ALARM, 0, "a register that is only written")?;
    port.reads(CLEAR_INTERRUPT, 0, "a register that is only written")?;
    port.waits(true, "a read stops nothing")
}

/// The choice: refused, by the reason.
fn width_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    for (offset, width, failure) in [
        (TIME_LOW, B, Failure::AccessFault),
        (TIME_LOW, H, Failure::AccessFault),
        (TIME_LOW, D, Failure::AccessFault),
        (TIME_LOW + 2, W, Failure::Misaligned),
        (TIME_LOW + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 0));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.says(DATE, "nothing was written")
}

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    let mut passed = 0;
    for ns in [1000, 1_000_000, 5_000_000_000] {
        port.pass(ns);
        passed += ns;
        port.says(DATE + passed, "a nanosecond is one")?;
    }
    Ok(())
}

/// The choice: as finely as the board says.
fn grain(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    for passed in 1..=3 {
        port.pass(1);
        port.says(DATE + passed, "one nanosecond more")?;
    }
    port.pass(0);
    port.says(DATE + 3, "no time has passed")
}

/// The choice: the date is the board's.
fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for date in [DATE, 0, 1_798_156_800_000_000_000] {
        Port::new(date, wrong).says(date, "the date at which the machine is switched on")?;
    }
    Ok(())
}

fn read_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.reads(TIME_LOW, 0xFFFF_FC18, "the low half")?;
    port.pass(1000);
    port.reads(TIME_HIGH, 0x1884_7A2B, "the half of the moment of the read")?;
    port.reads(TIME_HIGH, 0x1884_7A2B, "as often as it is read")?;
    port.says(0x1884_7A2C_0000_0000, "both halves of a later moment")
}

/// The choice: 0.
fn read_high_first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.reads(TIME_HIGH, 0, "nothing was kept yet")
}

fn write_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.writes(TIME_LOW, 5)?;
    port.says(0x1884_7A2B_0000_0005, "the low half was written")?;
    port.writes(TIME_HIGH, 7)?;
    port.pass(1);
    port.says(0x7_0000_0006, "the high half was written")
}

fn write_time_alarm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE + 100)?;
    port.pass(50);
    port.writes(TIME_HIGH, 0x7FFF_FFFF)?;
    port.pass(49);
    port.has(false, "the write brought the alarm nearer")?;
    port.pass(1);
    port.has(true, "it is due as it was before the write")?;
    port.writes(CLEAR_INTERRUPT, 1)?;
    port.sets(0x7FFF_FFFF_FFFF_FFFF)?;
    port.writes(TIME_HIGH, 0)?;
    port.waits(true, "an alarm that waits goes on waiting")
}

fn alarm_high(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.writes(ALARM_HIGH, 0x1884_7A2C)?;
    port.waits(false, "the high half sets nothing")?;
    port.reads(ALARM_HIGH, 0x1884_7A2C, "it is kept")?;
    port.reads(ALARM_LOW, 0, "the other half stays")?;
    port.writes(ALARM_HIGH, 0)?;
    port.has(false, "nor does it ring for the past")
}

fn alarm_low(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.writes(ALARM_HIGH, 0x1884_7A2C)?;
    port.writes(ALARM_LOW, 0x10)?;
    port.waits(true, "the low half sets the alarm")?;
    port.pass(1000 + 0x0F);
    port.waits(true, "to the whole of its time")?;
    port.pass(1);
    port.waits(false, "and there it rings")
}

fn alarm_waits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE + 3)?;
    for _ in 0..2 {
        port.pass(1);
        port.waits(true, "too early")?;
        port.has(false, "too early")?;
    }
    port.pass(1);
    port.waits(false, "the time has reached it")?;
    port.has(true, "the time has reached it")
}

fn alarm_past(wrong: Option<Wrong>) -> Result<(), String> {
    for alarm in [DATE, DATE - 1, 0] {
        let mut port = enabled(wrong)?;
        port.sets(alarm)?;
        port.has(true, "an alarm that is not for the future")?;
        port.waits(false, "it does not wait")?;
    }
    Ok(())
}

fn alarm_unsigned(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.writes(TIME_HIGH, 0x7FFF_FFFF)?;
    port.sets(0x8000_0000_0000_0000)?;
    port.has(false, "a greater number is later")?;
    port.waits(true, "a greater number is later")
}

/// The choice: it waits, like any other.
fn alarm_far(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(u64::MAX)?;
    port.pass(1 << 62);
    port.waits(true, "centuries are not over")?;
    port.has(false, "centuries are not over")?;
    port.pass(u64::MAX - DATE - (1 << 62));
    port.has(true, "the last nanosecond that the clock can say")
}

fn alarm_one(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE + 10)?;
    port.sets(DATE + 20)?;
    port.pass(10);
    port.has(false, "the first alarm was replaced")?;
    port.pass(10);
    port.has(true, "the second one rings")?;
    port.sets(DATE + 40)?;
    port.has(true, "the request is still there")?;
    port.waits(true, "while the next alarm waits")
}

fn alarm_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.sets(DATE + 10)?;
    port.pass(10);
    port.reads(ALARM_LOW, (DATE + 10) as u32, "it has rung")?;
    port.reads(ALARM_HIGH, 0x1884_7A2B, "it has rung")?;
    port.sets(DATE + 30)?;
    port.writes(CLEAR_ALARM, 1)?;
    port.reads(ALARM_LOW, (DATE + 30) as u32, "it was stopped")
}

fn ring(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE + 10)?;
    port.pass(10);
    port.waits(false, "it has rung")?;
    port.pass(1_000_000);
    port.has(true, "the request is kept")?;
    port.writes(CLEAR_INTERRUPT, 1)?;
    port.pass(1_000_000);
    port.has(false, "it rings once")
}

/// The choice: as soon as the time is there.
fn ring_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE + 10)?;
    port.pass(25);
    port.has(true, "nobody has read anything")
}

fn line(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.sets(DATE)?;
    port.has(false, "not enabled")?;
    port.writes(IRQ_ENABLED, 1)?;
    port.has(true, "enabled")?;
    port.writes(IRQ_ENABLED, 0)?;
    port.has(false, "not enabled any more")?;
    port.writes(CLEAR_INTERRUPT, 1)?;
    port.writes(IRQ_ENABLED, 1)?;
    port.has(false, "no request")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    for (written, read) in [(u32::MAX, 1), (0xFFFF_FFFE, 0), (3, 1), (2, 0)] {
        port.writes(IRQ_ENABLED, written)?;
        port.reads(IRQ_ENABLED, read, "bit 0 alone")?;
    }
    Ok(())
}

fn enable_later(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.sets(DATE + 10)?;
    port.pass(20);
    port.writes(IRQ_ENABLED, 1)?;
    port.has(true, "the request was kept")
}

fn clear_alarm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE)?;
    port.sets(DATE + 10)?;
    port.writes(CLEAR_ALARM, 0)?;
    port.waits(false, "it was stopped")?;
    port.has(true, "the request of the one before stays")?;
    port.writes(CLEAR_INTERRUPT, 1)?;
    port.pass(20);
    port.has(false, "it does not ring")
}

fn clear_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    for value in [1, 0, 0xFFFF_FFFE] {
        let mut port = enabled(wrong)?;
        port.sets(DATE)?;
        port.sets(DATE + 10)?;
        port.writes(CLEAR_INTERRUPT, value)?;
        port.has(false, "the request is over")?;
        port.waits(true, "the next alarm goes on waiting")?;
        port.pass(10);
        port.has(true, "and rings")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = enabled(wrong)?;
    port.sets(DATE)?;
    port.sets(DATE + 10)?;
    port.reset();
    port.reads(ALARM_LOW, 0, "the alarm time")?;
    port.reads(ALARM_HIGH, 0, "the alarm time")?;
    port.reads(IRQ_ENABLED, 0, "interrupts")?;
    port.waits(false, "the alarm")?;
    port.writes(IRQ_ENABLED, 1)?;
    port.has(false, "the request")?;
    port.pass(20);
    port.has(false, "the alarm does not ring for the next program")
}

fn reset_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(DATE, wrong);
    port.writes(TIME_HIGH, 9)?;
    port.reads(TIME_LOW, 0xFFFF_FC18, "the high half is kept")?;
    port.pass(1000);
    port.reset();
    port.reads(TIME_HIGH, 9, "what was kept")?;
    port.says(0xA_0000_0000, "the time that the program has set")
}

#[test]
fn every_declared_check_is_here() {
    let contract =
        include_str!("../../../../profiles/goldfish-rtc-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
}

#[test]
fn the_model_keeps_every_obligation_and_no_wrong_clock_does() {
    run(CHECKS);
}
