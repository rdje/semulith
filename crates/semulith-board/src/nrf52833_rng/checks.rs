//! The random number generator's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the generators that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET, SHORTS};

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the register of the event.
const READY: u64 = 0x100;
/// Offsets of the tasks.
const STARTS: u64 = 0;
const STOPS: u64 = 4;
/// The seed of the examinations, and the first numbers that follow from it.
const SEED: u64 = 1_234_567;
const FIRST: [u32; 8] = [89, 44, 136, 63, 227, 108, 151, 70];

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-RNG-MAP-POS",
        obligation: "OB-RNG-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-RNG-MAP-NEG",
        obligation: "OB-RNG-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-RNG-TASK-POS",
        obligation: "OB-RNG-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-RNG-TASK-NEG",
        obligation: "OB-RNG-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-RNG-TASK-OTHER-POS",
        obligation: "OB-RNG-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-RNG-TASK-OTHER-NEG",
        obligation: "OB-RNG-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-RNG-TASK-READ-POS",
        obligation: "OB-RNG-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-RNG-TASK-READ-NEG",
        obligation: "OB-RNG-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-RNG-EVENT-POS",
        obligation: "OB-RNG-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-RNG-EVENT-NEG",
        obligation: "OB-RNG-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-RNG-EVENT-OTHER-POS",
        obligation: "OB-RNG-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-RNG-EVENT-OTHER-NEG",
        obligation: "OB-RNG-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-RNG-EVENT-AGAIN-POS",
        obligation: "OB-RNG-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-RNG-EVENT-AGAIN-NEG",
        obligation: "OB-RNG-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-RNG-INTERRUPT-POS",
        obligation: "OB-RNG-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-RNG-INTERRUPT-NEG",
        obligation: "OB-RNG-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-RNG-INTERRUPT-END-POS",
        obligation: "OB-RNG-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-RNG-INTERRUPT-END-NEG",
        obligation: "OB-RNG-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-RNG-ENABLE-POS",
        obligation: "OB-RNG-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-RNG-ENABLE-NEG",
        obligation: "OB-RNG-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-RNG-ENABLE-READ-POS",
        obligation: "OB-RNG-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-RNG-ENABLE-READ-NEG",
        obligation: "OB-RNG-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-RNG-SHORTCUT-POS",
        obligation: "OB-RNG-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-RNG-SHORTCUT-NEG",
        obligation: "OB-RNG-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-RNG-ACCESS-OTHER-POS",
        obligation: "OB-RNG-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-RNG-ACCESS-OTHER-NEG",
        obligation: "OB-RNG-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-RNG-RESERVED-POS",
        obligation: "OB-RNG-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-RNG-RESERVED-NEG",
        obligation: "OB-RNG-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-RNG-RESERVED-BITS-POS",
        obligation: "OB-RNG-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-RNG-RESERVED-BITS-NEG",
        obligation: "OB-RNG-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-RNG-READ-ONLY-POS",
        obligation: "OB-RNG-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-RNG-READ-ONLY-NEG",
        obligation: "OB-RNG-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-RNG-STARTS-POS",
        obligation: "OB-RNG-STARTS",
        evidence: Evidence::Keeps(starts),
    },
    ContractCheck {
        id: "CHK-RNG-STARTS-NEG",
        obligation: "OB-RNG-STARTS",
        evidence: Evidence::Refuses(starts, Wrong::OnlyOne),
    },
    ContractCheck {
        id: "CHK-RNG-STOPS-POS",
        obligation: "OB-RNG-STOPS",
        evidence: Evidence::Keeps(stops),
    },
    ContractCheck {
        id: "CHK-RNG-STOPS-NEG",
        obligation: "OB-RNG-STOPS",
        evidence: Evidence::Refuses(stops, Wrong::StopIsDeaf),
    },
    ContractCheck {
        id: "CHK-RNG-EACH-POS",
        obligation: "OB-RNG-EACH",
        evidence: Evidence::Keeps(each),
    },
    ContractCheck {
        id: "CHK-RNG-EACH-NEG",
        obligation: "OB-RNG-EACH",
        evidence: Evidence::Refuses(each, Wrong::EventComesFirst),
    },
    ContractCheck {
        id: "CHK-RNG-OVERWRITTEN-POS",
        obligation: "OB-RNG-OVERWRITTEN",
        evidence: Evidence::Keeps(overwritten),
    },
    ContractCheck {
        id: "CHK-RNG-OVERWRITTEN-NEG",
        obligation: "OB-RNG-OVERWRITTEN",
        evidence: Evidence::Refuses(overwritten, Wrong::WaitsForTheReader),
    },
    ContractCheck {
        id: "CHK-RNG-NUMBERS-POS",
        obligation: "OB-RNG-NUMBERS",
        evidence: Evidence::Keeps(numbers),
    },
    ContractCheck {
        id: "CHK-RNG-NUMBERS-NEG",
        obligation: "OB-RNG-NUMBERS",
        evidence: Evidence::Refuses(numbers, Wrong::AlwaysTheSame),
    },
    ContractCheck {
        id: "CHK-RNG-BIAS-POS",
        obligation: "OB-RNG-BIAS",
        evidence: Evidence::Keeps(bias),
    },
    ContractCheck {
        id: "CHK-RNG-BIAS-NEG",
        obligation: "OB-RNG-BIAS",
        evidence: Evidence::Refuses(bias, Wrong::LeansWithoutIt),
    },
    ContractCheck {
        id: "CHK-RNG-CORRECTION-POS",
        obligation: "OB-RNG-CORRECTION",
        evidence: Evidence::Keeps(correction),
    },
    ContractCheck {
        id: "CHK-RNG-CORRECTION-NEG",
        obligation: "OB-RNG-CORRECTION",
        evidence: Evidence::Refuses(correction, Wrong::CorrectionIsFree),
    },
    ContractCheck {
        id: "CHK-RNG-TIME-POS",
        obligation: "OB-RNG-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-RNG-TIME-NEG",
        obligation: "OB-RNG-TIME",
        evidence: Evidence::Refuses(time, Wrong::OneMicrosecondLess),
    },
    ContractCheck {
        id: "CHK-RNG-FIRST-POS",
        obligation: "OB-RNG-FIRST",
        evidence: Evidence::Keeps(first),
    },
    ContractCheck {
        id: "CHK-RNG-FIRST-NEG",
        obligation: "OB-RNG-FIRST",
        evidence: Evidence::Refuses(first, Wrong::NoDelay),
    },
    ContractCheck {
        id: "CHK-RNG-START-AGAIN-POS",
        obligation: "OB-RNG-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-RNG-START-AGAIN-NEG",
        obligation: "OB-RNG-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::StartBeginsAgain),
    },
    ContractCheck {
        id: "CHK-RNG-STOP-HALF-POS",
        obligation: "OB-RNG-STOP-HALF",
        evidence: Evidence::Keeps(stop_half),
    },
    ContractCheck {
        id: "CHK-RNG-STOP-HALF-NEG",
        obligation: "OB-RNG-STOP-HALF",
        evidence: Evidence::Refuses(stop_half, Wrong::StopClears),
    },
    ContractCheck {
        id: "CHK-RNG-CONFIG-WHEN-POS",
        obligation: "OB-RNG-CONFIG-WHEN",
        evidence: Evidence::Keeps(config_when),
    },
    ContractCheck {
        id: "CHK-RNG-CONFIG-WHEN-NEG",
        obligation: "OB-RNG-CONFIG-WHEN",
        evidence: Evidence::Refuses(config_when, Wrong::CountsAtOnce),
    },
    ContractCheck {
        id: "CHK-RNG-RESET-POS",
        obligation: "OB-RNG-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-RNG-RESET-NEG",
        obligation: "OB-RNG-RESET",
        evidence: Evidence::Refuses(reset, Wrong::CorrectsFromTheReset),
    },
];

