//! The watchdog's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the watchdogs that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET};
use Doing::{IsHalted, Runs, Sleeps};

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the register of the event.
const ENDED: u64 = 0x100;
/// What a request is.
const ASKS: u32 = 0x6E52_4635;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-WDT-MAP-POS",
        obligation: "OB-WDT-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-WDT-MAP-NEG",
        obligation: "OB-WDT-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-WDT-TASK-POS",
        obligation: "OB-WDT-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-WDT-TASK-NEG",
        obligation: "OB-WDT-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-WDT-TASK-OTHER-POS",
        obligation: "OB-WDT-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-WDT-TASK-OTHER-NEG",
        obligation: "OB-WDT-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-WDT-TASK-READ-POS",
        obligation: "OB-WDT-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-WDT-TASK-READ-NEG",
        obligation: "OB-WDT-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-WDT-EVENT-POS",
        obligation: "OB-WDT-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-WDT-EVENT-NEG",
        obligation: "OB-WDT-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-WDT-EVENT-OTHER-POS",
        obligation: "OB-WDT-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-WDT-EVENT-OTHER-NEG",
        obligation: "OB-WDT-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-WDT-EVENT-AGAIN-POS",
        obligation: "OB-WDT-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-WDT-EVENT-AGAIN-NEG",
        obligation: "OB-WDT-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-WDT-INTERRUPT-POS",
        obligation: "OB-WDT-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-WDT-INTERRUPT-NEG",
        obligation: "OB-WDT-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-WDT-INTERRUPT-END-POS",
        obligation: "OB-WDT-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-WDT-INTERRUPT-END-NEG",
        obligation: "OB-WDT-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-WDT-ENABLE-POS",
        obligation: "OB-WDT-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-WDT-ENABLE-NEG",
        obligation: "OB-WDT-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-WDT-ENABLE-READ-POS",
        obligation: "OB-WDT-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-WDT-ENABLE-READ-NEG",
        obligation: "OB-WDT-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-WDT-ACCESS-OTHER-POS",
        obligation: "OB-WDT-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-WDT-ACCESS-OTHER-NEG",
        obligation: "OB-WDT-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-WDT-RESERVED-POS",
        obligation: "OB-WDT-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-WDT-RESERVED-NEG",
        obligation: "OB-WDT-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-WDT-RESERVED-BITS-POS",
        obligation: "OB-WDT-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-WDT-RESERVED-BITS-NEG",
        obligation: "OB-WDT-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-WDT-READ-ONLY-POS",
        obligation: "OB-WDT-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-WDT-READ-ONLY-NEG",
        obligation: "OB-WDT-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-WDT-STARTS-POS",
        obligation: "OB-WDT-STARTS",
        evidence: Evidence::Keeps(starts),
    },
    ContractCheck {
        id: "CHK-WDT-STARTS-NEG",
        obligation: "OB-WDT-STARTS",
        evidence: Evidence::Refuses(starts, Wrong::StartsAtTheEnd),
    },
    ContractCheck {
        id: "CHK-WDT-TIME-POS",
        obligation: "OB-WDT-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-WDT-TIME-NEG",
        obligation: "OB-WDT-TIME",
        evidence: Evidence::Refuses(time, Wrong::OneStepShort),
    },
    ContractCheck {
        id: "CHK-WDT-START-AGAIN-POS",
        obligation: "OB-WDT-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-WDT-START-AGAIN-NEG",
        obligation: "OB-WDT-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::StartReloads),
    },
    ContractCheck {
        id: "CHK-WDT-RUNSTATUS-POS",
        obligation: "OB-WDT-RUNSTATUS",
        evidence: Evidence::Keeps(runstatus),
    },
    ContractCheck {
        id: "CHK-WDT-RUNSTATUS-NEG",
        obligation: "OB-WDT-RUNSTATUS",
        evidence: Evidence::Refuses(runstatus, Wrong::NeverSeenRunning),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-POS",
        obligation: "OB-WDT-RELOAD",
        evidence: Evidence::Keeps(reload),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-NEG",
        obligation: "OB-WDT-RELOAD",
        evidence: Evidence::Refuses(reload, Wrong::NeverReloads),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-ALL-POS",
        obligation: "OB-WDT-RELOAD-ALL",
        evidence: Evidence::Keeps(reload_all),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-ALL-NEG",
        obligation: "OB-WDT-RELOAD-ALL",
        evidence: Evidence::Refuses(reload_all, Wrong::OneIsEnough),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-OTHER-POS",
        obligation: "OB-WDT-RELOAD-OTHER",
        evidence: Evidence::Keeps(reload_other),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-OTHER-NEG",
        obligation: "OB-WDT-RELOAD-OTHER",
        evidence: Evidence::Refuses(reload_other, Wrong::AnyValueIsARequest),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-DISABLED-POS",
        obligation: "OB-WDT-RELOAD-DISABLED",
        evidence: Evidence::Keeps(reload_disabled),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-DISABLED-NEG",
        obligation: "OB-WDT-RELOAD-DISABLED",
        evidence: Evidence::Refuses(reload_disabled, Wrong::DisabledOnesReload),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-NEW-POS",
        obligation: "OB-WDT-RELOAD-NEW",
        evidence: Evidence::Keeps(reload_new),
    },
    ContractCheck {
        id: "CHK-WDT-RELOAD-NEW-NEG",
        obligation: "OB-WDT-RELOAD-NEW",
        evidence: Evidence::Refuses(reload_new, Wrong::RequestsStay),
    },
    ContractCheck {
        id: "CHK-WDT-REQSTATUS-POS",
        obligation: "OB-WDT-REQSTATUS",
        evidence: Evidence::Keeps(reqstatus),
    },
    ContractCheck {
        id: "CHK-WDT-REQSTATUS-NEG",
        obligation: "OB-WDT-REQSTATUS",
        evidence: Evidence::Refuses(reqstatus, Wrong::RequestsAreOnes),
    },
    ContractCheck {
        id: "CHK-WDT-REQUEST-EARLY-POS",
        obligation: "OB-WDT-REQUEST-EARLY",
        evidence: Evidence::Keeps(request_early),
    },
    ContractCheck {
        id: "CHK-WDT-REQUEST-EARLY-NEG",
        obligation: "OB-WDT-REQUEST-EARLY",
        evidence: Evidence::Refuses(request_early, Wrong::EarlyRequestsCount),
    },
    ContractCheck {
        id: "CHK-WDT-REQUEST-NONE-POS",
        obligation: "OB-WDT-REQUEST-NONE",
        evidence: Evidence::Keeps(request_none),
    },
    ContractCheck {
        id: "CHK-WDT-REQUEST-NONE-NEG",
        obligation: "OB-WDT-REQUEST-NONE",
        evidence: Evidence::Refuses(request_none, Wrong::NoneIsAll),
    },
    ContractCheck {
        id: "CHK-WDT-REQUEST-READ-POS",
        obligation: "OB-WDT-REQUEST-READ",
        evidence: Evidence::Keeps(request_read),
    },
    ContractCheck {
        id: "CHK-WDT-REQUEST-READ-NEG",
        obligation: "OB-WDT-REQUEST-READ",
        evidence: Evidence::Refuses(request_read, Wrong::RequestsAreRead),
    },
    ContractCheck {
        id: "CHK-WDT-CRV-SMALL-POS",
        obligation: "OB-WDT-CRV-SMALL",
        evidence: Evidence::Keeps(crv_small),
    },
    ContractCheck {
        id: "CHK-WDT-CRV-SMALL-NEG",
        obligation: "OB-WDT-CRV-SMALL",
        evidence: Evidence::Refuses(crv_small, Wrong::AtLeastFifteen),
    },
    ContractCheck {
        id: "CHK-WDT-RESETS-POS",
        obligation: "OB-WDT-RESETS",
        evidence: Evidence::Keeps(resets),
    },
    ContractCheck {
        id: "CHK-WDT-RESETS-NEG",
        obligation: "OB-WDT-RESETS",
        evidence: Evidence::Refuses(resets, Wrong::NeverResets),
    },
    ContractCheck {
        id: "CHK-WDT-RESETS-LATER-POS",
        obligation: "OB-WDT-RESETS-LATER",
        evidence: Evidence::Keeps(resets_later),
    },
    ContractCheck {
        id: "CHK-WDT-RESETS-LATER-NEG",
        obligation: "OB-WDT-RESETS-LATER",
        evidence: Evidence::Refuses(resets_later, Wrong::ResetsAtOnce),
    },
    ContractCheck {
        id: "CHK-WDT-RESETS-SURELY-POS",
        obligation: "OB-WDT-RESETS-SURELY",
        evidence: Evidence::Keeps(resets_surely),
    },
    ContractCheck {
        id: "CHK-WDT-RESETS-SURELY-NEG",
        obligation: "OB-WDT-RESETS-SURELY",
        evidence: Evidence::Refuses(resets_surely, Wrong::RequestSavesTheChip),
    },
    ContractCheck {
        id: "CHK-WDT-INTERRUPT-WHEN-POS",
        obligation: "OB-WDT-INTERRUPT-WHEN",
        evidence: Evidence::Keeps(interrupt_when),
    },
    ContractCheck {
        id: "CHK-WDT-INTERRUPT-WHEN-NEG",
        obligation: "OB-WDT-INTERRUPT-WHEN",
        evidence: Evidence::Refuses(interrupt_when, Wrong::DisabledIsAtOnce),
    },
    ContractCheck {
        id: "CHK-WDT-LOCKED-POS",
        obligation: "OB-WDT-LOCKED",
        evidence: Evidence::Keeps(locked),
    },
    ContractCheck {
        id: "CHK-WDT-LOCKED-NEG",
        obligation: "OB-WDT-LOCKED",
        evidence: Evidence::Refuses(locked, Wrong::NeverLocked),
    },
    ContractCheck {
        id: "CHK-WDT-RUNS-ON-POS",
        obligation: "OB-WDT-RUNS-ON",
        evidence: Evidence::Keeps(runs_on),
    },
    ContractCheck {
        id: "CHK-WDT-RUNS-ON-NEG",
        obligation: "OB-WDT-RUNS-ON",
        evidence: Evidence::Refuses(runs_on, Wrong::SurvivesAReset),
    },
    ContractCheck {
        id: "CHK-WDT-SLEEP-POS",
        obligation: "OB-WDT-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-WDT-SLEEP-NEG",
        obligation: "OB-WDT-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::NeverRests),
    },
    ContractCheck {
        id: "CHK-WDT-HALT-POS",
        obligation: "OB-WDT-HALT",
        evidence: Evidence::Keeps(halt),
    },
    ContractCheck {
        id: "CHK-WDT-HALT-NEG",
        obligation: "OB-WDT-HALT",
        evidence: Evidence::Refuses(halt, Wrong::OneBitForBoth),
    },
    ContractCheck {
        id: "CHK-WDT-PAUSE-END-POS",
        obligation: "OB-WDT-PAUSE-END",
        evidence: Evidence::Keeps(pause_end),
    },
    ContractCheck {
        id: "CHK-WDT-PAUSE-END-NEG",
        obligation: "OB-WDT-PAUSE-END",
        evidence: Evidence::Refuses(pause_end, Wrong::EndRestsToo),
    },
    ContractCheck {
        id: "CHK-WDT-RESET-POS",
        obligation: "OB-WDT-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-WDT-RESET-NEG",
        obligation: "OB-WDT-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetsToZero),
    },
];

