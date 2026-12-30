//! The timer's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the timers that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET, SHORTS};
use semulith_core::env::AccessWidth::W;

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the register of the first compare's event.
const FIRST: u64 = 0x140;
const TIMER_MODE: u32 = 0;
const COUNTER_MODE: u32 = 1;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-TIM-MAP-POS",
        obligation: "OB-TIM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TIM-MAP-NEG",
        obligation: "OB-TIM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TIM-TASK-POS",
        obligation: "OB-TIM-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-TIM-TASK-NEG",
        obligation: "OB-TIM-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-TIM-TASK-OTHER-POS",
        obligation: "OB-TIM-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-TIM-TASK-OTHER-NEG",
        obligation: "OB-TIM-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-TIM-TASK-READ-POS",
        obligation: "OB-TIM-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-TIM-TASK-READ-NEG",
        obligation: "OB-TIM-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-TIM-EVENT-POS",
        obligation: "OB-TIM-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-TIM-EVENT-NEG",
        obligation: "OB-TIM-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-TIM-EVENT-OTHER-POS",
        obligation: "OB-TIM-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-TIM-EVENT-OTHER-NEG",
        obligation: "OB-TIM-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-TIM-EVENT-AGAIN-POS",
        obligation: "OB-TIM-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-TIM-EVENT-AGAIN-NEG",
        obligation: "OB-TIM-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-TIM-INTERRUPT-POS",
        obligation: "OB-TIM-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TIM-INTERRUPT-NEG",
        obligation: "OB-TIM-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-TIM-INTERRUPT-END-POS",
        obligation: "OB-TIM-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-TIM-INTERRUPT-END-NEG",
        obligation: "OB-TIM-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-TIM-ENABLE-POS",
        obligation: "OB-TIM-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-TIM-ENABLE-NEG",
        obligation: "OB-TIM-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-TIM-ENABLE-READ-POS",
        obligation: "OB-TIM-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-TIM-ENABLE-READ-NEG",
        obligation: "OB-TIM-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-TIM-SHORTCUT-POS",
        obligation: "OB-TIM-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-TIM-SHORTCUT-NEG",
        obligation: "OB-TIM-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-TIM-ACCESS-OTHER-POS",
        obligation: "OB-TIM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-TIM-ACCESS-OTHER-NEG",
        obligation: "OB-TIM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-TIM-RESERVED-POS",
        obligation: "OB-TIM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-TIM-RESERVED-NEG",
        obligation: "OB-TIM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-TIM-RESERVED-BITS-POS",
        obligation: "OB-TIM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-TIM-RESERVED-BITS-NEG",
        obligation: "OB-TIM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-TIM-INSTANCES-POS",
        obligation: "OB-TIM-INSTANCES",
        evidence: Evidence::Keeps(instances),
    },
    ContractCheck {
        id: "CHK-TIM-INSTANCES-NEG",
        obligation: "OB-TIM-INSTANCES",
        evidence: Evidence::Refuses(instances, Wrong::AllHaveSix),
    },
    ContractCheck {
        id: "CHK-TIM-STARTS-POS",
        obligation: "OB-TIM-STARTS",
        evidence: Evidence::Keeps(starts),
    },
    ContractCheck {
        id: "CHK-TIM-STARTS-NEG",
        obligation: "OB-TIM-STARTS",
        evidence: Evidence::Refuses(starts, Wrong::RunsAlways),
    },
    ContractCheck {
        id: "CHK-TIM-GOES-ON-POS",
        obligation: "OB-TIM-GOES-ON",
        evidence: Evidence::Keeps(goes_on),
    },
    ContractCheck {
        id: "CHK-TIM-GOES-ON-NEG",
        obligation: "OB-TIM-GOES-ON",
        evidence: Evidence::Refuses(goes_on, Wrong::StartClears),
    },
    ContractCheck {
        id: "CHK-TIM-RATE-POS",
        obligation: "OB-TIM-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-TIM-RATE-NEG",
        obligation: "OB-TIM-RATE",
        evidence: Evidence::Refuses(rate, Wrong::PrescalerIsLinear),
    },
    ContractCheck {
        id: "CHK-TIM-PRESCALER-PHASE-POS",
        obligation: "OB-TIM-PRESCALER-PHASE",
        evidence: Evidence::Keeps(prescaler_phase),
    },
    ContractCheck {
        id: "CHK-TIM-PRESCALER-PHASE-NEG",
        obligation: "OB-TIM-PRESCALER-PHASE",
        evidence: Evidence::Refuses(prescaler_phase, Wrong::FirstStepAtOnce),
    },
    ContractCheck {
        id: "CHK-TIM-PRESCALER-MORE-POS",
        obligation: "OB-TIM-PRESCALER-MORE",
        evidence: Evidence::Keeps(prescaler_more),
    },
    ContractCheck {
        id: "CHK-TIM-PRESCALER-MORE-NEG",
        obligation: "OB-TIM-PRESCALER-MORE",
        evidence: Evidence::Refuses(prescaler_more, Wrong::NineIsTheMost),
    },
    ContractCheck {
        id: "CHK-TIM-COUNTER-POS",
        obligation: "OB-TIM-COUNTER",
        evidence: Evidence::Keeps(counter),
    },
    ContractCheck {
        id: "CHK-TIM-COUNTER-NEG",
        obligation: "OB-TIM-COUNTER",
        evidence: Evidence::Refuses(counter, Wrong::CounterRunsByItself),
    },
    ContractCheck {
        id: "CHK-TIM-COUNT-TIMER-POS",
        obligation: "OB-TIM-COUNT-TIMER",
        evidence: Evidence::Keeps(count_timer),
    },
    ContractCheck {
        id: "CHK-TIM-COUNT-TIMER-NEG",
        obligation: "OB-TIM-COUNT-TIMER",
        evidence: Evidence::Refuses(count_timer, Wrong::CountsInBothModes),
    },
    ContractCheck {
        id: "CHK-TIM-MODE-OTHER-POS",
        obligation: "OB-TIM-MODE-OTHER",
        evidence: Evidence::Keeps(mode_other),
    },
    ContractCheck {
        id: "CHK-TIM-MODE-OTHER-NEG",
        obligation: "OB-TIM-MODE-OTHER",
        evidence: Evidence::Refuses(mode_other, Wrong::OtherModesAreTimers),
    },
    ContractCheck {
        id: "CHK-TIM-WIDTH-POS",
        obligation: "OB-TIM-WIDTH",
        evidence: Evidence::Keeps(width),
    },
    ContractCheck {
        id: "CHK-TIM-WIDTH-NEG",
        obligation: "OB-TIM-WIDTH",
        evidence: Evidence::Refuses(width, Wrong::WidthsInOrder),
    },
    ContractCheck {
        id: "CHK-TIM-OVERFLOW-POS",
        obligation: "OB-TIM-OVERFLOW",
        evidence: Evidence::Keeps(overflow),
    },
    ContractCheck {
        id: "CHK-TIM-OVERFLOW-NEG",
        obligation: "OB-TIM-OVERFLOW",
        evidence: Evidence::Refuses(overflow, Wrong::StaysAtTheEnd),
    },
    ContractCheck {
        id: "CHK-TIM-RUNNING-CHANGE-POS",
        obligation: "OB-TIM-RUNNING-CHANGE",
        evidence: Evidence::Keeps(running_change),
    },
    ContractCheck {
        id: "CHK-TIM-RUNNING-CHANGE-NEG",
        obligation: "OB-TIM-RUNNING-CHANGE",
        evidence: Evidence::Refuses(running_change, Wrong::ChangesWait),
    },
    ContractCheck {
        id: "CHK-TIM-NARROWER-POS",
        obligation: "OB-TIM-NARROWER",
        evidence: Evidence::Keeps(narrower),
    },
    ContractCheck {
        id: "CHK-TIM-NARROWER-NEG",
        obligation: "OB-TIM-NARROWER",
        evidence: Evidence::Refuses(narrower, Wrong::KeepsItsUpperBits),
    },
    ContractCheck {
        id: "CHK-TIM-CLEARS-POS",
        obligation: "OB-TIM-CLEARS",
        evidence: Evidence::Keeps(clears),
    },
    ContractCheck {
        id: "CHK-TIM-CLEARS-NEG",
        obligation: "OB-TIM-CLEARS",
        evidence: Evidence::Refuses(clears, Wrong::ClearStops),
    },
    ContractCheck {
        id: "CHK-TIM-CAPTURES-POS",
        obligation: "OB-TIM-CAPTURES",
        evidence: Evidence::Keeps(captures),
    },
    ContractCheck {
        id: "CHK-TIM-CAPTURES-NEG",
        obligation: "OB-TIM-CAPTURES",
        evidence: Evidence::Refuses(captures, Wrong::CapturesInTheFirst),
    },
    ContractCheck {
        id: "CHK-TIM-COMPARES-POS",
        obligation: "OB-TIM-COMPARES",
        evidence: Evidence::Keeps(compares),
    },
    ContractCheck {
        id: "CHK-TIM-COMPARES-NEG",
        obligation: "OB-TIM-COMPARES",
        evidence: Evidence::Refuses(compares, Wrong::ComparesOneLater),
    },
    ContractCheck {
        id: "CHK-TIM-COMPARE-STANDS-POS",
        obligation: "OB-TIM-COMPARE-STANDS",
        evidence: Evidence::Keeps(compare_stands),
    },
    ContractCheck {
        id: "CHK-TIM-COMPARE-STANDS-NEG",
        obligation: "OB-TIM-COMPARE-STANDS",
        evidence: Evidence::Refuses(compare_stands, Wrong::WritesCompareToo),
    },
    ContractCheck {
        id: "CHK-TIM-COMPARE-WIDTH-POS",
        obligation: "OB-TIM-COMPARE-WIDTH",
        evidence: Evidence::Keeps(compare_width),
    },
    ContractCheck {
        id: "CHK-TIM-COMPARE-WIDTH-NEG",
        obligation: "OB-TIM-COMPARE-WIDTH",
        evidence: Evidence::Refuses(compare_width, Wrong::ComparesAllBits),
    },
    ContractCheck {
        id: "CHK-TIM-CC-WHOLE-POS",
        obligation: "OB-TIM-CC-WHOLE",
        evidence: Evidence::Keeps(cc_whole),
    },
    ContractCheck {
        id: "CHK-TIM-CC-WHOLE-NEG",
        obligation: "OB-TIM-CC-WHOLE",
        evidence: Evidence::Refuses(cc_whole, Wrong::KeepsTheWidth),
    },
    ContractCheck {
        id: "CHK-TIM-STOP-FIRST-POS",
        obligation: "OB-TIM-STOP-FIRST",
        evidence: Evidence::Keeps(stop_first),
    },
    ContractCheck {
        id: "CHK-TIM-STOP-FIRST-NEG",
        obligation: "OB-TIM-STOP-FIRST",
        evidence: Evidence::Refuses(stop_first, Wrong::LastOneCounts),
    },
    ContractCheck {
        id: "CHK-TIM-SHUTDOWN-POS",
        obligation: "OB-TIM-SHUTDOWN",
        evidence: Evidence::Keeps(shutdown),
    },
    ContractCheck {
        id: "CHK-TIM-SHUTDOWN-NEG",
        obligation: "OB-TIM-SHUTDOWN",
        evidence: Evidence::Refuses(shutdown, Wrong::ShutdownKeepsTheCounter),
    },
    ContractCheck {
        id: "CHK-TIM-RESET-POS",
        obligation: "OB-TIM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TIM-RESET-NEG",
        obligation: "OB-TIM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::PrescalerSurvives),
    },
];

