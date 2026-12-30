//! The event generator's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the generators that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTEN, INTENCLR, INTENSET};

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the register of event 0.
const FIRST: u64 = crate::nrf52_bus::EVENTS;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-EGU-MAP-POS",
        obligation: "OB-EGU-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-EGU-MAP-NEG",
        obligation: "OB-EGU-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-EGU-TASK-POS",
        obligation: "OB-EGU-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-EGU-TASK-NEG",
        obligation: "OB-EGU-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-EGU-TASK-OTHER-POS",
        obligation: "OB-EGU-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-EGU-TASK-OTHER-NEG",
        obligation: "OB-EGU-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-EGU-TASK-READ-POS",
        obligation: "OB-EGU-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-EGU-TASK-READ-NEG",
        obligation: "OB-EGU-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-EGU-EVENT-POS",
        obligation: "OB-EGU-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-EGU-EVENT-NEG",
        obligation: "OB-EGU-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-EGU-EVENT-OTHER-POS",
        obligation: "OB-EGU-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-EGU-EVENT-OTHER-NEG",
        obligation: "OB-EGU-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-EGU-EVENT-AGAIN-POS",
        obligation: "OB-EGU-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-EGU-EVENT-AGAIN-NEG",
        obligation: "OB-EGU-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-EGU-INTERRUPT-POS",
        obligation: "OB-EGU-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-EGU-INTERRUPT-NEG",
        obligation: "OB-EGU-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-EGU-INTERRUPT-END-POS",
        obligation: "OB-EGU-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-EGU-INTERRUPT-END-NEG",
        obligation: "OB-EGU-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-EGU-ENABLE-POS",
        obligation: "OB-EGU-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-EGU-ENABLE-NEG",
        obligation: "OB-EGU-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-EGU-ENABLE-READ-POS",
        obligation: "OB-EGU-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-EGU-ENABLE-READ-NEG",
        obligation: "OB-EGU-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-EGU-ACCESS-OTHER-POS",
        obligation: "OB-EGU-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-EGU-ACCESS-OTHER-NEG",
        obligation: "OB-EGU-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-EGU-RESERVED-POS",
        obligation: "OB-EGU-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-EGU-RESERVED-NEG",
        obligation: "OB-EGU-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-EGU-RESERVED-BITS-POS",
        obligation: "OB-EGU-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-EGU-RESERVED-BITS-NEG",
        obligation: "OB-EGU-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-EGU-TRIGGER-POS",
        obligation: "OB-EGU-TRIGGER",
        evidence: Evidence::Keeps(trigger),
    },
    ContractCheck {
        id: "CHK-EGU-TRIGGER-NEG",
        obligation: "OB-EGU-TRIGGER",
        evidence: Evidence::Refuses(trigger, Wrong::NextEvent),
    },
    ContractCheck {
        id: "CHK-EGU-ONE-EACH-POS",
        obligation: "OB-EGU-ONE-EACH",
        evidence: Evidence::Keeps(one_each),
    },
    ContractCheck {
        id: "CHK-EGU-ONE-EACH-NEG",
        obligation: "OB-EGU-ONE-EACH",
        evidence: Evidence::Refuses(one_each, Wrong::AllEvents),
    },
    ContractCheck {
        id: "CHK-EGU-RESET-POS",
        obligation: "OB-EGU-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-EGU-RESET-NEG",
        obligation: "OB-EGU-RESET",
        evidence: Evidence::Refuses(reset, Wrong::EnabledSurvives),
    },
];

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
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(INTEN, 0x8421)?;
    port.writes(INTENSET, 0x0002)?;
    port.writes(INTENCLR, 0x0400)?;
    port.reads(INTEN, 0x8023, "written, one bit more, and one less")?;
    for event in 0..EVENTS {
        port.writes(u64::from(4 * event), 1)?;
        port.reads(FIRST + u64::from(4 * event), 1, "each one has its own")?;
    }
    Ok(())
}

fn trigger(wrong: Option<Wrong>) -> Result<(), String> {
    for event in 0..EVENTS {
        let mut port = Port::started(wrong);
        port.writes(u64::from(4 * event), 1)?;
        port.reads(FIRST + u64::from(4 * event), 1, "the event of the task")?;
        let raised = port.passed_on(0);
        held(raised >> event & 1 != 0, || {
            format!("event {event} is not passed on")
        })?;
    }
    Ok(())
}

fn one_each(wrong: Option<Wrong>) -> Result<(), String> {
    for event in 0..EVENTS {
        let mut port = Port::started(wrong);
        port.writes(u64::from(4 * event), 1)?;
        let raised = port.passed_on(0);
        held(raised.count_ones() == 1, || {
            format!("task {event} makes {raised:#x}")
        })?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["a new one", "after a reset"] {
        port.reads(INTEN, 0, why)?;
        for event in 0..EVENTS {
            port.reads(FIRST + u64::from(4 * event), 0, why)?;
            port.writes(u64::from(4 * event), 1)?;
        }
        port.writes(INTENSET, 0xFFFF)?;
        port.resets();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-egu-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
