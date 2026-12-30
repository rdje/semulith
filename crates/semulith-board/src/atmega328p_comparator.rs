//! The analog comparator of the ATmega328P (data sheet, §23), unit `atmega328p-comparator-lab-v0`: which of two
//! voltages is the higher one.
//!
//! The one at the pin AIN0, or the reference of the chip in its place, is compared with the one at AIN1. The converter
//! can put one of its own pins in the place of AIN1. The answer is a bit that a program reads, and a change of it can
//! interrupt the program or let timer 1 note the time.
//!
//! Every voltage is in microvolts, and [`Comparator::cycle`] gets those of one cycle.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `EXACT`: the comparator makes no error, and needs no time.
//! - `OFF-OUTPUT`: a comparator without power has the output 0.
//! - `MODE-RESERVED`: with ACIS at 1 no edge is an event.
//! - `FLAG-TIME`: ACI is set in the cycle in which ACO changes.
//! - `FLAG-TOGETHER`: an event wins against a one that is written to ACI in the same cycle.
//! - `CHANGE`: a change of ACIS is no event.
//! - `START`: the first cycle after a reset gives ACO its value, and is no event.
use crate::atmega328p_bus::Registers;

// Where the registers are, among the data.
/// The Analog Comparator Control and Status Register.
pub const ACSR: u16 = 0x50;
/// The Digital Input Disable Register 1.
pub const DIDR1: u16 = 0x7F;

/// `ACSR`: ACD, ACBG, ACO, ACI, ACIE, ACIC and ACIS.
const DISABLE: u8 = 1 << 7;
const REFERENCE: u8 = 1 << 6;
const OUTPUT: u8 = 1 << 5;
const EVENT: u8 = 1 << 4;
const INTERRUPTS: u8 = 1 << 3;
const CAPTURES: u8 = 1 << 2;
const MODE: u8 = 0b11;
/// `DIDR1`: AIN1D and AIN0D.
const WITHOUT_DIGITAL: u8 = 0b11;

/// The voltages of a cycle, in microvolts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voltages {
    /// The pin AIN0.
    pub plus: u32,
    /// The pin AIN1, or the one that the converter puts in its place.
    pub minus: u32,
    /// The reference of the chip.
    pub reference: u32,
}

/// The comparator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparator {
    /// `ACSR` without ACO and ACI, and `DIDR1`.
    control: u8,
    without_digital: u8,
    /// ACI.
    has_event: bool,
    /// The answer of this cycle, before the two stages.
    answer: bool,
    /// The two stages, of which the second one is ACO. `None` before the first cycle.
    stages: Option<(bool, bool)>,
    /// What a program writes in this cycle, and where.
    written: Option<(u16, u8)>,
}

impl Comparator {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    const fn has(&self, bit: u8) -> bool {
        self.control & bit != 0
    }

    /// Let one cycle pass, with these voltages.
    pub fn cycle(&mut self, now: Voltages) {
        let plus = if self.has(REFERENCE) {
            now.reference
        } else {
            now.plus
        };
        self.answer = plus > now.minus && !self.has(DISABLE);
        let (first, output) = self.stages.unwrap_or((self.answer, self.answer));
        self.stages = Some((self.answer, first));
        let is_event = first != output
            && match self.control & MODE {
                0 => true,
                1 => false,
                2 => output,
                _ => first,
            };
        match self.written.take() {
            Some((ACSR, data)) => {
                self.control = data & !(OUTPUT | EVENT);
                self.has_event &= data & EVENT == 0;
            }
            Some((_, data)) => self.without_digital = data & WITHOUT_DIGITAL,
            None => {}
        }
        self.has_event |= is_event;
    }

    /// Whether the comparator asks for its interrupt.
    #[must_use]
    pub fn requests(&self) -> bool {
        self.has_event && self.has(INTERRUPTS)
    }

    /// The processor has taken the interrupt.
    pub fn taken(&mut self) {
        self.has_event = false;
    }

    /// ACI, which can start the converter.
    #[must_use]
    pub fn has_event(&self) -> bool {
        self.has_event
    }

    /// What timer 1 gets in the place of its pin ICP1, if the comparator has that task: the answer before the stages.
    #[must_use]
    pub fn captures(&self) -> Option<bool> {
        self.has(CAPTURES).then_some(self.answer)
    }

    /// Whether AIN0 and AIN1 are cut off from the registers of their port, which read 0 for them then.
    #[must_use]
    pub fn cuts_off(&self) -> [bool; 2] {
        [1, 2].map(|bit| self.without_digital & bit != 0)
    }
}

impl Registers for Comparator {
    fn read(&mut self, at: u16) -> Option<u8> {
        let flag = |is: bool, bit| if is { bit } else { 0 };
        let output = self.stages.is_some_and(|stages| stages.1);
        match at {
            ACSR => Some(self.control | flag(output, OUTPUT) | flag(self.has_event, EVENT)),
            DIDR1 => Some(self.without_digital),
            _ => None,
        }
    }

    /// SBI and CBI reach neither register, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        matches!(at, ACSR | DIDR1).then(|| self.written = Some((at, data)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
