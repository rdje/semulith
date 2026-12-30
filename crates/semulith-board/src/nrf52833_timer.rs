//! A timer of the nRF52833 (product specification, §6.28), unit `nrf52833-timer-lab-v0`: a counter that a program does
//! not read itself, and up to six registers that take its value or wait for it.
//!
//! The model is told of each cycle of the 16 MHz clock, with [`Timer::tick`]. The chip has five such timers; three of
//! them have four registers for compares, and two have six. Tasks, events and interrupts are as [`crate::nrf52_bus`]
//! says.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `PRESCALER-PHASE`: the first step of the counter comes a whole period after `START`. `CLEAR` begins a new period
//!   too, and `STOP` forgets the one that has begun.
//! - `PRESCALER-MORE`: values above 9 divide by their power of two as well.
//! - `RUNNING-CHANGE`: new values of `MODE`, `BITMODE` and `PRESCALER` count at once.
//! - `NARROWER`: a counter that has more bits than a new `BITMODE` loses the upper ones.
//! - `MODE-OTHER`: the low power counter is a counter, and the value 3 is one too.
//! - `SHUTDOWN`: it stops the timer and clears the counter.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};

/// The task that starts the timer.
pub const START: u32 = 0;
/// That stops it.
pub const STOP: u32 = 1;
/// That counts one more, in the counter mode.
pub const COUNT: u32 = 2;
/// That sets the counter to 0.
pub const CLEAR: u32 = 3;
/// That turns the timer off.
pub const SHUTDOWN: u32 = 4;
/// That takes the counter in the first register. Those of the other registers follow.
pub const CAPTURE: u32 = 16;
/// The event of the first register. Those of the other registers follow.
pub const COMPARE: u32 = 16;

/// Offset of the register that tells a timer from a counter.
pub const MODE: u64 = 0x504;
/// Of the width of the counter.
pub const BITMODE: u64 = 0x508;
/// Of the prescaler.
pub const PRESCALER: u64 = 0x510;
/// Of the first register for a compare. The others follow.
pub const CC: u64 = 0x540;

/// The most registers for compares that a timer has.
const MOST: usize = 6;
const TASKS: u32 = 0x1F;

const fn to(event: u32, bit: u32, task: u32) -> Shortcut {
    Shortcut {
        bit: bit + event,
        event: COMPARE + event,
        task,
    }
}

static FOUR: Kind = Kind {
    tasks: TASKS | 0xF << CAPTURE,
    events: 0xF << COMPARE,
    shortcuts: &[
        to(0, 0, CLEAR),
        to(1, 0, CLEAR),
        to(2, 0, CLEAR),
        to(3, 0, CLEAR),
        to(0, 8, STOP),
        to(1, 8, STOP),
        to(2, 8, STOP),
        to(3, 8, STOP),
    ],
    has_inten: false,
};

static SIX: Kind = Kind {
    tasks: TASKS | 0x3F << CAPTURE,
    events: 0x3F << COMPARE,
    shortcuts: &[
        to(0, 0, CLEAR),
        to(1, 0, CLEAR),
        to(2, 0, CLEAR),
        to(3, 0, CLEAR),
        to(4, 0, CLEAR),
        to(5, 0, CLEAR),
        to(0, 8, STOP),
        to(1, 8, STOP),
        to(2, 8, STOP),
        to(3, 8, STOP),
        to(4, 8, STOP),
        to(5, 8, STOP),
    ],
    has_inten: false,
};

/// The timer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    signals: Signals,
    has_six: bool,
    counter: u32,
    is_running: bool,
    /// `STOP` came since the last cycle.
    has_stopped: bool,
    /// Cycles since the last step of the counter.
    phase: u32,
    mode: u32,
    width: u32,
    prescaler: u32,
    compares: [u32; MOST],
}

impl Timer {
    /// A timer after a reset, with six registers for compares or with four.
    #[must_use]
    pub const fn new(has_six: bool) -> Self {
        Self {
            signals: Signals::new(),
            has_six,
            counter: 0,
            is_running: false,
            has_stopped: false,
            phase: 0,
            mode: 0,
            width: 0,
            prescaler: 4,
            compares: [0; MOST],
        }
    }

    /// One cycle of the clock of 16 MHz.
    pub fn tick(&mut self) {
        self.has_stopped = false;
        if self.is_running && self.mode == 0 {
            self.phase += 1;
            if self.phase >> self.prescaler != 0 {
                self.phase = 0;
                self.step();
            }
        }
    }

    /// Whether the timer has been started, and not stopped.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.is_running
    }

    /// The bits of the counter that are there.
    const fn mask(&self) -> u32 {
        match self.width {
            0 => 0xFFFF,
            1 => 0xFF,
            2 => 0xFF_FFFF,
            _ => u32::MAX,
        }
    }

    /// The counter goes on by one, and every register that has this value makes its event.
    fn step(&mut self) {
        self.counter = self.counter.wrapping_add(1) & self.mask();
        let (now, mask) = (self.counter, self.mask());
        let compares = self.compares;
        for (event, compare) in (COMPARE..).zip(&compares[..self.registers()]) {
            if compare & mask == now {
                self.happen(event);
            }
        }
    }

    const fn registers(&self) -> usize {
        if self.has_six {
            MOST
        } else {
            4
        }
    }

    /// Which register for a compare is at `offset`.
    fn compare_at(&self, offset: u64) -> Option<usize> {
        let index = usize::try_from(offset.checked_sub(CC)? / 4).ok()?;
        (index < self.registers()).then_some(index)
    }
}

impl Block for Timer {
    fn kind(&self) -> &'static Kind {
        if self.has_six {
            &SIX
        } else {
            &FOUR
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        match task {
            START => {
                if !self.is_running && !self.has_stopped {
                    (self.is_running, self.phase) = (true, 0);
                }
            }
            STOP => (self.is_running, self.has_stopped) = (false, true),
            COUNT => {
                if self.is_running && self.mode != 0 {
                    self.step();
                }
            }
            CLEAR => (self.counter, self.phase) = (0, 0),
            SHUTDOWN => (self.is_running, self.has_stopped, self.counter) = (false, true, 0),
            _ => self.compares[(task - CAPTURE) as usize] = self.counter,
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            MODE => Some(self.mode),
            BITMODE => Some(self.width),
            PRESCALER => Some(self.prescaler),
            _ => self.compare_at(offset).map(|index| self.compares[index]),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            MODE => self.mode = data & 3,
            BITMODE => {
                self.width = data & 3;
                self.counter &= self.mask();
            }
            PRESCALER => self.prescaler = data & 0xF,
            _ => {
                let index = self.compare_at(offset)?;
                self.compares[index] = data;
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