impl Port {
    fn does(&mut self, task: u32) -> Result<(), String> {
        self.writes(u64::from(4 * task), 1)
    }

    fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            self.block.tick();
        }
    }

    /// Hold the counter to one value. Register 3 takes it.
    fn is_at(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        self.does(CAPTURE + 3)?;
        self.reads(CC + 12, wanted, why)
    }

    /// A counter of `width` that a program counts by itself, at `value`.
    fn counts_from(&mut self, width: u32, value: u32) -> Result<(), String> {
        self.writes(MODE, COUNTER_MODE)?;
        self.writes(BITMODE, width)?;
        self.does(START)?;
        self.block.put(value);
        Ok(())
    }

    /// Hold the event of register `index` to one answer, and clear it.
    fn has(&mut self, index: u64, wanted: u32, why: &str) -> Result<(), String> {
        self.reads(FIRST + 4 * index, wanted, why)?;
        self.writes(FIRST + 4 * index, 0)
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
fn shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(START)?;
    port.block.put(5);
    port.takes_its_shortcuts(|odd, task| {
        let (counter, is_running) = (odd.timer.counter, odd.timer.is_running());
        odd.tick();
        odd.timer.start(START);
        odd.put(5);
        match task {
            CLEAR => counter == 0,
            _ => !is_running,
        }
    })
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, data) in [
        (MODE, 1),
        (BITMODE, 2),
        (PRESCALER, 7),
        (SHORTS, 0x0102),
        (INTENSET, 0x21_0000),
        (INTENCLR, 0x01_0000),
    ] {
        port.writes(offset, data)?;
    }
    for index in 0..6 {
        port.writes(CC + 4 * index, 0x100 + index as u32)?;
    }
    for (offset, wanted) in [
        (MODE, 1),
        (BITMODE, 2),
        (PRESCALER, 7),
        (SHORTS, 0x0102),
        (INTENSET, 0x20_0000),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    for index in 0..6 {
        port.reads(
            CC + 4 * index,
            0x100 + index as u32,
            "a register of its own",
        )?;
    }
    Ok(())
}

