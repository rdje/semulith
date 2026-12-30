//! The clock control of the nRF52833 (product specification, §5.4), unit `nrf52833-clock-lab-v0`: the crystal of the fast
//! clock, the three sources of the slow one, the calibration, and a timer that says when the next one is due.
//!
//! The processor always has a fast clock: an oscillator inside the chip gives it until a program starts the crystal. The
//! slow clock of 32,768 Hz stands until a program starts it, or until another device needs it.
//!
//! The model is told of each cycle of 16 MHz with [`Clock::tick`], and answers with the edges of the slow clock. It shares
//! its 4 KiB of addresses, its interrupt, and the two registers that enable interrupts with [`crate::nrf52833_power`].
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FAST-POWER-UP`: the board says how long its crystal needs.
//! - `SETTLE-ZERO`, `SETTLE-LATE`: a 0 is no time at all, and a start goes on with the value that it began with.
//! - `START-AGAIN`: a second start makes its event at once if the oscillator runs, and nothing while it still starts.
//! - `STOP-EARLY`: a start that is stopped makes no event.
//! - `RUN-END`: after a stop `HFCLKRUN` and `LFCLKRUN` read 0.
//! - `FAST-INTERNAL`: while the oscillator inside the chip gives the fast clock, `HFCLKSTAT` reads 0.
//! - `RC-TIME`: the RC oscillator needs 1 ms.
//! - `SYNTH-TIME`: the slow clock that is made from the fast one is there at once.
//! - `OUTSIDE-TIME`: a signal from outside needs as long as a crystal.
//! - `SOURCE-OTHER`: the field for the source counts alone, and its value 3 starts nothing.
//! - `SOURCE-LATE`: a new source counts from the next start on.
//! - `RATE-ERROR`: every oscillator has exactly its nominal rate.
//! - `SWITCH`: another source goes on where the one before it was.
//! - `NEEDED-RESET`: a clock that the watchdog needs goes on through a reset that spares the watchdog.
//! - `CAL-TIME`: a calibration takes 16 ms.
//! - `CAL-WITHOUT`, `CAL-AGAIN`: without both oscillators, or during a calibration, the task does nothing.
//! - `CAL-END`: a calibration that loses one of its oscillators ends without its event.
//! - `TIMER-CLOCK`: the calibration timer counts the slow clock, and waits with it.
//! - `TIMER-DELAY`: it begins and ends with the next step of that clock.
//! - `TIMER-AGAIN`: a second start leaves its count.
//! - `TIMER-ZERO`: with 0 it is over as soon as it begins.
use crate::nrf52833_power::{Part, Reset};
use crate::nrf52_bus::{Block, Kind, Signals};

/// The task that starts the crystal of the fast clock.
pub const HFCLKSTART: u32 = 0;
/// The one that stops it.
pub const HFCLKSTOP: u32 = 1;
/// The task that starts the slow clock.
pub const LFCLKSTART: u32 = 2;
/// The one that stops it.
pub const LFCLKSTOP: u32 = 3;
/// The task that calibrates the RC oscillator.
pub const CAL: u32 = 4;
/// The task that starts the calibration timer.
pub const CTSTART: u32 = 5;
/// The one that stops it.
pub const CTSTOP: u32 = 6;
/// The event when the crystal of the fast clock runs.
pub const HFCLKSTARTED: u32 = 0;
/// When the slow clock has the source that a program wants.
pub const LFCLKSTARTED: u32 = 1;
/// At the end of a calibration.
pub const DONE: u32 = 3;
/// When the calibration timer is over.
pub const CTTO: u32 = 4;
/// When it has begun.
pub const CTSTARTED: u32 = 10;
/// When it has been stopped.
pub const CTSTOPPED: u32 = 11;

/// Offset of the register that says whether the crystal of the fast clock has been started.
pub const HFCLKRUN: u64 = 0x408;
/// Of the state of the fast clock.
pub const HFCLKSTAT: u64 = 0x40C;
/// Of the register that says whether the slow clock has been started.
pub const LFCLKRUN: u64 = 0x414;
/// Of the state of the slow clock.
pub const LFCLKSTAT: u64 = 0x418;
/// Of the source with which the slow clock was started.
pub const LFCLKSRCCOPY: u64 = 0x41C;
/// Of the source for the next start.
pub const LFCLKSRC: u64 = 0x518;
/// Of the time that the crystal of the fast clock needs to settle.
pub const HFXODEBOUNCE: u64 = 0x528;
/// Of that time for the crystal of the slow clock.
pub const LFXODEBOUNCE: u64 = 0x52C;
/// Of the interval of the calibration timer.
pub const CTIV: u64 = 0x538;
/// Of the settings of the trace port.
pub const TRACECONFIG: u64 = 0x55C;

/// Cycles of 16 MHz in a microsecond.
const MICROSECOND: u32 = 16;
/// The unit of [`HFXODEBOUNCE`]: 16 microseconds.
const SETTLING: u32 = 16 * MICROSECOND;
/// 8192 periods of the slow clock: the shorter time of [`LFXODEBOUNCE`].
const QUARTER_SECOND: u32 = 250_000 * MICROSECOND;
/// The unit of [`CTIV`] in periods of the slow clock.
const INTERVAL: u32 = 8192;
/// The start of the RC oscillator (§5.4.4.4, typical).
const RC_START: u32 = 1000 * MICROSECOND;
/// A calibration, by the model's choice.
const CALIBRATION: u32 = 16_000 * MICROSECOND;
/// Both halves of the slow clock's period in cycles of 16 MHz: 16,000,000 / 65,536 = 15,625 / 64.
const HALF_PERIOD: u32 = 15_625;
const CYCLE: u32 = 64;
/// The bit for a clock that runs, in both registers for the state.
const RUNS: u32 = 1 << 16;
/// Values of the source.
const RC: u32 = 0;
const CRYSTAL: u32 = 1;
const SYNTHESIZED: u32 = 2;

/// An oscillator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Oscillator {
    Stands,
    /// So many cycles are left.
    Starts(u32),
    Runs,
}

impl Oscillator {
    /// A cycle. The answer is whether it has begun to run.
    fn tick(&mut self) -> bool {
        match self {
            Self::Starts(left @ 2..) => *left -= 1,
            Self::Starts(_) => *self = Self::Runs,
            _ => return false,
        }
        *self == Self::Runs
    }
}

/// The calibration timer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Timer {
    Stands,
    /// It begins with the next step of the slow clock.
    Begins,
    /// So many steps are left.
    Counts(u32),
    /// It stops with the next step.
    Stops,
}

/// The clock control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    signals: Signals,
    /// Cycles that the crystal of the fast clock needs before it settles.
    power_up: u32,
    /// `LFCLKSRC`, `LFCLKSRCCOPY`, `HFXODEBOUNCE`, `LFXODEBOUNCE`, `CTIV` and `TRACECONFIG`.
    source: u32,
    copy: u32,
    fast_settling: u32,
    slow_settling: u32,
    interval: u32,
    trace: u32,
    /// The two crystals and the RC oscillator.
    fast: Oscillator,
    crystal: Oscillator,
    rc: Oscillator,
    /// A program has started the slow clock.
    is_started: bool,
    /// Another device needs it.
    is_needed: bool,
    /// How far the present half of the slow clock's period is, and whether it is the upper one.
    beat: u32,
    is_high: bool,
    /// Cycles until the calibration is done.
    calibrates: Option<u32>,
    timer: Timer,
}

impl Clock {
    /// The clock control when the supply has come. The crystal of the board needs `power_up` microseconds before it
    /// settles: 60 is typical for one of 2.5 mm by 2.0 mm, and 200 for one of 1.6 mm by 1.2 mm (§5.4.4.2).
    #[must_use]
    pub const fn new(power_up: u32) -> Self {
        Self {
            signals: Signals::new(),
            power_up: power_up * MICROSECOND,
            source: RC,
            copy: RC,
            fast_settling: 0x10,
            slow_settling: 0,
            interval: 0,
            trace: 0,
            fast: Oscillator::Stands,
            crystal: Oscillator::Stands,
            rc: Oscillator::Stands,
            is_started: false,
            is_needed: false,
            beat: 0,
            is_high: false,
            calibrates: None,
            timer: Timer::Stands,
        }
    }

    /// The chip is reset. The watchdog may still need the slow clock, so what [`Clock::need`] has said holds on.
    pub fn reset(&mut self, why: Reset) {
        let mut fresh = Self {
            power_up: self.power_up,
            is_needed: self.is_needed,
            ..Self::new(0)
        };
        if self.is_needed && !why.reaches(Part::Watchdog) {
            (fresh.rc, fresh.beat, fresh.is_high) = (self.rc, self.beat, self.is_high);
        }
        if !why.reaches(Part::Retained) {
            fresh.interval = self.interval;
        }
        if !why.reaches(Part::Debug) {
            fresh.trace = self.trace;
        }
        *self = fresh;
        self.choose();
    }

    /// The chip goes into System OFF: every clock stands until the reset that ends it.
    pub fn turn_off(&mut self) {
        (self.fast, self.crystal, self.rc) =
            (Oscillator::Stands, Oscillator::Stands, Oscillator::Stands);
        (self.is_started, self.is_needed) = (false, false);
        (self.calibrates, self.timer) = (None, Timer::Stands);
    }

    /// A cycle of 16 MHz. If the slow clock has an edge, the answer is whether it is a rising one.
    pub fn tick(&mut self) -> Option<bool> {
        if self.fast.tick() {
            self.happen(HFCLKSTARTED);
        }
        if self.crystal.tick() {
            self.happen(LFCLKSTARTED);
            self.choose();
        }
        if self.rc.tick() && self.is_started && self.copy == RC {
            self.happen(LFCLKSTARTED);
        }
        self.calibrate();
        self.slow_source()?;
        self.beat += CYCLE;
        if self.beat < HALF_PERIOD {
            return None;
        }
        self.beat -= HALF_PERIOD;
        self.is_high = !self.is_high;
        if self.is_high {
            self.count();
        }
        Some(self.is_high)
    }

    /// Whether another device needs the slow clock: the watchdog runs, or a counter waits for an edge.
    pub fn need(&mut self, is_needed: bool) {
        self.is_needed = is_needed;
        self.choose();
    }

    /// Whether something goes on that ends with an event: an oscillator starts, or a calibration or its timer runs.
    #[must_use]
    pub fn is_changing(&self) -> bool {
        let starts = |one: Oscillator| matches!(one, Oscillator::Starts(_));
        starts(self.fast)
            || starts(self.crystal)
            || starts(self.rc)
            || self.calibrates.is_some()
            || self.timer != Timer::Stands
    }

    /// Whether the fast clock comes from its crystal. The radio and USB need that.
    #[must_use]
    pub fn has_crystal(&self) -> bool {
        self.fast == Oscillator::Runs
    }

    /// The source that gives the slow clock now.
    fn slow_source(&self) -> Option<u32> {
        if self.crystal == Oscillator::Runs {
            Some(CRYSTAL)
        } else if self.is_started && self.copy == SYNTHESIZED {
            Some(SYNTHESIZED)
        } else if self.rc == Oscillator::Runs {
            Some(RC)
        } else {
            None
        }
    }

    /// The RC oscillator is on if somebody needs the slow clock and no other source gives it.
    fn choose(&mut self) {
        let has_other = matches!(self.slow_source(), Some(CRYSTAL | SYNTHESIZED));
        if has_other || !(self.is_started || self.is_needed) {
            self.rc = Oscillator::Stands;
        } else if self.rc == Oscillator::Stands {
            self.rc = Oscillator::Starts(RC_START);
        }
    }

    /// Whether the RC oscillator can be calibrated: it runs, and so does the crystal of the fast clock.
    fn can_calibrate(&self) -> bool {
        self.rc == Oscillator::Runs && self.has_crystal()
    }

    /// A cycle of a calibration.
    fn calibrate(&mut self) {
        let Some(left) = self.calibrates else { return };
        self.calibrates = (left > 1).then(|| left - 1);
        if !self.can_calibrate() {
            self.calibrates = None;
        } else if left == 1 {
            self.happen(DONE);
        }
    }

    /// The calibration timer sees a step of the slow clock.
    fn count(&mut self) {
        let left = match self.timer {
            Timer::Stands => return,
            Timer::Stops => {
                self.timer = Timer::Stands;
                return self.happen(CTSTOPPED);
            }
            Timer::Begins => {
                self.happen(CTSTARTED);
                self.interval * INTERVAL
            }
            Timer::Counts(left) => left - 1,
        };
        self.timer = Timer::Counts(left);
        if left == 0 {
            self.timer = Timer::Stands;
            self.happen(CTTO);
        }
    }

    fn start_slow_clock(&mut self) {
        let source = self.source & 3;
        if !self.is_started {
            if source > SYNTHESIZED {
                return;
            }
            (self.is_started, self.copy) = (true, source);
            if source == CRYSTAL {
                self.crystal = Oscillator::Starts(QUARTER_SECOND << self.slow_settling);
            }
            self.choose();
        }
        if self.slow_source() == Some(self.copy) {
            self.happen(LFCLKSTARTED);
        }
    }
}

static KIND: Kind = Kind {
    tasks: 0x7F,
    events: 1 << HFCLKSTARTED
        | 1 << LFCLKSTARTED
        | 1 << DONE
        | 1 << CTTO
        | 1 << CTSTARTED
        | 1 << CTSTOPPED,
    shortcuts: &[],
    has_inten: false,
};

impl Block for Clock {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        match task {
            HFCLKSTART => match self.fast {
                Oscillator::Stands => {
                    let settling = self.fast_settling * SETTLING;
                    self.fast = Oscillator::Starts(self.power_up + settling);
                }
                Oscillator::Starts(_) => {}
                Oscillator::Runs => self.happen(HFCLKSTARTED),
            },
            HFCLKSTOP => self.fast = Oscillator::Stands,
            LFCLKSTART => self.start_slow_clock(),
            LFCLKSTOP => {
                self.is_started = false;
                self.crystal = Oscillator::Stands;
                self.choose();
            }
            CAL => {
                if self.calibrates.is_none() && self.can_calibrate() {
                    self.calibrates = Some(CALIBRATION);
                }
            }
            CTSTART => match self.timer {
                Timer::Stands => self.timer = Timer::Begins,
                Timer::Counts(_) => self.happen(CTSTARTED),
                Timer::Begins | Timer::Stops => {}
            },
            _ => match self.timer {
                Timer::Stands => self.happen(CTSTOPPED),
                Timer::Counts(_) => self.timer = Timer::Stops,
                Timer::Begins | Timer::Stops => {}
            },
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            HFCLKRUN => (self.fast != Oscillator::Stands).into(),
            HFCLKSTAT if self.has_crystal() => RUNS | 1,
            HFCLKSTAT => 0,
            LFCLKRUN => self.is_started.into(),
            LFCLKSTAT => self.slow_source().map_or(0, |source| RUNS | source),
            LFCLKSRCCOPY => self.copy,
            LFCLKSRC => self.source,
            HFXODEBOUNCE => self.fast_settling,
            LFXODEBOUNCE => self.slow_settling,
            CTIV => self.interval,
            TRACECONFIG => self.trace,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            LFCLKSRC => self.source = data & 0x3_0003,
            HFXODEBOUNCE => self.fast_settling = data & 0xFF,
            LFXODEBOUNCE => self.slow_settling = data & 1,
            CTIV => self.interval = data & 0x7F,
            TRACECONFIG => self.trace = data & 0x3_0003,
            // The five for the state can only be read.
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
