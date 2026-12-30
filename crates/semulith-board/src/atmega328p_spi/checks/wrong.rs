//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `SPSR` and `SPDR` are exchanged.
    RegistersExchanged,
    /// SPE does nothing.
    WorksWhileOff,
    /// A master gives a level to MISO.
    MasterDrivesMiso,
    /// A slave has a level at MISO also while SS is high.
    SlaveAlwaysAnswers,
    /// A master receives what it sends.
    HearsItself,
    /// The first edge comes in the next cycle.
    FirstEdgeAtOnce,
    /// SPI2X does nothing.
    DoubleDoesNothing,
    /// DORD is the other way round.
    OrderIsReversed,
    /// SCK is low at rest.
    RestIsAlwaysLow,
    /// CPHA is the other way round.
    TakesWithTheOtherEdge,
    /// A slave takes no part.
    SlaveIsDeaf,
    /// The count of a slave goes on after a pause.
    KeepsAPart,
    /// A slave sees SCK a cycle later.
    SlaveSeesItLater,
    /// A slave counts every first edge.
    CountsAWrongEdge,
    /// The shift register is empty after a byte.
    SendsZeros,
    /// The wires for data are high between two bytes.
    LineRestsHigh,
    /// SPIF is never set by a byte.
    NoFlagAtTheEnd,
    /// With CPHA at 0 a byte is complete an edge earlier.
    CompleteWithTheLastBit,
    /// Both flags go away when `SPSR` is read.
    ReadingTheStatusClears,
    /// `SPDR` clears every flag if any has been seen.
    LaterFlagsGoToo,
    /// `SPDR` reads the shift register.
    ReadsTheShiftRegister,
    /// A byte that comes too early goes into the shift register.
    CollisionChangesTheByte,
    /// WCOL stays for ever.
    CollisionStays,
    /// For a slave a byte is on its way since SS went low.
    CollisionSinceTheSelect,
    /// SS does nothing to a master.
    IgnoresAnotherMaster,
    /// SS clears MSTR also when it is an output.
    ItsOwnSelectIsAFault,
    /// SS clears MSTR also while SPE is 0.
    FaultWhileOff,
    /// A byte on its way goes on when the port is a master again.
    GoesOnAfterwards,
    /// Another rate waits for the next byte.
    RateWaits,
    /// A byte that is written while SPE is 0 is lost.
    OffForgetsTheByte,
    /// The interrupt does not need SPIE.
    AsksWithoutSpie,
    /// A reset does not change `SPCR`.
    ControlSurvivesAReset,
    /// A reset does not change `SPDR`.
    DataSurvivesAReset,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub spi: Spi,
    wrong: Option<Wrong>,
    /// The pins of the last cycle.
    last: Inputs,
    /// A byte on its way that was given up: its edges, and the time to the next one.
    held: Option<(u8, u8)>,
    /// The registers of the rate when the byte began.
    rate: (u8, bool),
}

/// Every pin at rest, for a slave that nobody chooses.
pub const REST: Inputs = Inputs {
    select: true,
    is_select_input: true,
    clock: false,
    to_slave: true,
    to_master: true,
};

