//! A port of pins of the nRF52833 (product specification, §6.8), unit `nrf52833-gpio-lab-v0`.
//!
//! The chip has two ports, one of 32 pins and one of 10. A pin drives the wire behind it, pulls it up or down, or leaves
//! it alone: [`Port::drive`] says which. The board answers with the level of each wire, by [`Port::see`]. Other devices
//! can decide for a pin in place of the registers, by [`Port::take`].
//!
//! Each pin can wait for a level. The pins of a port that see theirs make its signal DETECT, which wakes the chip and
//! gives the event PORT of the device for the events of pins.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `PINS-ABSENT`: a pin that the port does not have has no bits, and its register in `PIN_CNF` reads 0.
//! - `IN-DISCONNECTED`: a pin whose input buffer is disconnected reads 0.
//! - `VALUES-OTHER`: the value 2 of `PULL` pulls nowhere, and the value 1 of `SENSE` waits for nothing.
//! - `LATCH-ZERO`: a store without a 1 to `LATCH` is no clear operation, and makes no new edge.
use crate::nrf52_bus::{Block, Kind, Signals};

/// Offset of the levels that the pins drive.
pub const OUT: u64 = 0x504;
/// Of those that a write raises.
pub const OUTSET: u64 = 0x508;
/// Of those that a write lowers.
pub const OUTCLR: u64 = 0x50C;
/// Of the levels of the pins.
pub const IN: u64 = 0x510;
/// Of the pins that are outputs.
pub const DIR: u64 = 0x514;
/// Of those that a write makes outputs.
pub const DIRSET: u64 = 0x518;
/// Of those that a write makes inputs.
pub const DIRCLR: u64 = 0x51C;
/// Of the pins that have seen their level.
pub const LATCH: u64 = 0x520;
/// Of the source of the signal DETECT.
pub const DETECTMODE: u64 = 0x524;
/// Of the configuration of pin 0. Those of the other pins follow.
pub const PIN_CNF: u64 = 0x700;

/// The fields of `PIN_CNF`.
const CONFIG: u32 = 0x0003_070F;
/// Its value after a reset: an input whose buffer is disconnected.
const AFTER_RESET: u32 = 2;

/// What a pin does to the wire behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    /// It drives the wire low.
    Low,
    /// It drives the wire high.
    High,
    /// It pulls the wire down, and anything else on the wire is stronger.
    PullsDown,
    /// It pulls the wire up.
    PullsUp,
    /// It leaves the wire alone.
    Nothing,
}

/// What another device decides for a pin in place of the registers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// Whether the pin is an output.
    pub is_output: Option<bool>,
    /// The level that it drives.
    pub level: Option<bool>,
    /// The input buffer is connected, whatever the register says.
    pub is_connected: bool,
}

/// A port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    signals: Signals,
    /// The pins that are there.
    pins: u32,
    out: u32,
    dir: u32,
    /// `PIN_CNF` without its bit for the direction, which is that of `DIR`.
    configs: [u32; 32],
    latch: u32,
    is_latched: bool,
    taken: [Taken; 32],
    /// The levels of the wires.
    levels: u32,
    detects: bool,
    has_risen: bool,
}

impl Port {
    /// A port after a reset, with the pins from 0 up to `count`.
    #[must_use]
    pub const fn new(count: u32) -> Self {
        Self {
            signals: Signals::new(),
            pins: u32::MAX >> (32 - count),
            out: 0,
            dir: 0,
            configs: [AFTER_RESET; 32],
            latch: 0,
            is_latched: false,
            taken: [Taken {
                is_output: None,
                level: None,
                is_connected: false,
            }; 32],
            levels: 0,
            detects: false,
            has_risen: false,
        }
    }

    /// What a pin does to its wire.
    #[must_use]
    pub fn drive(&self, pin: u32) -> Drive {
        let (taken, config) = (self.taken[pin as usize], self.configs[pin as usize]);
        let is_output = taken.is_output.unwrap_or(self.dir >> pin & 1 != 0);
        let is_high = taken.level.unwrap_or(self.out >> pin & 1 != 0);
        // The lowest bit of DRIVE is the strength, which no wire of a board shows.
        match (is_output, is_high, config >> 9 & 3, config >> 2 & 3) {
            (true, false, 0..=1 | 3, _) => Drive::Low,
            (true, true, 0..=2, _) => Drive::High,
            (_, _, _, 1) => Drive::PullsDown,
            (_, _, _, 3) => Drive::PullsUp,
            _ => Drive::Nothing,
        }
    }