impl Port {
    /// So many microseconds, and the numbers that came in them, each with its moment.
    fn waits(&mut self, microseconds: u32) -> Vec<(u32, u32)> {
        let mut numbers = Vec::new();
        for now in 1..=microseconds {
            self.block.step();
            if self.passed_on(0) & 1 << VALRDY != 0 {
                numbers.push((now, self.block.value().into()));
            }
        }
        numbers
    }

    /// The same, held against what is wanted.
    fn makes(&mut self, microseconds: u32, wanted: &[(u32, u32)]) -> Result<(), String> {
        let numbers = self.waits(microseconds);
        held(numbers == wanted, || {
            format!("{numbers:?} instead of {wanted:?}")
        })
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
fn shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.takes_its_shortcuts(|odd, _stop| {
        let is_running = odd.generator.is_running();
        odd.generator.start(START);
        !is_running
    })
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, 1)?;
    port.writes(SHORTS, 1)?;
    port.writes(INTENSET, 1)?;
    port.writes(STARTS, 1)?;
    port.waits(248);
    for (offset, wanted) in [
        (READY, 1),
        (SHORTS, 1),
        (INTENSET, 1),
        (INTENCLR, 1),
        (CONFIG, 1),
        (VALUE, FIRST[0]),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    Ok(())
}

fn starts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.makes(1000, &[])?;
    port.writes(STARTS, 1)?;
    let numbers = port.waits(128 + 30 * 50);
    held(numbers.len() == 50, || format!("{} numbers", numbers.len()))
}

