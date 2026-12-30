//! Timer 0 of the ATmega328P (data sheet, §15), unit `atmega328p-timer0-lab-v0`: a counter of eight bits with two
//! compare registers, two outputs and three interrupts.
//!
//! It counts what the prescaler gives it. The owner asks [`Timer::select`] what the program has chosen, and lets each
//! cycle of the clock pass with [`Timer::cycle`], saying whether the timer counts with its end. Most of what the timer
//! does is in [`crate::atmega328p_timer`], which all three timers of the chip share. Timer 2 has the same registers in
//! other places.
//!
//! A store takes effect when its cycle ends, after what the timer itself does there.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `BLOCK-TOP`: a match that a write to `TCNT0` blocks does not end the round either where `OCR0A` is TOP, as the
//!   data sheet says of timer 1 (§16.7.3).
//! - `PHASE-TIME`: in the modes with two slopes the overflow flag is set when the counter leaves 0, as for timer 1.
//! - `ABOVE-TOP`: a counter above TOP goes on to 255 and to 0, without a flag. A pulse whose compare value is above TOP
//!   does not end.
//! - `TOP-ZERO`: with two slopes and TOP at 0 the counter stays at 0, and both outputs are as at TOP.
//! - `SWITCH`: a compare value that still waits takes effect when the mode for pulses ends.
//! - `RESERVED-MODES`: the modes 4 and 6 are the modes 0 and 2.
//! - `RESERVED-OUTPUT`: 1 for the second output leaves the pin to its port in the modes for pulses.
//! - `SET-AND-CLEAR`: an event that comes in the cycle in which its flag is cleared sets the flag again.
use crate::atmega328p_bus::{kept, left, Registers};
use crate::atmega328p_port::Override;
use crate::atmega328p_timer::{Counter, Mode, Moment, Slope, Top};

/// Where the registers of a timer of eight bits are, among the data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Places {
    /// `TIFRn` with the flags, and `TIMSKn` with the interrupts that are enabled.
    pub flags: u16,
    /// TIMSK0 or TIMSK2.
    pub mask: u16,
    /// `TCCRnA`. `TCCRnB`, `TCNTn`, `OCRnA` and `OCRnB` follow.
    pub control: u16,
}

/// Those of timer 0.
pub const TIMER_0: Places = Places {
    flags: 0x35,
    mask: 0x6E,
    control: 0x44,
};

/// The bits that `TCCRnA` and `TCCRnB` have. The two that force a match read 0.
const CONTROL_A: u8 = 0b1111_0011;
const CONTROL_B: u8 = 0b0000_1111;
const INTERRUPTS: u8 = 0b111;

/// A timer of eight bits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    places: Places,
    counter: Counter,
    control: [u8; 2],
    flags: u8,
    mask: u8,
    /// The store of this cycle.
    store: Option<(u16, u8, u8)>,
}

impl Timer {
    /// After a reset, with its registers at these places.
    #[must_use]
    pub const fn new(places: Places) -> Self {
        Self {
            places,
            counter: Counter::new(0xFF),
            control: [0; 2],
            flags: 0,
            mask: 0,
            store: None,
        }
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new(self.places);
    }

    /// CSn2 to CSn0: what the timer counts.
    #[must_use]
    pub const fn select(&self) -> u8 {
        self.control[1] & 0b111
    }

    /// Let one cycle pass, with whose end the timer counts or not.
    pub fn cycle(&mut self, counts: bool) {
        let events = if counts { self.tick(0) } else { 0 };
        if let Some((at, data, bits)) = self.store.take() {
            self.land(at, data, bits);
        }
        self.set(events);
    }

    /// One edge of the timer's clock, in which the matches in `held` do not come. The flags that it would set.
    pub(crate) fn tick(&mut self, held: u8) -> u8 {
        self.counter
            .tick_with(self.mode(), [self.action(0), self.action(1)], held)
    }

    /// Set these flags.
    pub(crate) fn set(&mut self, flags: u8) {
        self.flags |= flags;
    }