    /// Another device decides for a pin from now on. [`Taken::default`] gives it back to the registers.
    pub fn take(&mut self, pin: u32, taken: Taken) {
        self.taken[pin as usize] = taken;
        self.refresh();
    }

    /// The wires behind the pins have these levels.
    pub fn see(&mut self, levels: u32) {
        if self.levels != levels {
            self.levels = levels;
            self.refresh();
        }
    }

    /// The levels as programs and other devices see them: only through a connected input buffer.
    #[must_use]
    pub fn inputs(&self) -> u32 {
        self.levels & self.connected()
    }

    /// The pins whose input buffer is connected.
    fn connected(&self) -> u32 {
        self.pins & Self::each(|pin| self.taken[pin].is_connected || self.configs[pin] & 2 == 0)
    }

    /// A bit for each pin of which `is_so` holds.
    fn each(is_so: impl Fn(usize) -> bool) -> u32 {
        (0..32).fold(0, |pins, pin| pins | u32::from(is_so(pin)) << pin)
    }

    /// The signal DETECT of the port.
    #[must_use]
    pub const fn detects(&self) -> bool {
        self.detects
    }

    /// Whether DETECT has risen since the last call.
    pub fn take_edge(&mut self) -> bool {
        std::mem::take(&mut self.has_risen)
    }

    /// The pins that see the level for which they wait.
    fn sensed(&self) -> u32 {
        let high = self.levels & Self::each(|pin| self.configs[pin] >> 16 == 2);
        let low = !self.levels & Self::each(|pin| self.configs[pin] >> 16 == 3);
        (high | low) & self.connected()
    }

    /// Something has changed: the pins look at their levels again.
    fn refresh(&mut self) {
        let sensed = self.sensed();
        self.latch |= sensed;
        let detects = if self.is_latched { self.latch } else { sensed } != 0;
        self.has_risen |= detects && !self.detects;
        self.detects = detects;
    }

    /// Which pin has its configuration at `offset`.
    fn pin_at(offset: u64) -> Option<u32> {
        let pin = u32::try_from(offset.checked_sub(PIN_CNF)? / 4).ok()?;
        (pin < 32).then_some(pin)
    }
}

impl Block for Port {
    fn kind(&self) -> &'static Kind {
        &Kind {
            tasks: 0,
            events: 0,
            shortcuts: &[],
            has_inten: false,
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    /// A port has no tasks.
    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            OUT | OUTSET | OUTCLR => Some(self.out),
            IN => Some(self.inputs()),
            DIR | DIRSET | DIRCLR => Some(self.dir),
            LATCH => Some(self.latch),
            DETECTMODE => Some(self.is_latched.into()),
            _ => {
                let pin = Self::pin_at(offset)?;
                let word = self.configs[pin as usize] | self.dir >> pin & 1;
                Some(if self.pins >> pin & 1 != 0 { word } else { 0 })
            }
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let bits = data & self.pins;
        match offset {
            OUT => self.out = bits,
            OUTSET => self.out |= bits,
            OUTCLR => self.out &= !bits,
            DIR => self.dir = bits,
            DIRSET => self.dir |= bits,
            DIRCLR => self.dir &= !bits,
            LATCH => {
                self.latch &= !data;
                self.refresh();
                self.has_risen |= self.is_latched && data != 0 && self.latch != 0;
            }
            DETECTMODE => {
                self.is_latched = data & 1 != 0;
                self.refresh();
            }
            _ => {
                let pin = Self::pin_at(offset)?;
                if self.pins >> pin & 1 != 0 {
                    self.configs[pin as usize] = data & CONFIG & !1;
                    self.dir = self.dir & !(1 << pin) | (data & 1) << pin;
                    self.refresh();
                }
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
