//! The SPI port of the ATmega328P (data sheet, §19), unit `atmega328p-spi-lab-v0`: a byte out and another one in at the
//! same time, over one wire for each and a third one for the clock.
//!
//! One side is the master and gives the clock on SCK. It sends on MOSI and receives on MISO. The other side is the
//! slave, and takes part while the master holds its pin SS low. Both have a shift register of eight bits. With each
//! period of the clock a bit goes from each of the two to the other one, so after eight periods they have exchanged
//! their bytes.
//!
//! [`Spi::cycle`] gets the pins as they stand, and [`Spi::pins`] says what the port does with them. Which ones are
//! outputs is up to `DDRB`, where the port leaves it free.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `START`: the first edge of the clock comes half a period after the store.
//! - `END`: a byte is complete with the last edge of the clock.
//! - `SLAVE-DELAY`: a slave sees an edge in the cycle in which it comes.
//! - `SLAVE-IDLE`: a slave waits for the first edge that leaves the level of rest.
//! - `RING`: a slave that has no new byte sends the one that it received last.
//! - `IDLE-LEVEL`: between two bytes a pin has the next bit with CPHA at 0, and the last one with CPHA at 1.
//! - `FLAG-LATER`: a flag that is set after `SPSR` was read stays when `SPDR` is reached.
//! - `COLLISION-SLAVE`: for a slave a transfer begins with the first edge of the clock.
//! - `FAULT-OFF`: a low level at SS does nothing while SPE is 0.
//! - `GIVEN-UP`: a byte on its way is lost when SPE or MSTR changes.
//! - `CHANGE`: the other bits have their effect at once, also on a byte on its way.
//! - `STORE-OFF`: a byte that is written while SPE is 0 waits in the shift register.
//! - `DATA-START`: `SPDR` is 0 after a reset.
use crate::atmega328p_bus::Registers;

// Where the registers are, among the data.
/// The SPI Control Register.
pub const SPCR: u16 = 0x4C;
/// The SPI Status Register.
pub const SPSR: u16 = 0x4D;
/// The SPI Data Register.
pub const SPDR: u16 = 0x4E;

/// `SPCR`: SPIE, SPE, DORD, MSTR, CPOL, CPHA and SPR.
const INTERRUPTS: u8 = 1 << 7;
const ENABLE: u8 = 1 << 6;
const LOWEST_FIRST: u8 = 1 << 5;
const MASTER: u8 = 1 << 4;
const POLARITY: u8 = 1 << 3;
const PHASE: u8 = 1 << 2;
const RATE: u8 = 0b11;
/// `SPSR`: SPIF, WCOL and SPI2X.
const COMPLETE: u8 = 1 << 7;
const COLLISION: u8 = 1 << 6;
const DOUBLE: u8 = 1;

/// The edges of the clock in a byte.
const EDGES: u8 = 16;

/// How the pins stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inputs {
    /// The level at SS.
    pub select: bool,
    /// Whether `DDRB` makes that pin an input.
    pub is_select_input: bool,
    /// The level at SCK.
    pub clock: bool,
    /// The level at MOSI.
    pub to_slave: bool,
    /// The level at MISO.
    pub to_master: bool,
}

/// What the port does with a pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    /// Nothing: it is a pin as the others.
    Free,
    /// It is an input, whatever `DDRB` has.
    Input,
    /// It has this level, if `DDRB` makes it an output.
    Level(bool),
}

/// What the port does with its four pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pins {
    /// SS.
    pub select: Drive,
    /// SCK.
    pub clock: Drive,
    /// MOSI.
    pub to_slave: Drive,
    /// MISO.
    pub to_master: Drive,
}

/// The port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spi {
    control: u8,
    /// SPIF and WCOL, and which of them a program has read as 1.
    flags: u8,
    seen: u8,
    is_double: bool,
    shift: u8,
    /// The byte that was received last.
    buffer: u8,
    /// How many edges of this byte have been.
    edges: u8,
    /// The bit that is on its way out.
    line: bool,
    /// As a master: for how many cycles the clock stays as it is. 0 is a clock at rest.
    down: u8,
    /// How SCK and SS stood in the last cycle.
    was_high: bool,
    is_selected: bool,
    /// What a program writes in this cycle, and where.
    written: Option<(u16, u8)>,
}

impl Spi {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    const fn has(&self, bit: u8) -> bool {
        self.control & bit != 0
    }

    /// Half a period of the clock that a master gives, in cycles (Table 19-5).
    const fn half(&self) -> u8 {
        let half = match self.control & RATE {
            0 => 2,
            1 => 8,
            2 => 32,
            _ => 64,
        };
        half >> self.is_double as u8
    }