impl Port {
    /// A watchdog that has just been started.
    fn runs(&mut self, reload: u32, enabled: u32) -> Result<(), String> {
        self.writes(CRV, reload)?;
        self.writes(RREN, enabled)?;
        self.writes(u64::from(4 * START), 1)
    }

    fn asks(&mut self, register: u64) -> Result<(), String> {
        self.writes(RR + 4 * register, ASKS)
    }

    /// Steps of the clock in which the chip is not reset.
    fn waits(&mut self, count: u32, doing: Doing) -> Result<(), String> {
        for step in 1..=count {
            held(!self.block.step(doing), || {
                format!("a reset at step {step} of {count}")
            })?;
        }
        Ok(())
    }

    /// The step that resets the chip.
    fn resets(&mut self, doing: Doing) -> Result<(), String> {
        held(self.block.step(doing), || "no reset".to_owned())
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
    port.writes(CRV, 0x1234_5678)?;
    port.writes(RREN, 0xA5)?;
    port.writes(CONFIG, 8)?;
    port.writes(INTENSET, 1)?;
    for (offset, wanted) in [
        (CRV, 0x1234_5678),
        (RREN, 0xA5),
        (REQSTATUS, 0xA5),
        (CONFIG, 8),
        (INTENCLR, 1),
        (RUNSTATUS, 0),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    port.writes(0, 1)?;
    for (register, left) in [(0, 0xA4), (2, 0xA0), (5, 0x80)] {
        port.asks(register)?;
        port.reads(REQSTATUS, left, "a register for each request")?;
    }
    Ok(())
}

fn starts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CRV, 20)?;
    port.waits(40, Runs)?;
    port.writes(0, 1)?;
    port.waits(20, Runs)?;
    port.resets(Runs)
}

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    for reload in [15, 16, 100, 3000] {
        let mut port = Port::started(wrong);
        port.runs(reload, 1)?;
        for after in ["the start", "a reload"] {
            for step in 0..reload {
                port.block.step(Runs);
                port.reads(ENDED, 0, &format!("step {step} after {after}"))?;
            }
            port.asks(0)?;
        }
        for _ in 0..=reload {
            port.block.step(Runs);
        }
        port.reads(ENDED, 1, "one step more")?;
    }
    Ok(())
}

