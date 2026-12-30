//! The interconnect's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the interconnects that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;

mod wrong;
use wrong::{Port, Wrong};

/// An event and two tasks of other devices.
const EVENT: u32 = 0x4000_A140;
const TASK: u32 = 0x4001_4000;
const SECOND: u32 = 0x4001_4004;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PPI-MAP-POS",
        obligation: "OB-PPI-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PPI-MAP-NEG",
        obligation: "OB-PPI-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PPI-TASK-POS",
        obligation: "OB-PPI-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-PPI-TASK-NEG",
        obligation: "OB-PPI-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-PPI-TASK-OTHER-POS",
        obligation: "OB-PPI-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-PPI-TASK-OTHER-NEG",
        obligation: "OB-PPI-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-PPI-TASK-READ-POS",
        obligation: "OB-PPI-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-PPI-TASK-READ-NEG",
        obligation: "OB-PPI-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-PPI-ACCESS-OTHER-POS",
        obligation: "OB-PPI-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PPI-ACCESS-OTHER-NEG",
        obligation: "OB-PPI-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PPI-RESERVED-POS",
        obligation: "OB-PPI-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PPI-RESERVED-NEG",
        obligation: "OB-PPI-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PPI-CONNECTS-POS",
        obligation: "OB-PPI-CONNECTS",
        evidence: Evidence::Keeps(connects),
    },
    ContractCheck {
        id: "CHK-PPI-CONNECTS-NEG",
        obligation: "OB-PPI-CONNECTS",
        evidence: Evidence::Refuses(connects, Wrong::NextChannel),
    },
    ContractCheck {
        id: "CHK-PPI-FORK-POS",
        obligation: "OB-PPI-FORK",
        evidence: Evidence::Keeps(fork),
    },
    ContractCheck {
        id: "CHK-PPI-FORK-NEG",
        obligation: "OB-PPI-FORK",
        evidence: Evidence::Refuses(fork, Wrong::NoSecondTask),
    },
    ContractCheck {
        id: "CHK-PPI-ENABLED-POS",
        obligation: "OB-PPI-ENABLED",
        evidence: Evidence::Keeps(enabled),
    },
    ContractCheck {
        id: "CHK-PPI-ENABLED-NEG",
        obligation: "OB-PPI-ENABLED",
        evidence: Evidence::Refuses(enabled, Wrong::AlwaysEnabled),
    },
    ContractCheck {
        id: "CHK-PPI-SINGLE-POS",
        obligation: "OB-PPI-SINGLE",
        evidence: Evidence::Keeps(single),
    },
    ContractCheck {
        id: "CHK-PPI-SINGLE-NEG",
        obligation: "OB-PPI-SINGLE",
        evidence: Evidence::Refuses(single, Wrong::SetWritesAll),
    },
    ContractCheck {
        id: "CHK-PPI-MANY-POS",
        obligation: "OB-PPI-MANY",
        evidence: Evidence::Keeps(many),
    },
    ContractCheck {
        id: "CHK-PPI-MANY-NEG",
        obligation: "OB-PPI-MANY",
        evidence: Evidence::Refuses(many, Wrong::FirstChannelOnly),
    },
    ContractCheck {
        id: "CHK-PPI-FIXED-POS",
        obligation: "OB-PPI-FIXED",
        evidence: Evidence::Keeps(fixed),
    },
    ContractCheck {
        id: "CHK-PPI-FIXED-NEG",
        obligation: "OB-PPI-FIXED",
        evidence: Evidence::Refuses(fixed, Wrong::FixedAreEmpty),
    },
    ContractCheck {
        id: "CHK-PPI-FIXED-FORK-POS",
        obligation: "OB-PPI-FIXED-FORK",
        evidence: Evidence::Keeps(fixed_fork),
    },
    ContractCheck {
        id: "CHK-PPI-FIXED-FORK-NEG",
        obligation: "OB-PPI-FIXED-FORK",
        evidence: Evidence::Refuses(fixed_fork, Wrong::FixedHaveNoFork),
    },
    ContractCheck {
        id: "CHK-PPI-DELAY-POS",
        obligation: "OB-PPI-DELAY",
        evidence: Evidence::Keeps(delay),
    },
    ContractCheck {
        id: "CHK-PPI-DELAY-NEG",
        obligation: "OB-PPI-DELAY",
        evidence: Evidence::Refuses(delay, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-ENABLE-POS",
        obligation: "OB-PPI-GROUP-ENABLE",
        evidence: Evidence::Keeps(group_enable),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-ENABLE-NEG",
        obligation: "OB-PPI-GROUP-ENABLE",
        evidence: Evidence::Refuses(group_enable, Wrong::GroupIsAll),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-DISABLE-POS",
        obligation: "OB-PPI-GROUP-DISABLE",
        evidence: Evidence::Keeps(group_disable),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-DISABLE-NEG",
        obligation: "OB-PPI-GROUP-DISABLE",
        evidence: Evidence::Refuses(group_disable, Wrong::DisableTurnsOffAll),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-FIRST-POS",
        obligation: "OB-PPI-GROUP-FIRST",
        evidence: Evidence::Keeps(group_first),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-FIRST-NEG",
        obligation: "OB-PPI-GROUP-FIRST",
        evidence: Evidence::Refuses(group_first, Wrong::LastTaskCounts),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-CHANGE-POS",
        obligation: "OB-PPI-GROUP-CHANGE",
        evidence: Evidence::Keeps(group_change),
    },
    ContractCheck {
        id: "CHK-PPI-GROUP-CHANGE-NEG",
        obligation: "OB-PPI-GROUP-CHANGE",
        evidence: Evidence::Refuses(group_change, Wrong::ChangeEnables),
    },
    ContractCheck {
        id: "CHK-PPI-OTHER-ADDRESS-POS",
        obligation: "OB-PPI-OTHER-ADDRESS",
        evidence: Evidence::Keeps(other_address),
    },
    ContractCheck {
        id: "CHK-PPI-OTHER-ADDRESS-NEG",
        obligation: "OB-PPI-OTHER-ADDRESS",
        evidence: Evidence::Refuses(other_address, Wrong::RefusesOtherAddresses),
    },
    ContractCheck {
        id: "CHK-PPI-DISABLED-WAITING-POS",
        obligation: "OB-PPI-DISABLED-WAITING",
        evidence: Evidence::Keeps(disabled_waiting),
    },
    ContractCheck {
        id: "CHK-PPI-DISABLED-WAITING-NEG",
        obligation: "OB-PPI-DISABLED-WAITING",
        evidence: Evidence::Refuses(disabled_waiting, Wrong::DisableForgets),
    },
    ContractCheck {
        id: "CHK-PPI-RESET-POS",
        obligation: "OB-PPI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PPI-RESET-NEG",
        obligation: "OB-PPI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::GroupsSurvive),
    },
];