fn instances(wrong: Option<Wrong>) -> Result<(), String> {
    for (has_six, count) in [(false, 4), (true, 6)] {
        let mut port = Port::of(has_six, wrong);
        port.writes(INTENSET, u32::MAX)?;
        port.reads(INTENSET, ((1 << count) - 1) << COMPARE, "its events")?;
        port.writes(SHORTS, u32::MAX)?;
        port.reads(SHORTS, ((1 << count) - 1) * 0x101, "its shortcuts")?;
        for index in 0..6 {
            port.writes(CC + 4 * index, 9)?;
            port.reads(
                CC + 4 * index,
                if index < count { 9 } else { 0 },
                "its registers",
            )?;
            port.writes(u64::from(4 * CAPTURE) + 4 * index, 1)?;
            port.reads(CC + 4 * index, 0, "its captures")?;
        }
        let strays = port.block.signals().strays();
        held(strays == 4 * (6 - count), || {
            format!("{strays} noted with {count} registers")
        })?;
    }
    Ok(())
}

fn starts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PRESCALER, 0)?;
    port.ticks(9);
    port.is_at(0, "not started")?;
    port.does(START)?;
    port.ticks(9);
    port.is_at(9, "it runs")?;
    port.does(STOP)?;
    port.ticks(9);
    port.is_at(9, "stopped")
}

