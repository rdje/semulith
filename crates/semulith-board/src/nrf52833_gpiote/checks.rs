//! The contract checks of the tasks and events of pins, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the devices that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET};

mod wrong;
use wrong::{Port, Wrong};

/// Offset of the register of the first channel's event, and of the event of a whole port.
const IN: u64 = 0x100;
const PORT: u64 = 0x17C;
/// Values of `MODE`, and of `POLARITY` at its place.
const EVENT: u32 = 1;
const TASK: u32 = 3;
const RISES: u32 = 1 << 16;
const FALLS: u32 = 2 << 16;
const BOTH: u32 = 3 << 16;
const HIGH: u32 = 1 << 20;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PEV-MAP-POS",
        obligation: "OB-PEV-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PEV-MAP-NEG",
        obligation: "OB-PEV-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-POS",
        obligation: "OB-PEV-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-NEG",
        obligation: "OB-PEV-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-OTHER-POS",
        obligation: "OB-PEV-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-OTHER-NEG",
        obligation: "OB-PEV-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-READ-POS",
        obligation: "OB-PEV-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-READ-NEG",
        obligation: "OB-PEV-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-POS",
        obligation: "OB-PEV-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-NEG",
        obligation: "OB-PEV-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-OTHER-POS",
        obligation: "OB-PEV-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-OTHER-NEG",
        obligation: "OB-PEV-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-AGAIN-POS",
        obligation: "OB-PEV-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-AGAIN-NEG",
        obligation: "OB-PEV-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-PEV-INTERRUPT-POS",
        obligation: "OB-PEV-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-PEV-INTERRUPT-NEG",
        obligation: "OB-PEV-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-PEV-INTERRUPT-END-POS",
        obligation: "OB-PEV-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-PEV-INTERRUPT-END-NEG",
        obligation: "OB-PEV-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-PEV-ENABLE-POS",
        obligation: "OB-PEV-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-PEV-ENABLE-NEG",
        obligation: "OB-PEV-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-PEV-ENABLE-READ-POS",
        obligation: "OB-PEV-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-PEV-ENABLE-READ-NEG",
        obligation: "OB-PEV-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-PEV-ACCESS-OTHER-POS",
        obligation: "OB-PEV-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PEV-ACCESS-OTHER-NEG",
        obligation: "OB-PEV-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PEV-RESERVED-POS",
        obligation: "OB-PEV-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PEV-RESERVED-NEG",
        obligation: "OB-PEV-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PEV-RESERVED-BITS-POS",
        obligation: "OB-PEV-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PEV-RESERVED-BITS-NEG",
        obligation: "OB-PEV-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-MODE-POS",
        obligation: "OB-PEV-EVENT-MODE",
        evidence: Evidence::Keeps(event_mode),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-MODE-NEG",
        obligation: "OB-PEV-EVENT-MODE",
        evidence: Evidence::Refuses(event_mode, Wrong::EventsLeaveTheDirection),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-BUFFER-POS",
        obligation: "OB-PEV-EVENT-BUFFER",
        evidence: Evidence::Keeps(event_buffer),
    },
    ContractCheck {
        id: "CHK-PEV-EVENT-BUFFER-NEG",
        obligation: "OB-PEV-EVENT-BUFFER",
        evidence: Evidence::Refuses(event_buffer, Wrong::BufferStaysAsItIs),
    },
    ContractCheck {
        id: "CHK-PEV-EDGE-POS",
        obligation: "OB-PEV-EDGE",
        evidence: Evidence::Keeps(edge),
    },
    ContractCheck {
        id: "CHK-PEV-EDGE-NEG",
        obligation: "OB-PEV-EDGE",
        evidence: Evidence::Refuses(edge, Wrong::EdgesAreExchanged),
    },
    ContractCheck {
        id: "CHK-PEV-CONFIG-EDGE-POS",
        obligation: "OB-PEV-CONFIG-EDGE",
        evidence: Evidence::Keeps(config_edge),
    },
    ContractCheck {
        id: "CHK-PEV-CONFIG-EDGE-NEG",
        obligation: "OB-PEV-CONFIG-EDGE",
        evidence: Evidence::Refuses(config_edge, Wrong::FirstLevelIsAnEdge),
    },
    ContractCheck {
        id: "CHK-PEV-PORT-POS",
        obligation: "OB-PEV-PORT",
        evidence: Evidence::Keeps(port),
    },
    ContractCheck {
        id: "CHK-PEV-PORT-NEG",
        obligation: "OB-PEV-PORT",
        evidence: Evidence::Refuses(port, Wrong::PortIsSilent),
    },
    ContractCheck {
        id: "CHK-PEV-PORT-BOTH-POS",
        obligation: "OB-PEV-PORT-BOTH",
        evidence: Evidence::Keeps(port_both),
    },
    ContractCheck {
        id: "CHK-PEV-PORT-BOTH-NEG",
        obligation: "OB-PEV-PORT-BOTH",
        evidence: Evidence::Refuses(port_both, Wrong::SecondPortIsSilent),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-MODE-POS",
        obligation: "OB-PEV-TASK-MODE",
        evidence: Evidence::Keeps(task_mode),
    },
    ContractCheck {
        id: "CHK-PEV-TASK-MODE-NEG",
        obligation: "OB-PEV-TASK-MODE",
        evidence: Evidence::Refuses(task_mode, Wrong::TasksLeaveTheDirection),
    },
    ContractCheck {
        id: "CHK-PEV-OUTINIT-POS",
        obligation: "OB-PEV-OUTINIT",
        evidence: Evidence::Keeps(outinit),
    },
    ContractCheck {
        id: "CHK-PEV-OUTINIT-NEG",
        obligation: "OB-PEV-OUTINIT",
        evidence: Evidence::Refuses(outinit, Wrong::StartsLow),
    },
    ContractCheck {
        id: "CHK-PEV-CONFIG-AGAIN-POS",
        obligation: "OB-PEV-CONFIG-AGAIN",
        evidence: Evidence::Keeps(config_again),
    },
    ContractCheck {
        id: "CHK-PEV-CONFIG-AGAIN-NEG",
        obligation: "OB-PEV-CONFIG-AGAIN",
        evidence: Evidence::Refuses(config_again, Wrong::SecondWriteKeepsTheLevel),
    },
    ContractCheck {
        id: "CHK-PEV-SET-POS",
        obligation: "OB-PEV-SET",
        evidence: Evidence::Keeps(set),
    },
    ContractCheck {
        id: "CHK-PEV-SET-NEG",
        obligation: "OB-PEV-SET",
        evidence: Evidence::Refuses(set, Wrong::SetClears),
    },
    ContractCheck {
        id: "CHK-PEV-OUT-POS",
        obligation: "OB-PEV-OUT",
        evidence: Evidence::Keeps(out),
    },
    ContractCheck {
        id: "CHK-PEV-OUT-NEG",
        obligation: "OB-PEV-OUT",
        evidence: Evidence::Refuses(out, Wrong::OutOnlyToggles),
    },
    ContractCheck {
        id: "CHK-PEV-PRIORITY-POS",
        obligation: "OB-PEV-PRIORITY",
        evidence: Evidence::Keeps(priority),
    },
    ContractCheck {
        id: "CHK-PEV-PRIORITY-NEG",
        obligation: "OB-PEV-PRIORITY",
        evidence: Evidence::Refuses(priority, Wrong::LastTaskCounts),
    },
    ContractCheck {
        id: "CHK-PEV-PRIORITY-NONE-POS",
        obligation: "OB-PEV-PRIORITY-NONE",
        evidence: Evidence::Keeps(priority_none),
    },
    ContractCheck {
        id: "CHK-PEV-PRIORITY-NONE-NEG",
        obligation: "OB-PEV-PRIORITY-NONE",
        evidence: Evidence::Refuses(priority_none, Wrong::IdleOutIsWeak),
    },
    ContractCheck {
        id: "CHK-PEV-SAME-TIME-POS",
        obligation: "OB-PEV-SAME-TIME",
        evidence: Evidence::Keeps(same_time),
    },
    ContractCheck {
        id: "CHK-PEV-SAME-TIME-NEG",
        obligation: "OB-PEV-SAME-TIME",
        evidence: Evidence::Refuses(same_time, Wrong::EveryTaskIsLater),
    },
    ContractCheck {
        id: "CHK-PEV-OTHER-MODE-POS",
        obligation: "OB-PEV-OTHER-MODE",
        evidence: Evidence::Keeps(other_mode),
    },
    ContractCheck {
        id: "CHK-PEV-OTHER-MODE-NEG",
        obligation: "OB-PEV-OTHER-MODE",
        evidence: Evidence::Refuses(other_mode, Wrong::TasksWorkInEveryMode),
    },
    ContractCheck {
        id: "CHK-PEV-MODE-OTHER-POS",
        obligation: "OB-PEV-MODE-OTHER",
        evidence: Evidence::Keeps(mode_other),
    },
    ContractCheck {
        id: "CHK-PEV-MODE-OTHER-NEG",
        obligation: "OB-PEV-MODE-OTHER",
        evidence: Evidence::Refuses(mode_other, Wrong::TwoIsATask),
    },
    ContractCheck {
        id: "CHK-PEV-DISABLED-POS",
        obligation: "OB-PEV-DISABLED",
        evidence: Evidence::Keeps(disabled),
    },
    ContractCheck {
        id: "CHK-PEV-DISABLED-NEG",
        obligation: "OB-PEV-DISABLED",
        evidence: Evidence::Refuses(disabled, Wrong::KeepsItsPin),
    },
    ContractCheck {
        id: "CHK-PEV-SHARED-POS",
        obligation: "OB-PEV-SHARED",
        evidence: Evidence::Keeps(shared),
    },
    ContractCheck {
        id: "CHK-PEV-SHARED-NEG",
        obligation: "OB-PEV-SHARED",
        evidence: Evidence::Refuses(shared, Wrong::LastChannelDecides),
    },
    ContractCheck {
        id: "CHK-PEV-PIN-POS",
        obligation: "OB-PEV-PIN",
        evidence: Evidence::Keeps(pin),
    },
    ContractCheck {
        id: "CHK-PEV-PIN-NEG",
        obligation: "OB-PEV-PIN",
        evidence: Evidence::Refuses(pin, Wrong::OnePortOnly),
    },
    ContractCheck {
        id: "CHK-PEV-RESET-POS",
        obligation: "OB-PEV-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PEV-RESET-NEG",
        obligation: "OB-PEV-RESET",
        evidence: Evidence::Refuses(reset, Wrong::FirstChannelIsOn),
    },
];

