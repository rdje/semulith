//! Timer 1 of the ATmega328P (data sheet, §16), unit `atmega328p-timer1-lab-v0`: a counter of sixteen bits with two
//! compare registers, two outputs, an input that captures the counter, and four interrupts.
//!
//! It counts what the prescaler gives it. The owner asks [`Timer::select`] what the program has chosen, and lets each
//! cycle of the clock pass with [`Timer::cycle`], saying whether the timer counts with its end. The counter itself is in
//! [`crate::atmega328p_timer`], which all three timers of the chip share. [`Timer::connect`] says how the input stands,
//! whether that is the pin ICP1 or the output of the analog comparator.
//!
//! The bus has eight bits. The upper eight of a register of sixteen go through a byte that all of them share, `TEMP`.
//!
//! A store takes effect when its cycle ends, after what the timer itself does there.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `BLOCK-ROUND`: a match that a write to `TCNT1` blocks does not end the round in the modes 4 and 12 either.
//! - `ZERO-WRITTEN`: after a write of 0 the counter goes up, also if it was on its way down.
//! - `SYMMETRY`: with two slopes an output gets the level at TOP that it has between its two matches, or not.
//! - `ABOVE-TOP`: a counter above TOP goes on its way without a flag: up to 65,535 and to 0, or down to TOP. A pulse
//!   whose compare value is above TOP does not end.
//! - `TOP-ZERO`: with two slopes and TOP at 0 the counter stays at 0, and both outputs are as at TOP.
//! - `SWITCH`: a compare value that still waits takes effect when the mode for pulses ends.
//! - `RESERVED-MODE`: mode 13 is mode 12.
//! - `CAPTURE-COUNT`: a capture takes the count of the cycle that ends with it.
//! - `EDGE-CHANGE`: another choice of the edge captures nothing by itself. Nor does the noise canceler when it is
//!   switched, if the input has stood still for seven cycles.
//! - `SET-AND-CLEAR`: an event that comes in the cycle in which its flag is cleared sets the flag again.
use crate::atmega328p_bus::{kept, left, Registers};
use crate::atmega328p_port::Override;
use crate::atmega328p_timer::{Counter, Mode, Moment, Slope, Top, REGISTER};

// Where the registers are, among the data. Of those with sixteen bits it is the lower byte, and the upper one follows.
/// The Interrupt Flag Register.
pub const TIFR1: u16 = 0x36;
/// The Interrupt Mask Register.
pub const TIMSK1: u16 = 0x6F;
/// The Control Register A.
pub const TCCR1A: u16 = 0x80;
/// The Control Register B.
pub const TCCR1B: u16 = 0x81;
/// The Control Register C.
pub const TCCR1C: u16 = 0x82;
/// The low byte of the counter. The high byte of each of these four follows it.
pub const TCNT1: u16 = 0x84;
/// The Input Capture Register.
pub const ICR1: u16 = 0x86;
/// The Output Compare Register A.
pub const OCR1A: u16 = 0x88;
/// The Output Compare Register B.
pub const OCR1B: u16 = 0x8A;

/// The bits that `TCCR1A` and `TCCR1B` have.
const CONTROL_A: u8 = 0b1111_0011;
const CONTROL_B: u8 = 0b1101_1111;
/// ICNC1 and ICES1: only four equal samples count, and the edge is a rising one.
const NOISE: u8 = 1 << 7;
const RISING: u8 = 1 << 6;
/// ICF1, beside the flags that all timers have.
const CAPTURED: u8 = 1 << 5;
const INTERRUPTS: u8 = CAPTURED | 0b111;

/// The way from the input to the edge detector.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Input {
    level: bool,
    /// The input as the clock sampled it, the last sample in bit 0. What the detector sees is one cycle older.
    samples: u8,
    /// What the last four equal samples were.
    calm: bool,
    /// What the edge detector saw in the last cycle.
    seen: bool,
}

impl Input {
    /// An input that has stood like this for long.
    fn at(level: bool) -> Self {
        Self {
            level,
            samples: if level { 0xFF } else { 0 },
            calm: level,
            seen: level,
        }
    }

    /// Let one cycle pass. Whether it ends with an edge, and whether that is a rising one.
    fn cycle(&mut self, is_calmed: bool) -> Option<bool> {
        let last_four = self.samples >> 1 & 0b1111;
        let now = if is_calmed {
            self.calm
        } else {
            last_four & 1 != 0
        };
        if last_four == 0 || last_four == 0b1111 {
            self.calm = last_four != 0;
        }
        self.samples = self.samples << 1 | u8::from(self.level);
        let before = std::mem::replace(&mut self.seen, now);
        (now != before).then_some(now)
    }
}