fn goes_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PRESCALER, 0)?;
    port.does(START)?;
    port.ticks(7);
    port.does(STOP)?;
    port.ticks(1);
    port.does(START)?;
    port.is_at(7, "a start leaves the counter")?;
    port.ticks(3);
    port.is_at(10, "it goes on from there")?;
    port.does(START)?;
    port.is_at(10, "a second start does nothing")
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for prescaler in 0..=9 {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, prescaler)?;
        port.does(START)?;
        port.ticks((3 << prescaler) - 1);
        port.is_at(2, "a cycle before the third step")?;
        port.ticks(1);
        port.is_at(3, "the third step")?;
        port.ticks(5 << prescaler);
        port.is_at(8, "five more")?;
    }
    Ok(())
}

/// The choice: a whole step after START and after CLEAR, and STOP forgets what has passed.
fn prescaler_phase(wrong: Option<Wrong>) -> Result<(), String> {
    for task in [START, CLEAR] {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, 3)?;
        port.does(START)?;
        port.ticks(5);
        if task == START {
            port.does(STOP)?;
            port.ticks(1);
        }
        port.does(task)?;
        port.ticks(7);
        port.is_at(0, "not a whole step yet")?;
        port.ticks(1);
        port.is_at(1, "the first step")?;
    }
    Ok(())
}

