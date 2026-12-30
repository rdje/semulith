//! The tasks and events of the pins of the nRF52833 (product specification, §6.9), unit `nrf52833-gpiote-lab-v0`.
//!
//! Each of its eight channels has one pin. In the event mode an edge at the pin is an event. In the task mode tasks set
//! the pin, so that another device can do it by the interconnect. One more event says that the signal DETECT of a port of
//! pins has risen.
//!
//! The chip shows the device its pins with [`PinEvents::see`], and asks with [`PinEvents::pin`] and
//! [`PinEvents::taken`] what a channel decides for its own. [`PinEvents::tick`] is one cycle of the 16 MHz clock.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `EVENT-BUFFER`: a channel in the event mode connects the input buffer of its pin.
//! - `CONFIG-EDGE`: a write to `CONFIG` is no edge. The level that the pin has then is the first one.
//! - `CONFIG-AGAIN`: each write to `CONFIG` in the task mode gives the pin the level of `OUTINIT`.
//! - `PORT-BOTH`: the event `PORT` comes with the signal DETECT of either port.
//! - `SAME-TIME`: tasks come at the same time when they come in the same period of the clock of 16 MHz.
//! - `OTHER-MODE`: tasks do nothing in a channel that is not in the task mode.
//! - `MODE-OTHER`: the value 2 of `MODE` is no mode, like 0.
//! - `SHARED`: of two channels with the same pin, the one with the lower number decides.
use crate::nrf52833_gpio::Taken;
use crate::nrf52_bus::{Block, Kind, Signals};

/// How many channels there are.
pub const CHANNELS: usize = 8;
/// The task of channel 0 that does what `POLARITY` says. Those of the other channels follow.
pub const TASK_OUT: u32 = 0;
/// The one that sets its pin high.
pub const TASK_SET: u32 = 12;
/// The one that sets it low.
pub const TASK_CLR: u32 = 24;
/// The event of the signal DETECT.
pub const EVENT_PORT: u32 = 31;
/// Offset of the configuration of channel 0. Those of the other channels follow.
pub const CONFIG: u64 = 0x510;

/// The fields of `CONFIG`.
const FIELDS: u32 = 0x0013_3F03;

/// One channel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Channel {
    config: u32,
    /// The level that a task has given to the pin.
    is_high: bool,
    /// The level before the first task of this cycle, and the rank of the task that counts. 0 is none.
    before: bool,
    rank: u32,
    /// The level of the pin when it was last seen in the event mode.
    seen: Option<bool>,
}

impl Channel {
    const fn is_event(&self) -> bool {
        self.config & 3 == 1
    }

    const fn is_task(&self) -> bool {
        self.config & 3 == 3
    }

    /// 1 is a rising edge or a set, 2 a falling edge or a clear, and 3 both or a toggle.
    const fn polarity(&self) -> u32 {
        self.config >> 16 & 3
    }
}

/// The device.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PinEvents {
    signals: Signals,
    channels: [Channel; CHANNELS],
}

impl PinEvents {
    /// The device after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The pin that a channel has: the number of its port, and its own.
    #[must_use]
    pub const fn pin(&self, channel: usize) -> Option<(usize, u32)> {
        let one = &self.channels[channel];
        if one.is_event() || one.is_task() {
            Some(((one.config >> 13 & 1) as usize, one.config >> 8 & 0x1F))
        } else {
            None
        }
    }

    /// What the channels decide for a pin in place of its own registers.
    #[must_use]
    pub fn taken(&self, port: usize, pin: u32) -> Taken {
        let channel = (0..CHANNELS).find(|channel| self.pin(*channel) == Some((port, pin)));
        channel.map_or_else(Taken::default, |channel| {
            let one = &self.channels[channel];
            Taken {
                is_output: Some(one.is_task()),
                level: one.is_task().then_some(one.is_high),
                is_connected: one.is_event(),
            }
        })
    }

    /// The levels that the pins of both ports have, through their input buffers.
    pub fn see(&mut self, ports: [u32; 2]) {
        for (event, index) in (0..).zip(0..CHANNELS) {
            let Some((port, pin)) = self.pin(index) else {
                continue;
            };
            let one = &mut self.channels[index];
            let level = ports[port] >> pin & 1 != 0;
            let edge = if level { 1 } else { 2 };
            let has_changed = one.is_event() && one.seen.is_some_and(|seen| seen != level);
            one.seen = Some(level);
            if has_changed && one.polarity() & edge != 0 {
                self.happen(event);
            }
        }
    }

    /// The signal DETECT of a port has risen.
    pub fn detects(&mut self) {
        self.happen(EVENT_PORT);
    }

    /// One cycle of the clock of 16 MHz: tasks from now on come later than those before.
    pub fn tick(&mut self) {
        for one in &mut self.channels {
            one.rank = 0;
        }
    }

    /// Which channel has its register at `offset`.
    fn channel_at(offset: u64) -> Option<usize> {
        let index = usize::try_from(offset.checked_sub(CONFIG)? / 4).ok()?;
        (index < CHANNELS).then_some(index)
    }
}

impl Block for PinEvents {
    fn kind(&self) -> &'static Kind {
        &Kind {
            tasks: 0xFF << TASK_OUT | 0xFF << TASK_SET | 0xFF << TASK_CLR,
            events: 0xFF | 1 << EVENT_PORT,
            shortcuts: &[],
            has_inten: false,
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        let (rank, channel) = match task {
            TASK_CLR.. => (2, task - TASK_CLR),
            TASK_SET.. => (1, task - TASK_SET),
            _ => (3, task),
        };
        let one = &mut self.channels[channel as usize];
        if !one.is_task() || one.rank >= rank {
            return;
        }
        if one.rank == 0 {
            one.before = one.is_high;
        }
        one.rank = rank;
        one.is_high = match (rank, one.polarity()) {
            (1, _) | (3, 1) => true,
            (2, _) | (3, 2) => false,
            (_, 3) => !one.before,
            _ => one.before,
        };
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        Self::channel_at(offset).map(|channel| self.channels[channel].config)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let one = &mut self.channels[Self::channel_at(offset)?];
        *one = Channel {
            config: data & FIELDS,
            is_high: data >> 20 & 1 != 0,
            ..Channel::default()
        };
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
