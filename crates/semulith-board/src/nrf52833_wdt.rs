//! The watchdog of the nRF52833 (product specification, §6.34), unit `nrf52833-wdt-lab-v0`: a counter that goes down
//! with the clock of 32,768 Hz and resets the chip at its end, unless the program asks for a reload in time.
//!
//! A program can enable up to eight registers for such requests, for example one for each of its parts. The counter is
//! reloaded only when all of them have been written.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `START-AGAIN`: a second `START` does nothing.
//! - `REQUEST-EARLY`: a request before the start is forgotten.
//! - `REQUEST-NONE`: without an enabled register the counter is never reloaded.
//! - `REQUEST-READ`: the registers for requests read 0.
//! - `CRV-SMALL`: a reload value below 15 is taken like any other.
//! - `PAUSE-END`: the two steps between the event and the reset go on during a pause.
//! - `INTERRUPT-WHEN`: the interrupt counts if it is enabled when the counter comes to its end.
use crate::nrf52_bus::{Block, Kind, Signals};

/// The task that starts the watchdog.
pub const START: u32 = 0;
/// The event at the end of the counter.
pub const TIMEOUT: u32 = 0;

/// Offset of the register that says whether the watchdog runs.
pub const RUNSTATUS: u64 = 0x400;
/// Of the requests that are still missing.
pub const REQSTATUS: u64 = 0x404;
/// Of the value that the counter begins with.
pub const CRV: u64 = 0x504;
/// Of the registers for requests that are enabled.
pub const RREN: u64 = 0x508;
/// Of the settings for pauses.
pub const CONFIG: u64 = 0x50C;
/// Of the first register for a request. The other seven follow.
pub const RR: u64 = 0x600;

/// What a request is.
const RELOAD: u32 = 0x6E52_4635;
/// `CONFIG`: the watchdog goes on while the processor sleeps.
const SLEEP: u32 = 1;
/// And while a debugger has stopped it.
const HALT: u32 = 1 << 3;

/// What the processor does while a step of the clock goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// It runs a program.
    Runs,
    /// It sleeps.
    Sleeps,
    /// A debugger has stopped it.
    IsHalted,
}

/// The watchdog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watchdog {
    signals: Signals,
    is_running: bool,
    counter: u32,
    /// `CRV`, `RREN` and `CONFIG`.
    reload: u32,
    enabled: u32,
    config: u32,
    /// The enabled registers that have not been written yet.
    missing: u32,
    /// Steps before the one that resets the chip, once the counter has come to its end.
    until_reset: Option<u32>,
}

impl Default for Watchdog {
    fn default() -> Self {
        Self::new()
    }
}

impl Watchdog {
    /// The watchdog after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            signals: Signals::new(),
            is_running: false,
            counter: 0,
            reload: u32::MAX,
            enabled: 1,
            config: 1,
            missing: 1,
            until_reset: None,
        }
    }

    /// A step of the slow clock. The answer is whether the chip is reset now.
    pub fn step(&mut self, doing: Doing) -> bool {
        if let Some(left) = self.until_reset {
            self.until_reset = left.checked_sub(1);
            return left == 0;
        }
        let goes_on = match doing {
            Doing::Runs => true,
            Doing::Sleeps => self.config & SLEEP != 0,
            Doing::IsHalted => self.config & HALT != 0,
        };
        if !self.is_running || !goes_on {
            return false;
        }
        if self.counter != 0 {
            self.counter -= 1;
            return false;
        }
        self.happen(TIMEOUT);
        let has_interrupt = self.signals.enabled() != 0;
        self.until_reset = has_interrupt.then_some(1);
        !has_interrupt
    }

    /// Whether the slow clock is needed.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.is_running
    }

    /// The counter begins again.
    fn begin(&mut self) {
        self.counter = self.reload;
        self.missing = self.enabled;
    }
}

static KIND: Kind = Kind {
    tasks: 1 << START,
    events: 1 << TIMEOUT,
    shortcuts: &[],
    has_inten: false,
};

impl Block for Watchdog {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, _task: u32) {
        if !self.is_running {
            self.is_running = true;
            self.begin();
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            RUNSTATUS => Some(self.is_running.into()),
            REQSTATUS => Some(self.missing),
            CRV => Some(self.reload),
            RREN => Some(self.enabled),
            CONFIG => Some(self.config),
            // Those for requests can only be written.
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            CRV | RREN | CONFIG if self.is_running => {}
            CRV => self.reload = data,
            RREN => (self.enabled, self.missing) = (data & 0xFF, data & 0xFF),
            CONFIG => self.config = data & (SLEEP | HALT),
            RR..=0x61C => {
                let register = 1 << ((offset - RR) / 4);
                if self.is_running && data == RELOAD && self.missing & register != 0 {
                    self.missing &= !register;
                    if self.missing == 0 {
                        self.begin();
                    }
                }
            }
            // The two for the state can only be read.
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
