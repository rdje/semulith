//! The real-time counter's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the counters that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET};

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the registers of the events.
const TICKED: u64 = 0x100;
const OVERFLOWED: u64 = 0x104;
const COMPARED: u64 = 0x140;
const ALL: u32 = 0xF_0003;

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
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-POS",
        obligation: "OB-RTC-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-NEG",
        obligation: "OB-RTC-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-OTHER-POS",
        obligation: "OB-RTC-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-OTHER-NEG",
        obligation: "OB-RTC-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-READ-POS",
        obligation: "OB-RTC-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-READ-NEG",
        obligation: "OB-RTC-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-RTC-EVENT-POS",
        obligation: "OB-RTC-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-RTC-EVENT-NEG",
        obligation: "OB-RTC-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-RTC-EVENT-OTHER-POS",
        obligation: "OB-RTC-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-RTC-EVENT-OTHER-NEG",
        obligation: "OB-RTC-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-RTC-EVENT-AGAIN-POS",
        obligation: "OB-RTC-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-RTC-EVENT-AGAIN-NEG",
        obligation: "OB-RTC-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-RTC-INTERRUPT-POS",
        obligation: "OB-RTC-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-RTC-INTERRUPT-NEG",
        obligation: "OB-RTC-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-RTC-INTERRUPT-END-POS",
        obligation: "OB-RTC-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-RTC-INTERRUPT-END-NEG",
        obligation: "OB-RTC-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-POS",
        obligation: "OB-RTC-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-NEG",
        obligation: "OB-RTC-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-READ-POS",
        obligation: "OB-RTC-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-RTC-ENABLE-READ-NEG",
        obligation: "OB-RTC-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-RTC-ACCESS-OTHER-POS",
        obligation: "OB-RTC-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-RTC-ACCESS-OTHER-NEG",
        obligation: "OB-RTC-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-RTC-RESERVED-POS",
        obligation: "OB-RTC-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-RTC-RESERVED-NEG",
        obligation: "OB-RTC-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-RTC-RESERVED-BITS-POS",
        obligation: "OB-RTC-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-RTC-RESERVED-BITS-NEG",
        obligation: "OB-RTC-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-RTC-READ-ONLY-POS",
        obligation: "OB-RTC-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-RTC-READ-ONLY-NEG",
        obligation: "OB-RTC-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-RTC-INSTANCES-POS",
        obligation: "OB-RTC-INSTANCES",
        evidence: Evidence::Keeps(instances),
    },
    ContractCheck {
        id: "CHK-RTC-INSTANCES-NEG",
        obligation: "OB-RTC-INSTANCES",
        evidence: Evidence::Refuses(instances, Wrong::AllHaveFour),
    },
    ContractCheck {
        id: "CHK-RTC-RATE-POS",
        obligation: "OB-RTC-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-RTC-RATE-NEG",
        obligation: "OB-RTC-RATE",
        evidence: Evidence::Refuses(rate, Wrong::PrescalerIsOff),
    },
    ContractCheck {
        id: "CHK-RTC-PRESCALER-RESTART-POS",
        obligation: "OB-RTC-PRESCALER-RESTART",
        evidence: Evidence::Keeps(prescaler_restart),
    },
    ContractCheck {
        id: "CHK-RTC-PRESCALER-RESTART-NEG",
        obligation: "OB-RTC-PRESCALER-RESTART",
        evidence: Evidence::Refuses(prescaler_restart, Wrong::PeriodGoesOn),
    },
    ContractCheck {
        id: "CHK-RTC-PRESCALER-LOCKED-POS",
        obligation: "OB-RTC-PRESCALER-LOCKED",
        evidence: Evidence::Keeps(prescaler_locked),
    },
    ContractCheck {
        id: "CHK-RTC-PRESCALER-LOCKED-NEG",
        obligation: "OB-RTC-PRESCALER-LOCKED",
        evidence: Evidence::Refuses(prescaler_locked, Wrong::PrescalerIsOpen),
    },
    ContractCheck {
        id: "CHK-RTC-STARTED-WHEN-POS",
        obligation: "OB-RTC-STARTED-WHEN",
        evidence: Evidence::Keeps(started_when),
    },
    ContractCheck {
        id: "CHK-RTC-STARTED-WHEN-NEG",
        obligation: "OB-RTC-STARTED-WHEN",
        evidence: Evidence::Refuses(started_when, Wrong::LockedOnlyWhileItRuns),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-DELAY-POS",
        obligation: "OB-RTC-TASK-DELAY",
        evidence: Evidence::Keeps(task_delay),
    },
    ContractCheck {
        id: "CHK-RTC-TASK-DELAY-NEG",
        obligation: "OB-RTC-TASK-DELAY",
        evidence: Evidence::Refuses(task_delay, Wrong::TasksAtTheNextEdge),
    },
    ContractCheck {
        id: "CHK-RTC-TASKS-TOGETHER-POS",
        obligation: "OB-RTC-TASKS-TOGETHER",
        evidence: Evidence::Keeps(tasks_together),
    },
    ContractCheck {
        id: "CHK-RTC-TASKS-TOGETHER-NEG",
        obligation: "OB-RTC-TASKS-TOGETHER",
        evidence: Evidence::Refuses(tasks_together, Wrong::FirstTaskCounts),
    },
    ContractCheck {
        id: "CHK-RTC-STARTS-POS",
        obligation: "OB-RTC-STARTS",
        evidence: Evidence::Keeps(starts),
    },
    ContractCheck {
        id: "CHK-RTC-STARTS-NEG",
        obligation: "OB-RTC-STARTS",
        evidence: Evidence::Refuses(starts, Wrong::StopClears),
    },
    ContractCheck {
        id: "CHK-RTC-CLEARS-POS",
        obligation: "OB-RTC-CLEARS",
        evidence: Evidence::Keeps(clears),
    },
    ContractCheck {
        id: "CHK-RTC-CLEARS-NEG",
        obligation: "OB-RTC-CLEARS",
        evidence: Evidence::Refuses(clears, Wrong::ClearIsAStepToo),
    },
    ContractCheck {
        id: "CHK-RTC-NEAR-THE-END-POS",
        obligation: "OB-RTC-NEAR-THE-END",
        evidence: Evidence::Keeps(near_the_end),
    },
    ContractCheck {
        id: "CHK-RTC-NEAR-THE-END-NEG",
        obligation: "OB-RTC-NEAR-THE-END",
        evidence: Evidence::Refuses(near_the_end, Wrong::SixteenStepsMore),
    },
    ContractCheck {
        id: "CHK-RTC-OVERFLOW-POS",
        obligation: "OB-RTC-OVERFLOW",
        evidence: Evidence::Keeps(overflow),
    },
    ContractCheck {
        id: "CHK-RTC-OVERFLOW-NEG",
        obligation: "OB-RTC-OVERFLOW",
        evidence: Evidence::Refuses(overflow, Wrong::OverflowsWithoutAWord),
    },
    ContractCheck {
        id: "CHK-RTC-TICK-POS",
        obligation: "OB-RTC-TICK",
        evidence: Evidence::Keeps(tick),
    },
    ContractCheck {
        id: "CHK-RTC-TICK-NEG",
        obligation: "OB-RTC-TICK",
        evidence: Evidence::Refuses(tick, Wrong::TicksWithTheClock),
    },
    ContractCheck {
        id: "CHK-RTC-COUNTER-POS",
        obligation: "OB-RTC-COUNTER",
        evidence: Evidence::Keeps(counter),
    },
    ContractCheck {
        id: "CHK-RTC-COUNTER-NEG",
        obligation: "OB-RTC-COUNTER",
        evidence: Evidence::Refuses(counter, Wrong::SixteenBitsAreRead),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-POS",
        obligation: "OB-RTC-COMPARE",
        evidence: Evidence::Keeps(compare),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-NEG",
        obligation: "OB-RTC-COMPARE",
        evidence: Evidence::Refuses(compare, Wrong::ComparesOneLater),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-STANDS-POS",
        obligation: "OB-RTC-COMPARE-STANDS",
        evidence: Evidence::Keeps(compare_stands),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-STANDS-NEG",
        obligation: "OB-RTC-COMPARE-STANDS",
        evidence: Evidence::Refuses(compare_stands, Wrong::ClearComparesToo),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-START-POS",
        obligation: "OB-RTC-COMPARE-START",
        evidence: Evidence::Keeps(compare_start),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-START-NEG",
        obligation: "OB-RTC-COMPARE-START",
        evidence: Evidence::Refuses(compare_start, Wrong::FirstStepIsSilent),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-JUMP-POS",
        obligation: "OB-RTC-COMPARE-JUMP",
        evidence: Evidence::Keeps(compare_jump),
    },
    ContractCheck {
        id: "CHK-RTC-COMPARE-JUMP-NEG",
        obligation: "OB-RTC-COMPARE-JUMP",
        evidence: Evidence::Refuses(compare_jump, Wrong::JumpComparesToo),
    },
    ContractCheck {
        id: "CHK-RTC-CC-IN-TIME-POS",
        obligation: "OB-RTC-CC-IN-TIME",
        evidence: Evidence::Keeps(cc_in_time),
    },
    ContractCheck {
        id: "CHK-RTC-CC-IN-TIME-NEG",
        obligation: "OB-RTC-CC-IN-TIME",
        evidence: Evidence::Refuses(cc_in_time, Wrong::TwoAheadIsLate),
    },
    ContractCheck {
        id: "CHK-RTC-CC-LATE-POS",
        obligation: "OB-RTC-CC-LATE",
        evidence: Evidence::Keeps(cc_late),
    },
    ContractCheck {
        id: "CHK-RTC-CC-LATE-NEG",
        obligation: "OB-RTC-CC-LATE",
        evidence: Evidence::Refuses(cc_late, Wrong::OneAheadIsInTime),
    },
    ContractCheck {
        id: "CHK-RTC-ROUTE-POS",
        obligation: "OB-RTC-ROUTE",
        evidence: Evidence::Keeps(route),
    },
    ContractCheck {
        id: "CHK-RTC-ROUTE-NEG",
        obligation: "OB-RTC-ROUTE",
        evidence: Evidence::Refuses(route, Wrong::EventsNeedNoSwitch),
    },
    ContractCheck {
        id: "CHK-RTC-ROUTE-ON-POS",
        obligation: "OB-RTC-ROUTE-ON",
        evidence: Evidence::Keeps(route_on),
    },
    ContractCheck {
        id: "CHK-RTC-ROUTE-ON-NEG",
        obligation: "OB-RTC-ROUTE-ON",
        evidence: Evidence::Refuses(route_on, Wrong::InterruptsGoOnToo),
    },
    ContractCheck {
        id: "CHK-RTC-ROUTE-SINGLE-POS",
        obligation: "OB-RTC-ROUTE-SINGLE",
        evidence: Evidence::Keeps(route_single),
    },
    ContractCheck {
        id: "CHK-RTC-ROUTE-SINGLE-NEG",
        obligation: "OB-RTC-ROUTE-SINGLE",
        evidence: Evidence::Refuses(route_single, Wrong::RouteWritesAll),
    },
    ContractCheck {
        id: "CHK-RTC-RESET-POS",
        obligation: "OB-RTC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-RTC-RESET-NEG",
        obligation: "OB-RTC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::RunsAfterAReset),
    },
];