/// The choice: nothing.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 3)?;
    port.asks(1)?;
    port.waits(12, Runs)?;
    port.writes(0, 1)?;
    port.reads(REQSTATUS, 1, "the request stands")?;
    port.waits(8, Runs)?;
    port.resets(Runs)
}

fn runstatus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RUNSTATUS, 0, "before the start")?;
    port.runs(20, 1)?;
    port.reads(RUNSTATUS, 1, "it runs")?;
    port.waits(5, Sleeps)?;
    port.reads(RUNSTATUS, 1, "and goes on")
}

fn reload(wrong: Option<Wrong>) -> Result<(), String> {
    for enabled in [1, 0x80, 0x18, 0xFF] {
        let mut port = Port::started(wrong);
        port.runs(20, enabled)?;
        port.waits(20, Runs)?;
        for register in (0..8).filter(|register| enabled >> register & 1 != 0) {
            port.asks(register)?;
        }
        port.waits(20, Runs)?;
        port.resets(Runs)?;
    }
    Ok(())
}

fn reload_all(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 0b111)?;
    port.waits(10, Runs)?;
    port.asks(0)?;
    port.asks(2)?;
    port.asks(0)?;
    port.waits(10, Runs)?;
    port.resets(Runs)
}

fn reload_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 1)?;
    port.waits(10, Runs)?;
    for value in [0, 1, ASKS ^ 1, ASKS ^ 0x8000_0000, !ASKS, u32::MAX] {
        port.writes(RR, value)?;
        port.reads(REQSTATUS, 1, "still missing")?;
    }
    port.waits(10, Runs)?;
    port.resets(Runs)
}

