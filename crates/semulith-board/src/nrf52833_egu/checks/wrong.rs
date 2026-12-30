//! Event generators that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use crate::nrf52_bus::{INTENCLR, INTENSET};
use semulith_core::env::{AccessWidth, Failure};

/// A generator that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `INTENSET` and `INTENCLR` are exchanged.
    RegistersExchanged,
    /// A task makes the event behind its own.
    NextEvent,
    /// A task makes all events.
    AllEvents,
    /// A reset leaves the interrupts enabled.
    EnabledSurvives,
}

/// The generator behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    generator: EventGenerator,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (5, |odd: &mut Odd| odd.signals().take_raised() != 0),
            written: &[],
            gaps: &[
                0x40, 0x7C, 0x80, 0x140, 0x17C, 0x200, 0x2FC, 0x30C, 0x500, 0xFFC,
            ],
            read_only: &[],
        };
        let generator = EventGenerator::new();
        Self::new(Odd { generator, wrong }, shape, fault)
    }

    pub fn resets(&mut self) {
        let enabled = self.block.generator.load(INTENSET, AccessWidth::W).unwrap();
        self.block.generator = EventGenerator::new();
        if self.block.wrong == Some(Wrong::EnabledSurvives) {
            self.block
                .generator
                .store(INTENSET, AccessWidth::W, enabled)
                .unwrap();
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.generator.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.generator.signals()
    }

    fn start(&mut self, task: u32) {
        match self.wrong {
            Some(Wrong::NextEvent) => self.generator.start((task + 1) % EVENTS),
            Some(Wrong::AllEvents) => (0..EVENTS).for_each(|event| self.generator.start(event)),
            _ => self.generator.start(task),
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.generator.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.generator.write(offset, data)
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), INTENSET) => {
                self.generator.store(INTENCLR, width, data)
            }
            (Some(Wrong::RegistersExchanged), INTENCLR) => {
                self.generator.store(INTENSET, width, data)
            }
            (Some(Wrong::NextEvent | Wrong::AllEvents), 0..0x40)
                if data == 1 && width == AccessWidth::W =>
            {
                self.start((offset / 4) as u32);
                Ok(())
            }
            _ => self.generator.store(offset, width, data),
        }
    }
}
