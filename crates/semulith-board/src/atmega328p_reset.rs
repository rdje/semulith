//! The resets of the ATmega328P and its watchdog (data sheet, §11), unit `atmega328p-reset-lab-v0`.
//!
//! Four things reset the chip: a supply that has just come, one that is too low, a low level at the pin RESET, and the
//! watchdog. Each leaves a flag in `MCUSR`, so that a program can see why it starts. The board says how the pin and
//! the supply stand, with [`Reset::set_pin`] and [`Reset::set_supply`]. The chip is held while [`Reset::is_held`] says
//! so, and starts after the time in [`Fuses::after_a_reset`].
//!
//! The watchdog counts the cycles of an oscillator of its own, one with each [`Reset::tick`]. A program that works
//! restarts it now and then with WDR. If that does not happen in time, the watchdog interrupts the program, or resets
//! the chip, or does first the one and then the other.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `POWER-LEVEL`: the supply is there from 1.4 V on, and until it is under 1.3 V.
//! - `SHORT-PULSE`: every low level counts that the board tells, and every dip of the supply.
//! - `BROWN-OUT-RESERVED`: the reserved levels are the highest one, 4.3 V.
//! - `TOGETHER`: every source that holds the chip leaves its flag, also when another one was first.
//! - `FLAG-ONE`: a one that is written to a flag changes nothing.
//! - `TIME-RESERVED`: the reserved times are the longest one.
//! - `CHANGE-AGAIN`: the first store of the sequence once more starts the four cycles again.
//! - `CHANGE-TWICE`: the second store ends them.
//! - `COUNT-STOPPED`: while the watchdog is stopped its counter stands still, and a reset sets it to 0.
//! - `AT-ONCE`: the chip sees the end of the time, and the watchdog a WDR, without a delay.
use crate::atmega328p_bus::Registers;
use crate::atmega328p_clock::{Fuses, Window};

// Where the registers are, among the data.
/// The MCU Status Register.
pub const MCUSR: u16 = 0x54;
/// The Watchdog Timer Control Register.
pub const WDTCSR: u16 = 0x60;

/// `MCUSR`: the sources that have reset the chip.
const POWER_ON: u8 = 1;
const EXTERNAL: u8 = 1 << 1;
const BROWN_OUT: u8 = 1 << 2;
const WATCHDOG: u8 = 1 << 3;
/// `WDTCSR`: WDIF, WDIE, WDCE and WDE, and the four bits of WDP, of which the highest one is apart.
const FLAG: u8 = 1 << 7;
const INTERRUPTS: u8 = 1 << 6;
const CHANGE: u8 = 1 << 4;
const RESETS: u8 = 1 << 3;
const TIME: u8 = 0b10_0111;

/// How long a program has for the second store of the sequence.
const TIME_FOR_THE_SECOND_STORE: u8 = 4;

/// The supply in millivolts at which the chip has power, going up and going down.
const POWER_COMES: u32 = 1400;
const POWER_GOES: u32 = 1300;
/// How far the levels up and down of the watch over the supply are from the one between them.
const HALF_OF_THE_HYSTERESIS: u32 = 25;

/// RSTDISBL: the pin RESET is a pin as the others.
const fn frees_the_pin(fuses: Fuses) -> bool {
    fuses.high & 1 << 7 == 0
}

/// WDTON: the watchdog always runs, and resets the chip.
const fn keeps_the_watchdog_on(fuses: Fuses) -> bool {
    fuses.high & 1 << 4 == 0
}

/// BODLEVEL: the supply in millivolts under which the chip is reset, if anything watches it.
const fn lowest_supply(fuses: Fuses) -> Option<u32> {
    match fuses.extended & 7 {
        7 => None,
        6 => Some(1800),
        5 => Some(2700),
        _ => Some(4300),
    }
}

/// The resets and the watchdog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reset {
    fuses: Fuses,
    /// How the board has the pin RESET and the supply, and whether the supply is watched now.
    is_pin_high: bool,
    supply: u32,
    is_watched: bool,
    /// The two circuits that look at the supply, each with a level up and another one down.
    has_power: bool,
    is_too_low: bool,
    is_held: bool,
    /// `MCUSR`, and `WDTCSR` without WDCE.
    causes: u8,
    control: u8,
    may_change: Window,
    /// What a program writes in this cycle, and where.
    written: Option<(u16, u8)>,
    /// The cycles of the oscillator since the last WDR.
    count: u32,
}

impl Reset {
    /// A chip with these fuses, which has no supply yet.
    #[must_use]
    pub fn new(fuses: Fuses) -> Self {
        let mut reset = Self {
            fuses,
            is_pin_high: true,
            supply: 0,
            is_watched: true,
            has_power: false,
            is_too_low: lowest_supply(fuses).is_some(),
            is_held: true,
            causes: POWER_ON,
            control: 0,
            may_change: Window::default(),
            written: None,
            count: 0,
        };
        reset.begin(POWER_ON);
        reset
    }

    /// The level at the pin RESET from now on. Whether it resets the chip.
    pub fn set_pin(&mut self, is_high: bool) -> bool {
        self.is_pin_high = is_high;
        self.judge()
    }