    /// The bit of the shift register that goes next.
    const fn next(&self) -> bool {
        self.shift & if self.has(LOWEST_FIRST) { 1 } else { 1 << 7 } != 0
    }

    /// The bit at the pin.
    const fn out(&self) -> bool {
        if self.edges == 0 && !self.has(PHASE) {
            self.next()
        } else {
            self.line
        }
    }

    /// What the port does with its pins.
    #[must_use]
    pub fn pins(&self) -> Pins {
        let (is_on, is_master) = (self.has(ENABLE), self.has(MASTER));
        let of_master = |level| match (is_on, is_master) {
            (false, _) => Drive::Free,
            (true, false) => Drive::Input,
            (true, true) => level,
        };
        let answers = is_on && !is_master && self.is_selected;
        Pins {
            select: of_master(Drive::Free),
            clock: of_master(Drive::Level(self.has(POLARITY) != (self.edges & 1 != 0))),
            to_slave: of_master(Drive::Level(self.out())),
            to_master: match is_on {
                false => Drive::Free,
                true if answers => Drive::Level(self.out()),
                true => Drive::Input,
            },
        }
    }

    /// Whether the port asks for its interrupt.
    #[must_use]
    pub fn requests(&self) -> bool {
        self.has(INTERRUPTS) && self.flags & COMPLETE != 0
    }

    /// The processor has taken the interrupt.
    pub fn taken(&mut self) {
        self.flags &= !COMPLETE;
    }

    /// Let one cycle pass, with the pins as they stand in it.
    pub fn cycle(&mut self, inputs: Inputs) {
        self.is_selected = !inputs.select;
        if self.has(ENABLE) && self.has(MASTER) {
            if self.is_selected && inputs.is_select_input {
                // Another master wants to speak.
                self.control &= !MASTER;
                self.stop();
                self.set(COMPLETE);
            } else if self.down != 0 {
                self.down -= 1;
                if self.down == 0 {
                    self.edge(inputs.to_master);
                    self.down = if self.edges == 0 { 0 } else { self.half() };
                }
            }
        } else if !self.is_selected {
            self.edges = 0;
        } else if self.has(ENABLE) && inputs.clock != self.was_high {
            // The odd edges leave the level of rest.
            let leaves = inputs.clock != self.has(POLARITY);
            if leaves || self.edges != 0 {
                self.edge(inputs.to_slave);
            }
        }
        self.was_high = inputs.clock;
        if let Some((at, data)) = self.written.take() {
            self.land(at, data);
        }
    }

    /// An edge of the clock: a bit is taken from the other side, or the next one is put out.
    fn edge(&mut self, level: bool) {
        self.line = self.out();
        self.edges += 1;
        if (self.edges & 1 != 0) == self.has(PHASE) {
            self.line = self.next();
        } else if self.has(LOWEST_FIRST) {
            self.shift = self.shift >> 1 | u8::from(level) << 7;
        } else {
            self.shift = self.shift << 1 | u8::from(level);
        }
        if self.edges == EDGES {
            self.edges = 0;
            self.buffer = self.shift;
            self.set(COMPLETE);
        }
    }

    /// Set a flag. A program has not seen it yet.
    fn set(&mut self, flag: u8) {
        self.flags |= flag;
        self.seen &= !flag;
    }

    /// The byte on its way is given up.
    fn stop(&mut self) {
        (self.edges, self.down) = (0, 0);
    }

    /// A program reaches `SPDR`: the flags that it has seen go away.
    fn reach(&mut self) {
        self.flags &= !std::mem::take(&mut self.seen);
    }

    fn land(&mut self, at: u16, data: u8) {
        match at {
            SPCR => {
                if (self.control ^ data) & (ENABLE | MASTER) != 0 {
                    self.stop();
                }
                self.control = data;
            }
            SPSR => self.is_double = data & DOUBLE != 0,
            _ => {
                self.reach();
                if self.edges != 0 || self.down != 0 {
                    self.set(COLLISION);
                    return;
                }
                self.shift = data;
                if self.has(ENABLE) && self.has(MASTER) {
                    self.down = self.half();
                }
            }
        }
    }
}

impl Registers for Spi {
    fn read(&mut self, at: u16) -> Option<u8> {
        match at {
            SPCR => Some(self.control),
            SPSR => {
                self.seen = self.flags;
                Some(self.flags | u8::from(self.is_double))
            }
            SPDR => {
                self.reach();
                Some(self.buffer)
            }
            _ => None,
        }
    }

    /// SBI and CBI reach none of the registers, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        matches!(at, SPCR..=SPDR).then(|| self.written = Some((at, data)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