impl Port {
    fn does(&mut self, task: u32) -> Result<(), String> {
        self.writes(u64::from(4 * task), 1)
    }

    /// Whole periods of the slow clock: a falling and a rising edge each.
    fn steps(&mut self, count: u32) {
        for _ in 0..count {
            self.block.clock(false);
            self.block.clock(true);
        }
    }

    fn is_at(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        self.reads(COUNTER, wanted, why)
    }

    /// Hold an event's register to one answer, and clear it.
    fn has(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        self.reads(offset, wanted, why)?;
        self.writes(offset, 0)
    }

    /// A counter that runs and has just come to `value`, and whose events all reach their registers.
    fn runs_from(&mut self, value: u32) -> Result<(), String> {
        self.writes(EVTEN, ALL)?;
        self.block.put(value - 1);
        self.does(START)?;
        self.steps(1);
        self.is_at(value, "the first step")?;
        for event in [
            TICKED,
            OVERFLOWED,
            COMPARED,
            COMPARED + 4,
            COMPARED + 8,
            COMPARED + 12,
        ] {
            self.writes(event, 0)?;
        }
        Ok(())
    }
}

fn task(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).starts_a_task()
}

/// The choice: nothing starts.
fn task_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).starts_nothing_by_another_value()
}

/// The choice: 0.
fn task_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_nothing_of_a_task()
}