/// The choice: such a value divides by its power of two as well.
fn prescaler_more(wrong: Option<Wrong>) -> Result<(), String> {
    for prescaler in 10..16 {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, prescaler)?;
        port.does(START)?;
        port.ticks((1 << prescaler) - 1);
        port.is_at(0, "not a whole step yet")?;
        port.ticks(1);
        port.is_at(1, "the first step")?;
    }
    Ok(())
}

fn counter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MODE, COUNTER_MODE)?;
    port.writes(PRESCALER, 0)?;
    port.does(COUNT)?;
    port.is_at(0, "not started")?;
    port.does(START)?;
    port.ticks(20);
    port.is_at(0, "the clock does nothing")?;
    for wanted in 1..4 {
        port.does(COUNT)?;
        port.is_at(wanted, "one more")?;
    }
    port.does(STOP)?;
    port.does(COUNT)?;
    port.is_at(3, "stopped")
}

fn count_timer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MODE, TIMER_MODE)?;
    port.does(START)?;
    port.does(COUNT)?;
    port.is_at(0, "a timer does not count tasks")
}

/// The choice: both values are a counter.
fn mode_other(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [2, 3] {
        let mut port = Port::started(wrong);
        port.writes(MODE, mode)?;
        port.reads(MODE, mode, "the value is kept")?;
        port.writes(PRESCALER, 0)?;
        port.does(START)?;
        port.ticks(3);
        port.is_at(0, "the clock does nothing")?;
        port.does(COUNT)?;
        port.is_at(1, "a task counts")?;
    }
    Ok(())
}

/// The widths, by their value in the register.
const WIDTHS: [u32; 4] = [0xFFFF, 0xFF, 0xFF_FFFF, u32::MAX];

fn width(wrong: Option<Wrong>) -> Result<(), String> {
    for (width, most) in (0..).zip(WIDTHS) {
        let mut port = Port::started(wrong);
        port.counts_from(width, most - 1)?;
        port.does(COUNT)?;
        port.is_at(most, "the highest value")?;
        port.does(COUNT)?;
        port.block.put(most >> 1);
        port.does(COUNT)?;
        port.is_at((most >> 1) + 1, "the highest bit is there")?;
        let mut port = Port::started(wrong);
        port.counts_from(width, most)?;
        port.does(COUNT)?;
        port.does(CAPTURE + 3)?;
        let after = port.load(CC + 12, W);
        held(after != Ok(u64::from(most) + 1), || {
            format!("{after:x?} with the width {width}")
        })?;
    }
    Ok(())
}

fn overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.counts_from(0, 0xFFFF)?;
    port.does(COUNT)?;
    port.is_at(0, "it starts over")?;
    port.has(0, 1, "and this is a step like others")?;
    port.does(COUNT)?;
    port.is_at(1, "and goes on")
}

/// The choice: at once.
fn running_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(START)?;
    port.ticks(16);
    port.is_at(1, "sixteen cycles for a step")?;
    port.writes(PRESCALER, 1)?;
    port.ticks(2);
    port.is_at(2, "two cycles for a step")?;
    port.block.put(0x1FF);
    port.writes(BITMODE, 1)?;
    port.is_at(0xFF, "eight bits")
}

/// The choice: the upper bits are lost.
fn narrower(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(BITMODE, 3)?;
    port.block.put(0x1234_5678);
    port.writes(BITMODE, 0)?;
    port.writes(BITMODE, 3)?;
    port.is_at(0x5678, "16 bits are left")
}

fn clears(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PRESCALER, 0)?;
    port.does(START)?;
    port.ticks(4);
    port.does(CLEAR)?;
    port.is_at(0, "cleared")?;
    port.ticks(2);
    port.is_at(2, "it still runs")
}

