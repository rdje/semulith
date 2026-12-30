//! The temperature sensor's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the sensors that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET};

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the register of the event.
const READY: u64 = 0x100;
/// Offsets of the tasks.
const STARTS: u64 = 0;
const STOPS: u64 = 4;
/// The registers of the correction: where they begin, how many, which bits they have, and their values after a reset.
const CURVE: [(u64, u32, &[u32]); 3] = [
    (0x520, 0xFFF, &[0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3]),
    (
        0x540,
        0x3FFF,
        &[0x3FEF, 0x3FBE, 0x3FBE, 0x012, 0x124, 0x27C],
    ),
    (0x560, 0xFF, &[0xE2, 0x00, 0x19, 0x3C, 0x50]),
];

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-TEMP-MAP-POS",
        obligation: "OB-TEMP-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TEMP-MAP-NEG",
        obligation: "OB-TEMP-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TEMP-TASK-POS",
        obligation: "OB-TEMP-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-TEMP-TASK-NEG",
        obligation: "OB-TEMP-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-TEMP-TASK-OTHER-POS",
        obligation: "OB-TEMP-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-TEMP-TASK-OTHER-NEG",
        obligation: "OB-TEMP-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-TEMP-TASK-READ-POS",
        obligation: "OB-TEMP-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-TEMP-TASK-READ-NEG",
        obligation: "OB-TEMP-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-TEMP-EVENT-POS",
        obligation: "OB-TEMP-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-TEMP-EVENT-NEG",
        obligation: "OB-TEMP-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-TEMP-EVENT-OTHER-POS",
        obligation: "OB-TEMP-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-TEMP-EVENT-OTHER-NEG",
        obligation: "OB-TEMP-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-TEMP-EVENT-AGAIN-POS",
        obligation: "OB-TEMP-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-TEMP-EVENT-AGAIN-NEG",
        obligation: "OB-TEMP-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-TEMP-INTERRUPT-POS",
        obligation: "OB-TEMP-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TEMP-INTERRUPT-NEG",
        obligation: "OB-TEMP-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-TEMP-INTERRUPT-END-POS",
        obligation: "OB-TEMP-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-TEMP-INTERRUPT-END-NEG",
        obligation: "OB-TEMP-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-TEMP-ENABLE-POS",
        obligation: "OB-TEMP-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-TEMP-ENABLE-NEG",
        obligation: "OB-TEMP-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-TEMP-ENABLE-READ-POS",
        obligation: "OB-TEMP-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-TEMP-ENABLE-READ-NEG",
        obligation: "OB-TEMP-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-TEMP-ACCESS-OTHER-POS",
        obligation: "OB-TEMP-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-TEMP-ACCESS-OTHER-NEG",
        obligation: "OB-TEMP-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-TEMP-RESERVED-POS",
        obligation: "OB-TEMP-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-TEMP-RESERVED-NEG",
        obligation: "OB-TEMP-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-TEMP-RESERVED-BITS-POS",
        obligation: "OB-TEMP-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-TEMP-RESERVED-BITS-NEG",
        obligation: "OB-TEMP-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-TEMP-READ-ONLY-POS",
        obligation: "OB-TEMP-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-TEMP-READ-ONLY-NEG",
        obligation: "OB-TEMP-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-TEMP-MEASURES-POS",
        obligation: "OB-TEMP-MEASURES",
        evidence: Evidence::Keeps(measures),
    },
    ContractCheck {
        id: "CHK-TEMP-MEASURES-NEG",
        obligation: "OB-TEMP-MEASURES",
        evidence: Evidence::Refuses(measures, Wrong::EventComesFirst),
    },
    ContractCheck {
        id: "CHK-TEMP-ONCE-POS",
        obligation: "OB-TEMP-ONCE",
        evidence: Evidence::Keeps(once),
    },
    ContractCheck {
        id: "CHK-TEMP-ONCE-NEG",
        obligation: "OB-TEMP-ONCE",
        evidence: Evidence::Refuses(once, Wrong::GoesOn),
    },
    ContractCheck {
        id: "CHK-TEMP-STOPS-POS",
        obligation: "OB-TEMP-STOPS",
        evidence: Evidence::Keeps(stops),
    },
    ContractCheck {
        id: "CHK-TEMP-STOPS-NEG",
        obligation: "OB-TEMP-STOPS",
        evidence: Evidence::Refuses(stops, Wrong::StopIsDeaf),
    },
    ContractCheck {
        id: "CHK-TEMP-UNIT-POS",
        obligation: "OB-TEMP-UNIT",
        evidence: Evidence::Keeps(unit),
    },
    ContractCheck {
        id: "CHK-TEMP-UNIT-NEG",
        obligation: "OB-TEMP-UNIT",
        evidence: Evidence::Refuses(unit, Wrong::WholeDegrees),
    },
    ContractCheck {
        id: "CHK-TEMP-SIGN-POS",
        obligation: "OB-TEMP-SIGN",
        evidence: Evidence::Keeps(sign),
    },
    ContractCheck {
        id: "CHK-TEMP-SIGN-NEG",
        obligation: "OB-TEMP-SIGN",
        evidence: Evidence::Refuses(sign, Wrong::SixteenBits),
    },
    ContractCheck {
        id: "CHK-TEMP-CURVE-RESET-POS",
        obligation: "OB-TEMP-CURVE-RESET",
        evidence: Evidence::Keeps(curve_reset),
    },
    ContractCheck {
        id: "CHK-TEMP-CURVE-RESET-NEG",
        obligation: "OB-TEMP-CURVE-RESET",
        evidence: Evidence::Refuses(curve_reset, Wrong::CurveIsZero),
    },
    ContractCheck {
        id: "CHK-TEMP-CURVE-POS",
        obligation: "OB-TEMP-CURVE",
        evidence: Evidence::Keeps(curve),
    },
    ContractCheck {
        id: "CHK-TEMP-CURVE-NEG",
        obligation: "OB-TEMP-CURVE",
        evidence: Evidence::Refuses(curve, Wrong::AddsTheOffset),
    },
    ContractCheck {
        id: "CHK-TEMP-TIME-POS",
        obligation: "OB-TEMP-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-TEMP-TIME-NEG",
        obligation: "OB-TEMP-TIME",
        evidence: Evidence::Refuses(time, Wrong::OneMicrosecondLess),
    },
    ContractCheck {
        id: "CHK-TEMP-EXACT-POS",
        obligation: "OB-TEMP-EXACT",
        evidence: Evidence::Keeps(exact),
    },
    ContractCheck {
        id: "CHK-TEMP-EXACT-NEG",
        obligation: "OB-TEMP-EXACT",
        evidence: Evidence::Refuses(exact, Wrong::OneQuarterMore),
    },
    ContractCheck {
        id: "CHK-TEMP-RANGE-POS",
        obligation: "OB-TEMP-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-TEMP-RANGE-NEG",
        obligation: "OB-TEMP-RANGE",
        evidence: Evidence::Refuses(range, Wrong::StaysInTheRange),
    },
    ContractCheck {
        id: "CHK-TEMP-MOMENT-POS",
        obligation: "OB-TEMP-MOMENT",
        evidence: Evidence::Keeps(moment),
    },
    ContractCheck {
        id: "CHK-TEMP-MOMENT-NEG",
        obligation: "OB-TEMP-MOMENT",
        evidence: Evidence::Refuses(moment, Wrong::BeginningCounts),
    },
    ContractCheck {
        id: "CHK-TEMP-START-AGAIN-POS",
        obligation: "OB-TEMP-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-TEMP-START-AGAIN-NEG",
        obligation: "OB-TEMP-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::StartBeginsAgain),
    },
    ContractCheck {
        id: "CHK-TEMP-RESULT-KEPT-POS",
        obligation: "OB-TEMP-RESULT-KEPT",
        evidence: Evidence::Keeps(result_kept),
    },
    ContractCheck {
        id: "CHK-TEMP-RESULT-KEPT-NEG",
        obligation: "OB-TEMP-RESULT-KEPT",
        evidence: Evidence::Refuses(result_kept, Wrong::StopClears),
    },
    ContractCheck {
        id: "CHK-TEMP-RESET-POS",
        obligation: "OB-TEMP-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TEMP-RESET-NEG",
        obligation: "OB-TEMP-RESET",
        evidence: Evidence::Refuses(reset, Wrong::MeasuresFromTheReset),
    },
];