fn event(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).keeps_an_event()
}

/// The choice: nothing changes.
fn event_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_another_value_for_an_event()
}

fn event_again(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).passes_on_every_event()
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).requests_its_interrupt()
}

/// The choice: the request ends with the store.
fn interrupt_end(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ends_its_interrupt_at_once()
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).enables_single_interrupts()
}

fn enable_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_what_is_enabled()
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
    port.writes(PRESCALER, 0x123)?;
    port.writes(EVTEN, 0x5_0002)?;
    port.writes(INTENSET, 0xA_0001)?;
    port.writes(INTENCLR, 0x8_0000)?;
    for index in 0..4 {
        port.writes(CC + 4 * index, 0x10_0000 + index as u32)?;
    }
    for (offset, wanted) in [
        (PRESCALER, 0x123),
        (EVTEN, 0x5_0002),
        (INTENSET, 0x2_0001),
        (COUNTER, 0),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    for index in 0..4 {
        port.reads(
            CC + 4 * index,
            0x10_0000 + index as u32,
            "a register of its own",
        )?;
    }
    Ok(())
}

fn instances(wrong: Option<Wrong>) -> Result<(), String> {
    for (has_four, count) in [(false, 3), (true, 4)] {
        let mut port = Port::of(has_four, wrong);
        let events = ((1 << count) - 1) << COMPARE | 3;
        for offset in [INTENSET, EVTEN] {
            port.writes(offset, u32::MAX)?;
            port.reads(offset, events, "its events")?;
        }
        for index in 0..4 {
            port.writes(CC + 4 * index, 9)?;
            port.reads(
                CC + 4 * index,
                if index < count { 9 } else { 0 },
                "its registers",
            )?;
        }
        port.runs_from(8)?;
        port.writes(INTENCLR, u32::MAX)?;
        port.steps(1);
        for index in 0..4 {
            port.reads(
                COMPARED + 4 * index,
                u32::from(index < count),
                "its compares",
            )?;
        }
    }
    Ok(())
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for prescaler in [0, 1, 2, 7, 327, 4095] {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, prescaler)?;
        port.does(START)?;
        port.steps(prescaler);
        port.is_at(0, "not a whole period yet")?;
        port.steps(1);
        port.is_at(1, "the first step")?;
        port.steps(3 * (prescaler + 1) - 1);
        port.is_at(3, "a step of the clock before the fourth")?;
        port.steps(1);
        port.is_at(4, "the fourth")?;
    }
    Ok(())
}