/// The register of one channel.
fn config(channel: u32) -> u64 {
    CONFIG + u64::from(4 * channel)
}

impl Port {
    fn does(&mut self, task: u32) -> Result<(), String> {
        self.writes(u64::from(4 * task), 1)
    }

    /// A task in a cycle of its own.
    fn does_later(&mut self, task: u32) -> Result<(), String> {
        self.block.tick();
        self.does(task)
    }

    /// Hold what is decided for a pin of the first port to one answer: its level, if it is an output.
    fn gives(&mut self, pin: u32, wanted: Option<bool>, why: &str) -> Result<(), String> {
        let found = self.block.taken(0, pin);
        let is_right = found.level == wanted && found.is_output == wanted.map(|_| true);
        held(is_right, || format!("{why}: {found:?}, not {wanted:?}"))
    }

    /// Hold the event of a channel to one answer, and clear it.
    fn has(&mut self, channel: u32, wanted: u32, why: &str) -> Result<(), String> {
        self.reads(IN + u64::from(4 * channel), wanted, why)?;
        self.writes(IN + u64::from(4 * channel), 0)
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
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let value = |channel: u32| {
        channel << 16 & 0x3_0000 | (31 - channel) << 8 | channel & 1 | (channel & 4) << 18
    };
    for channel in 0..8 {
        port.writes(config(channel), value(channel))?;
    }
    port.writes(INTENSET, 0x8000_0005)?;
    port.writes(INTENCLR, 1)?;
    for channel in 0..8 {
        port.reads(config(channel), value(channel), "a register of its own")?;
    }
    port.reads(INTENSET, 0x8000_0004, "the interrupts")
}

fn event_mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(config(3), EVENT | BOTH | HIGH | 9 << 8)?;
    let taken = port.block.taken(0, 9);
    held(
        taken.is_output == Some(false) && taken.level.is_none(),
        || format!("{taken:?}"),
    )
}