impl Port {
    /// So many microseconds without a result.
    fn waits(&mut self, microseconds: u32) -> Result<(), String> {
        for now in 1..=microseconds {
            self.block.step();
            let raised = self.passed_on(0);
            held(raised == 0, || {
                format!("an event after {now} of {microseconds}")
            })?;
        }
        Ok(())
    }

    /// A microsecond with a result.
    fn ends(&mut self, wanted: i32) -> Result<(), String> {
        self.block.step();
        let raised = self.passed_on(0);
        held(raised == 1 << DATARDY, || format!("events {raised:#x}"))?;
        self.reads(TEMP, wanted as u32, "the result")
    }

    /// A whole measurement.
    fn measures(&mut self, quarters: i32) -> Result<(), String> {
        self.block.sensor.warm_to(quarters);
        self.writes(STARTS, 1)?;
        self.waits(35)?;
        self.ends(quarters)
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
    port.writes(INTENSET, 1)?;
    port.reads(INTENCLR, 1, "both read the same")?;
    for (first, bits, values) in CURVE {
        for index in 0..values.len() as u64 {
            port.writes(first + 4 * index, bits - index as u32)?;
        }
    }
    port.measures(300)?;
    for (first, bits, values) in CURVE {
        for index in 0..values.len() as u64 {
            port.reads(first + 4 * index, bits - index as u32, "each has its own")?;
        }
    }
    port.reads(READY, 1, "the event")
}

fn measures(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    for _ in 0..35 {
        port.block.step();
        port.reads(READY, 0, "it still measures")?;
        port.reads(TEMP, 0, "and has no result")?;
    }
    port.block.step();
    port.reads(READY, 1, "the event")?;
    port.reads(TEMP, 80, "and the result")
}

fn once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.measures(80)?;
    port.waits(200)?;
    port.measures(84)
}