fn prescaler_restart(wrong: Option<Wrong>) -> Result<(), String> {
    for (task, from) in [(START, 1), (CLEAR, 0), (TRIGOVRFLW, NEAR_THE_END)] {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, 9)?;
        port.does(START)?;
        port.steps(10 + 6);
        port.is_at(1, "six steps into a period")?;
        port.does(task)?;
        port.steps(1);
        port.is_at(from, "the task has its effect")?;
        // A start may count with its own edge, and the other two do not.
        let rest = if task == START { 8 } else { 9 };
        port.steps(rest);
        port.is_at(from, "a new period")?;
        port.steps(1);
        port.is_at(from + 1, "its end")?;
    }
    Ok(())
}

fn prescaler_locked(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PRESCALER, 2)?;
    port.does(START)?;
    port.steps(1);
    port.writes(PRESCALER, 5)?;
    port.reads(PRESCALER, 2, "it runs")?;
    port.does(STOP)?;
    port.steps(1);
    port.writes(PRESCALER, 5)?;
    port.reads(PRESCALER, 5, "it stands")
}

/// The choice: from the task START on until a STOP has had its effect.
fn started_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PRESCALER, 2)?;
    port.does(START)?;
    port.writes(PRESCALER, 5)?;
    port.reads(PRESCALER, 2, "START waits for its edge")?;
    port.block.clock(false);
    port.writes(PRESCALER, 5)?;
    port.reads(PRESCALER, 2, "it has seen the first one")?;
    port.block.clock(true);
    port.does(STOP)?;
    port.block.clock(false);
    port.writes(PRESCALER, 5)?;
    port.reads(PRESCALER, 2, "STOP waits for its edge")?;
    port.block.clock(true);
    port.does(START)?;
    port.does(STOP)?;
    port.writes(PRESCALER, 5)?;
    port.reads(PRESCALER, 5, "a START that is taken back")
}