fn stops(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(200);
    port.writes(STOPS, 1)?;
    port.makes(1000, &[])?;
    port.writes(STARTS, 1)?;
    port.makes(158, &[(158, FIRST[2])])
}

fn each(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(128);
    for number in FIRST {
        for _ in 0..29 {
            port.block.step();
            port.reads(READY, 0, "no event yet")?;
        }
        port.block.step();
        port.reads(READY, 1, "the event")?;
        port.reads(VALUE, number, "and its number")?;
        port.writes(READY, 0)?;
    }
    Ok(())
}

fn overwritten(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(128);
    let mut last = 0;
    for number in FIRST {
        for _ in 0..29 {
            port.block.step();
            port.reads(VALUE, last, "it is still there")?;
        }
        port.block.step();
        port.reads(VALUE, number, "nobody has cleared the event")?;
        last = number;
    }
    Ok(())
}

/// The choice: a sequence that goes on after a reset.
fn numbers(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for part in FIRST.chunks(4) {
        port.writes(STARTS, 1)?;
        let numbers: Vec<_> = port
            .waits(128 + 4 * 30)
            .iter()
            .map(|number| number.1)
            .collect();
        held(numbers == part, || {
            format!("{numbers:?} instead of {part:?}")
        })?;
        port.is_reset();
    }
    Ok(())
}

/// The choice: there is none.
fn bias(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    let ones: u32 = port
        .waits(128 + 30 * 4000)
        .iter()
        .map(|number| number.1.count_ones())
        .sum();
    // 32,000 bits: a tenth of a half more or less is ten times what chance does.
    held((14_400..17_600).contains(&ones), || {
        format!("{ones} ones in 32000 bits")
    })
}

fn correction(wrong: Option<Wrong>) -> Result<(), String> {
    let count = |config| {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.writes(STARTS, 1)?;
        Ok::<_, String>(port.waits(6000).len())
    };
    let (without, with) = (count(0)?, count(1)?);
    held(with != 0 && with < without, || {
        format!("{with} numbers with it, {without} without")
    })
}

/// The choice: always the typical time.
fn time(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, time) in [(0, 30), (1, 120)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.writes(STARTS, 1)?;
        port.waits(128 + time);
        port.makes(
            3 * time,
            &[(time, FIRST[1]), (2 * time, FIRST[2]), (3 * time, FIRST[3])],
        )?;
    }
    Ok(())
}

fn first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for number in &FIRST[..3] {
        port.writes(STARTS, 1)?;
        port.makes(158, &[(158, *number)])?;
        port.writes(STOPS, 1)?;
    }
    Ok(())
}

/// The choice: nothing.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(100);
    port.writes(STARTS, 1)?;
    port.makes(58, &[(58, FIRST[0])])
}

/// The choice: it is lost, and the last one stays.
fn stop_half(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(158 + 29);
    port.writes(STOPS, 1)?;
    port.waits(100);
    port.reads(VALUE, FIRST[0], "the last one")?;
    port.writes(STARTS, 1)?;
    port.makes(158, &[(158, FIRST[1])])
}

/// The choice: from the next number on.
fn config_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(STARTS, 1)?;
    port.waits(158 + 10);
    port.writes(CONFIG, 1)?;
    port.makes(140, &[(20, FIRST[1]), (140, FIRST[2])])
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [READY, SHORTS, INTENSET, CONFIG, VALUE] {
        port.reads(offset, 0, "after a reset")?;
    }
    port.makes(1000, &[])
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-rng-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
