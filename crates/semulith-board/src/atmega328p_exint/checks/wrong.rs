//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `EICRA` and `PCICR` are exchanged.
    RegistersExchanged,
    /// A high level asks.
    HighAsks,
    /// A low level sets the flag.
    LevelsSetTheFlag,
    /// 01 waits for a rising edge.
    AnyIsRising,
    /// 10 takes every change.
    FallingIsAny,
    /// 11 waits for a falling edge.
    RisingIsFalling,
    /// An edge counts once two samples agree.
    NeedsALongerPulse,
    /// What is over before the clock samples it counts too.
    SeesShortPulses,
    /// The flag of a line needs a cycle more.
    EdgesComeLate,
    /// `EIMSK` does nothing.
    LinesNeedNoEnable,
    /// A line that is off sets no flag.
    ForgetsWhatIsOff,
    /// A zero clears a flag.
    ZerosClear,
    /// A flag stays when its interrupt is taken.
    TakingLeavesTheFlag,
    /// A flag that is cleared stays clear for the cycle.
    ClearingWins,
    /// A write to `EICRA` sets the flags of the lines with edges.
    SwitchingSetsTheFlag,
    /// The first group and the third are exchanged.
    GroupsExchanged,
    /// A pin that goes low is no change.
    OnlyRisingPins,
    /// Every pin is watched.
    MasksDoNothing,
    /// `PCICR` does nothing.
    GroupsNeedNoEnable,
    /// The flag of a group is set with the first edge of the clock.
    ChangesComeAtOnce,
    /// Only a flag wakes the chip.
    NeedsAClockToWake,
    /// A low level asks until it is taken.
    RemembersTheLevel,
    /// No edge on a line wakes the chip.
    EdgesWakeNobody,
    /// Nor does a change that the clock has seen.
    HalfwayIsLost,
    /// The masks survive a reset.
    KeepsTheMasks,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
#[derive(Default)]
pub struct Odd {
    pub block: ExternalInterrupts,
    wrong: Option<Wrong>,
    /// Lines and groups, as the wrong blocks remember them: with a pulse, with an edge a cycle ago, cleared in this
    /// cycle, and low once.
    pulses: (u8, u8),
    earlier: u8,
    cleared: (u8, u8),
    was_low: u8,
}

const SHAPE: Shape = Shape {
    absent: &[
        (EICRA, 0xF0),
        (EIMSK, 0xFC),
        (EIFR, 0xFC),
        (PCICR, 0xF8),
        (PCIFR, 0xF8),
        (PCMSK0 + 1, 0x80),
    ],
    read_only: &[],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            wrong,
            ..Odd::default()
        };
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn connect(&mut self, mut pins: Pins) {
        if self.is(Wrong::GroupsExchanged) {
            pins.groups.swap(0, 2);
        }
        self.block.connect(pins);
        self.pulses.0 |= self.block.moved();
        self.pulses.1 |= self.block.differing();
        self.was_low |= self.block.low() & self.block.lines_on;
    }

    /// The lines that have moved, as this block has it.
    fn moved(&mut self) -> u8 {
        let wrong = self.wrong;
        let moved = self.block.lines(|sense, before, now| match (sense, wrong) {
            (1, Some(Wrong::AnyIsRising)) => before < now,
            (2, Some(Wrong::FallingIsAny)) => before != now,
            (3, Some(Wrong::RisingIsFalling)) => before > now,
            (1, _) => before != now,
            (2, _) => before > now,
            (3, _) => before < now,
            _ => false,
        });
        let earlier = std::mem::replace(&mut self.earlier, moved);
        match wrong {
            Some(Wrong::EdgesComeLate) => earlier,
            Some(Wrong::NeedsALongerPulse) => {
                earlier & !(self.block.pins.lines ^ self.block.sampled.lines)
            }
            Some(Wrong::ForgetsWhatIsOff) => moved & self.block.lines_on,
            Some(Wrong::SeesShortPulses) => moved | self.pulses.0,
            _ => moved,
        }
    }

    /// Let one cycle pass.
    pub fn cycle(&mut self) {
        let (flags, moved) = (self.block.line_flags, self.moved());
        let masks = self.block.masks;
        if self.is(Wrong::MasksDoNothing) {
            self.block.masks = PINS;
        }
        if self.is(Wrong::OnlyRisingPins) {
            for (sampled, now) in self
                .block
                .sampled
                .groups
                .iter_mut()
                .zip(self.block.pins.groups)
            {
                *sampled &= now;
            }
        }
        self.block.cycle();
        self.block.masks = masks;
        self.block.line_flags = flags | moved;
        match self.wrong {
            Some(Wrong::SeesShortPulses) => self.block.changed |= self.pulses.1,
            Some(Wrong::ChangesComeAtOnce) => self.block.group_flags |= self.block.changed,
            Some(Wrong::ClearingWins) => {
                self.block.line_flags &= !self.cleared.0;
                self.block.group_flags &= !self.cleared.1;
            }
            _ => {}
        }
        (self.pulses, self.cleared) = ((0, 0), (0, 0));
    }

    pub fn requests(&self) -> u8 {
        let mut block = self.block.clone();
        match self.wrong {
            Some(Wrong::LinesNeedNoEnable) => block.lines_on = 0b11,
            Some(Wrong::GroupsNeedNoEnable) => block.groups_on = 0b111,
            Some(Wrong::HighAsks) => block.pins.lines = !block.pins.lines,
            Some(Wrong::RemembersTheLevel) => return block.requests() | self.was_low,
            _ => {}
        }
        block.requests()
    }

    pub fn wakes(&self) -> u8 {
        let mut block = self.block.clone();
        match self.wrong {
            Some(Wrong::NeedsAClockToWake) => {
                return block.enabled(block.line_flags, block.group_flags)
            }
            Some(Wrong::EdgesWakeNobody) => block.sampled.lines = block.pins.lines,
            Some(Wrong::HalfwayIsLost) => (block.changed, block.settled) = (0, 0),
            _ => {}
        }
        block.wakes()
    }

    pub fn taken(&mut self, interrupts: u8) {
        self.was_low &= !interrupts;
        self.cleared = (interrupts & 0b11, interrupts >> LINES);
        if !self.is(Wrong::TakingLeavesTheFlag) {
            self.block.taken(interrupts);
        }
    }

    pub fn reset(&mut self) {
        let masks = self.block.masks;
        self.block.reset();
        if self.is(Wrong::KeepsTheMasks) {
            self.block.masks = masks;
        }
    }

    /// The register that this address reaches.
    fn exchanged(&self, at: u16) -> u16 {
        match (self.wrong, at) {
            (Some(Wrong::RegistersExchanged), EICRA) => PCICR,
            (Some(Wrong::RegistersExchanged), PCICR) => EICRA,
            _ => at,
        }
    }
}

impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let value = self.block.read(self.exchanged(at));
        match (self.wrong, at) {
            (Some(Wrong::LevelsSetTheFlag), EIFR) => value.map(|flags| flags | self.block.low()),
            _ => value,
        }
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let data = match (self.wrong, at) {
            (Some(Wrong::ZerosClear), EIFR | PCIFR) => !data,
            _ => data,
        };
        match at {
            EIFR => self.cleared.0 = data & bits,
            PCIFR => self.cleared.1 = data & bits,
            _ => {}
        }
        self.block.write(self.exchanged(at), data, bits)?;
        if self.is(Wrong::SwitchingSetsTheFlag) && at == EICRA {
            self.block.line_flags |= !self.block.watched_for_a_level() & 0b11;
        }
        Some(())
    }
}
