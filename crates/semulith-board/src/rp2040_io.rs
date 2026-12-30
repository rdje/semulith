//! The functions of the pins of the RP2040 (data sheet, §2.19), unit `rp2040-io-lab-v0`: which device drives a
//! pin, which one sees it, and when a pin interrupts.
//!
//! The chip has two banks of pins, each with its own block of registers and one model of a [`Bank`]: 30 for the
//! board, and six for the flash memory, in the order SCLK, SSn, SD0, SD1, SD2 and SD3. The switches of the pads
//! are other blocks, and they have the six in another order.
//!
//! Whoever composes the chip gives the bank what each function does, with [`Bank::drive`], and the levels that
//! the pads have, with [`Bank::set_pad`]. It gets back what the pads shall do, what a device sees of its pins,
//! and three interrupts: for each processor one, and one that wakes the chip.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Bank::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FUNCTION-OTHER`: a number that the tables do not name chooses nothing, like 31.
//! - `INPUT-NONE`: a device sees a low level where no pin has its function.
//! - `FLAG-PLACE`: a 1 clears an edge at each of the four places.
//! - `PULSE`: each change of a level that the model is told is an edge, however soon the next one comes.
//! - `OVERRIDE-EDGE`: a new `IRQOVER` that changes what the interrupts see makes an edge.
use crate::rp2040_bus::{Block, Change};

/// Offset of the state of the first pin. The pin `n` has its state 8 times `n` further.
pub const STATUS: u64 = 0x0;
/// Offset of the control of the first pin.
pub const CTRL: u64 = 0x4;

const IRQTOPROC: u32 = 1 << 26;
const IRQFROMPAD: u32 = 1 << 24;
const INTOPERI: u32 = 1 << 19;
const INFROMPAD: u32 = 1 << 17;
const OETOPAD: u32 = 1 << 13;
const OEFROMPERI: u32 = 1 << 12;
const OUTTOPAD: u32 = 1 << 9;
const OUTFROMPERI: u32 = 1 << 8;

/// The four fields of a control register that change a signal, by their lowest bit.
const IRQOVER: u32 = 28;
const INOVER: u32 = 16;
const OEOVER: u32 = 12;
const OUTOVER: u32 = 8;
const FUNCSEL: u32 = 0x1F;
const FIELDS: u32 = 3 << IRQOVER | 3 << INOVER | 3 << OEOVER | 3 << OUTOVER | FUNCSEL;
/// The number that chooses no function.
const NULL: u32 = 31;

/// What a pin can interrupt for, one bit for each. The two edges are kept, and the levels are not.
const LEVEL_LOW: u32 = 1;
const LEVEL_HIGH: u32 = 2;
const EDGE_LOW: u32 = 4;
const EDGE_HIGH: u32 = 8;
const EDGES: u32 = 0xCCCC_CCCC;

/// Pins in one register of interrupts.
const PER_WORD: usize = 8;
/// The most words of interrupts that a bank has.
const WORDS: usize = 4;

/// Who is interrupted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// The processor 0.
    First,
    /// The processor 1.
    Second,
    /// The oscillator that sleeps.
    Wake,
}

/// A signal of a device that a pin can have. The number says which of the devices, or of its slices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Signal {
    SpiRx(u8),
    SpiSelect(u8),
    SpiClock(u8),
    SpiTx(u8),
    UartTx(u8),
    UartRx(u8),
    UartCts(u8),
    UartRts(u8),
    I2cData(u8),
    I2cClock(u8),
    PwmA(u8),
    PwmB(u8),
    /// The bit of this pin in the block that both processors share.
    Sio,
    /// The bit of this pin in a programmable block.
    Pio(u8),
    ClockIn(u8),
    ClockOut(u8),
    UsbOvercurrent,
    UsbPower,
    UsbPowerOn,
    /// The line of this pin at the interface for the flash memory.
    Flash,
}

/// What drives a pin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drive {
    /// The level, if the pin is driven.
    pub level: bool,
    /// Whether it is.
    pub is_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pin {
    ctrl: u32,
    /// What the function does.
    wants: Drive,
    /// The level at the pad.
    level: bool,
    edges: u32,
}