fn captures(wrong: Option<Wrong>) -> Result<(), String> {
    for index in 0..6 {
        let mut port = Port::started(wrong);
        port.block.put(0x77);
        port.does(CAPTURE + index)?;
        for other in 0..6 {
            let wanted = if other == index { 0x77 } else { 0 };
            port.reads(CC + u64::from(4 * other), wanted, "the one that was asked")?;
        }
        port.does(START)?;
        port.ticks(16);
        port.reads(CC + u64::from(4 * index), 0x77, "it is a copy")?;
    }
    Ok(())
}

fn compares(wrong: Option<Wrong>) -> Result<(), String> {
    for index in 0..6 {
        let mut port = Port::started(wrong);
        for other in 0..6 {
            port.writes(CC + 4 * other, 0x40)?;
        }
        port.writes(CC + 4 * index, 0x21)?;
        port.counts_from(0, 0x1F)?;
        for (wanted, why) in [(0, "one before"), (1, "it is there"), (0, "one behind")] {
            port.does(COUNT)?;
            port.has(index, wanted, why)?;
        }
        for other in 0..6 {
            port.has(other, 0, "the others wait")?;
        }
    }
    Ok(())
}

fn compare_stands(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.counts_from(0, 5)?;
    port.writes(CC, 5)?;
    port.has(0, 0, "written while it is there")?;
    port.writes(CC + 4, 0)?;
    port.does(CLEAR)?;
    port.has(1, 0, "cleared to it")?;
    port.does(CAPTURE + 2)?;
    port.has(2, 0, "captured")
}

fn compare_width(wrong: Option<Wrong>) -> Result<(), String> {
    for (width, most) in (0..).zip(WIDTHS) {
        let mut port = Port::started(wrong);
        port.counts_from(width, 0x21)?;
        port.writes(CC, !most | 0x22)?;
        port.writes(CC + 4, (most >> 1) + 0x24)?;
        port.does(COUNT)?;
        port.has(0, 1, "the bits above do not count")?;
        port.does(COUNT)?;
        port.has(1, 0, "the highest bit counts")?;
    }
    Ok(())
}

fn cc_whole(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for width in 0..4 {
        port.writes(BITMODE, width)?;
        port.writes(CC, 0xFEDC_BA98)?;
        port.reads(CC, 0xFEDC_BA98, "all 32 bits")?;
    }
    port.writes(BITMODE, 1)?;
    port.reads(CC, 0xFEDC_BA98, "they stay")
}

fn stop_first(wrong: Option<Wrong>) -> Result<(), String> {
    for order in [[START, STOP], [STOP, START]] {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, 0)?;
        for task in order {
            port.does(task)?;
        }
        port.ticks(4);
        port.is_at(0, "it does not run")?;
        port.does(START)?;
        port.ticks(4);
        port.is_at(4, "a start in a later period counts")?;
    }
    Ok(())
}

/// The choice: a stop, and the counter is cleared.
fn shutdown(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PRESCALER, 0)?;
    port.does(START)?;
    port.ticks(4);
    port.does(SHUTDOWN)?;
    port.does(START)?;
    port.is_at(
        0,
        "cleared, and a start in the same period counts as little as after a stop",
    )?;
    port.ticks(4);
    port.is_at(0, "stopped")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["a new one", "after a reset"] {
        for offset in [MODE, BITMODE, SHORTS, INTENSET, FIRST, CC, CC + 4, CC + 20] {
            port.reads(offset, 0, why)?;
        }
        port.reads(PRESCALER, 4, why)?;
        port.ticks(40);
        port.is_at(0, why)?;
        port.does(START)?;
        for (offset, data) in [
            (MODE, 1),
            (BITMODE, 2),
            (PRESCALER, 1),
            (SHORTS, 1),
            (INTENSET, 1 << 16),
            (CC, 1),
            (CC + 20, 7),
        ] {
            port.writes(offset, data)?;
        }
        port.does(COUNT)?;
        port.does(CAPTURE + 1)?;
        port.block.resets();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-timer-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