/// The choice: it does.
fn event_buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (mode, wanted) in [(EVENT, true), (TASK, false), (0, false)] {
        port.writes(config(3), mode | 9 << 8)?;
        let taken = port.block.taken(0, 9);
        held(taken.is_connected == wanted, || {
            format!("{taken:?} in mode {mode}")
        })?;
    }
    Ok(())
}

fn edge(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in 0..8 {
        for (polarity, rising, falling) in [(0, 0, 0), (RISES, 1, 0), (FALLS, 0, 1), (BOTH, 1, 1)] {
            let mut port = Port::started(wrong);
            port.writes(config(channel), EVENT | polarity | 9 << 8)?;
            port.block.see([0, 0]);
            for (levels, wanted) in [
                (1 << 9, rising),
                (1 << 9, 0),
                (!0, 0),
                (!(1 << 9), falling),
                (0, 0),
            ] {
                port.block.see([levels, 0]);
                port.has(channel, wanted, "an edge")?;
            }
        }
    }
    Ok(())
}

/// The choice: it cannot.
fn config_edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for levels in [1 << 9, 0, 1 << 9] {
        port.writes(config(0), EVENT | BOTH | 9 << 8)?;
        port.block.see([levels, 0]);
        port.has(0, 0, "the first level")?;
    }
    port.block.see([0, 0]);
    port.has(0, 1, "the second one is an edge")
}