/// The register of the event of a channel.
fn eep(channel: u32) -> u64 {
    EEP + u64::from(8 * channel)
}

fn second(channel: u32) -> u64 {
    FORK + u64::from(4 * channel)
}

fn chg(group: u32) -> u64 {
    CHG + u64::from(4 * group)
}

impl Port {
    /// Connect a channel, without enabling it.
    fn connects(&mut self, channel: u32, event: u32, tasks: [u32; 2]) -> Result<(), String> {
        self.writes(eep(channel), event)?;
        self.writes(eep(channel) + 4, tasks[0])?;
        self.writes(second(channel), tasks[1])
    }

    /// The tasks that start in one cycle of the clock, in the order of the channels.
    fn cycle(&mut self) -> Vec<u32> {
        let starts = self.block.tick();
        let channels = (0..CHANNELS).filter(|channel| starts >> channel & 1 != 0);
        let tasks: Vec<_> = channels
            .flat_map(|channel| self.block.tasks(channel))
            .collect();
        tasks.into_iter().filter(|task| *task != 0).collect()
    }

    /// Hold the tasks that start after `events` to a list.
    fn answers(&mut self, events: &[u32], wanted: &[u32], why: &str) -> Result<(), String> {
        events.iter().for_each(|event| self.block.notice(*event));
        let found = self.cycle();
        held(found == wanted, || {
            format!("{why}: {found:x?}, not {wanted:x?}")
        })
    }

