//! An event generator of the nRF52833 (product specification, §6.7), unit `nrf52833-egu-lab-v0`: sixteen tasks, and
//! each makes its event.
//!
//! So a program, or another device through the interconnect, can ask for an interrupt that has the priority of this
//! device. The chip has six of them. Everything else is as [`crate::nrf52_bus`] says.
use crate::nrf52_bus::{Block, Kind, Signals};

/// How many events a generator has.
pub const EVENTS: u32 = 16;

/// An event generator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventGenerator {
    signals: Signals,
}

impl EventGenerator {
    /// The generator after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            signals: Signals::new(),
        }
    }
}

impl Block for EventGenerator {
    fn kind(&self) -> &'static Kind {
        &Kind {
            tasks: 0xFFFF,
            events: 0xFFFF,
            shortcuts: &[],
            has_inten: true,
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        self.happen(task);
    }

    fn read(&mut self, _offset: u64) -> Option<u32> {
        None
    }

    fn write(&mut self, _offset: u64, _data: u32) -> Option<()> {
        None
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