impl Pin {
    fn over(&self, field: u32, signal: bool) -> bool {
        match self.ctrl >> field & 3 {
            0 => signal,
            1 => !signal,
            2 => false,
            _ => true,
        }
    }

    /// What the interrupts see of it.
    fn irq(&self) -> bool {
        self.over(IRQOVER, self.level)
    }

    fn input(&self) -> bool {
        self.over(INOVER, self.level)
    }

    fn output(&self) -> Drive {
        Drive {
            level: self.over(OUTOVER, self.wants.level),
            is_enabled: self.over(OEOVER, self.wants.is_enabled),
        }
    }

    /// Change something, and keep the edge if the interrupts see one.
    fn changes(&mut self, change: impl FnOnce(&mut Self)) {
        let before = self.irq();
        change(self);
        match (before, self.irq()) {
            (false, true) => self.edges |= EDGE_HIGH,
            (true, false) => self.edges |= EDGE_LOW,
            _ => {}
        }
    }

    fn status(&self) -> u32 {
        let pad = self.output();
        [
            (self.irq(), IRQTOPROC),
            (self.level, IRQFROMPAD | INFROMPAD),
            (self.input(), INTOPERI),
            (pad.is_enabled, OETOPAD),
            (self.wants.is_enabled, OEFROMPERI),
            (pad.level, OUTTOPAD),
            (self.wants.level, OUTFROMPERI),
        ]
        .into_iter()
        .fold(0, |word, (is_set, bits)| {
            word | if is_set { bits } else { 0 }
        })
    }
}

/// One bank of pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bank {
    pins: Vec<Pin>,
    /// For each of the three that are interrupted, what is enabled and what is forced.
    masks: [[[u32; WORDS]; 2]; 3],
    off_map: u64,
}

impl Bank {
    fn new(pins: usize) -> Self {
        let pin = Pin {
            ctrl: NULL,
            wants: Drive::default(),
            level: false,
            edges: 0,
        };
        Self {
            pins: vec![pin; pins],
            masks: [[[0; WORDS]; 2]; 3],
            off_map: 0,
        }
    }

    /// The 30 pins for the board, after a power-up, with a low level at each.
    #[must_use]
    pub fn user() -> Self {
        Self::new(30)
    }

    /// The six pins for the flash memory: SCLK, SSn, SD0, SD1, SD2 and SD3.
    #[must_use]
    pub fn flash() -> Self {
        Self::new(6)
    }

    /// A reset of the block. The levels at the pads stay as they are.
    pub fn reset(&mut self) {
        for pin in &mut self.pins {
            (pin.ctrl, pin.wants, pin.edges) = (NULL, Drive::default(), 0);
        }
        self.masks = [[[0; WORDS]; 2]; 3];
    }

    /// The signal that the pin `pin` has now.
    #[must_use]
    pub fn signal(&self, pin: usize) -> Option<Signal> {
        let function = self.pins[pin].ctrl & FUNCSEL;
        match self.pins.len() {
            30 => of_user(pin, function),
            _ => match function {
                0 => Some(Signal::Flash),
                5 => Some(Signal::Sio),
                _ => None,
            },
        }
    }

    /// Ask for each pin what its signal does. A pin without one is not driven.
    pub fn drive(&mut self, does: impl Fn(usize, Signal) -> Drive) {
        for pin in 0..self.pins.len() {
            let signal = self.signal(pin);
            self.pins[pin].wants = signal.map_or(Drive::default(), |signal| does(pin, signal));
        }
    }

    /// What the pad of the pin `pin` shall do.
    #[must_use]
    pub fn output(&self, pin: usize) -> Drive {
        self.pins[pin].output()
    }

    /// The pad of the pin `pin` has this level now.
    pub fn set_pad(&mut self, pin: usize, level: bool) {
        self.pins[pin].changes(|pin| pin.level = level);
    }

    /// The levels as the processors and the programmable blocks see them, whatever function a pin has.
    #[must_use]
    pub fn inputs(&self) -> u32 {
        let pins = self.pins.iter().enumerate();
        pins.fold(0, |word, (at, pin)| word | u32::from(pin.input()) << at)
    }