const SHAPE: Shape = Shape {
    absent: &[(SPSR, 0b11_1110)],
    read_only: &[(SPSR, COMPLETE | COLLISION)],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            spi: Spi::new(),
            wrong,
            last: REST,
            held: None,
            rate: (0, false),
        };
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn is_busy(&self) -> bool {
        self.spi.edges != 0 || self.spi.down != 0
    }

    pub fn requests(&self) -> bool {
        self.spi.requests() || self.is(Wrong::AsksWithoutSpie) && self.spi.flags & COMPLETE != 0
    }

    pub fn reset(&mut self) {
        let before = self.spi.clone();
        self.spi.reset();
        match self.wrong {
            Some(Wrong::ControlSurvivesAReset) => self.spi.control = before.control,
            Some(Wrong::DataSurvivesAReset) => self.spi.buffer = before.buffer,
            _ => {}
        }
    }

    /// `SPCR` as a wrong block understands it.
    fn bent(&self, control: u8) -> u8 {
        match self.wrong {
            Some(Wrong::WorksWhileOff) => control | ENABLE,
            Some(Wrong::OrderIsReversed) => control ^ LOWEST_FIRST,
            Some(Wrong::RestIsAlwaysLow) => control & !POLARITY,
            Some(Wrong::TakesWithTheOtherEdge) => control ^ PHASE,
            _ => control,
        }
    }

    pub fn pins(&self) -> Pins {
        let mut spi = self.spi.clone();
        spi.control = self.bent(spi.control);
        let mut pins = spi.pins();
        match self.wrong {
            Some(Wrong::MasterDrivesMiso) if spi.has(ENABLE) && spi.has(MASTER) => {
                pins.to_master = Drive::Level(true);
            }
            Some(Wrong::SlaveAlwaysAnswers) if spi.has(ENABLE) && !spi.has(MASTER) => {
                pins.to_master = Drive::Level(spi.out());
            }
            Some(Wrong::LineRestsHigh) if !self.is_busy() && spi.has(MASTER) => {
                pins.to_slave = Drive::Level(true)
            }
            _ => {}
        }
        pins
    }

    pub fn cycle(&mut self, inputs: Inputs) {
        let mut inputs = inputs;
        let before = self.spi.clone();
        let last = std::mem::replace(&mut self.last, inputs);
        let is_master = before.has(MASTER);
        match self.wrong {
            Some(Wrong::HearsItself) => inputs.to_master = before.out(),
            Some(Wrong::SlaveIsDeaf) => inputs.clock = before.was_high,
            Some(Wrong::SlaveSeesItLater) => inputs.clock = last.clock,
            Some(Wrong::IgnoresAnotherMaster) => inputs.is_select_input = false,
            Some(Wrong::ItsOwnSelectIsAFault) => inputs.is_select_input = true,
            Some(Wrong::CountsAWrongEdge)
                if before.edges == 0 && inputs.clock != before.was_high && !inputs.select =>
            {
                self.spi.edges = u8::from(inputs.clock == before.has(POLARITY));
            }
            _ => {}
        }
        let written = self.spi.written;
        let held = (self.spi.edges, self.spi.down);
        self.spi.control = self.bent(before.control);
        let is_rate_bent = self.is(Wrong::RateWaits) && self.is_busy();
        let rate = (before.control & RATE, before.is_double);
        if is_rate_bent {
            self.spi.control = before.control & !RATE | self.rate.0;
            self.spi.is_double = self.rate.1;
            self.spi.written = None;
        }
        self.spi.cycle(inputs);
        if is_rate_bent {
            self.spi.control = self.spi.control & !RATE | rate.0;
            self.spi.is_double = rate.1;
            if let Some((at, data)) = written {
                self.spi.land(at, data);
            }
        } else if self.is(Wrong::RateWaits) {
            self.rate = (self.spi.control & RATE, self.spi.is_double);
        } else if !matches!(written, Some((SPCR, _))) {
            let is_faulted = is_master && !self.spi.has(MASTER);
            self.spi.control = before.control & if is_faulted { !MASTER } else { 0xFF };
        }
        self.bend(&before, held, written);
    }

    /// What is wrong after a cycle.
    fn bend(&mut self, before: &Spi, held: (u8, u8), written: Option<(u16, u8)>) {
        let has_landed = |at| written.is_some_and(|store| store.0 == at);
        let was_busy = before.edges != 0 || before.down != 0;
        let is_complete =
            self.spi.flags & !before.flags & COMPLETE != 0 && before.edges == EDGES - 1;
        match self.wrong {
            Some(Wrong::FirstEdgeAtOnce) if has_landed(SPDR) && !was_busy && self.spi.down != 0 => {
                self.spi.down = 1
            }
            Some(Wrong::DoubleDoesNothing)
                if self.spi.down != 0 && self.spi.down != before.down - before.down.min(1) =>
            {
                self.spi.down <<= u8::from(self.spi.is_double);
            }
            Some(Wrong::KeepsAPart) if self.last.select && !before.has(MASTER) => {
                self.spi.edges = before.edges
            }
            Some(Wrong::SendsZeros) if is_complete => self.spi.shift = 0,
            Some(Wrong::NoFlagAtTheEnd) if is_complete => self.spi.flags &= !COMPLETE,
            Some(Wrong::CompleteWithTheLastBit)
                if !before.has(PHASE) && self.spi.edges == EDGES - 1 =>
            {
                self.spi.buffer = self.spi.shift;
                self.spi.set(COMPLETE);
            }
            Some(Wrong::CompleteWithTheLastBit) if !before.has(PHASE) && is_complete => {}
            Some(Wrong::CollisionChangesTheByte) if has_landed(SPDR) && was_busy => {
                self.spi.shift = written.unwrap_or_default().1;
            }
            Some(Wrong::CollisionStays) => self.spi.flags |= before.flags & COLLISION,
            Some(Wrong::CollisionSinceTheSelect)
                if has_landed(SPDR)
                    && !before.has(MASTER)
                    && before.has(ENABLE)
                    && !self.last.select =>
            {
                self.spi.set(COLLISION);
            }
            Some(Wrong::FaultWhileOff)
                if before.has(MASTER) && !before.has(ENABLE) && !self.last.select =>
            {
                self.spi.control &= !MASTER;
                self.spi.set(COMPLETE);
            }
            Some(Wrong::GoesOnAfterwards) if has_landed(SPCR) => {
                if was_busy && !self.is_busy() {
                    self.held = Some(held);
                } else if self.spi.has(ENABLE) && self.spi.has(MASTER) {
                    (self.spi.edges, self.spi.down) =
                        self.held.take().unwrap_or((self.spi.edges, self.spi.down));
                }
            }
            Some(Wrong::OffForgetsTheByte) if has_landed(SPDR) && !before.has(ENABLE) => {
                self.spi.shift = before.shift
            }
            _ => {}
        }
    }

    fn place(&self, at: u16) -> u16 {
        match at {
            SPSR if self.is(Wrong::RegistersExchanged) => SPDR,
            SPDR if self.is(Wrong::RegistersExchanged) => SPSR,
            _ => at,
        }
    }
}

/// A store and its cycle, with the pins as they were.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let seen = self.spi.seen;
        let value = self.spi.read(self.place(at))?;
        match self.wrong {
            Some(Wrong::ReadingTheStatusClears) if at == SPSR => self.spi.flags = 0,
            Some(Wrong::LaterFlagsGoToo) if at == SPDR && seen != 0 => self.spi.flags = 0,
            Some(Wrong::ReadsTheShiftRegister) if at == SPDR => return Some(self.spi.shift),
            Some(Wrong::CollisionStays) if at == SPDR => self.spi.flags |= seen & COLLISION,
            _ => {}
        }
        Some(value)
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        self.spi.write(self.place(at), data, bits)?;
        self.cycle(self.last);
        Some(())
    }
}