fn port(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(PORT, 0, "before")?;
    port.block.detects(0);
    port.reads(PORT, 1, "DETECT has risen")?;
    port.writes(PORT, 0)?;
    port.block.see([1, 0]);
    port.reads(PORT, 0, "a pin alone does nothing")
}

/// The choice: each of the two makes the event.
fn port_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for which in [0, 1, 0] {
        port.block.detects(which);
        port.reads(PORT, 1, "either port")?;
        port.writes(PORT, 0)?;
    }
    Ok(())
}

fn task_mode(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in 0..8 {
        let mut port = Port::started(wrong);
        port.writes(config(channel), TASK | 20 << 8 | HIGH)?;
        for pin in 0..32 {
            port.gives(pin, (pin == 20).then_some(true), "one pin is taken")?;
        }
    }
    Ok(())
}

fn outinit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (channel, setting) in [(1, HIGH), (2, 0)] {
        port.writes(config(channel), TASK | channel << 8 | setting)?;
        port.gives(channel, Some(setting != 0), "the first level")?;
        port.block.tick();
        port.gives(channel, Some(setting != 0), "it stays")?;
    }
    Ok(())
}

/// The choice: it does.
fn config_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.writes(config(1), TASK | 7 << 8 | HIGH)?;
        port.gives(7, Some(true), "the first level")?;
        port.does_later(TASK_CLR + 1)?;
        port.gives(7, Some(false), "cleared")?;
        port.block.tick();
    }
    Ok(())
}

fn set(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in 0..8 {
        let mut port = Port::started(wrong);
        for other in 0..8 {
            port.writes(config(other), TASK | other << 8)?;
        }
        for (task, wanted) in [
            (TASK_SET, true),
            (TASK_SET, true),
            (TASK_CLR, false),
            (TASK_CLR, false),
            (TASK_SET, true),
        ] {
            port.does_later(task + channel)?;
            for other in 0..8 {
                port.gives(
                    other,
                    Some(wanted && other == channel),
                    "the pin of the channel",
                )?;
            }
        }
    }
    Ok(())
}

fn out(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in 0..8 {
        for (polarity, from_low, from_high) in [
            (0, false, true),
            (RISES, true, true),
            (FALLS, false, false),
            (BOTH, true, false),
        ] {
            for (setting, wanted) in [(0, from_low), (HIGH, from_high)] {
                let mut port = Port::started(wrong);
                port.writes(config(channel), TASK | polarity | setting | 9 << 8)?;
                port.does(TASK_OUT + channel)?;
                port.gives(9, Some(wanted), "the task OUT")?;
            }
        }
    }
    Ok(())
}