/// Timer 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    counter: Counter,
    control: [u8; 2],
    /// `ICR1`.
    captured: u16,
    /// `TEMP`.
    shared: u8,
    flags: u8,
    mask: u8,
    /// The store of this cycle.
    store: Option<(u16, u8)>,
    input: Input,
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            counter: Counter::new(0xFFFF),
            control: [0; 2],
            captured: 0,
            shared: 0,
            flags: 0,
            mask: 0,
            store: None,
            input: Input::default(),
        }
    }

    /// A reset of the chip. The input stands as before.
    pub fn reset(&mut self) {
        let input = Input::at(self.input.level);
        *self = Self {
            input,
            ..Self::new()
        };
    }

    /// CS12 to CS10: what the timer counts.
    #[must_use]
    pub const fn select(&self) -> u8 {
        self.control[1] & 0b111
    }

    /// Say how the input stands from now on.
    pub fn connect(&mut self, level: bool) {
        self.input.level = level;
    }

    /// Let one cycle pass, with whose end the timer counts or not.
    pub fn cycle(&mut self, counts: bool) {
        let mode = self.mode();
        let count = self.counter.count();
        let mut events = 0;
        if counts {
            let done = self.counter.tick(mode, [self.action(0), self.action(1)]);
            events = done & !REGISTER;
            if done & REGISTER != 0 {
                events |= CAPTURED;
            }
        }
        let edge = self.input.cycle(self.control[1] & NOISE != 0);
        if edge == Some(self.control[1] & RISING != 0) && !matches!(mode.top, Top::Register(_)) {
            self.captured = count;
            events |= CAPTURED;
        }
        if let Some((at, data)) = self.store.take() {
            self.land(at, data);
        }
        self.flags |= events;
    }

    /// The interrupts that are asked for, with the bits of the flags: the overflow, the two matches, and the capture
    /// (bit 5).
    #[must_use]
    pub const fn requests(&self) -> u8 {
        self.flags & self.mask
    }

    /// The processor has taken these interrupts.
    pub fn taken(&mut self, interrupts: u8) {
        self.flags &= !interrupts;
    }

    /// The outputs OC1A (bit 0) and OC1B (bit 1): which of them have their pins, and the levels there. The port still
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

    /// Table 16-4, from WGM13 to WGM10.
    fn mode(&self) -> Mode {
        let number = self.control[1] >> 1 & 0b1100 | self.control[0] & 0b11;
        let fixed = Top::Fixed((0x80 << (number & 0b11)) - 1);
        let register = Top::Register(self.captured);
        let chosen = if number & 1 == 0 {
            register
        } else {
            Top::Compare
        };
        let (slope, top, update, overflow) = match number {
            1..=3 => (Slope::Dual, fixed, Some(Moment::Top), Moment::Bottom),
            5..=7 => (Slope::Single, fixed, Some(Moment::Bottom), Moment::Top),
            0 => (Slope::Single, Top::Fixed(0xFFFF), None, Moment::Max),
            4 => (Slope::Single, Top::Compare, None, Moment::Max),
            12 | 13 => (Slope::Single, register, None, Moment::Max),
            8 | 9 => (Slope::Dual, chosen, Some(Moment::Bottom), Moment::Bottom),
            10 | 11 => (Slope::Dual, chosen, Some(Moment::Top), Moment::Bottom),
            _ => (Slope::Single, chosen, Some(Moment::Bottom), Moment::Top),
        };
        Mode {
            slope,
            top,
            update,
            overflow,
            toggles: matches!(number, 9 | 11 | 14 | 15),
        }
    }

    /// COM1x1 and COM1x0 of an output.
    const fn action(&self, which: usize) -> u8 {
        self.control[0] >> (6 - 2 * which) & 0b11
    }

    /// What a program finds at an address, or `None` if no register is there.
    fn look(&self, at: u16) -> Option<u8> {
        Some(match at {
            TIFR1 => self.flags,
            TIMSK1 => self.mask,
            TCCR1A => self.control[0],
            TCCR1B => self.control[1],
            TCCR1C => 0,
            TCNT1 => self.counter.count() as u8,
            ICR1 => self.captured as u8,
            0x85 | 0x87 => self.shared,
            0x88..=0x8B => self
                .counter
                .compare(usize::from(at - OCR1A) / 2)
                .to_le_bytes()[usize::from(at % 2)],
            _ => return None,
        })
    }

    /// What a store into one of the registers from `TCCR1A` on does.
    fn land(&mut self, at: u16, data: u8) {
        let word = u16::from_be_bytes([self.shared, data]);
        let mode = self.mode();
        match at {
            TCCR1A => self.control[0] = data & CONTROL_A,
            TCCR1B => self.control[1] = data & CONTROL_B,
            TCCR1C if mode.makes_pulses() => {}
            TCCR1C => {
                for which in 0..2 {
                    if data & 0x80 >> which != 0 {
                        self.counter.force(which, self.action(which));
                    }
                }
            }
            TCNT1 => self.counter.set_count(word),
            ICR1 => {
                if matches!(mode.top, Top::Register(_)) {
                    self.captured = word;
                }
            }
            OCR1A | OCR1B => {
                let unused = if let Top::Fixed(top) = mode.top {
                    !top
                } else {
                    0
                };
                self.counter
                    .set_compare(usize::from(at - OCR1A) / 2, word & !unused);
            }
            _ => self.shared = data,
        }
        self.counter.enter(self.mode());
    }
}

impl Registers for Timer {
    fn read(&mut self, at: u16) -> Option<u8> {
        match at {
            TCNT1 => self.shared = (self.counter.count() >> 8) as u8,
            ICR1 => self.shared = (self.captured >> 8) as u8,
            _ => {}
        }
        self.look(at)
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let now = self.look(at)?;
        match at {
            TIFR1 => self.flags = left(self.flags, data, bits),
            TIMSK1 => self.mask = kept(now, data, bits) & INTERRUPTS,
            _ => self.store = Some((at, kept(now, data, bits))),
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
