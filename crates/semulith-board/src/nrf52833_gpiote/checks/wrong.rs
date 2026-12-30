//! Devices that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A device that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The registers of the channels stand in the other order.
    RegistersExchanged,
    /// The event mode leaves the direction of its pin.
    EventsLeaveTheDirection,
    /// It leaves the input buffer.
    BufferStaysAsItIs,
    /// A rising edge is a falling one.
    EdgesAreExchanged,
    /// The first level that a channel sees is an edge if it is high.
    FirstLevelIsAnEdge,
    /// The signal of a port makes no event.
    PortIsSilent,
    /// That of the second port makes none.
    SecondPortIsSilent,
    /// The task mode leaves the direction of its pin.
    TasksLeaveTheDirection,
    /// A pin is low at first.
    StartsLow,
    /// A second write leaves the level.
    SecondWriteKeepsTheLevel,
    /// `SET` sets the pin low.
    SetClears,
    /// `OUT` toggles with every polarity.
    OutOnlyToggles,
    /// Of several tasks the last one counts.
    LastTaskCounts,
    /// An `OUT` that does nothing does not hold the others back.
    IdleOutIsWeak,
    /// No two tasks come at the same time.
    EveryTaskIsLater,
    /// Tasks work in every mode.
    TasksWorkInEveryMode,
    /// The value 2 of `MODE` is the task mode.
    TwoIsATask,
    /// A channel that is disabled keeps its pin.
    KeepsItsPin,
    /// Of two channels with one pin the higher number decides.
    LastChannelDecides,
    /// The field for the port does not count.
    OnePortOnly,
    /// The first channel has a pin after a reset.
    FirstChannelIsOn,
}

/// The device behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    device: PinEvents,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut device = PinEvents::new();
        if fault.is_some() || wrong == Some(Wrong::FirstChannelIsOn) {
            // So that one sees its tasks.
            device.channels[0].config = 3;
        }
        let shape = Shape {
            begins: (TASK_SET, |odd: &mut Odd| {
                odd.device.channels[0].config = 3;
                std::mem::take(&mut odd.device.channels[0].is_high)
            }),
            written: &[
                (CONFIG, FIELDS),
                (CONFIG + 0x1C, FIELDS),
                (0x304, 0x8000_00FF),
            ],
            gaps: &[
                0x20, 0x2C, 0x50, 0x5C, 0x80, 0xFC, 0x120, 0x178, 0x180, 0x200, 0x300, 0x50C,
                0x530, 0xFFC,
            ],
            read_only: &[],
        };
        Self::new(Odd { device, wrong }, shape, fault)
    }
}

impl Odd {
    pub fn is_high(&self, channel: usize) -> bool {
        self.device.channels[channel].is_high
    }

    pub fn pin(&self, channel: usize) -> Option<(usize, u32)> {
        let (port, pin) = self.device.pin(channel)?;
        Some((
            if self.wrong == Some(Wrong::OnePortOnly) {
                0
            } else {
                port
            },
            pin,
        ))
    }

    pub fn taken(&self, port: usize, pin: u32) -> Taken {
        let mut device = self.device.clone();
        if self.wrong == Some(Wrong::LastChannelDecides) {
            device.channels.reverse();
        }
        let mut taken = device.taken(port, pin);
        match self.wrong {
            Some(Wrong::EventsLeaveTheDirection) if taken.level.is_none() => taken.is_output = None,
            Some(Wrong::BufferStaysAsItIs) => taken.is_connected = false,
            Some(Wrong::TasksLeaveTheDirection) if taken.level.is_some() => taken.is_output = None,
            _ => {}
        }
        taken
    }

    pub fn see(&mut self, ports: [u32; 2]) {
        for one in &mut self.device.channels {
            match self.wrong {
                Some(Wrong::FirstLevelIsAnEdge) => one.seen = one.seen.or(Some(false)),
                Some(Wrong::EdgesAreExchanged) if matches!(one.polarity(), 1 | 2) => {
                    one.config ^= 3 << 16
                }
                _ => {}
            }
        }
        self.device.see(ports);
        for one in &mut self.device.channels {
            if self.wrong == Some(Wrong::EdgesAreExchanged) && matches!(one.polarity(), 1 | 2) {
                one.config ^= 3 << 16;
            }
        }
    }

    /// The signal of the port with the number `port` has risen.
    pub fn detects(&mut self, port: usize) {
        match self.wrong {
            Some(Wrong::PortIsSilent) => {}
            Some(Wrong::SecondPortIsSilent) if port == 1 => {}
            _ => self.device.detects(),
        }
    }

    pub fn tick(&mut self) {
        self.device.tick();
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.device.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.device.signals()
    }

    fn start(&mut self, task: u32) {
        let channel = task as usize % 12;
        let config = self.device.channels[channel].config;
        let one = &mut self.device.channels[channel];
        let mut now = task;
        match self.wrong {
            Some(Wrong::SetClears) if (TASK_SET..TASK_CLR).contains(&task) => now += 12,
            Some(Wrong::OutOnlyToggles) => one.config |= 3 << 16,
            Some(Wrong::LastTaskCounts | Wrong::EveryTaskIsLater) => one.rank = 0,
            Some(Wrong::IdleOutIsWeak) if task < TASK_SET && one.polarity() == 0 => return,
            Some(Wrong::TasksWorkInEveryMode) => one.config |= 3,
            _ => {}
        }
        self.device.start(now);
        self.device.channels[channel].config = config;
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.device.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let before = self.device.channels;
        let offset = match self.wrong {
            Some(Wrong::RegistersExchanged) if (CONFIG..CONFIG + 0x20).contains(&offset) => {
                2 * CONFIG + 0x1C - offset
            }
            _ => offset,
        };
        let is_two = self.wrong == Some(Wrong::TwoIsATask) && data & 3 == 2;
        self.device
            .write(offset, if is_two { data | 1 } else { data })?;
        for (one, before) in self.device.channels.iter_mut().zip(before) {
            match self.wrong {
                Some(Wrong::StartsLow) if one.config != before.config => one.is_high = false,
                Some(Wrong::SecondWriteKeepsTheLevel) if before.is_task() => {
                    one.is_high = before.is_high
                }
                Some(Wrong::KeepsItsPin) if one.config & 3 == 0 && before.config & 3 != 0 => {
                    *one = before
                }
                _ => {}
            }
        }
        Some(())
    }
}
