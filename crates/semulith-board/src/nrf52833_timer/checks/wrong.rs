//! Timers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A timer that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `MODE` and `BITMODE` are exchanged.
    RegistersExchanged,
    /// Every timer has six registers for compares.
    AllHaveSix,
    /// `STOP` does nothing.
    RunsAlways,
    /// `START` clears the counter.
    StartClears,
    /// A step takes as many cycles as `PRESCALER` says, and one more.
    PrescalerIsLinear,
    /// The first step comes after one cycle.
    FirstStepAtOnce,
    /// A prescaler above 9 divides like 9.
    NineIsTheMost,
    /// The clock counts in the counter mode too.
    CounterRunsByItself,
    /// `COUNT` counts in the timer mode too.
    CountsInBothModes,
    /// The values 2 and 3 of `MODE` are timers.
    OtherModesAreTimers,
    /// The widths are 8, 16, 24 and 32 bits, in this order.
    WidthsInOrder,
    /// The highest value stays.
    StaysAtTheEnd,
    /// A new prescaler or width counts after the next start.
    ChangesWait,
    /// The bits above a new width come back with a wider one.
    KeepsItsUpperBits,
    /// `CLEAR` stops the timer.
    ClearStops,
    /// Every capture goes to the first register.
    CapturesInTheFirst,
    /// An event comes one step late.
    ComparesOneLater,
    /// A register that is written with the counter's value makes its event.
    WritesCompareToo,
    /// All 32 bits are compared.
    ComparesAllBits,
    /// A register keeps only the bits that the counter has.
    KeepsTheWidth,
    /// Of `START` and `STOP` in one period the later one counts.
    LastOneCounts,
    /// `SHUTDOWN` leaves the counter.
    ShutdownKeepsTheCounter,
    /// A reset leaves the prescaler.
    PrescalerSurvives,
}

/// The timer behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub timer: Timer,
    wrong: Option<Wrong>,
    /// A register and its value that wait for the next start.
    waits: Option<(u64, u32)>,
    /// Cycles since the last step, where a wrong timer counts them itself.
    passed: u32,
}

const BITS: u32 = 0x3F_0000;

impl Port {
    /// One with six registers.
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::of(true, wrong)
    }

    pub fn of(has_six: bool, wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (START, |odd: &mut Odd| odd.timer.is_running()),
            written: &[(MODE, 3), (BITMODE, 3), (PRESCALER, 0xF), (0x304, BITS)],
            gaps: &[
                0x14, 0x3C, 0x58, 0x100, 0x13C, 0x158, 0x204, 0x300, 0x500, 0x50C, 0x514, 0x53C,
                0x558, 0xFFC,
            ],
            read_only: &[],
        };
        let odd = Odd {
            timer: Timer::new(has_six || wrong == Some(Wrong::AllHaveSix)),
            wrong,
            waits: None,
            passed: 0,
        };
        Self::new(odd, shape, fault)
    }
}

impl Odd {
    /// Set the counter, which no program can.
    pub fn put(&mut self, value: u32) {
        self.timer.counter = value;
    }

    pub fn tick(&mut self) {
        let (is_running, mode) = (self.timer.is_running, self.timer.mode);
        let is_other = matches!(self.wrong, Some(Wrong::OtherModesAreTimers)) && mode >= 2;
        if is_other || self.wrong == Some(Wrong::CounterRunsByItself) {
            self.timer.mode = 0;
        }
        let prescaler = self.timer.prescaler;
        match self.wrong {
            Some(Wrong::NineIsTheMost) => self.timer.prescaler = prescaler.min(9),
            Some(Wrong::PrescalerIsLinear) if is_running && mode == 0 => {
                // The part that has passed is counted here, and the model then makes its step at once.
                self.timer.prescaler = 0;
                self.passed += 1;
                if self.passed <= prescaler {
                    self.timer.has_stopped = false;
                    self.timer.prescaler = prescaler;
                    return;
                }
                self.passed = 0;
            }
            _ => {}
        }
        self.steps(Timer::tick);
        (self.timer.prescaler, self.timer.mode) = (prescaler, mode);
    }

