//! Blocks of pins that each break one of the contract's 25 obligations, for its negative checks.
use super::super::*;

/// A block of pins that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The registers lie in reverse order.
    RegistersReversed,
    /// A byte is answered.
    AnswersBytes,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// `input_val` reads the pins, whether they are let in or not.
    ReadsUngated,
    /// `input_val` keeps what is written.
    InputValKeeps,
    /// Every pin is an output.
    DrivesAlways,
    /// `output_val` reads the levels that the chip drives.
    OutputValReadsThePin,
    /// The pull-ups do nothing.
    NoPullUp,
    /// A pin that nothing drives is 1.
    FloatsHigh,
    /// What is outside is stronger than the chip.
    OutsideWins,
    /// `ds` keeps nothing.
    StrengthIsLost,
    /// The level that a function gives is not inverted.
    InvertsSoftwareOnly,
    /// The two functions of a pin are swapped.
    FunctionsSwapped,
    /// The pins of the first function are one too high.
    MapIsShifted,
    /// A pin given to a function that it does not have is not driven.
    NobodyDrives,
    /// A function controls every signal of its pins.
    FunctionTakesAll,
    /// A function does not control whether its pin is let in.
    FunctionNeverListens,
    /// A rise is noted as a fall, and a fall as a rise.
    EdgesSwapped,
    /// A pin that is not let in has no low level.
    LevelsNeedAnInput,
    /// Nothing is pending at a pin whose interrupt is not enabled.
    PendingNeedsEnable,
    /// Any write to a pending register clears it.
    AnyWriteClears,
    /// A level that goes on is not noted again.
    LevelOnce,
    /// Levels raise no interrupt.
    OnlyEdgesInterrupt,
    /// A change from outside is seen when the next one comes.
    SeesLate,
    /// A reset leaves the outputs as they are.
    ResetKeepsOutputs,
}

const RISE_IP: u64 = RISE_IE + 4;
const FALL_IP: u64 = RISE_IE + 12;
const HIGH_IP: u64 = RISE_IE + 20;

/// The block under examination: the model, or the model with one thing wrong.
pub struct Port {
    gpio: Gpio,
    wrong: Option<Wrong>,
    functions: [Function; 2],
    /// The last word that was stored.
    stored: u32,
    /// What came from outside and is not seen yet.
    late: Control,
}

impl Port {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let mut port = Self {
            gpio: Gpio::new(),
            wrong,
            functions: Default::default(),
            stored: 0,
            late: Control::default(),
        };
        port.outside(Control::default());
        port
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn off_map(&self) -> u64 {
        self.gpio.off_map()
    }

    pub fn fights(&self) -> u32 {
        self.gpio.fights()
    }

    pub fn reset(&mut self) {
        let (enable, level) = (self.gpio.at(OUTPUT_EN), self.gpio.at(OUTPUT_VAL));
        self.gpio.reset();
        if self.is(Wrong::ResetKeepsOutputs) {
            self.gpio
                .store(OUTPUT_EN, AccessWidth::W, enable.into())
                .unwrap();
            self.gpio
                .store(OUTPUT_VAL, AccessWidth::W, level.into())
                .unwrap();
        }
    }

    pub fn outside(&mut self, mut outside: Control) {
        if self.is(Wrong::FloatsHigh) {
            outside.value |= !outside.pins;
            outside.pins = u32::MAX;
        }
        if self.is(Wrong::SeesLate) {
            std::mem::swap(&mut outside, &mut self.late);
        }
        self.gpio.outside(outside);
    }

    pub fn function(&mut self, which: usize, function: Function) {
        if self.wrong.is_none() {
            return self.gpio.function(which, function);
        }
        self.functions[which] = function;
        self.connect();
    }