fn reload_disabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 0b10)?;
    port.waits(10, Runs)?;
    port.asks(0)?;
    port.asks(7)?;
    port.reads(REQSTATUS, 0b10, "the one that is enabled")?;
    port.waits(10, Runs)?;
    port.resets(Runs)
}

fn reload_new(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 0b11)?;
    for _ in 0..3 {
        port.waits(20, Runs)?;
        port.asks(1)?;
        port.reads(REQSTATUS, 0b01, "one is missing")?;
        port.asks(0)?;
        port.reads(REQSTATUS, 0b11, "both again")?;
    }
    port.waits(20, Runs)?;
    port.resets(Runs)
}

fn reqstatus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RREN, 0x0F)?;
    port.reads(REQSTATUS, 0x0F, "all that are enabled")?;
    port.writes(0, 1)?;
    port.asks(3)?;
    port.reads(REQSTATUS, 0x07, "one has asked")
}

/// The choice: it is forgotten.
fn request_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RREN, 3)?;
    port.asks(0)?;
    port.reads(REQSTATUS, 3, "before the start")?;
    port.writes(0, 1)?;
    port.reads(REQSTATUS, 3, "after it")
}

/// The choice: the counter is never reloaded.
fn request_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 0)?;
    port.waits(10, Runs)?;
    port.reads(REQSTATUS, 0, "none is missing")?;
    for register in 0..8 {
        port.asks(register)?;
    }
    port.waits(10, Runs)?;
    port.resets(Runs)
}

