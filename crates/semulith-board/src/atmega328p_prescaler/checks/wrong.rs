//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};
use crate::atmega328p_bus::ALL;

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// The register is where IN and OUT have it.
    Elsewhere,
    /// The choices 3 and 4 are exchanged.
    ChoicesExchanged,
    /// The choice 0 is every cycle too.
    ZeroIsEveryCycle,
    /// Each rate is half of what it has to be.
    TakesTwiceAsLong,
    /// The counter runs only in cycles in which a timer uses it.
    RunsWhenItIsUsed,
    /// It begins in the middle of the shortest period.
    BeginsHalfway,
    /// PSRSYNC does nothing.
    SetsNothingBack,
    /// The register reads what was written.
    BitsStay,
    /// TSM does nothing.
    HoldsNothing,
    /// Nothing ends what TSM holds.
    StaysHeld,
    /// While the prescaler is held no timer has a clock.
    HoldsEveryClock,
    /// 6 and 7 are exchanged.
    EdgesExchanged,
    /// An edge counts with the end of its cycle.
    EdgesCountAtOnce,
    /// What is over before the clock samples it counts too.
    SeesShortPulses,
    /// PSRASY does nothing.
    ForgetsTimer2,
    /// PSRASY clears itself at once, whatever clock timer 2 has.
    DoesNotWaitForTimer2,
    /// The register survives a reset.
    StaysHeldAfterAReset,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken, and two timers that count.
#[derive(Default)]
pub struct Odd {
    pub block: Prescaler,
    wrong: Option<Wrong>,
    /// What the timers have chosen, and how often each has counted.
    pub choices: [u8; 2],
    pub counts: [u32; 2],
    /// How often the prescaler of timer 2 was set back.
    pub resets: u32,
    turns: [bool; 2],
    pulses: u8,
    last: u8,
}

const SHAPE: Shape = Shape {
    absent: &[(GTCCR, 0x7C)],
    read_only: &[],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            wrong,
            ..Odd::default()
        };
        odd.begins();
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// Where the counter begins.
    fn begins(&mut self) {
        if self.is(Wrong::BeginsHalfway) {
            self.block.count = 4;
        }
    }

    pub fn connect(&mut self, pins: u8) {
        if self.is(Wrong::SeesShortPulses) {
            self.pulses |= self.block.pins ^ pins;
        }
        self.block.connect(pins);
    }

    /// Let one cycle pass, and the timers count.
    pub fn cycle(&mut self) {
        let is_set_back = self
            .block
            .written
            .is_some_and(|value| value & TIMERS_0_1 != 0);
        let count = self.block.count;
        if self.is(Wrong::EdgesCountAtOnce) {
            self.block.samples = [self.block.pins, self.block.pins, self.last];
            self.last = self.block.pins;
        }
        let pulses = std::mem::take(&mut self.pulses) & !(self.block.pins ^ self.block.samples[0]);
        let is_apart = self.block.is_timer2_apart;
        self.block.is_timer2_apart &= !self.is(Wrong::DoesNotWaitForTimer2);
        let mut ticks = self.block.cycle();
        self.block.is_timer2_apart = is_apart;
        ticks.rising |= pulses;
        let is_used = self.choices.iter().any(|choice| (2..6).contains(choice));
        if self.is(Wrong::SetsNothingBack) && is_set_back {
            self.block.count = count + 1;
        }
        if self.is(Wrong::RunsWhenItIsUsed) && !is_used {
            self.block.count = count;
        }
        if is_set_back {
            self.begins();
        }
        let is_held = self.is(Wrong::HoldsEveryClock) && self.block.control & HOLD != 0;
        for timer in 0..2 {
            let choice = match (self.wrong, self.choices[timer]) {
                (Some(Wrong::ChoicesExchanged), 3) => 4,
                (Some(Wrong::ChoicesExchanged), 4) => 3,
                (Some(Wrong::ZeroIsEveryCycle), 0) => 1,
                (Some(Wrong::EdgesExchanged), choice @ (6 | 7)) => choice ^ 1,
                (_, choice) => choice,
            };
            let mut counts = ticks.of(timer as u32, choice) && !is_held;
            if self.is(Wrong::TakesTwiceAsLong) && (2..6).contains(&choice) && counts {
                self.turns[timer] ^= true;
                counts = !self.turns[timer];
            }
            self.counts[timer] += u32::from(counts);
        }
        self.resets += u32::from(ticks.resets_timer2 && !self.is(Wrong::ForgetsTimer2));
    }

    pub fn reset(&mut self) {
        let control = self.block.control;
        self.block.reset();
        if self.is(Wrong::StaysHeldAfterAReset) {
            self.block.control = control;
        }
    }
}

/// A store and its cycle, in which no timer counts.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        self.block.read(if self.is(Wrong::Elsewhere) {
            at + 0x20
        } else {
            at
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let data = match self.wrong {
            Some(Wrong::HoldsNothing) => data & !HOLD,
            Some(Wrong::StaysHeld) => data | self.block.control,
            _ => data,
        };
        self.block.write(
            if self.is(Wrong::Elsewhere) {
                at + 0x20
            } else {
                at
            },
            data,
            bits,
        )?;
        let (choices, counts) = (std::mem::take(&mut self.choices), self.counts);
        self.cycle();
        (self.choices, self.counts) = (choices, counts);
        if self.is(Wrong::BitsStay) && bits == ALL {
            self.block.control = data & 0x83;
        }
        Some(())
    }
}