    /// Those of `flags` whose interrupts are enabled.
    pub(crate) const fn enabled(&self, flags: u8) -> u8 {
        flags & self.mask
    }

    pub(crate) const fn count(&self) -> u8 {
        self.counter.count() as u8
    }

    /// The interrupts that are asked for, with the bits of the flags: the overflow, and the two matches.
    #[must_use]
    pub const fn requests(&self) -> u8 {
        self.enabled(self.flags)
    }

    /// The processor has taken these interrupts.
    pub fn taken(&mut self, interrupts: u8) {
        self.flags &= !interrupts;
    }

    /// The outputs OCnA (bit 0) and OCnB (bit 1): which of them have their pins, and the levels there. The port still
    /// decides whether the chip drives the pin.
    #[must_use]
    pub fn outputs(&self) -> Override {
        let connects =
            |which: usize| u8::from(self.mode().connects(which, self.action(which))) << which;
        Override {
            pins: connects(0) | connects(1),
            to: self.counter.outputs(),
        }
    }

    /// Table 15-8, from WGMn2 to WGMn0.
    fn mode(&self) -> Mode {
        let number = self.control[1] >> 1 & 0b100 | self.control[0] & 0b11;
        let is_long = number & 0b100 == 0;
        let (slope, update, overflow) = match number & 0b11 {
            1 => (Slope::Dual, Some(Moment::Top), Moment::Bottom),
            3 if is_long => (Slope::Single, Some(Moment::Bottom), Moment::Max),
            3 => (Slope::Single, Some(Moment::Bottom), Moment::Top),
            _ => (Slope::Single, None, Moment::Max),
        };
        Mode {
            slope,
            top: if number == 4 || is_long && number != 2 {
                Top::Fixed(0xFF)
            } else {
                Top::Compare
            },
            update,
            overflow,
            toggles: !is_long,
        }
    }

    /// COMnx1 and COMnx0 of an output.
    const fn action(&self, which: usize) -> u8 {
        self.control[0] >> (6 - 2 * which) & 0b11
    }

    /// What a store into one of the five registers from `TCCRnA` on does.
    pub(crate) fn land(&mut self, at: u16, data: u8, bits: u8) {
        let register = at - self.places.control;
        match register {
            which @ (0 | 1) => {
                let control = &mut self.control[usize::from(which)];
                *control = readable(which, kept(*control, data, bits));
            }
            2 => self
                .counter
                .set_count(kept(self.count(), data, bits).into()),
            _ => {
                let which = usize::from(register - 3);
                let value = kept(self.counter.compare(which) as u8, data, bits);
                self.counter.set_compare(which, value.into());
            }
        }
        self.counter.enter(self.mode());
        if register == 1 && !self.mode().makes_pulses() {
            for which in 0..2 {
                if data & bits & 0x80 >> which != 0 {
                    self.counter.force(which, self.action(which));
                }
            }
        }
    }
}

/// What a program reads of `data` in one of the five registers.
pub(crate) const fn readable(register: u16, data: u8) -> u8 {
    match register {
        0 => data & CONTROL_A,
        1 => data & CONTROL_B,
        _ => data,
    }
}

impl Registers for Timer {
    fn read(&mut self, at: u16) -> Option<u8> {
        let Places {
            flags,
            mask,
            control,
        } = self.places;
        Some(match at {
            _ if at == flags => self.flags,
            _ if at == mask => self.mask,
            _ => match at.checked_sub(control)? {
                which @ 0..=1 => self.control[usize::from(which)],
                2 => self.count(),
                which @ (3 | 4) => self.counter.compare(usize::from(which - 3)) as u8,
                _ => return None,
            },
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let Places {
            flags,
            mask,
            control,
        } = self.places;
        match at {
            _ if at == flags => self.flags = left(self.flags, data, bits),
            _ if at == mask => self.mask = kept(self.mask, data, bits) & INTERRUPTS,
            _ if (control..control + 5).contains(&at) => self.store = Some((at, data, bits)),
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
