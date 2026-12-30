//! Timer 2 of the ATmega328P (data sheet, §18), unit `atmega328p-timer2-lab-v0`: the counter of timer 0 with a prescaler
//! of its own, which can also run on a watch crystal, and goes on with it while the chip sleeps.
//!
//! The counter, the modes, the outputs and the interrupts are those of [`crate::atmega328p_timer0`], in other places.
//! What is here is the rest. The owner lets each cycle of the chip's clock pass with [`Timer::cycle`], and says when the
//! crystal, or the signal at the pin TOSC1, rises with [`Timer::edge`]. [`Timer::source`] says which of them the program
//! has chosen.
//!
//! On the crystal the timer lives in a time of its own. A store waits for two edges of the crystal, and a flag comes to
//! the program a clock of the timer and three cycles of the chip later. The clock of the chip can stand still
//! meanwhile: [`Timer::wakes`] says when the timer wants it back.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `AS-TIMER-0`: what is open for timer 0 is as there.
//! - `PHASE`: the prescaler is 0 after a reset of the chip, and after a program sets it back.
//! - `CHANGE`: when `AS2` changes, all registers keep their contents, and a store that waits takes effect at once.
//! - `BUSY-WRITE`: a second store replaces the one that waits, and waits for two edges itself.
//! - `TOGETHER`: stores that wait for the same edge take effect in the order in which they were written.
//! - `NO-MATCH-OTHER`: a store into one compare register that waits does not keep the other one from matching.
//! - `SET-BACK-TIME`: on the crystal the prescaler is set back with the next edge.
use crate::atmega328p_bus::{kept, Registers, ALL};
use crate::atmega328p_port::Override;
use crate::atmega328p_timer0::{self as timer0, Places};

// Where the registers are, among the data.
/// The Interrupt Flag Register.
pub const TIFR2: u16 = 0x37;
/// The Interrupt Mask Register.
pub const TIMSK2: u16 = 0x70;
/// The Control Register A.
pub const TCCR2A: u16 = 0xB0;
/// The Control Register B.
pub const TCCR2B: u16 = 0xB1;
/// The counter.
pub const TCNT2: u16 = 0xB2;
/// The Output Compare Register A.
pub const OCR2A: u16 = 0xB3;
/// The Output Compare Register B.
pub const OCR2B: u16 = 0xB4;
/// The Asynchronous Status Register.
pub const ASSR: u16 = 0xB6;

/// Those that are as in timer 0.
pub const TIMER_2: Places = Places {
    flags: TIFR2,
    mask: TIMSK2,
    control: TCCR2A,
};

/// EXCLK and AS2: a signal at the pin and no crystal, and a clock of its own.
const SIGNAL: u8 = 1 << 6;
const APART: u8 = 1 << 5;
/// The bits of `ASSR` that say which store waits, in the order of the registers from `TCCR2A` on.
const BUSY: [u8; 5] = [1 << 1, 1, 1 << 4, 1 << 3, 1 << 2];
/// CS22 to CS20: the timer counts every so many edges of its clock.
const RATES: [u16; 8] = [0, 1, 8, 32, 64, 128, 256, 1024];

/// What the timer runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The clock of the chip.
    Chip,
    /// The crystal between TOSC1 and TOSC2, whose oscillator runs then.
    Crystal,
    /// A signal at the pin TOSC1.
    Signal,
}

/// A store that waits for so many edges of the crystal.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Waiting {
    at: u16,
    data: u8,
    edges: u8,
}

