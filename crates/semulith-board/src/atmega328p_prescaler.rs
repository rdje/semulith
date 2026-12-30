//! What clocks timers 0 and 1 of the ATmega328P (data sheet, §17), unit `atmega328p-prescaler-lab-v0`.
//!
//! A counter of ten bits runs with the clock of the devices, and a timer takes every 8th, 64th, 256th or 1024th of its
//! cycles. Both timers share it, and it runs whether they use it or not. A timer can also take every cycle, or the
//! edges of a pin of its own, T0 or T1.
//!
//! [`Prescaler::cycle`] lets one cycle pass and says what a timer can count with its end: [`Ticks::of`] picks what the
//! timer has chosen. The one register, `GTCCR`, sets the counter back, and can hold it there. Timer 2 has a prescaler
//! of its own, but the bit that sets it back is here too: [`Ticks::resets_timer2`].
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `PHASE`: the counter is 0 after a reset of the chip, and with the end of the cycle in which a program sets it
//!   back. The first of every N cycles comes N cycles later.
//! - `HOLD-DIRECT`: a timer that takes every cycle, or the edges of its pin, goes on while the prescaler is held.
//! - `SHORT-PULSE`: what is over before the clock samples it was never there.
use crate::atmega328p_bus::{kept, Registers};

/// Where the register is, among the data.
pub const GTCCR: u16 = 0x43;
/// TSM: the other two bits stay, and hold what they set back.
const HOLD: u8 = 1 << 7;
/// PSRASY: the prescaler of timer 2.
const TIMER_2: u8 = 1 << 1;
/// PSRSYNC: this one.
const TIMERS_0_1: u8 = 1;

/// What a timer can count with the end of a cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticks {
    /// The counter as it was in that cycle.
    count: u16,
    /// The pins with an edge, T0 and T1.
    rising: u8,
    falling: u8,
    /// The prescaler of timer 2 is set back.
    pub resets_timer2: bool,
}

impl Ticks {
    /// Whether timer `timer` (0 or 1) counts, with `select` in CSn2 to CSn0.
    #[must_use]
    pub fn of(self, timer: u32, select: u8) -> bool {
        let every = |cycles: u16| self.count % cycles == cycles - 1;
        match select & 7 {
            0 => false,
            1 => true,
            2 => every(8),
            3 => every(64),
            4 => every(256),
            5 => every(1024),
            6 => self.falling >> timer & 1 != 0,
            _ => self.rising >> timer & 1 != 0,
        }
    }
}

/// The prescaler and the two pins.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prescaler {
    /// `GTCCR`, and what a program writes to it in this cycle.
    control: u8,
    written: Option<u8>,
    count: u16,
    /// T0 and T1 as they stand, and as the clock sampled them one, two and three cycles ago.
    pins: u8,
    samples: [u8; 3],
    /// Timer 2 has a clock of its own.
    is_timer2_apart: bool,
}

impl Prescaler {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A reset of the chip. The pins stand as before.
    pub fn reset(&mut self) {
        *self = Self {
            pins: self.pins,
            samples: [self.pins; 3],
            ..Self::default()
        };
    }

    /// Say how T0 (bit 0) and T1 (bit 1) stand from now on, whoever drives them.
    pub fn connect(&mut self, pins: u8) {
        self.pins = pins;
    }

    /// Say whether timer 2 runs on a clock of its own. Then PSRASY stays until [`Prescaler::timer2_was_reset`].
    pub fn set_timer2_apart(&mut self, is_apart: bool) {
        self.is_timer2_apart = is_apart;
    }

    /// The prescaler of timer 2 has been set back.
    pub fn timer2_was_reset(&mut self) {
        if self.control & HOLD == 0 {
            self.control &= !TIMER_2;
        }
    }

    /// Let one cycle pass.
    pub fn cycle(&mut self) -> Ticks {
        let [_, before, long_before] = self.samples;
        let (count, held) = (self.count, self.control);
        self.samples = [self.pins, self.samples[0], before];
        self.count = (count + 1) % 1024;
        self.control = self.written.take().unwrap_or(held);
        if (held | self.control) & TIMERS_0_1 != 0 {
            self.count = 0;
        }
        let resets_timer2 = (held | self.control) & TIMER_2 != 0;
        if self.control & HOLD == 0 {
            self.control &= if self.is_timer2_apart { TIMER_2 } else { 0 };
        }
        Ticks {
            count,
            rising: before & !long_before,
            falling: !before & long_before,
            resets_timer2,
        }
    }
}

impl Registers for Prescaler {
    fn read(&mut self, at: u16) -> Option<u8> {
        (at == GTCCR).then_some(self.control)
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        (at == GTCCR).then(|| {
            self.written = Some(kept(self.control, data, bits) & (HOLD | TIMER_2 | TIMERS_0_1))
        })
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
