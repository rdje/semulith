//! Random number generators that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A generator that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `CONFIG` and `VALUE` are exchanged.
    RegistersExchanged,
    /// It makes one number and stands.
    OnlyOne,
    /// `STOP` does nothing.
    StopIsDeaf,
    /// The event happens a microsecond before the number is there.
    EventComesFirst,
    /// A number waits until the program has cleared the event of the last one.
    WaitsForTheReader,
    /// Every number is the first one.
    AlwaysTheSame,
    /// Without the correction bit 0 is always 0, and so is bit 1.
    LeansWithoutIt,
    /// The correction takes no time.
    CorrectionIsFree,
    /// Every number comes a microsecond early.
    OneMicrosecondLess,
    /// The first number comes like the others.
    NoDelay,
    /// A second `START` begins again.
    StartBeginsAgain,
    /// `STOP` clears the number.
    StopClears,
    /// A new setting counts for the number that is in the making.
    CountsAtOnce,
    /// The correction is on after a reset.
    CorrectsFromTheReset,
}

/// The generator behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub generator: RandomNumbers,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (START, |odd: &mut Odd| odd.generator.left.take().is_some()),
            written: &[(CONFIG, 1)],
            gaps: &[
                0x8, 0x7C, 0x104, 0x17C, 0x204, 0x300, 0x30C, 0x500, 0x50C, 0xFFC,
            ],
            read_only: &[(VALUE, 0xFF)],
        };
        let mut generator = RandomNumbers::new(super::SEED);
        generator.corrects = wrong == Some(Wrong::CorrectsFromTheReset);
        Self::new(Odd { generator, wrong }, shape, fault)
    }

    pub fn is_reset(&mut self) {
        self.block.generator = self.block.generator.after_a_reset();
    }
}

impl Odd {
    /// What a program would read, whatever is wrong with the registers.
    pub fn value(&self) -> u8 {
        self.generator.value
    }

    pub fn step(&mut self) {
        let it = &mut self.generator;
        let (sequence, value) = (it.sequence, it.value);
        let waits = it.signals.kept() != 0;
        match (self.wrong, it.left) {
            (Some(Wrong::EventComesFirst), Some(2)) => it.happen(VALRDY),
            (Some(Wrong::OneMicrosecondLess), Some(2)) => it.left = Some(1),
            _ => {}
        }
        it.step();
        if it.sequence == sequence {
            return;
        }
        match self.wrong {
            Some(Wrong::OnlyOne) => it.left = None,
            Some(Wrong::WaitsForTheReader) if waits => (it.sequence, it.value) = (sequence, value),
            Some(Wrong::AlwaysTheSame) => it.sequence = sequence,
            Some(Wrong::LeansWithoutIt) if !it.corrects => it.value &= 0xFC,
            Some(Wrong::CorrectionIsFree) => it.left = it.left.map(|left| left.min(RAW)),
            _ => {}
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
        let it = &mut self.generator;
        let left = it.left;
        match (self.wrong, task) {
            (Some(Wrong::StopIsDeaf), STOP) => return,
            (Some(Wrong::StopClears), STOP) => it.value = 0,
            (Some(Wrong::StartBeginsAgain), START) => it.left = None,
            _ => {}
        }
        it.start(task);
        match self.wrong {
            Some(Wrong::NoDelay) if left.is_none() => it.left = it.left.map(|left| left - 128),
            Some(Wrong::CorrectionIsFree) => it.left = it.left.map(|left| left.min(128 + RAW)),
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let offset = match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), CONFIG | VALUE) => CONFIG + VALUE - offset,
            _ => offset,
        };
        self.generator.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let it = &mut self.generator;
        let before = it.corrects;
        it.write(offset, data)?;
        if self.wrong == Some(Wrong::CountsAtOnce) && !before && it.corrects {
            it.left = it.left.map(|left| left + CORRECTED - RAW);
        }
        Some(())
    }
}
