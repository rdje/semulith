//! Counters that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use semulith_core::env::AccessWidth;

/// A counter that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The registers for compares stand in the other order.
    RegistersExchanged,
    /// Every counter has four registers for compares.
    AllHaveFour,
    /// The prescaler does nothing.
    PrescalerIsOff,
    /// A task begins no new period.
    PeriodGoesOn,
    /// The prescaler can be written at any time.
    PrescalerIsOpen,
    /// It can be written until the counter runs.
    LockedOnlyWhileItRuns,
    /// A task needs a rising edge alone.
    TasksAtTheNextEdge,
    /// Of two opposite tasks the first one counts.
    FirstTaskCounts,
    /// `STOP` clears the counter.
    StopClears,
    /// The counter goes on with the edge that clears it.
    ClearIsAStepToo,
    /// `TRIGOVRFLW` sets 0xffffe0.
    SixteenStepsMore,
    /// No event tells that the counter is over.
    OverflowsWithoutAWord,
    /// `TICK` comes with the clock, whatever the prescaler says.
    TicksWithTheClock,
    /// `COUNTER` reads 16 bits.
    SixteenBitsAreRead,
    /// An event comes one step late.
    ComparesOneLater,
    /// `CLEAR` makes the event of a register with 0.
    ClearComparesToo,
    /// The first step after a start makes no event.
    FirstStepIsSilent,
    /// `TRIGOVRFLW` makes the event of a register with its value.
    JumpComparesToo,
    /// A new value counts one step later still.
    TwoAheadIsLate,
    /// A new value counts at once.
    OneAheadIsInTime,
    /// Every event reaches its register.
    EventsNeedNoSwitch,
    /// An event that interrupts goes on to other devices.
    InterruptsGoOnToo,
    /// A write to `EVTENSET` clears the others.
    RouteWritesAll,
    /// The counter runs after a reset.
    RunsAfterAReset,
}

/// The counter behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    counter: Counter,
    wrong: Option<Wrong>,
    /// Values that a wrong counter knows one step later.
    later: [u32; 4],
}

impl Port {
    /// One with four registers for compares.
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::of(true, wrong)
    }

    pub fn of(has_four: bool, wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (START, |odd: &mut Odd| {
                odd.clock(false);
                odd.clock(true);
                odd.counter.is_running
            }),
            written: &[
                (EVTEN, 0xF_0003),
                (PRESCALER, 0xFFF),
                (CC, HIGHEST),
                (CC + 12, HIGHEST),
            ],
            gaps: &[
                0x10, 0x7C, 0x108, 0x13C, 0x150, 0x200, 0x300, 0x33C, 0x34C, 0x500, 0x50C, 0x53C,
                0x550, 0xFFC,
            ],
            read_only: &[(COUNTER, HIGHEST)],
        };
        let mut counter = Counter::new(has_four || wrong == Some(Wrong::AllHaveFour));
        counter.is_running = wrong == Some(Wrong::RunsAfterAReset);
        let odd = Odd {
            counter,
            wrong,
            later: [0; 4],
        };
        Self::new(odd, shape, fault)
    }
}

impl Odd {
    /// Set the counter, which no program can.
    pub fn put(&mut self, value: u32) {
        self.counter.counter = value;
    }

    pub fn clock(&mut self, is_rising: bool) {
        let it = &mut self.counter;
        let (armed, left, prescaler, before) = (it.armed, it.left, it.prescaler, it.counter);
        let has = |task: u32| armed >> task & 1 != 0;
        let (known, compares, evten) = (it.known, it.compares, it.evten);
        match self.wrong {
            Some(Wrong::PrescalerIsOff) => (it.prescaler, it.left) = (0, 0),
            Some(Wrong::OneAheadIsInTime) => it.known = compares,
            Some(Wrong::ComparesOneLater) => it.known = known.map(|value| value.wrapping_add(1)),
            Some(Wrong::InterruptsGoOnToo) => it.evten |= it.signals.enabled(),
            Some(Wrong::FirstStepIsSilent) if has(START) => it.known = [u32::MAX; 4],
            _ => {}
        }
        it.clock(is_rising);
        (it.prescaler, it.evten) = (prescaler, evten);
        if !is_rising {
            it.known = known;
            return;
        }
        let begins = has(CLEAR) || has(TRIGOVRFLW);
        match self.wrong {
            Some(Wrong::PeriodGoesOn) if armed != 0 && it.is_running => {
                it.left = if left == 0 { prescaler } else { left - 1 };
            }
            Some(Wrong::StopClears) if has(STOP) => it.counter = 0,
            Some(Wrong::ClearIsAStepToo) if has(CLEAR) && it.is_running => it.counter = 1,
            Some(Wrong::SixteenStepsMore) if has(TRIGOVRFLW) => it.counter -= 16,
            Some(Wrong::OverflowsWithoutAWord) => it.store(0x104, AccessWidth::W, 0).unwrap(),
            Some(Wrong::TicksWithTheClock) if it.is_running => it.happen(TICK),
            Some(Wrong::ClearComparesToo) if has(CLEAR) => self.compares_again(),
            Some(Wrong::JumpComparesToo) if has(TRIGOVRFLW) => self.compares_again(),
            Some(Wrong::EventsNeedNoSwitch) if it.counter != before && !begins => it.happen(TICK),
            Some(Wrong::TwoAheadIsLate) => it.known = std::mem::replace(&mut self.later, compares),
            _ => {}
        }
    }

    /// The events of the registers that have the counter's value now.
    fn compares_again(&mut self) {
        for (event, value) in (COMPARE..).zip(self.counter.known) {
            if value == self.counter.counter {
                self.counter.occur(event);
            }
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.counter.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.counter.signals()
    }

    fn start(&mut self, task: u32) {
        let it = &mut self.counter;
        let has_opposite = it.asked >> (task ^ 1) & 1 != 0;
        match self.wrong {
            Some(Wrong::FirstTaskCounts) if has_opposite => {}
            Some(Wrong::TasksAtTheNextEdge) => it.armed |= 1 << task,
            _ => it.start(task),
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.counter.read(offset)?;
        let is_short = self.wrong == Some(Wrong::SixteenBitsAreRead) && offset == COUNTER;
        Some(if is_short { word & 0xFFFF } else { word })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let it = &mut self.counter;
        match (self.wrong, offset) {
            (Some(Wrong::PrescalerIsOpen), PRESCALER) => it.prescaler = data & 0xFFF,
            (Some(Wrong::LockedOnlyWhileItRuns), PRESCALER) if !it.is_running => {
                it.prescaler = data & 0xFFF
            }
            (Some(Wrong::RegistersExchanged), CC..=0x54C) => {
                return it.write(2 * CC + 0xC - offset, data)
            }
            (Some(Wrong::RouteWritesAll), EVTENSET) => it.evten = 0,
            _ => {}
        }
        it.write(offset, data)
    }
}