    /// What a device sees at its input `signal`: whether any of the pins that have it is high.
    #[must_use]
    pub fn input(&self, signal: Signal) -> bool {
        (0..self.pins.len()).any(|pin| self.signal(pin) == Some(signal) && self.pins[pin].input())
    }

    /// Whether the bank interrupts `to`.
    #[must_use]
    pub fn interrupt(&self, to: To) -> bool {
        (0..self.words()).any(|word| self.pending(to as usize, word) != 0)
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    fn words(&self) -> usize {
        self.pins.len().div_ceil(PER_WORD)
    }

    /// Four bits for each of eight pins.
    fn raw(&self, word: usize) -> u32 {
        let pins = self.pins.iter().skip(word * PER_WORD).take(PER_WORD);
        pins.enumerate().fold(0, |bits, (at, pin)| {
            let level = if pin.irq() { LEVEL_HIGH } else { LEVEL_LOW };
            bits | (pin.edges | level) << (4 * at)
        })
    }

    fn pending(&self, to: usize, word: usize) -> u32 {
        let [enabled, forced] = self.masks[to];
        self.raw(word) & enabled[word] | forced[word]
    }

    /// Which bits of a word of interrupts there are.
    fn there(&self, word: usize) -> u32 {
        let pins = (self.pins.len() - word * PER_WORD).min(PER_WORD);
        u32::MAX >> (4 * (PER_WORD - pins))
    }

    /// Which word of interrupts stands at `offset`: the raw ones first, and then for each of the three what is
    /// enabled, forced, and pending.
    fn place(&self, offset: u64) -> Option<(usize, usize)> {
        let at = (offset as usize / 4).checked_sub(2 * self.pins.len())?;
        let (kind, word) = (at / self.words(), at % self.words());
        (kind < 10).then_some((kind, word))
    }
}

/// Table 279.
fn of_user(pin: usize, function: u32) -> Option<Signal> {
    use Signal::*;
    let which = |at: usize, of: usize| (at % of) as u8;
    Some(match function {
        1 => [SpiRx, SpiSelect, SpiClock, SpiTx][pin % 4](which(pin / 8, 2)),
        2 => [UartTx, UartRx, UartCts, UartRts][pin % 4](which((pin + 4) / 8, 2)),
        3 => [I2cData, I2cClock][pin % 2](which(pin / 2, 2)),
        4 => [PwmA, PwmB][pin % 2](which(pin / 2, 8)),
        5 => Sio,
        6 => Pio(0),
        7 => Pio(1),
        8 => match pin {
            20 => ClockIn(0),
            21 => ClockOut(0),
            22 => ClockIn(1),
            23 => ClockOut(1),
            24 => ClockOut(2),
            25 => ClockOut(3),
            _ => return None,
        },
        9 => [UsbOvercurrent, UsbPower, UsbPowerOn][pin % 3],
        _ => return None,
    })
}

impl Block for Bank {
    fn read(&mut self, offset: u64) -> Option<u32> {
        if let Some(pin) = self.pins.get(offset as usize / 8) {
            return Some(if offset % 8 == CTRL {
                pin.ctrl
            } else {
                pin.status()
            });
        }
        let (kind, word) = self.place(offset)?;
        let Some(of) = kind.checked_sub(1) else {
            return Some(self.raw(word));
        };
        Some(match of % 3 {
            2 => self.pending(of / 3, word),
            mask => self.masks[of / 3][mask][word],
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        if let Some(pin) = self.pins.get_mut(offset as usize / 8) {
            if offset % 8 == CTRL {
                pin.changes(|pin| pin.ctrl = change.of(pin.ctrl, data) & FIELDS);
            }
            return (offset % 8 == CTRL).then_some(());
        }
        let (kind, word) = self.place(offset)?;
        let there = self.there(word);
        let Some(of) = kind.checked_sub(1) else {
            let pins = self.pins.iter_mut().skip(word * PER_WORD).take(PER_WORD);
            for (at, pin) in pins.enumerate() {
                pin.edges &= !((data & EDGES) >> (4 * at));
            }
            return Some(());
        };
        let mask = self.masks[of / 3].get_mut(of % 3)?;
        mask[word] = change.of(mask[word], data) & there;
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
