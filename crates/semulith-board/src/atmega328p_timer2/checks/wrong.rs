//! Timers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A timer that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `OCR2A` and `OCR2B` are exchanged.
    RegistersExchanged,
    /// Bit WGM22 does nothing.
    HasThreeModes,
    /// The compare registers are one more than what is written.
    ComparesWithOneMore,
    /// Each output does what the other one should.
    OutputsExchanged,
    /// A flag stays when its interrupt is taken.
    TakingLeavesTheFlag,
    /// The modes 4 and 6 have no clock.
    ReservedModesStop,
    /// The rates 3 to 5 are 64, 256 and 1024.
    RatesOfTimer0,
    /// The prescaler begins at 4.
    BeginsHalfway,
    /// PSRASY does nothing.
    SetsNothingBack,
    /// With AS2 the timer still has the clock of the chip.
    CountsTheChipsClock,
    /// EXCLK does nothing.
    AlwaysACrystal,
    /// A change of AS2 clears the compare registers.
    ChangeClears,
    /// One edge is enough for a store.
    LandsWithTheFirstEdge,
    /// `ASSR` has no busy bits.
    IsNeverBusy,
    /// A second store is lost.
    ForgetsTheSecond,
    /// Stores that are due together take effect in the order of their addresses.
    LandByAddress,
    /// The control and compare registers read what is in effect.
    ReadsWhatIsInEffect,
    /// A store that waits keeps nothing from matching.
    MatchesMeanwhile,
    /// One into a compare register keeps the other one from matching too.
    OneStopsBoth,
    /// On the crystal a flag is set with the next cycle of the chip.
    FlagsComeAtOnce,
    /// There the outputs change with the edge after.
    OutputsComeLater,
    /// There the prescaler is set back with the second edge.
    SetsBackLater,
    /// Nothing wakes the chip.
    NeverWakes,
    /// An event wakes it once only.
    WakesOnce,
    /// `TCNT2` reads right after a sleep.
    ReadsTheCounterAtOnce,
    /// A reset leaves `ASSR` as it is.
    KeepsTheCrystal,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub timer: Timer,
    wrong: Option<Wrong>,
    /// The outputs before the last edge of the crystal.
    shown: Override,
    /// One edge has passed since the prescaler should be set back.
    has_waited: bool,
}