    /// The supply from now on, in millivolts. Whether it resets the chip.
    pub fn set_supply(&mut self, millivolts: u32) -> bool {
        self.supply = millivolts;
        self.judge()
    }

    /// Whether the supply is watched from now on: a program can turn that off for a sleep. Whether it resets the chip.
    pub fn watch(&mut self, is_watched: bool) -> bool {
        self.is_watched = is_watched;
        self.judge()
    }

    /// Something holds the chip in its reset.
    #[must_use]
    pub fn is_held(&self) -> bool {
        self.is_held
    }

    /// Look at the pin and at the supply. Whether a reset begins.
    fn judge(&mut self) -> bool {
        self.has_power = self.supply
            >= if self.has_power {
                POWER_GOES
            } else {
                POWER_COMES
            };
        let lowest = lowest_supply(self.fuses).filter(|_| self.is_watched);
        self.is_too_low = lowest.is_some_and(|level| {
            let half = HALF_OF_THE_HYSTERESIS;
            self.supply
                < if self.is_too_low {
                    level + half
                } else {
                    level - half
                }
        });
        let mut sources = 0;
        if !self.has_power {
            sources = POWER_ON;
        } else {
            if self.is_too_low {
                sources |= BROWN_OUT;
            }
            if !self.is_pin_high && !frees_the_pin(self.fuses) {
                sources |= EXTERNAL;
            }
        }
        let was_held = std::mem::replace(&mut self.is_held, sources != 0);
        if self.is_held {
            self.begin(sources);
        }
        self.is_held && !was_held
    }

    /// The registers after a reset with these causes.
    fn begin(&mut self, causes: u8) {
        // A supply that has just come leaves no other flag.
        self.causes = if causes == POWER_ON {
            causes
        } else {
            self.causes | causes
        };
        self.control = 0;
        self.may_change.close();
        self.written = None;
        self.count = 0;
        self.lock();
    }

    /// WDE is 1 while WDRF is, and with the fuse WDTON both bits are locked.
    fn lock(&mut self) {
        if self.causes & WATCHDOG != 0 {
            self.control |= RESETS;
        }
        if keeps_the_watchdog_on(self.fuses) {
            self.control = self.control & !INTERRUPTS | RESETS;
        }
    }

    /// The instruction WDR.
    pub fn restart_the_watchdog(&mut self) {
        self.count = 0;
    }

    /// Whether the watchdog counts.
    #[must_use]
    pub fn is_watchdog_running(&self) -> bool {
        self.control & (RESETS | INTERRUPTS) != 0
    }

    /// After how many cycles of its oscillator the watchdog acts.
    fn time(&self) -> u32 {
        let select = self.control >> 2 & 8 | self.control & 7;
        2048 << select.min(9)
    }

    /// Let one cycle of the watchdog's oscillator pass. Whether the watchdog resets the chip.
    pub fn tick(&mut self) -> bool {
        if self.is_held || !self.is_watchdog_running() {
            return false;
        }
        self.count += 1;
        if self.count < self.time() {
            return false;
        }
        self.count = 0;
        let is_first = self.control & (INTERRUPTS | FLAG) == INTERRUPTS;
        if is_first || self.control & RESETS == 0 {
            self.control |= FLAG;
            return false;
        }
        self.begin(WATCHDOG);
        true
    }

    /// Let one cycle of the processor pass.
    pub fn cycle(&mut self) {
        match self.written.take() {
            Some((MCUSR, data)) => self.causes &= data,
            Some((_, data)) => self.store_control(data),
            None => {}
        }
        self.may_change.cycle();
    }

    fn store_control(&mut self, data: u8) {
        let mut kept = self.control & (FLAG & !data | RESETS | TIME);
        if data & (CHANGE | RESETS) == CHANGE | RESETS {
            self.may_change.open(TIME_FOR_THE_SECOND_STORE);
        } else if data & CHANGE == 0 && self.may_change.is_open() {
            self.may_change.close();
            kept = kept & FLAG | data & TIME;
        }
        self.control = kept | data & (INTERRUPTS | RESETS);
        self.lock();
    }

    /// Whether the watchdog asks for its interrupt.
    #[must_use]
    pub fn requests(&self) -> bool {
        self.control & (FLAG | INTERRUPTS) == FLAG | INTERRUPTS
    }

    /// The processor has taken the interrupt. If the watchdog may reset the chip, it does so the next time.
    pub fn taken(&mut self) {
        self.control &= if self.control & RESETS != 0 {
            !(FLAG | INTERRUPTS)
        } else {
            !FLAG
        };
    }
}

impl Registers for Reset {
    fn read(&mut self, at: u16) -> Option<u8> {
        match at {
            MCUSR => Some(self.causes),
            WDTCSR => Some(self.control | if self.may_change.is_open() { CHANGE } else { 0 }),
            _ => None,
        }
    }

    /// SBI and CBI reach neither register, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        matches!(at, MCUSR | WDTCSR).then(|| self.written = Some((at, data)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