    /// Something that may be a step of the counter. A wrong timer compares other values, or stays where it is.
    fn steps(&mut self, does: impl FnOnce(&mut Timer)) {
        let (before, mask, compares) = (self.timer.counter, self.timer.mask(), self.timer.compares);
        self.timer.compares = compares.map(|compare| match self.wrong {
            Some(Wrong::ComparesOneLater) => compare.wrapping_add(1),
            // The next value of the counter is another one.
            Some(Wrong::ComparesAllBits) if compare & !mask != 0 => before,
            _ => compare,
        });
        does(&mut self.timer);
        self.timer.compares = compares;
        let is_over = self.timer.counter == 0 && before == mask;
        if is_over && self.wrong == Some(Wrong::StaysAtTheEnd) {
            self.timer.counter = before;
        }
    }

    pub fn resets(&mut self) {
        let prescaler = self.timer.prescaler;
        self.timer = Timer::new(self.timer.has_six);
        if self.wrong == Some(Wrong::PrescalerSurvives) {
            self.timer.prescaler = prescaler;
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.timer.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.timer.signals()
    }

    fn start(&mut self, task: u32) {
        if task == COUNT && !(self.wrong == Some(Wrong::CountsInBothModes) && self.timer.mode == 0)
        {
            self.steps(|timer| timer.start(COUNT));
            return;
        }
        let timer = &mut self.timer;
        let (was_running, before) = (timer.is_running, timer.counter);
        match (self.wrong, task) {
            (Some(Wrong::RunsAlways), STOP) => return,
            (Some(Wrong::StartClears), START) => timer.counter = 0,
            (Some(Wrong::LastOneCounts), START) => timer.has_stopped = false,
            (Some(Wrong::CapturesInTheFirst), CAPTURE..) => {
                timer.start(CAPTURE);
                return;
            }
            (_, COUNT) => {
                timer.mode = 1;
                timer.start(COUNT);
                timer.mode = 0;
                return;
            }
            _ => {}
        }
        timer.start(task);
        match (self.wrong, task) {
            (Some(Wrong::ClearStops), CLEAR) => timer.start(STOP),
            (Some(Wrong::ShutdownKeepsTheCounter), SHUTDOWN) => timer.counter = before,
            (Some(Wrong::FirstStepAtOnce), START | CLEAR) => {
                timer.phase = (1 << timer.prescaler) - 1
            }
            (Some(Wrong::ChangesWait), START) if !was_running => {
                if let Some((offset, data)) = self.waits.take() {
                    timer.write(offset, data).unwrap();
                }
            }
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.timer.read(offset)
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let offset = match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), MODE) => BITMODE,
            (Some(Wrong::RegistersExchanged), BITMODE) => MODE,
            _ => offset,
        };
        let (counter, mask) = (self.timer.counter, self.timer.mask());
        let data = match (self.wrong, offset) {
            (Some(Wrong::WidthsInOrder), BITMODE) if data < 2 => data ^ 1,
            (Some(Wrong::KeepsTheWidth), CC..) => data & mask,
            _ => data,
        };
        if self.wrong == Some(Wrong::ChangesWait)
            && self.timer.is_running
            && matches!(offset, PRESCALER | BITMODE)
        {
            self.waits = Some((offset, data));
            return Some(());
        }
        self.timer.write(offset, data)?;
        match (self.wrong, offset) {
            (Some(Wrong::KeepsItsUpperBits), BITMODE) => self.timer.counter = counter,
            (Some(Wrong::WritesCompareToo), CC..) if data == counter => {
                self.timer.happen(COMPARE + ((offset - CC) / 4) as u32);
            }
            _ => {}
        }
        Some(())
    }

    fn happen(&mut self, event: u32) {
        self.timer.happen(event);
    }
}