    fn does(&mut self, task: u32) -> Result<(), String> {
        self.writes(u64::from(4 * task), 1)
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

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let all = [(EEP, 40), (CHG, 6), (FORK, 32)];
    let cells: Vec<u64> = all
        .iter()
        .flat_map(|(first, count)| (0..*count).map(move |index| first + 4 * index))
        .collect();
    for offset in &cells {
        port.writes(*offset, 0x1000 + *offset as u32)?;
    }
    port.writes(CHEN, 0x1234)?;
    for offset in &cells {
        port.reads(*offset, 0x1000 + *offset as u32, "each has its own")?;
    }
    port.reads(CHEN, 0x1234, "the channels")
}

fn connects(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in 0..FREE {
        let mut port = Port::started(wrong);
        port.connects(channel, EVENT, [TASK + channel, 0])?;
        port.writes(CHENSET, 1 << channel)?;
        port.answers(&[EVENT], &[TASK + channel], "the event of the channel")?;
        port.answers(&[], &[], "one event is one start")?;
        port.answers(&[EVENT + 4, EVENT - 4, 0], &[], "other events")?;
    }
    Ok(())
}

fn fork(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.connects(9, EVENT, [TASK, SECOND])?;
    port.connects(10, EVENT + 4, [0, SECOND])?;
    port.writes(CHENSET, 3 << 9)?;
    port.answers(&[EVENT], &[TASK, SECOND], "both tasks")?;
    port.answers(&[EVENT + 4], &[SECOND], "the second one alone")
}

fn enabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for channel in 0..FREE {
        port.connects(channel, EVENT, [TASK + channel, 0])?;
    }
    port.answers(&[EVENT], &[], "no channel is enabled")?;
    port.writes(CHEN, 1 << 5 | 1 << 17)?;
    port.answers(&[EVENT], &[TASK + 5, TASK + 17], "two are")?;
    port.writes(CHENCLR, 1 << 5)?;
    port.answers(&[EVENT], &[TASK + 17], "one is")
}

fn single(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CHENSET, 0x8000_0011)?;
    port.writes(CHENSET, 0x0000_0110)?;
    for offset in [CHEN, CHENSET, CHENCLR] {
        port.reads(offset, 0x8000_0111, "both writes count")?;
    }
    port.writes(CHENCLR, 0x8000_0001)?;
    port.writes(CHENCLR, 0)?;
    for offset in [CHEN, CHENSET, CHENCLR] {
        port.reads(offset, 0x0000_0110, "the others stay")?;
    }
    Ok(())
}

fn many(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.connects(0, EVENT, [TASK, 0])?;
    port.connects(7, EVENT, [SECOND, 0])?;
    port.connects(19, EVENT + 4, [TASK, 0])?;
    port.writes(CHEN, u32::MAX)?;
    port.answers(&[EVENT], &[TASK, SECOND], "one event, two channels")?;
    port.answers(&[EVENT + 4], &[TASK], "another event, the same task")
}

/// The pairs of Table 65 once more, by the numbers of the devices.
const PAIRS: [(u32, u32, u32, u32); 12] = [
    (8, 0x140, 1, 0x00),
    (8, 0x140, 1, 0x04),
    (8, 0x144, 1, 0x10),
    (1, 0x128, 15, 0x00),
    (1, 0x100, 15, 0x00),
    (1, 0x104, 15, 0x04),
    (1, 0x104, 8, 0x44),
    (1, 0x10C, 8, 0x48),
    (11, 0x140, 1, 0x00),
    (11, 0x140, 1, 0x04),
    (11, 0x140, 8, 0x0C),
    (11, 0x140, 8, 0x00),
];

fn fixed(wrong: Option<Wrong>) -> Result<(), String> {
    for (channel, (from, event, to, task)) in (FREE..).zip(PAIRS) {
        let mut port = Port::started(wrong);
        port.writes(CHENSET, 1 << channel)?;
        let (event, task) = (
            0x4000_0000 + (from << 12) + event,
            0x4000_0000 + (to << 12) + task,
        );
        port.answers(&[event], &[task], "its own pair")?;
    }
    Ok(())
}