fn task_delay(wrong: Option<Wrong>) -> Result<(), String> {
    for is_low in [false, true] {
        let mut port = Port::started(wrong);
        port.runs_from(5)?;
        if is_low {
            port.block.clock(false);
        }
        port.does(CLEAR)?;
        port.is_at(5, "no edge yet")?;
        if is_low {
            port.block.clock(true);
            port.is_at(6, "a rising edge alone")?;
        }
        port.block.clock(false);
        port.is_at(if is_low { 6 } else { 5 }, "the falling edge")?;
        port.block.clock(true);
        port.is_at(0, "and the rising one")?;
    }
    Ok(())
}

/// The choice: the later one counts.
fn tasks_together(wrong: Option<Wrong>) -> Result<(), String> {
    for (tasks, counts) in [([START, STOP], false), ([STOP, START], true)] {
        let mut port = Port::started(wrong);
        port.does(tasks[0])?;
        port.does(tasks[1])?;
        port.steps(4);
        port.is_at(if counts { 4 } else { 0 }, "of START and STOP")?;
    }
    for (tasks, wanted) in [
        ([CLEAR, TRIGOVRFLW], NEAR_THE_END),
        ([TRIGOVRFLW, CLEAR], 0),
    ] {
        let mut port = Port::started(wrong);
        port.block.put(5);
        port.does(tasks[0])?;
        port.does(tasks[1])?;
        port.steps(2);
        port.is_at(wanted, "of CLEAR and TRIGOVRFLW")?;
    }
    Ok(())
}

fn starts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.steps(5);
    port.is_at(0, "not started")?;
    port.does(START)?;
    port.steps(5);
    port.is_at(5, "it runs")?;
    port.does(STOP)?;
    port.steps(5);
    port.is_at(5, "it stands")?;
    port.does(START)?;
    port.steps(5);
    port.is_at(10, "it goes on from there")
}

fn clears(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.put(7);
    port.does(CLEAR)?;
    port.steps(1);
    port.is_at(0, "a counter that stands")?;
    port.steps(1);
    port.is_at(0, "it still stands")?;
    port.does(START)?;
    port.steps(4);
    port.does(CLEAR)?;
    port.steps(1);
    port.is_at(0, "a counter that runs")?;
    port.steps(1);
    port.is_at(1, "it goes on")
}

fn near_the_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(TRIGOVRFLW)?;
    port.steps(1);
    port.is_at(0xFF_FFF0, "close to its end")?;
    port.does(START)?;
    port.steps(15);
    port.is_at(0xFF_FFFF, "fifteen steps")
}

fn overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_from(0xFF_FFFE)?;
    port.steps(1);
    port.has(OVERFLOWED, 0, "the highest value")?;
    port.steps(1);
    port.is_at(0, "it is over")?;
    port.has(OVERFLOWED, 1, "with an event")?;
    port.steps(1);
    port.is_at(1, "it goes on")?;
    port.has(OVERFLOWED, 0, "once")
}

fn tick(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(EVTEN, ALL)?;
    port.writes(PRESCALER, 2)?;
    port.does(START)?;
    for _ in 0..3 {
        for wanted in [0, 0, 1] {
            port.steps(1);
            port.has(TICKED, wanted, "with the counter")?;
        }
    }
    Ok(())
}

fn counter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for value in [0x12_3456, 0xFF_FFFF, 0x80_0000, 1] {
        port.block.put(value);
        port.is_at(value, "24 bits")?;
    }
    Ok(())
}

fn compare(wrong: Option<Wrong>) -> Result<(), String> {
    for index in 0..4 {
        let mut port = Port::started(wrong);
        for other in 0..4 {
            port.writes(CC + 4 * other, 0x40)?;
        }
        port.writes(CC + 4 * index, 0x21)?;
        port.runs_from(0x1F)?;
        for (wanted, why) in [(0, "one before"), (1, "it is there"), (0, "one behind")] {
            port.steps(1);
            port.has(COMPARED + 4 * index, wanted, why)?;
        }
        for other in 0..4 {
            port.has(COMPARED + 4 * other, 0, "the others wait")?;
        }
    }
    Ok(())
}