/// The choice: 0.
fn request_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 0xFF)?;
    for register in 0..8 {
        port.asks(register)?;
        port.reads(RR + 4 * register, 0, "a register that is only written")?;
    }
    Ok(())
}

/// The choice: like any other.
fn crv_small(wrong: Option<Wrong>) -> Result<(), String> {
    for reload in [0, 1, 14] {
        let mut port = Port::started(wrong);
        port.runs(reload, 1)?;
        port.reads(CRV, reload, "the value")?;
        port.waits(reload, Runs)?;
        port.resets(Runs)?;
    }
    Ok(())
}

fn resets(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(15, 1)?;
    port.waits(15, Runs)?;
    port.resets(Runs)?;
    port.reads(ENDED, 1, "with the event")
}

fn resets_later(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(INTENSET, 1)?;
    port.runs(15, 1)?;
    port.waits(16, Runs)?;
    port.reads(ENDED, 1, "the event")?;
    port.waits(1, Runs)?;
    port.resets(Runs)
}

fn resets_surely(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(INTENSET, 1)?;
    port.runs(15, 1)?;
    port.waits(16, Runs)?;
    port.asks(0)?;
    port.writes(ENDED, 0)?;
    port.waits(1, Runs)?;
    port.asks(0)?;
    port.resets(Runs)
}

/// The choice: it stays two steps.
fn interrupt_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(INTENSET, 1)?;
    port.runs(15, 1)?;
    port.waits(16, Runs)?;
    port.writes(INTENCLR, 1)?;
    port.waits(1, Runs)?;
    port.resets(Runs)
}

fn locked(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 3)?;
    for (offset, value) in [(CRV, 20), (RREN, 3), (CONFIG, 1)] {
        port.writes(offset, 0x38)?;
        port.reads(offset, value, "it is locked")?;
    }
    port.asks(0)?;
    port.asks(1)?;
    port.waits(20, Runs)?;
    port.resets(Runs)
}

fn runs_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(20, 1)?;
    port.writes(0, 0)?;
    port.reads(RUNSTATUS, 1, "there is no stop")?;
    port.after_a_reset();
    port.reads(RUNSTATUS, 0, "a reset ends it")?;
    port.writes(CRV, 77)?;
    port.reads(CRV, 77, "and opens the registers")
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, goes_on) in [(0, false), (1, true), (8, false), (9, true)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.runs(30, 1)?;
        port.waits(10, Sleeps)?;
        port.waits(if goes_on { 20 } else { 30 }, Runs)?;
        port.resets(Runs)?;
    }
    Ok(())
}

fn halt(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, goes_on) in [(0, false), (1, false), (8, true), (9, true)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.runs(30, 1)?;
        port.waits(10, IsHalted)?;
        port.waits(if goes_on { 20 } else { 30 }, Runs)?;
        port.resets(Runs)?;
    }
    Ok(())
}

/// The choice: they go on.
fn pause_end(wrong: Option<Wrong>) -> Result<(), String> {
    for doing in [Sleeps, IsHalted] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, 0)?;
        port.writes(INTENSET, 1)?;
        port.runs(15, 1)?;
        port.waits(16, Runs)?;
        port.waits(1, doing)?;
        port.resets(doing)?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, wanted) in [
        (ENDED, 0),
        (INTENSET, 0),
        (RUNSTATUS, 0),
        (REQSTATUS, 1),
        (CRV, u32::MAX),
        (RREN, 1),
        (CONFIG, 1),
    ] {
        port.reads(offset, wanted, "after a reset")?;
    }
    port.waits(5, Runs)
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-wdt-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