const SHAPE: Shape = Shape {
    absent: &[
        (TCCR2A, 0x0C),
        (TCCR2B, 0xF0),
        (TIMSK2, 0xF8),
        (TIFR2, 0xF8),
        (ASSR, 0x80),
    ],
    read_only: &[(ASSR, 0x1F)],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut timer = Timer::new();
        if wrong == Some(Wrong::BeginsHalfway) {
            timer.prescaler = 4;
        }
        let shown = timer.outputs();
        let odd = Odd {
            timer,
            wrong,
            shown,
            has_waited: false,
        };
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// Let one cycle of the chip pass.
    pub fn cycle(&mut self, sets_back: bool) {
        if self.is(Wrong::CountsTheChipsClock) && self.timer.is_apart() {
            self.timer.choice &= !APART;
            self.timer.cycle(sets_back);
            self.timer.choice |= APART;
            return;
        }
        let was_apart = self.timer.is_apart();
        self.timer
            .cycle(sets_back && !self.is(Wrong::SetsNothingBack));
        if self.is(Wrong::ChangeClears) && self.timer.is_apart() != was_apart {
            self.timer.timer.land(OCR2A, 0, ALL);
            self.timer.timer.land(OCR2B, 0, ALL);
        }
        if self.is(Wrong::FlagsComeAtOnce) {
            let flags = self
                .timer
                .stages
                .iter()
                .fold(self.timer.fresh, |all, flags| all | flags);
            self.timer.timer.set(flags);
            (self.timer.fresh, self.timer.stages) = (0, [0; 3]);
        }
        self.shown = self.timer.outputs();
    }

    pub fn edge(&mut self, is_awake: bool) -> bool {
        self.shown = self.timer.outputs();
        if self.is(Wrong::LandsWithTheFirstEdge) {
            self.timer
                .waiting
                .iter_mut()
                .for_each(|waiting| waiting.edges = 1);
        }
        if self.is(Wrong::LandByAddress) {
            self.timer.waiting.sort_by_key(|waiting| waiting.at);
        }
        if self.is(Wrong::SetsBackLater) && self.timer.is_set_back && !self.has_waited {
            self.has_waited = true;
            self.timer.is_set_back = false;
            self.timer.edge(is_awake);
            self.timer.is_set_back = true;
            return false;
        }
        self.has_waited = false;
        let waiting = self.timer.waiting.clone();
        let waits = |at| waiting.iter().any(|waiting| waiting.at == at);
        // What waits is put aside for the clock, or both compare registers wait.
        if self.is(Wrong::MatchesMeanwhile) {
            self.timer.waiting.clear();
        }
        if self.is(Wrong::OneStopsBoth) && waits(OCR2A) != waits(OCR2B) {
            let at = if waits(OCR2A) { OCR2B } else { OCR2A };
            let (data, edges) = (0, 3);
            self.timer.waiting.push(Waiting { at, data, edges });
            let was_set_back = self.timer.edge(is_awake);
            self.timer.waiting.retain(|waiting| waiting.at != at);
            return was_set_back;
        }
        let was_set_back = self.timer.edge(is_awake);
        if self.is(Wrong::MatchesMeanwhile) {
            self.timer.waiting = waiting;
            self.timer
                .waiting
                .iter_mut()
                .for_each(|waiting| waiting.edges -= 1);
            self.timer.land(|waiting| waiting.edges == 0);
            self.timer.shown = self.timer.timer.count();
        }
        was_set_back
    }

    pub fn sleep(&mut self) {
        if self.is(Wrong::WakesOnce) {
            self.timer.waking = 0;
        }
        self.timer.sleep();
    }

    pub fn wakes(&self) -> bool {
        self.timer.wakes() && !self.is(Wrong::NeverWakes)
    }

    pub fn requests(&self) -> u8 {
        self.timer.requests()
    }

    pub fn taken(&mut self, interrupts: u8) {
        if !self.is(Wrong::TakingLeavesTheFlag) {
            self.timer.taken(interrupts);
        }
    }

    pub fn outputs(&self) -> Override {
        let Override { pins, to } = self.timer.outputs();
        match self.wrong {
            Some(Wrong::OutputsExchanged) => Override {
                pins: pins >> 1 | (pins & 1) << 1,
                to: to >> 1 | (to & 1) << 1,
            },
            Some(Wrong::OutputsComeLater) => self.shown,
            _ => Override { pins, to },
        }
    }

    pub fn source(&self) -> Source {
        match self.timer.source() {
            Source::Signal if self.is(Wrong::AlwaysACrystal) => Source::Crystal,
            source => source,
        }
    }

    pub fn reset(&mut self) {
        let choice = self.timer.choice;
        self.timer.reset();
        if self.is(Wrong::KeepsTheCrystal) {
            self.timer.choice = choice;
        }
    }

    /// The register that this address reaches.
    fn place(&self, at: u16) -> u16 {
        match (self.wrong, at) {
            (Some(Wrong::RegistersExchanged), OCR2A) => OCR2B,
            (Some(Wrong::RegistersExchanged), OCR2B) => OCR2A,
            _ => at,
        }
    }
}

/// A store, and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let value = self.timer.read(self.place(at));
        match self.wrong {
            Some(Wrong::ComparesWithOneMore) if at == OCR2A || at == OCR2B => {
                value.map(|value| value.wrapping_sub(1))
            }
            Some(Wrong::IsNeverBusy) if at == ASSR => value.map(|value| value & (SIGNAL | APART)),
            Some(Wrong::ReadsWhatIsInEffect) if at != ASSR && at != TCNT2 => {
                self.timer.timer.read(at)
            }
            Some(Wrong::ReadsTheCounterAtOnce) if at == TCNT2 => Some(self.timer.timer.count()),
            _ => value,
        }
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let control = self.timer.timer.read(TCCR2A)?;
        let data = match (self.wrong, at, data & 0b1111) {
            (Some(Wrong::HasThreeModes), TCCR2B, _) => data & !0b1000,
            (Some(Wrong::ComparesWithOneMore), OCR2A | OCR2B, _) => data.wrapping_add(1),
            (Some(Wrong::ReservedModesStop), TCCR2B, 0b1000..) if control & 1 == 0 => {
                data & 0b1100_1000
            }
            (Some(Wrong::RatesOfTimer0), TCCR2B, 3..=5) => {
                data & !0b111 | [4, 6, 7][usize::from(data & 0b111) - 3]
            }
            _ => data,
        };
        let waits = self.timer.waiting.iter().any(|waiting| waiting.at == at);
        if self.is(Wrong::ForgetsTheSecond) && waits {
            self.cycle(false);
            return Some(());
        }
        self.timer.write(self.place(at), data, bits)?;
        self.cycle(false);
        Some(())
    }
}