fn compare_stands(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CC + 4, 9)?;
    port.runs_from(5)?;
    port.does(CLEAR)?;
    port.steps(1);
    port.has(COMPARED, 0, "cleared to it")?;
    port.does(STOP)?;
    port.steps(1);
    port.block.put(9);
    port.steps(2);
    port.does(START)?;
    port.steps(1);
    port.is_at(10, "it runs again")?;
    port.has(COMPARED + 4, 0, "started with it")
}

/// The choice: it can.
fn compare_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(EVTEN, ALL)?;
    port.writes(CC, 8)?;
    port.block.put(7);
    port.steps(2);
    port.does(START)?;
    port.steps(1);
    port.is_at(8, "the first step")?;
    port.has(COMPARED, 1, "comes to the value")
}

/// The choice: it cannot.
fn compare_jump(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CC, NEAR_THE_END)?;
    port.runs_from(5)?;
    port.does(TRIGOVRFLW)?;
    port.steps(1);
    port.is_at(NEAR_THE_END, "the task")?;
    port.has(COMPARED, 0, "is no step")
}

fn cc_in_time(wrong: Option<Wrong>) -> Result<(), String> {
    for is_low in [false, true] {
        let mut port = Port::started(wrong);
        port.runs_from(0x30)?;
        if is_low {
            // As late as possible in this step.
            port.block.clock(false);
        }
        port.writes(CC, 0x32)?;
        if is_low {
            port.block.clock(true);
        } else {
            port.steps(1);
        }
        port.has(COMPARED, 0, "one before")?;
        port.steps(1);
        port.has(COMPARED, 1, "two ahead")?;
    }
    Ok(())
}

/// The choice: the new value is missed, and the old one still counts for one step.
fn cc_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_from(0x30)?;
    port.writes(CC, 0x31)?;
    port.reads(CC, 0x31, "the register has it at once")?;
    port.steps(3);
    port.has(COMPARED, 0, "one ahead is too late")?;
    port.writes(CC, 0x35)?;
    port.steps(1);
    port.writes(CC, 0x100)?;
    port.steps(1);
    port.has(COMPARED, 1, "the old value, one step")?;
    port.writes(CC, 0x37)?;
    port.writes(CC, 0x100)?;
    port.steps(3);
    port.has(COMPARED, 0, "a value that was never known")
}

fn route(wrong: Option<Wrong>) -> Result<(), String> {
    for (evten, inten, wanted) in [
        (0, 0, 0),
        (1, 0, 1),
        (0, 1, 1),
        (1, 1, 1),
        (ALL - 1, ALL - 1, 0),
    ] {
        let mut port = Port::started(wrong);
        port.writes(EVTEN, evten)?;
        port.writes(INTENSET, inten)?;
        port.does(START)?;
        port.steps(1);
        port.reads(TICKED, wanted, "one of the two is needed")?;
    }
    Ok(())
}

fn route_on(wrong: Option<Wrong>) -> Result<(), String> {
    for (evten, inten, wanted) in [(1, 0, 1), (0, 1, 0), (1, 1, 1)] {
        let mut port = Port::started(wrong);
        port.writes(EVTEN, evten)?;
        port.writes(INTENSET, inten)?;
        port.does(START)?;
        port.steps(1);
        let found = port.passed_on(0);
        held(found == wanted, || {
            format!("{found:#x} goes on with EVTEN {evten} and INTENSET {inten}")
        })?;
    }
    Ok(())
}

fn route_single(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(EVTENSET, 0x1_0001)?;
    port.writes(EVTENSET, 0x8_0002)?;
    port.writes(EVTENCLR, 0x1_0000)?;
    port.writes(EVTENCLR, 0)?;
    for offset in [EVTEN, EVTENSET, EVTENCLR] {
        port.reads(offset, 0x8_0003, "single bits")?;
    }
    port.reads(INTENSET, 0, "the interrupts are others")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [
        TICKED,
        OVERFLOWED,
        COMPARED,
        INTENSET,
        EVTEN,
        COUNTER,
        PRESCALER,
        CC,
        CC + 12,
    ] {
        port.reads(offset, 0, "after a reset")?;
    }
    port.steps(3);
    port.is_at(0, "it stands")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-rtc-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
