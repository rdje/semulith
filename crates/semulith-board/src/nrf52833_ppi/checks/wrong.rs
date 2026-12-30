//! Interconnects that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// An interconnect that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// A write to an end point goes to the other one of the channel.
    RegistersExchanged,
    /// An event starts the task of the next channel.
    NextChannel,
    /// The second task does not start.
    NoSecondTask,
    /// Every channel is enabled.
    AlwaysEnabled,
    /// A write to `CHENSET` disables the others.
    SetWritesAll,
    /// Only the first channel with the event starts its task.
    FirstChannelOnly,
    /// The channels from 20 on have no ends.
    FixedAreEmpty,
    /// And they have no second task.
    FixedHaveNoFork,
    /// A task starts with its event.
    StartsAtOnce,
    /// A group that is enabled has all channels.
    GroupIsAll,
    /// A group that is disabled has all channels.
    DisableTurnsOffAll,
    /// Of two tasks in one period the later one counts.
    LastTaskCounts,
    /// A write to a group enables its channels.
    ChangeEnables,
    /// An end point does not take an address outside the devices.
    RefusesOtherAddresses,
    /// A channel that is disabled forgets its event.
    DisableForgets,
    /// A reset leaves the groups.
    GroupsSurvive,
}

/// The interconnect behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    interconnect: Interconnect,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut interconnect = Interconnect::new();
        // Group 1 has a channel, so that one sees its task.
        interconnect.groups[1] = u32::from(matches!(wrong, Some(Wrong::Bus(_)))) << 9;
        let shape = Shape {
            begins: (2, |odd: &mut Odd| {
                odd.interconnect.groups[1] = 1 << 9;
                std::mem::take(&mut odd.interconnect.enabled) != 0
            }),
            written: &[],
            gaps: &[
                0x30, 0x7C, 0x100, 0x200, 0x304, 0x4FC, 0x50C, 0x5B0, 0x7FC, 0x818, 0x90C, 0x990,
                0xFFC,
            ],
            read_only: &[],
        };
        Self::new(
            Odd {
                interconnect,
                wrong,
            },
            shape,
            fault,
        )
    }
}

impl Odd {
    /// An event, and the channels that a wrong one starts with it.
    pub fn notices(&mut self, event: u32) -> u32 {
        self.notice(event);
        match self.wrong {
            Some(Wrong::StartsAtOnce) => self.interconnect.tick(),
            _ => 0,
        }
    }

    pub fn notice(&mut self, event: u32) {
        let it = &mut self.interconnect;
        let (enabled, waited) = (it.enabled, it.waiting);
        if self.wrong == Some(Wrong::AlwaysEnabled) {
            it.enabled = u32::MAX;
        }
        it.notice(event);
        it.enabled = enabled;
        let new = it.waiting & !waited;
        it.waiting = match self.wrong {
            Some(Wrong::FirstChannelOnly) => waited | new & new.wrapping_neg(),
            Some(Wrong::NextChannel) => waited | new << 1,
            Some(Wrong::FixedAreEmpty) => it.waiting & ((1 << FREE) - 1),
            _ => it.waiting,
        };
    }

    pub fn tick(&mut self) -> u32 {
        self.interconnect.tick()
    }

    pub fn tasks(&self, channel: u32) -> [u32; 2] {
        let [first, second] = self.interconnect.tasks(channel);
        match self.wrong {
            Some(Wrong::NoSecondTask) => [first, 0],
            Some(Wrong::FixedHaveNoFork) if channel >= FREE => [first, 0],
            _ => [first, second],
        }
    }

    pub fn resets(&mut self) {
        let groups = self.interconnect.groups;
        self.interconnect = Interconnect::new();
        if self.wrong == Some(Wrong::GroupsSurvive) {
            self.interconnect.groups = groups;
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.interconnect.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.interconnect.signals()
    }

    fn start(&mut self, task: u32) {
        let it = &mut self.interconnect;
        match self.wrong {
            Some(Wrong::GroupIsAll) if task.is_multiple_of(2) => it.enabled = u32::MAX,
            Some(Wrong::DisableTurnsOffAll) if task % 2 == 1 => it.enabled = 0,
            Some(Wrong::LastTaskCounts) => {
                it.just_enabled = 0;
                it.start(task);
            }
            _ => it.start(task),
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.interconnect.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let it = &mut self.interconnect;
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), EEP..0x5B0) => return it.write(offset ^ 4, data),
            (Some(Wrong::SetWritesAll), CHENSET) => it.enabled = 0,
            (Some(Wrong::ChangeEnables), CHG..0x818) => it.enabled |= data,
            (Some(Wrong::RefusesOtherAddresses), EEP..0x5B0 | FORK..0x990) if data >> 28 != 4 => {
                return Some(())
            }
            (Some(Wrong::DisableForgets), CHENCLR) => it.waiting &= !data,
            _ => {}
        }
        it.write(offset, data)
    }
}