fn fixed_fork(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in FREE..CHANNELS {
        let mut port = Port::started(wrong);
        port.writes(second(channel), SECOND)?;
        port.writes(CHENSET, 1 << channel)?;
        let (from, event, ..) = PAIRS[(channel - FREE) as usize];
        port.block.notice(0x4000_0000 + (from << 12) + event);
        let found = port.cycle();
        held(found.last() == Some(&SECOND) && found.len() == 2, || {
            format!("{found:x?} of {channel}")
        })?;
    }
    Ok(())
}

fn delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.connects(3, EVENT, [TASK, 0])?;
    port.writes(CHENSET, 1 << 3)?;
    let early = port.block.notices(EVENT);
    held(early == 0, || format!("{early:#x} at once"))?;
    port.answers(&[], &[TASK], "one period later")?;
    port.answers(&[], &[], "and only once")
}

fn group_enable(wrong: Option<Wrong>) -> Result<(), String> {
    for group in 0..6 {
        let mut port = Port::started(wrong);
        for other in 0..6 {
            port.writes(chg(other), 0x0100_0001 << other)?;
        }
        port.writes(CHEN, 0x8000_0000)?;
        port.does(2 * group)?;
        port.reads(
            CHEN,
            0x8000_0000 | 0x0100_0001 << group,
            "the channels of the group, too",
        )?;
    }
    Ok(())
}

fn group_disable(wrong: Option<Wrong>) -> Result<(), String> {
    for group in 0..6 {
        let mut port = Port::started(wrong);
        for other in 0..6 {
            port.writes(chg(other), 0x0100_0001 << other)?;
        }
        port.writes(CHEN, u32::MAX)?;
        port.does(2 * group + 1)?;
        port.reads(
            CHEN,
            !(0x0100_0001 << group),
            "all but the channels of the group",
        )?;
    }
    Ok(())
}

fn group_first(wrong: Option<Wrong>) -> Result<(), String> {
    for tasks in [[0, 3], [3, 0], [0, 1]] {
        let mut port = Port::started(wrong);
        port.writes(chg(0), 0b0110)?;
        port.writes(chg(1), 0b0011)?;
        port.writes(CHEN, 0b0001)?;
        for task in tasks {
            port.does(task)?;
        }
        let first = if tasks[1] == 1 { 0b0111 } else { 0b0110 };
        port.reads(CHEN, first, "enabled and disabled in one period")?;
        port.cycle();
        port.does(tasks[0].max(tasks[1]))?;
        let later = if tasks[1] == 1 { 0b0001 } else { 0b0100 };
        port.reads(CHEN, later, "disabled in a later one")?;
    }
    Ok(())
}

fn group_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(chg(2), 0xF0)?;
    port.reads(CHEN, 0, "nothing is enabled")?;
    port.does(4)?;
    port.writes(chg(2), 0x0F)?;
    port.reads(CHEN, 0xF0, "nothing has changed")
}

/// The choice: every value is kept, and nothing starts by it.
fn other_address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for value in [1, TASK, u32::MAX] {
        port.connects(4, value, [value, value])?;
        for offset in [eep(4), eep(4) + 4, second(4)] {
            port.reads(offset, value, "it is kept")?;
        }
    }
    Ok(())
}

/// The choice: the task starts.
fn disabled_waiting(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.connects(11, EVENT, [TASK, 0])?;
    port.writes(CHENSET, 1 << 11)?;
    port.block.notice(EVENT);
    port.writes(CHENCLR, 1 << 11)?;
    port.answers(&[EVENT], &[TASK], "the event had come before")?;
    port.answers(&[EVENT], &[], "it is disabled now")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["a new one", "after a reset"] {
        port.reads(CHEN, 0, why)?;
        for (first, count) in [(EEP, 40), (CHG, 6), (FORK, 32)] {
            for index in 0..count {
                port.reads(first + 4 * index, 0, why)?;
                port.writes(first + 4 * index, EVENT)?;
            }
        }
        port.writes(CHEN, u32::MAX)?;
        port.block.notice(EVENT);
        port.block.resets();
        port.answers(&[], &[], "no event waits")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-ppi-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