fn priority(wrong: Option<Wrong>) -> Result<(), String> {
    let (set, clr, out) = (TASK_SET, TASK_CLR, TASK_OUT);
    // The first level is low, and OUT toggles it.
    let orders: [(&[u32], bool); 7] = [
        (&[set, clr], false),
        (&[clr, set], false),
        (&[set, out], true),
        (&[clr, out], true),
        (&[out, clr], true),
        (&[set, clr, out], true),
        (&[out, set, clr], true),
    ];
    for (tasks, wanted) in orders {
        let mut port = Port::started(wrong);
        port.writes(config(0), TASK | BOTH | 9 << 8)?;
        for task in tasks {
            port.does(*task)?;
        }
        port.gives(9, Some(wanted), &format!("{tasks:?} at the same time"))?;
    }
    Ok(())
}

fn priority_none(wrong: Option<Wrong>) -> Result<(), String> {
    for (other, setting) in [(TASK_SET, 0), (TASK_CLR, HIGH)] {
        for tasks in [[TASK_OUT, other], [other, TASK_OUT]] {
            let mut port = Port::started(wrong);
            port.writes(config(0), TASK | setting | 9 << 8)?;
            port.does(tasks[0])?;
            port.does(tasks[1])?;
            port.gives(9, Some(setting != 0), "no change")?;
        }
    }
    Ok(())
}

/// The choice: a period of the clock of 16 MHz.
fn same_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(config(0), TASK | BOTH | 9 << 8)?;
    port.does(TASK_OUT)?;
    port.does(TASK_OUT)?;
    port.gives(9, Some(true), "twice in a period is once")?;
    port.does_later(TASK_OUT)?;
    port.gives(9, Some(false), "a period later")?;
    port.does_later(TASK_SET)?;
    port.gives(9, Some(true), "and the next one")
}

/// The choice: nothing.
fn other_mode(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, EVENT] {
        for task in [TASK_SET, TASK_OUT] {
            let mut port = Port::started(wrong);
            port.writes(config(0), mode | BOTH | 9 << 8)?;
            port.does(task)?;
            held(!port.block.is_high(0), || {
                format!("task {task} in mode {mode} has an effect")
            })?;
        }
    }
    Ok(())
}

/// The choice: no mode.
fn mode_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(config(5), 2 | HIGH | BOTH | 9 << 8)?;
    port.reads(config(5), 2 | HIGH | BOTH | 9 << 8, "the value is kept")?;
    let taken = port.block.taken(0, 9);
    held(taken == Taken::default(), || format!("{taken:?}"))
}

fn disabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for mode in [EVENT, TASK] {
        port.writes(config(5), mode | HIGH | 9 << 8)?;
        port.writes(config(5), HIGH | 9 << 8)?;
        let taken = port.block.taken(0, 9);
        held(taken == Taken::default(), || {
            format!("{taken:?} after mode {mode}")
        })?;
    }
    Ok(())
}

/// The choice: the lower number decides.
fn shared(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(config(6), TASK | 9 << 8 | HIGH)?;
    port.writes(config(2), TASK | 9 << 8)?;
    port.gives(9, Some(false), "channel 2")?;
    port.writes(config(2), 0)?;
    port.gives(9, Some(true), "channel 6 alone")
}

fn pin(wrong: Option<Wrong>) -> Result<(), String> {
    for which in 0..2 {
        for pin in 0..32 {
            let mut port = Port::started(wrong);
            port.writes(config(4), EVENT | RISES | pin << 8 | which << 13)?;
            let found = port.block.pin(4);
            held(found == Some((which as usize, pin)), || {
                format!("{found:?}, not P{which}.{pin}")
            })?;
            port.block.see([0, 0]);
            port.block.see(if which == 0 {
                [!(1 << pin), !0]
            } else {
                [!0, !(1 << pin)]
            });
            port.has(4, 0, "all the other pins")?;
            port.block.see([!0, !0]);
            port.has(4, 1, "its own")?;
        }
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for channel in 0..8 {
        port.reads(config(channel), 0, "after a reset")?;
        port.has(channel, 0, "after a reset")?;
        let found = port.block.pin(channel as usize);
        held(found.is_none(), || format!("{found:?}"))?;
    }
    port.reads(INTENSET, 0, "after a reset")?;
    port.reads(PORT, 0, "after a reset")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-gpiote-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
