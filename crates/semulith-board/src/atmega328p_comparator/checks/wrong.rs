//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `ACSR` and `DIDR1` are exchanged.
    RegistersExchanged,
    /// The output is 1 while AIN1 has the higher voltage.
    TheOtherWayRound,
    /// The voltages must differ by ten millivolts.
    NeedsTenMillivolts,
    /// ACO follows after one edge.
    OneStage,
    /// The reference takes the place of AIN1.
    ReferenceTakesTheOtherPlace,
    /// ACD does nothing.
    NeverOff,
    /// Without power the output is 1.
    OffIsHigh,
    /// ACIS at 2 and at 3 are exchanged.
    EdgesExchanged,
    /// With ACIS at 1 every change counts.
    ReservedIsEveryChange,
    /// The first stage sets ACI.
    EventBeforeTheStages,
    /// ACI ignores what is written.
    FlagStaysWithAOne,
    /// A one that is written wins against an event.
    StoreWinsAgainstTheEvent,
    /// A change of ACIS sets ACI.
    AnotherModeIsAnEvent,
    /// The interrupt does not need ACIE.
    AsksWithoutAcie,
    /// The timer gets ACO.
    TimerGetsTheLateOutput,
    /// AIN0D is for AIN1, and AIN1D for AIN0.
    CutsTheOtherPin,
    /// A reset does not change `ACSR`.
    ControlSurvivesAReset,
    /// The output was 0 before the first cycle.
    FirstValueIsAnEvent,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub comparator: Comparator,
    wrong: Option<Wrong>,
    /// The voltages of the last cycle.
    pub now: Voltages,
}

const SHAPE: Shape = Shape {
    absent: &[(DIDR1, 0xFC)],
    read_only: &[(ACSR, OUTPUT)],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            comparator: Comparator::new(),
            wrong,
            now: Voltages {
                plus: 1_000_000,
                minus: 2_000_000,
                reference: 1_100_000,
            },
        };
        odd.begin();
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begin(&mut self) {
        if self.is(Wrong::FirstValueIsAnEvent) {
            self.comparator.stages = Some((false, false));
        }
    }

    pub fn reset(&mut self) {
        let control = self.comparator.control;
        self.comparator.reset();
        self.begin();
        if self.is(Wrong::ControlSurvivesAReset) {
            self.comparator.control = control;
        }
    }

    pub fn requests(&self) -> bool {
        self.comparator.requests() || self.is(Wrong::AsksWithoutAcie) && self.comparator.has_event
    }

    pub fn captures(&self) -> Option<bool> {
        let late = self.comparator.stages.is_some_and(|stages| stages.1);
        let is_late = self.is(Wrong::TimerGetsTheLateOutput);
        self.comparator
            .captures()
            .map(|answer| if is_late { late } else { answer })
    }

    pub fn cuts_off(&self) -> [bool; 2] {
        let [plus, minus] = self.comparator.cuts_off();
        if self.is(Wrong::CutsTheOtherPin) {
            [minus, plus]
        } else {
            [plus, minus]
        }
    }

    pub fn cycle(&mut self) {
        let mut now = self.now;
        let before = self.comparator.clone();
        match self.wrong {
            Some(Wrong::TheOtherWayRound) => {
                (now.plus, now.reference) = (now.minus, now.minus);
                now.minus = if before.has(REFERENCE) {
                    self.now.reference
                } else {
                    self.now.plus
                };
            }
            Some(Wrong::NeedsTenMillivolts) => now.minus += 10_000,
            Some(Wrong::ReferenceTakesTheOtherPlace) if before.has(REFERENCE) => {
                (now.reference, now.minus) = (now.plus, now.reference);
            }
            Some(Wrong::NeverOff) => self.comparator.control &= !DISABLE,
            Some(Wrong::OffIsHigh) if before.has(DISABLE) => {
                self.comparator.control &= !(DISABLE | REFERENCE);
                (now.plus, now.minus) = (1, 0);
            }
            Some(Wrong::EdgesExchanged) if before.control & 2 != 0 => self.comparator.control ^= 1,
            Some(Wrong::ReservedIsEveryChange) if before.control & MODE == 1 => {
                self.comparator.control ^= 1
            }
            Some(Wrong::StoreWinsAgainstTheEvent) if matches!(before.written, Some((ACSR, data)) if data & EVENT != 0) =>
            {
                self.comparator.stages = self.comparator.stages.map(|stages| (stages.1, stages.1));
            }
            _ => {}
        }
        self.comparator.cycle(now);
        if before.written.is_none() {
            self.comparator.control = before.control;
        }
        let answer = self.comparator.answer;
        match (self.wrong, before.written) {
            (Some(Wrong::OneStage), _) => self.comparator.stages = Some((answer, answer)),
            (Some(Wrong::EventBeforeTheStages), _)
                if before.stages.is_some_and(|stages| stages.0 != answer) =>
            {
                self.comparator.has_event = true;
            }
            (Some(Wrong::FlagStaysWithAOne), Some((ACSR, _))) => {
                self.comparator.has_event |= before.has_event
            }
            (Some(Wrong::AnotherModeIsAnEvent), Some((ACSR, data)))
                if (data ^ before.control) & MODE != 0 =>
            {
                self.comparator.has_event = true;
            }
            _ => {}
        }
    }

    fn place(&self, at: u16) -> u16 {
        match at {
            ACSR if self.is(Wrong::RegistersExchanged) => DIDR1,
            DIDR1 if self.is(Wrong::RegistersExchanged) => ACSR,
            _ => at,
        }
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        self.comparator.read(self.place(at))
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        self.comparator.write(self.place(at), data, bits)?;
        self.cycle();
        Some(())
    }
}