    /// Give the model the functions as the wrong block takes them.
    fn connect(&mut self) {
        let mut functions = self.functions;
        if self.is(Wrong::FunctionsSwapped) {
            functions.swap(0, 1);
        }
        for (which, mut function) in functions.into_iter().enumerate() {
            match self.wrong {
                Some(Wrong::InvertsSoftwareOnly) => function.output.value ^= self.gpio.at(OUT_XOR),
                Some(Wrong::FunctionTakesAll) => {
                    function.output.pins = u32::MAX;
                    function.output_en.pins = u32::MAX;
                }
                Some(Wrong::FunctionNeverListens) => function.input_en.pins = 0,
                Some(Wrong::MapIsShifted) if which == 0 => {
                    let has = HAS_FUNCTION[0] << 1;
                    function.output.pins &= has;
                    function.output_en.pins &= has;
                }
                _ => {}
            }
            self.gpio.function(which, function);
        }
    }

    pub fn pins(&self) -> Control {
        let mut pins = self.gpio.pins();
        match self.wrong {
            Some(Wrong::DrivesAlways) => {
                pins.pins = u32::MAX;
                pins.value = self.gpio.at(OUTPUT_VAL);
            }
            Some(Wrong::NobodyDrives) => {
                let sel = self.gpio.at(IOF_SEL);
                let has = HAS_FUNCTION[0] & !sel | HAS_FUNCTION[1] & sel;
                pins.pins &= has | !self.gpio.at(IOF_EN);
                pins.value &= pins.pins;
            }
            _ => {}
        }
        pins
    }

    pub fn interrupts(&self) -> u32 {
        let edges = [RISE_IE, RISE_IE + 8].map(|ie| self.gpio.at(ie) & self.gpio.at(ie + 4));
        match self.wrong {
            Some(Wrong::OnlyEdgesInterrupt) => edges[0] | edges[1],
            _ => self.gpio.interrupts(),
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let mut offset = self.place(offset);
        if width == AccessWidth::B && self.is(Wrong::AnswersBytes) {
            return Ok(0);
        }
        if self.is(Wrong::EdgesSwapped) && matches!(offset, RISE_IP | FALL_IP) {
            offset = RISE_IP + FALL_IP - offset;
        }
        let value = self.gpio.load(offset, width)?;
        let gpio = &self.gpio;
        let is_pending = (RISE_IE..=LOW_IP).contains(&offset) && offset % 8 == 4;
        let level = || gpio.pins().over(gpio.outside.over(gpio.at(PUE)));
        let pulled = || gpio.at(PUE) & !gpio.pins().pins & !gpio.outside.pins;
        let value = match self.wrong {
            Some(Wrong::OnesInTheGaps) if offset > OUT_XOR => u32::MAX,
            Some(Wrong::ReadsUngated) if offset == INPUT_VAL => level(),
            Some(Wrong::InputValKeeps) if offset == INPUT_VAL => self.stored,
            Some(Wrong::OutputValReadsThePin) if offset == OUTPUT_VAL => gpio.pins().value,
            Some(Wrong::NoPullUp) if offset == INPUT_VAL => gpio.value() & !pulled(),
            Some(Wrong::OutsideWins) if offset == INPUT_VAL => {
                gpio.outside.over(level()) & gpio.at(INPUT_EN)
            }
            Some(Wrong::StrengthIsLost) if offset == DS => 0,
            Some(Wrong::LevelsNeedAnInput) if offset == LOW_IP => value as u32 & gpio.at(INPUT_EN),
            Some(Wrong::PendingNeedsEnable) if is_pending => value as u32 & gpio.at(offset - 4),
            Some(Wrong::LevelOnce) if offset == HIGH_IP => value as u32 & !self.stored,
            _ => return Ok(value),
        };
        Ok(value.into())
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        if self.wrong.is_none() {
            return self.gpio.store(offset, width, data);
        }
        let offset = self.place(offset);
        let is_pending = (RISE_IE..=LOW_IP).contains(&offset) && offset % 8 == 4;
        let clears = self.is(Wrong::AnyWriteClears) && is_pending;
        let data = if clears { u32::MAX.into() } else { data };
        self.gpio.store(offset, width, data)?;
        self.stored = data as u32;
        self.connect();
        Ok(())
    }

    fn place(&self, offset: u64) -> u64 {
        if self.is(Wrong::RegistersReversed) && offset <= OUT_XOR {
            OUT_XOR - offset
        } else {
            offset
        }
    }
}
