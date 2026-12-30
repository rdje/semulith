//! Ports that each break one of the contract's obligations, for its negative checks.
use super::super::{self as model, *};
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use semulith_core::env::{AccessWidth, Failure};

/// A port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `OUT` and `DIR` are exchanged.
    RegistersExchanged,
    /// A port of ten pins has 32.
    AllPinsAreThere,
    /// An input drives its level like an output.
    InputsDrive,
    /// A write to a register that sets bits clears the others.
    SetWritesAll,
    /// The direction in `PIN_CNF` is not that of `DIR`.
    TwoDirections,
    /// Every strength drives both levels.
    DrivesBoth,
    /// Up is down.
    PullsAreExchanged,
    /// `IN` has the inputs alone.
    OutputsReadZero,
    /// `IN` has the pins whose buffer is disconnected too.
    ReadsThroughNoBuffer,
    /// A pin waits for the other level.
    SensesTheOther,
    /// A pin whose buffer is disconnected waits for its level.
    SensesThroughNoBuffer,
    /// The values that no table lists pull and wait.
    OtherValuesDoMore,
    /// `DETECT` follows pin 0 alone.
    OnlyPinZeroDetects,
    /// A pin makes its signal only when the level comes.
    WaitsForAChange,
    /// A bit of `LATCH` ends with the signal of its pin.
    LatchForgets,
    /// A write clears a bit whose pin still has its signal.
    ClearsWhatIsThere,
    /// `DETECT` always comes from the pins.
    NeverLatched,
    /// A bit that is left makes no new edge.
    NoNewEdge,
    /// A write of 0 makes one too.
    ZeroMakesAnEdge,
    /// A pin that is given back keeps what the other device has decided.
    KeepsWhatWasTaken,
    /// The input buffers are connected after a reset.
    BuffersStartConnected,
}

/// The port behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    port: model::Port,
    wrong: Option<Wrong>,
}

impl Port {
    /// One with 32 pins.
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::of(32, wrong)
    }

    pub fn of(count: u32, wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let count = if wrong == Some(Wrong::AllPinsAreThere) {
            32
        } else {
            count
        };
        let mut port = model::Port::new(count);
        if wrong == Some(Wrong::BuffersStartConnected) {
            port.configs = [0; 32];
        }
        let shape = Shape {
            begins: (0, |_: &mut Odd| false),
            written: &[(DETECTMODE, 1), (PIN_CNF, CONFIG), (PIN_CNF + 0x7C, CONFIG)],
            gaps: &[
                0, 0x7C, 0x100, 0x200, 0x304, 0x500, 0x528, 0x6FC, 0x780, 0xFFC,
            ],
            read_only: &[(IN, u32::MAX)],
        };
        Self::new(Odd { port, wrong }, shape, fault)
    }
}

impl Odd {
    pub fn drive(&self, pin: u32) -> Drive {
        let mut port = self.port.clone();
        let config = &mut port.configs[pin as usize];
        match self.wrong {
            Some(Wrong::InputsDrive) => port.dir = u32::MAX,
            Some(Wrong::DrivesBoth) => *config &= !0x700,
            Some(Wrong::PullsAreExchanged) if *config & 4 != 0 => *config ^= 8,
            Some(Wrong::OtherValuesDoMore) if *config & 0xC == 8 => *config |= 4,
            _ => {}
        }
        port.drive(pin)
    }

    pub fn take(&mut self, pin: u32, taken: Taken) {
        if self.wrong != Some(Wrong::KeepsWhatWasTaken) || taken != Taken::default() {
            self.port.take(pin, taken);
        }
    }

    pub fn see(&mut self, levels: u32) {
        self.port.see(levels);
        self.look();
    }

    /// A wrong port has looked at its pins in another way.
    fn look(&mut self) {
        let port = &mut self.port;
        let first = port.configs[0] >> 16 == 2 && port.levels & 1 != 0;
        let disconnected = port.each_disconnected();
        match self.wrong {
            Some(Wrong::OnlyPinZeroDetects) if port.detects != first => {
                port.has_risen = first;
                port.detects = first;
            }
            Some(Wrong::LatchForgets) => port.latch = port.sensed(),
            Some(Wrong::SensesThroughNoBuffer) => port.latch |= disconnected,
            _ => {}
        }
    }

    pub fn detects(&self) -> bool {
        self.port.detects()
    }

    pub fn take_edge(&mut self) -> bool {
        self.port.take_edge()
    }
}

impl model::Port {
    /// The pins that wait and see their level, but only behind a buffer that is disconnected.
    fn each_disconnected(&self) -> u32 {
        let mut other = self.clone();
        other.configs = other.configs.map(|config| config & !2);
        other.sensed() & !self.sensed()
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.port.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.port.signals()
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let port = &self.port;
        match (self.wrong, offset) {
            (Some(Wrong::OutputsReadZero), IN) => Some(port.inputs() & !port.dir),
            (Some(Wrong::ReadsThroughNoBuffer), IN) => Some(port.levels),
            _ => self.port.read(offset),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let port = &mut self.port;
        let (dir, latch, sensed) = (port.dir, port.latch, port.sensed());
        let (mut offset, mut word) = (offset, data);
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), OUT) => offset = DIR,
            (Some(Wrong::RegistersExchanged), DIR) => offset = OUT,
            (Some(Wrong::SetWritesAll), OUTSET) => offset = OUT,
            (Some(Wrong::SetWritesAll), DIRSET) => offset = DIR,
            (Some(Wrong::SensesTheOther), PIN_CNF..) if data >> 17 & 1 != 0 => word ^= 1 << 16,
            (Some(Wrong::OtherValuesDoMore), PIN_CNF..) if data >> 16 & 3 == 1 => word |= 1 << 17,
            _ => {}
        }
        let had_risen = port.has_risen;
        port.write(offset, word)?;
        match (self.wrong, offset) {
            (Some(Wrong::TwoDirections), PIN_CNF..) => port.dir = dir,
            (Some(Wrong::ClearsWhatIsThere), LATCH) => port.latch = latch & !data,
            (Some(Wrong::WaitsForAChange), PIN_CNF..) => {
                port.latch = latch;
                port.has_risen = had_risen;
            }
            (Some(Wrong::NeverLatched), DETECTMODE) => {
                port.is_latched = false;
                port.refresh();
                port.has_risen = had_risen;
            }
            (Some(Wrong::NoNewEdge), LATCH) => port.has_risen = had_risen,
            (Some(Wrong::ZeroMakesAnEdge), LATCH) => {
                port.has_risen |= port.is_latched && port.latch != 0
            }
            _ => {}
        }
        if sensed != port.sensed() || self.wrong == Some(Wrong::SensesThroughNoBuffer) {
            self.look();
        }
        Some(())
    }

    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let found = self.port.load(offset, width);
        match self.wrong {
            Some(Wrong::OutputsReadZero | Wrong::ReadsThroughNoBuffer)
                if offset == IN && found.is_ok() =>
            {
                Ok(self.read(IN).unwrap_or(0).into())
            }
            _ => found,
        }
    }
}