/// Timer 2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    timer: timer0::Timer,
    /// What a program has written to `ASSR`.
    choice: u8,
    prescaler: u16,
    /// The prescaler is to be set back with the next edge of its clock.
    is_set_back: bool,
    /// The store of this cycle, and those that wait for the crystal.
    store: Option<(u16, u8)>,
    waiting: Vec<Waiting>,
    /// The counter as a program reads it.
    shown: u8,
    /// Flags on their way from the crystal to the program: those of the last clock of the timer, and those that the
    /// chip's clock has seen no, one and two times.
    fresh: u8,
    stages: [u8; 3],
    /// Those that wake the chip until the next edge of the crystal.
    waking: u8,
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer {
    /// After a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            timer: timer0::Timer::new(TIMER_2),
            choice: 0,
            prescaler: 0,
            is_set_back: false,
            store: None,
            waiting: Vec::new(),
            shown: 0,
            fresh: 0,
            stages: [0; 3],
            waking: 0,
        }
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// What the program has chosen for the timer to run on. With anything but the chip's clock the pins TOSC1 and TOSC2
    /// do not belong to port B.
    #[must_use]
    pub const fn source(&self) -> Source {
        match (self.is_apart(), self.choice & SIGNAL != 0) {
            (false, _) => Source::Chip,
            (true, false) => Source::Crystal,
            (true, true) => Source::Signal,
        }
    }

    const fn is_apart(&self) -> bool {
        self.choice & APART != 0
    }

    /// Let one cycle of the chip's clock pass, in which `PSRASY` sets the prescaler back or not.
    pub fn cycle(&mut self, sets_back: bool) {
        self.is_set_back |= sets_back;
        let [first, second, mut events] = self.stages;
        self.stages = [0, first, second];
        if !self.is_apart() {
            events |= self.clock().unwrap_or(0);
            self.shown = self.timer.count();
        }
        if let Some((at, data)) = self.store.take() {
            if at == ASSR {
                self.choice = data & (SIGNAL | APART);
            } else {
                self.waiting.retain(|waiting| waiting.at != at);
                self.waiting.push(Waiting { at, data, edges: 2 });
            }
        }
        if !self.is_apart() {
            self.land(|_| true);
            self.shown = self.timer.count();
        }
        self.timer.set(events);
    }

    /// The crystal, or the signal at TOSC1, rises, while the chip's clock runs or not. Whether that has set the
    /// prescaler back.
    pub fn edge(&mut self, is_awake: bool) -> bool {
        if !self.is_apart() {
            return false;
        }
        let was_set_back = self.is_set_back;
        self.waking = 0;
        if let Some(events) = self.clock() {
            self.waking = std::mem::replace(&mut self.fresh, events);
            self.stages[0] |= self.waking;
        }
        for waiting in &mut self.waiting {
            waiting.edges -= 1;
        }
        self.land(|waiting| waiting.edges == 0);
        if is_awake {
            self.shown = self.timer.count();
        }
        was_set_back
    }

    /// The clock of the chip is about to stop. An event that has just woken it does so again, with its interrupt.
    pub fn sleep(&mut self) {
        self.stages[0] |= self.waking;
    }

    /// Whether the timer wants the clock of the chip back.
    #[must_use]
    pub fn wakes(&self) -> bool {
        self.timer.enabled(self.waking) != 0
    }

    /// The interrupts that are asked for, with the bits of the flags: the overflow, and the two matches.
    #[must_use]
    pub const fn requests(&self) -> u8 {
        self.timer.requests()
    }

    /// The processor has taken these interrupts.
    pub fn taken(&mut self, interrupts: u8) {
        self.timer.taken(interrupts);
    }

    /// The outputs OC2A (bit 0) and OC2B (bit 1): which of them have their pins, and the levels there.
    #[must_use]
    pub fn outputs(&self) -> Override {
        self.timer.outputs()
    }

    /// An edge of the clock that the prescaler has. If the timer counts with it, the flags that this would set.
    fn clock(&mut self) -> Option<u8> {
        let every = RATES[usize::from(self.timer.select())];
        let counts = every != 0 && self.prescaler % every == every - 1;
        self.prescaler = if std::mem::take(&mut self.is_set_back) {
            0
        } else {
            (self.prescaler + 1) % 1024
        };
        // While a new value waits, there is nothing to compare, or nothing to compare with.
        let waits = |at| {
            self.waiting
                .iter()
                .any(|waiting| waiting.at == TCNT2 || waiting.at == at)
        };
        let held = u8::from(waits(OCR2A)) | u8::from(waits(OCR2B)) << 1;
        counts.then(|| self.timer.tick(held))
    }

    /// Let the stores take effect that need not wait any longer.
    fn land(&mut self, is_due: impl Fn(&Waiting) -> bool) {
        for waiting in self.waiting.extract_if(.., |waiting| is_due(waiting)) {
            self.timer.land(waiting.at, waiting.data, ALL);
        }
    }
}

impl Registers for Timer {
    fn read(&mut self, at: u16) -> Option<u8> {
        Some(match at {
            ASSR => {
                let busy = self
                    .waiting
                    .iter()
                    .map(|waiting| BUSY[usize::from(waiting.at - TCCR2A)]);
                busy.fold(self.choice, |all, bit| all | bit)
            }
            TCNT2 => self.shown,
            TCCR2A..=OCR2B => match self.waiting.iter().find(|waiting| waiting.at == at) {
                Some(waiting) => timer0::readable(at - TCCR2A, waiting.data),
                None => self.timer.read(at)?,
            },
            _ => self.timer.read(at)?,
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        if matches!(at, TCCR2A..=OCR2B | ASSR) {
            self.store = Some((at, kept(self.read(at)?, data, bits)));
            return Some(());
        }
        self.timer.write(at, data, bits)
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
