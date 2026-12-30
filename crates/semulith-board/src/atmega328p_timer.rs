//! What the timers of the ATmega328P have in common (data sheet, §15, §16 and §18): a counter, two registers to compare
//! it with, and an output for each.
//!
//! A [`Mode`] says how the counter runs, a row of the table of its timer. [`Counter::tick`] is one edge of the timer's
//! clock. Everything that such an edge does comes from the value that the counter had before it: a match sets its flag
//! when the counter leaves the matching value, and what happens "at TOP" happens when it leaves TOP (Figures 15-10,
//! 15-11 and 16-12).
//!
//! The registers belong to each timer, and so does what the data sheet leaves open.

/// The flags of a timer, as `TIFRn` and `TIMSKn` have them.
pub const OVERFLOW: u8 = 1;
/// The first of the two matches. The second one follows.
pub const MATCH: u8 = 1 << 1;
/// The counter left a TOP that is [`Top::Register`]. No timer has its flag in this place.
pub const REGISTER: u8 = 1 << 3;

/// The way that a counter goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slope {
    /// Up to TOP, and from 0 again.
    Single,
    /// Up to TOP and down to 0.
    Dual,
}

/// When something happens that happens once in each round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// When the counter leaves its highest possible value.
    Max,
    /// It comes to the highest value of its mode.
    Top,
    /// It comes to 0.
    Bottom,
}

/// Where TOP comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Top {
    /// A value that the mode has.
    Fixed(u16),
    /// The first compare register.
    Compare,
    /// What another register has now.
    Register(u16),
}

/// How a counter runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    /// How it counts.
    pub slope: Slope,
    /// Where its highest value comes from.
    pub top: Top,
    /// When a new compare value takes effect. `None`: at once, and then this is no mode for pulses.
    pub update: Option<Moment>,
    /// When the overflow flag is set.
    pub overflow: Moment,
    /// Whether the first output can toggle in a mode for pulses.
    pub toggles: bool,
}

impl Mode {
    /// Whether the mode is one for pulses of a chosen width.
    #[must_use]
    pub const fn makes_pulses(self) -> bool {
        self.update.is_some()
    }

    /// Whether output `which` (0 or 1) has its pin, with `action` in its two bits COMnx1 and COMnx0.
    #[must_use]
    pub const fn connects(self, which: usize, action: u8) -> bool {
        match action {
            0 => false,
            1 => !self.makes_pulses() || which == 0 && self.toggles,
            _ => true,
        }
    }
}

/// The counter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counter {
    /// The highest value that it can have.
    max: u16,
    pub(crate) count: u16,
    pub(crate) is_down: bool,
    /// A program has written the counter, and the next edge finds no match.
    pub(crate) is_blocked: bool,
    /// What a program has written to compare with, and what is compared.
    pub(crate) written: [u16; 2],
    pub(crate) compared: [u16; 2],
    /// OCnx, one bit for each output.
    pub(crate) outputs: u8,
}

impl Counter {
    /// A counter at 0 whose largest number is `max`.
    #[must_use]
    pub const fn new(max: u16) -> Self {
        Self {
            max,
            count: 0,
            is_down: false,
            is_blocked: false,
            written: [0; 2],
            compared: [0; 2],
            outputs: 0,
        }
    }

    /// The number that it is at.
    #[must_use]
    pub const fn count(&self) -> u16 {
        self.count
    }

    /// What a program reads of compare register `which`: what it wrote last.
    #[must_use]
    pub const fn compare(&self, which: usize) -> u16 {
        self.written[which]
    }

    /// The levels of the two outputs.
    #[must_use]
    pub const fn outputs(&self) -> u8 {
        self.outputs
    }

    /// A program writes the counter.
    pub fn set_count(&mut self, count: u16) {
        self.count = count;
        self.is_blocked = true;
    }

    /// A program writes compare register `which`. [`Counter::enter`] has to follow.
    pub fn set_compare(&mut self, which: usize, value: u16) {
        self.written[which] = value;
    }

    /// A store is over, and the mode is this one now. Without pulses a new compare value takes effect at once.
    pub fn enter(&mut self, mode: Mode) {
        if !mode.makes_pulses() {
            self.compared = self.written;
        }
    }

    /// Do to output `which` what a match does in a mode without pulses.
    pub fn force(&mut self, which: usize, action: u8) {
        let bit = 1 << which;
        match action {
            1 => self.outputs ^= bit,
            2 => self.outputs &= !bit,
            3 => self.outputs |= bit,
            _ => {}
        }
    }

    /// One edge of the timer's clock, with what each output does. The flags that it sets.
    pub fn tick(&mut self, mode: Mode, actions: [u8; 2]) -> u8 {
        self.tick_with(mode, actions, 0)
    }

    /// The same, but the matches in `held`, a bit for each, do not come.
    pub fn tick_with(&mut self, mode: Mode, actions: [u8; 2], held: u8) -> u8 {
        let now = self.count;
        let is_blocked = std::mem::take(&mut self.is_blocked);
        let [first, second] = self.compared.map(|value| value == now && !is_blocked);
        let matches = [first && held & 1 == 0, second && held & 2 == 0];
        let is_top = match mode.top {
            Top::Fixed(top) => top == now,
            Top::Compare => matches[0],
            Top::Register(top) => top == now && !is_blocked,
        };
        let is_up = mode.slope == Slope::Single || !is_top && (now == 0 || !self.is_down);
        self.is_down = !is_up;
        self.count = match mode.slope {
            Slope::Single if is_top => 0,
            _ if is_up => now.wrapping_add(1) & self.max,
            _ => now.saturating_sub(1),
        };
        let is_now = |moment| match (moment, mode.slope) {
            (Moment::Max, _) => now == self.max,
            (Moment::Top, _) => is_top,
            // With one slope the edge that leaves the end of a round begins the next.
            (Moment::Bottom, Slope::Single) => self.count == 0,
            (Moment::Bottom, Slope::Dual) => now == 0,
        };
        let mut flags = if is_now(mode.overflow) { OVERFLOW } else { 0 };
        if is_top && matches!(mode.top, Top::Register(_)) {
            flags |= REGISTER;
        }
        if mode.update.is_some_and(is_now) {
            self.compared = self.written;
        }
        for (which, action) in actions.into_iter().enumerate() {
            if matches[which] {
                flags |= MATCH << which;
            }
            if !mode.makes_pulses() || action < 2 {
                if matches[which] && mode.connects(which, action) {
                    self.force(which, action);
                }
                continue;
            }
            // A pulse is high until its match, or low if it is inverted.
            let level = match mode.slope {
                Slope::Single if self.count == 0 => Some(true),
                Slope::Dual if is_top => Some(self.compared[which] >= now),
                _ if matches[which] => Some(!is_up),
                _ => None,
            };
            if let Some(level) = level {
                self.force(which, if level { action ^ 1 } else { action });
            }
        }
        flags
    }
}
