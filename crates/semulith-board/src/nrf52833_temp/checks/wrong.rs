//! Temperature sensors that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A sensor that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The slopes and the offsets are exchanged.
    RegistersExchanged,
    /// The event happens a microsecond before the result is there.
    EventComesFirst,
    /// After a result the next measurement begins by itself.
    GoesOn,
    /// `STOP` does nothing.
    StopIsDeaf,
    /// The result has whole degrees.
    WholeDegrees,
    /// The upper half of a result is 0.
    SixteenBits,
    /// The correction is 0 after a reset.
    CurveIsZero,
    /// The first offset is added to the result.
    AddsTheOffset,
    /// A measurement takes a microsecond less.
    OneMicrosecondLess,
    /// Each result is a quarter of a degree too high.
    OneQuarterMore,
    /// A result stays between -40 °C and 105 °C.
    StaysInTheRange,
    /// The temperature at the start counts.
    BeginningCounts,
    /// A second `START` begins again.
    StartBeginsAgain,
    /// `STOP` clears the result.
    StopClears,
    /// The first measurement begins by itself.
    MeasuresFromTheReset,
}

/// The sensor behind the bus, in a chip of 20 °C.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub sensor: Thermometer,
    at_the_start: i32,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (START, |odd: &mut Odd| odd.sensor.left.take().is_some()),
            written: &[
                (0x520, 0xFFF),
                (0x524, 0xFFF),
                (0x528, 0xFFF),
                (0x52C, 0xFFF),
                (0x530, 0xFFF),
                (0x534, 0xFFF),
                (0x540, 0x3FFF),
                (0x544, 0x3FFF),
                (0x548, 0x3FFF),
                (0x54C, 0x3FFF),
                (0x550, 0x3FFF),
                (0x554, 0x3FFF),
                (0x560, 0xFF),
                (0x564, 0xFF),
                (0x568, 0xFF),
                (0x56C, 0xFF),
                (0x570, 0xFF),
            ],
            gaps: &[
                0x8, 0x7C, 0x104, 0x200, 0x300, 0x504, 0x50C, 0x51C, 0x538, 0x53C, 0x558, 0x55C,
                0x574, 0xFFC,
            ],
            read_only: &[(TEMP, u32::MAX)],
        };
        let mut sensor = Thermometer::new(80);
        if wrong == Some(Wrong::CurveIsZero) {
            (sensor.slopes, sensor.offsets, sensor.borders) = ([0; 6], [0; 6], [0; 5]);
        }
        if wrong == Some(Wrong::MeasuresFromTheReset) {
            sensor.start(START);
        }
        Self::new(
            Odd {
                sensor,
                at_the_start: 80,
                wrong,
            },
            shape,
            fault,
        )
    }
}

impl Odd {
    pub fn step(&mut self) {
        let it = &mut self.sensor;
        let left = it.left;
        match (self.wrong, left) {
            (Some(Wrong::EventComesFirst), Some(2)) => it.happen(DATARDY),
            (Some(Wrong::OneMicrosecondLess), Some(2)) => it.left = Some(1),
            _ => {}
        }
        let ends = it.left == Some(1);
        it.step();
        if !ends {
            return;
        }
        match self.wrong {
            Some(Wrong::GoesOn) => it.start(START),
            Some(Wrong::WholeDegrees) => it.result /= 4,
            Some(Wrong::SixteenBits) => it.result &= 0xFFFF,
            Some(Wrong::AddsTheOffset) => it.result += i32::from(it.offsets[0]) - 0x3FEF,
            Some(Wrong::OneQuarterMore) => it.result += 1,
            Some(Wrong::StaysInTheRange) => it.result = it.result.clamp(-160, 420),
            Some(Wrong::BeginningCounts) => it.result = self.at_the_start,
            _ => {}
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.sensor.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.sensor.signals()
    }

    fn start(&mut self, task: u32) {
        let it = &mut self.sensor;
        self.at_the_start = it.quarters;
        match (self.wrong, task) {
            (Some(Wrong::StopIsDeaf), STOP) => return,
            (Some(Wrong::StopClears), STOP) => it.result = 0,
            (Some(Wrong::StartBeginsAgain), START) => it.left = None,
            _ => {}
        }
        it.start(task);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        self.sensor.read(self.place(offset))
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.sensor.write(self.place(offset), data)
    }
}

impl Odd {
    fn place(&self, offset: u64) -> u64 {
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), A..=0x534) => offset + (B - A),
            (Some(Wrong::RegistersExchanged), B..=0x554) => offset - (B - A),
            _ => offset,
        }
    }
}
