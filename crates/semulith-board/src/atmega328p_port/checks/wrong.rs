//! Ports that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};
use crate::atmega328p_bus::ALL;

/// A port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `DDRx` and `PORTx` are exchanged.
    RegistersExchanged,
    /// The pins whose bits are clear are the outputs.
    InputsDrive,
    /// An output is low where its bit is set.
    DrivesTheOpposite,
    /// An output has a pull-up as well.
    OutputsArePulled,
    /// PUD does nothing.
    PullUpsStay,
    /// A one in `PINx` toggles nothing for an input.
    OnlyOutputsToggle,
    /// `PINx` reads 0 for an output.
    OnlyInputsAreRead,
    /// `PINx` shows a store in the next cycle.
    SeesItsStoresAtOnce,
    /// `PINx` takes a cycle more for what is outside.
    OutsideComesLate,
    /// The devices see what `PINx` shows.
    DevicesSeeItLate,
    /// No device decides about a pull-up.
    KeepsItsPullUps,
    /// Or about a direction.
    KeepsItsDirections,
    /// Or about a level.
    KeepsItsValues,
    /// Or about an input.
    KeepsItsInputs,
    /// The inputs stay on when the chip sleeps.
    InputsStayOn,
    /// The port has the pins that the chip needs.
    HasEveryPin,
    /// A store for such a pin is lost.
    LosesTheStores,
    /// A reset lets the pins go with the next cycle.
    ResetWaitsForTheClock,
    /// `PINx` reads ones after a reset.
    PinsReadHighAfterAReset,
    /// A pin that nothing holds is high.
    FloatingIsHigh,
    /// Where two drive a pin, what is outside wins.
    OutsideWins,
}

/// The port of the examinations: port C, which has seven pins.
pub const PINS: u8 = 0x7F;

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    port: Port,
    wrong: Option<Wrong>,
    asked: Overrides,
    outside: Outside,
    taken: u8,
    /// The pins as they were before a reset, until the clock runs.
    before_reset: Option<(u8, u8)>,
    was_reset: bool,
}

const SHAPE: Shape = Shape {
    absent: &[(PIN, !PINS), (DDR, !PINS), (PORT, !PINS)],
    read_only: &[],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            port: Port::new(PINS),
            wrong,
            asked: Overrides::default(),
            outside: Outside::default(),
            taken: 0,
            before_reset: None,
            was_reset: false,
        };
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// Let one cycle pass.
    pub fn cycle(&mut self) {
        (self.before_reset, self.was_reset) = (None, false);
        let connected = self.outside;
        if self.is(Wrong::FloatingIsHigh) {
            let free = self.port.floating();
            self.port.connect(Outside {
                driven: connected.driven | free,
                high: connected.high | free,
            });
        }
        self.port.advance(1);
        self.port.connect(connected);
        self.settle();
        if self.is(Wrong::SeesItsStoresAtOnce) {
            self.port.advance(1);
        }
    }

    /// What some of the wrong ports decide themselves, for the pins about which no device does.
    fn settle(&mut self) {
        let mut decided = self.asked;
        let own = |given: Override, to: u8| Override {
            pins: ALL,
            to: given.of(to),
        };
        match self.wrong {
            Some(Wrong::InputsDrive) => {
                decided.directions = own(decided.directions, !self.port.shown.0)
            }
            Some(Wrong::DrivesTheOpposite) => {
                decided.values = own(decided.values, !self.port.shown.1)
            }
            Some(Wrong::KeepsItsPullUps) => decided.pull_ups = Override::default(),
            Some(Wrong::KeepsItsDirections) => decided.directions = Override::default(),
            Some(Wrong::KeepsItsValues) => decided.values = Override::default(),
            Some(Wrong::KeepsItsInputs) => decided.inputs = Override::default(),
            _ => {}
        }
        self.port.set_overrides(decided);
    }

    pub fn decide(&mut self, overrides: Overrides) {
        self.asked = overrides;
        self.settle();
    }

    pub fn connect(&mut self, driven: u8, high: u8) {
        self.outside = Outside { driven, high };
        self.port.connect(self.outside);
        if self.is(Wrong::OutsideComesLate) {
            self.port.connect(Outside::default());
        }
    }

    pub fn switch_pull_ups_off(&mut self, is_off: bool) {
        self.port
            .switch_pull_ups_off(is_off && !self.is(Wrong::PullUpsStay));
    }

    pub fn clamp(&mut self, is_clamped: bool) {
        self.port.clamp(is_clamped && !self.is(Wrong::InputsStayOn));
    }

    pub fn take(&mut self, pins: u8) {
        self.taken = pins;
        self.port
            .take(if self.is(Wrong::HasEveryPin) { 0 } else { pins });
    }

    pub fn reset(&mut self) {
        self.before_reset = Some((self.port.driven(), self.port.pulled()));
        self.was_reset = true;
        self.port.reset();
        self.settle();
    }

    pub fn driven(&self) -> u8 {
        match self.before_reset {
            Some((driven, _)) if self.is(Wrong::ResetWaitsForTheClock) => driven,
            _ => self.port.driven(),
        }
    }

    pub fn pulled(&self) -> u8 {
        match self.before_reset {
            Some((_, pulled)) if self.is(Wrong::ResetWaitsForTheClock) => pulled,
            _ if self.is(Wrong::OutputsArePulled) => {
                self.port.pulled() | self.port.driven() & self.port.values()
            }
            _ => self.port.pulled(),
        }
    }

    pub fn levels(&self) -> u8 {
        let levels = self.port.levels();
        match self.wrong {
            Some(Wrong::OutsideWins) => {
                levels & !self.outside.driven | self.outside.high & self.outside.driven
            }
            _ => levels,
        }
    }

    pub fn inputs(&mut self) -> u8 {
        match self.wrong {
            Some(Wrong::DevicesSeeItLate) => self.port.seen,
            _ => self.port.inputs(),
        }
    }

    /// The register that this address reaches.
    fn exchanged(&self, at: u16) -> u16 {
        match (self.wrong, at) {
            (Some(Wrong::RegistersExchanged), DDR) => PORT,
            (Some(Wrong::RegistersExchanged), PORT) => DDR,
            _ => at,
        }
    }
}

impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let value = self.port.read(self.exchanged(at));
        match (self.wrong, at) {
            (Some(Wrong::OnlyInputsAreRead), PIN) => value.map(|pins| pins & !self.port.driven()),
            (Some(Wrong::PinsReadHighAfterAReset), PIN) if self.was_reset => Some(PINS),
            (Some(Wrong::OutsideWins), PIN) => value.map(|_| self.levels()),
            _ => value,
        }
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let bits = match (self.wrong, at) {
            (Some(Wrong::LosesTheStores), _) => bits & !self.taken,
            (Some(Wrong::OnlyOutputsToggle), PIN) => bits & self.port.directions,
            _ => bits,
        };
        self.port.write(self.exchanged(at), data, bits)
    }
}
