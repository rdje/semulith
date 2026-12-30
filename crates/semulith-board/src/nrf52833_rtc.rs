//! A real-time counter of the nRF52833 (product specification, §6.20), unit `nrf52833-rtc-lab-v0`: 24 bits that go on
//! with the clock of 32,768 Hz, also while the fast clocks rest.
//!
//! The chip has three of them, one with three registers for compares and two with four. The model is told of both edges
//! of the slow clock, with [`Counter::clock`], because a task has to wait for a falling and a rising one.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `STARTED-WHEN`: `PRESCALER` takes no value from the task `START` on until a `STOP` has had its effect.
//! - `TASKS-TOGETHER`: of `START` and `STOP`, and of `CLEAR` and `TRIGOVRFLW`, the later one counts if both wait for the
//!   same edge.
//! - `CC-LATE`: a new value in `CC` counts from the second step of the slow clock after the write. A value that is one
//!   ahead of the counter is missed, and the old value still counts for one step.
//! - `COMPARE-START`: the first step after a start makes its event like any other.
//! - `COMPARE-JUMP`: `TRIGOVRFLW` makes no event `COMPARE`.
use crate::nrf52_bus::{Block, Kind, Signals};

/// The task that starts the counter.
pub const START: u32 = 0;
/// That stops it.
pub const STOP: u32 = 1;
/// That sets it to 0.
pub const CLEAR: u32 = 2;
/// That sets it to a value close to its end.
pub const TRIGOVRFLW: u32 = 3;
/// The event of each step.
pub const TICK: u32 = 0;
/// The event of the step from the highest value to 0.
pub const OVRFLW: u32 = 1;
/// The event of the first register for a compare. Those of the others follow.
pub const COMPARE: u32 = 16;

/// Offset of the events that go to other devices.
pub const EVTEN: u64 = 0x340;
/// Of those that a write adds.
pub const EVTENSET: u64 = 0x344;
/// Of those that a write takes away.
pub const EVTENCLR: u64 = 0x348;
/// Of the counter.
pub const COUNTER: u64 = 0x504;
/// Of the prescaler.
pub const PRESCALER: u64 = 0x508;
/// Of the first register for a compare. The others follow.
pub const CC: u64 = 0x540;

const HIGHEST: u32 = 0xFF_FFFF;
/// What `TRIGOVRFLW` sets.
const NEAR_THE_END: u32 = 0xFF_FFF0;

/// The counter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counter {
    signals: Signals,
    has_four: bool,
    /// `EVTEN`.
    evten: u32,
    counter: u32,
    is_running: bool,
    prescaler: u32,
    /// Rising edges until the next step.
    left: u32,
    /// The registers for compares, and their values as the counter knows them.
    compares: [u32; 4],
    known: [u32; 4],
    /// Tasks that wait for a falling edge, and those that have seen it.
    asked: u32,
    armed: u32,
}

impl Counter {
    /// A counter after a reset, with four registers for compares or with three.
    #[must_use]
    pub const fn new(has_four: bool) -> Self {
        Self {
            signals: Signals::new(),
            has_four,
            evten: 0,
            counter: 0,
            is_running: false,
            prescaler: 0,
            left: 0,
            compares: [0; 4],
            known: [0; 4],
            asked: 0,
            armed: 0,
        }
    }

    /// The slow clock has an edge.
    pub fn clock(&mut self, is_rising: bool) {
        if !is_rising {
            self.armed |= std::mem::take(&mut self.asked);
            return;
        }
        let armed = std::mem::take(&mut self.armed);
        let has = |task: u32| armed >> task & 1 != 0;
        self.is_running = has(START) || self.is_running && !has(STOP);
        if has(START) {
            self.left = self.prescaler;
        }
        if has(CLEAR) || has(TRIGOVRFLW) {
            self.counter = if has(CLEAR) { 0 } else { NEAR_THE_END };
            self.left = self.prescaler;
        } else if self.is_running {
            if self.left == 0 {
                self.left = self.prescaler;
                self.step();
            } else {
                self.left -= 1;
            }
        }
        self.known = self.compares;
    }

    /// The counter goes on by one.
    fn step(&mut self) {
        self.counter = (self.counter + 1) & HIGHEST;
        self.occur(TICK);
        if self.counter == 0 {
            self.occur(OVRFLW);
        }
        let known = self.known;
        for (event, compare) in (COMPARE..).zip(&known[..self.registers()]) {
            if *compare == self.counter {
                self.occur(event);
            }
        }
    }

    /// An event comes to its register only if something is enabled that needs it.
    fn occur(&mut self, event: u32) {
        if (self.evten | self.signals.enabled()) >> event & 1 != 0 {
            self.happen(event);
        }
    }

    /// Whether the slow clock is needed: the counter runs, or a task waits for an edge.
    #[must_use]
    pub const fn needs_its_clock(&self) -> bool {
        self.is_running || self.asked | self.armed != 0
    }

    const fn registers(&self) -> usize {
        if self.has_four {
            4
        } else {
            3
        }
    }

    /// Which register for a compare is at `offset`.
    fn compare_at(&self, offset: u64) -> Option<usize> {
        let index = usize::try_from(offset.checked_sub(CC)? / 4).ok()?;
        (index < self.registers()).then_some(index)
    }
}

static FOUR: Kind = Kind {
    tasks: 0xF,
    events: 1 << TICK | 1 << OVRFLW | 0xF << COMPARE,
    shortcuts: &[],
    has_inten: false,
};

static THREE: Kind = Kind {
    events: 1 << TICK | 1 << OVRFLW | 7 << COMPARE,
    ..FOUR
};

impl Block for Counter {
    fn kind(&self) -> &'static Kind {
        if self.has_four {
            &FOUR
        } else {
            &THREE
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn routed(&self) -> u32 {
        self.evten
    }

    fn start(&mut self, task: u32) {
        // Bit 0 of the number tells the two tasks of a pair apart.
        self.asked = self.asked & !(1 << (task ^ 1)) | 1 << task;
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            EVTEN | EVTENSET | EVTENCLR => Some(self.evten),
            COUNTER => Some(self.counter),
            PRESCALER => Some(self.prescaler),
            _ => self.compare_at(offset).map(|index| self.compares[index]),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let events = data & self.kind().events;
        match offset {
            EVTEN => self.evten = events,
            EVTENSET => self.evten |= events,
            EVTENCLR => self.evten &= !data,
            PRESCALER => {
                let will_run = (self.asked | self.armed) >> START & 1 != 0;
                if !self.is_running && !will_run {
                    self.prescaler = data & 0xFFF;
                }
            }
            _ => {
                let index = self.compare_at(offset)?;
                self.compares[index] = data & HIGHEST;
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