fn stops(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(35)?;
    port.writes(STOPS, 1)?;
    port.waits(200)?;
    port.measures(80)
}

fn unit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    (0..9).try_for_each(|quarters| port.measures(quarters))
}

fn sign(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.measures(-1)?;
    port.reads(TEMP, u32::MAX, "a quarter of a degree below 0")?;
    port.measures(-160)
}

fn curve_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (first, _, values) in CURVE {
        for (index, value) in values.iter().enumerate() {
            port.reads(first + 4 * index as u64, *value, "after a reset")?;
        }
    }
    Ok(())
}

/// The choice: they are kept, and change nothing.
fn curve(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (first, bits, values) in CURVE {
        for index in 0..values.len() as u64 {
            for value in [bits, 0, bits & 0x55, 1] {
                port.writes(first + 4 * index, value)?;
                port.reads(first + 4 * index, value, "it is kept")?;
                port.measures(100)?;
            }
        }
    }
    Ok(())
}

/// The choice: always the typical time.
fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    [-100, 0, 400]
        .into_iter()
        .try_for_each(|quarters| port.measures(quarters))
}

/// The choice: there is no error.
fn exact(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    [-160, -40, 0, 100, 420]
        .into_iter()
        .try_for_each(|quarters| port.measures(quarters))
}

/// The choice: like any other.
fn range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    [-161, -1000, 421, 1000]
        .into_iter()
        .try_for_each(|quarters| port.measures(quarters))
}

/// The choice: its end.
fn moment(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(35)?;
    port.block.sensor.warm_to(90);
    port.ends(90)
}

/// The choice: nothing.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(20)?;
    port.writes(STARTS, 1)?;
    port.waits(15)?;
    port.ends(80)
}

/// The choice: until the next one, also after a `STOP`.
fn result_kept(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.measures(80)?;
    port.block.sensor.warm_to(90);
    port.writes(STARTS, 1)?;
    port.waits(10)?;
    port.reads(TEMP, 80, "during the next measurement")?;
    port.writes(STOPS, 1)?;
    port.reads(TEMP, 80, "after a stop")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [READY, INTENSET, TEMP] {
        port.reads(offset, 0, "after a reset")?;
    }
    port.waits(200)
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-temp-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
