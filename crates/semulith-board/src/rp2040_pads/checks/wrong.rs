//! Pads that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// Pads that break one obligation and are the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The first pad has the first register.
    RegistersExchanged,
    /// `OD` does nothing.
    OdIgnored,
    /// The chip sees what it drives, whatever the wire has.
    SeesWhatItDrives,
    /// An input that is switched off is high.
    OffIsHigh,
    /// A pull is stronger than a pad that drives.
    PullsWin,
    /// What is connected counts only if it drives.
    ResistorIgnored,
    /// A pull-up does nothing.
    PullUpMissing,
    /// A pull-down pulls up.
    PullDownIsUp,
    /// Both together pull up.
    KeeperPullsUp,
    /// A pad without anything is high.
    FloatsHigh,
    /// The chip wins.
    ChipWins,
    /// The strengths are 2, 4, 6 and 8 mA.
    StrengthIsLinear,
    /// Fast is slow.
    FastIsSlow,
    /// Hysteresis is off when it is on.
    HysteresisExchanged,
    /// 1 stands for 3.3 V.
    VoltageExchanged,
    /// No pad has a pull after a reset.
    StartsWithoutPulls,
}

/// The pads behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pads: Pads,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    plain: (0x10, FIELDS),
    written: &[(0x0, 1), (0x4, FIELDS), (0x7C, FIELDS), (0x80, FIELDS)],
    gaps: &[0x84, 0x100, 0xFFC],
    read_only: &[],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::of(Pads::user(), wrong)
    }

    pub fn of(pads: Pads, wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd { pads, wrong };
        odd.begins();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Pads;
    fn deref(&self) -> &Pads {
        &self.pads
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Pads {
        &mut self.pads
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        for pad in 0..self.pads.pads.len() {
            if self.is(Wrong::StartsWithoutPulls) {
                self.pads.pads[pad].control &= !(PUE | PDE);
            }
            self.bend(pad);
        }
    }

    pub fn reset(&mut self) {
        self.pads.reset();
        self.begins();
    }

    /// The level of a pad once more, by the broken rule.
    fn bend(&mut self, pad: usize) {
        let pad = &mut self.pads.pads[pad];
        let (up, down) = (pad.has(PUE), pad.has(PDE));
        let is_alone = pad.outside == Outside::Open && pad.driven().is_none();
        match self.wrong {
            Some(Wrong::OdIgnored) if pad.wants.is_enabled => pad.level = pad.wants.level,
            Some(Wrong::PullsWin) if up != down => pad.level = up,
            Some(Wrong::ResistorIgnored) if pad.outside == Outside::Pulled(!up) => pad.level = up,
            Some(Wrong::PullUpMissing) if is_alone && up && !down => pad.level = false,
            Some(Wrong::PullDownIsUp) if is_alone && down && !up => pad.level = true,
            Some(Wrong::KeeperPullsUp) if is_alone && down && up => pad.level = true,
            Some(Wrong::FloatsHigh) if is_alone && !down && !up => pad.level = true,
            Some(Wrong::ChipWins) => pad.level = pad.driven().unwrap_or(pad.level),
            _ => {}
        }
    }

    pub fn drive(&mut self, pad: usize, wants: Drive) {
        self.pads.drive(pad, wants);
        self.bend(pad);
    }

    pub fn connect(&mut self, pad: usize, outside: Outside) {
        self.pads.connect(pad, outside);
        self.bend(pad);
    }

    pub fn input(&self, pad: usize) -> bool {
        let one = &self.pads.pads[pad];
        match self.wrong {
            Some(Wrong::SeesWhatItDrives) => one.driven().unwrap_or(one.level),
            Some(Wrong::OffIsHigh) if !one.has(IE) => true,
            _ => self.pads.input(pad),
        }
    }

    pub fn strength(&self, pad: usize) -> u32 {
        match self.wrong {
            Some(Wrong::StrengthIsLinear) => 2 * (self.pads.pads[pad].control >> DRIVE & 3) + 2,
            _ => self.pads.strength(pad),
        }
    }

    pub fn is_fast(&self, pad: usize) -> bool {
        self.pads.is_fast(pad) != self.is(Wrong::FastIsSlow)
    }

    pub fn has_hysteresis(&self, pad: usize) -> bool {
        self.pads.has_hysteresis(pad) != self.is(Wrong::HysteresisExchanged)
    }

    pub fn is_for_1v8(&self) -> bool {
        self.pads.is_for_1v8() != self.is(Wrong::VoltageExchanged)
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            0x4 | 0x8 if self.is(Wrong::RegistersExchanged) => 0xC - offset,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        self.pads.read(self.place(offset))
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let offset = self.place(offset);
        self.pads.write(offset, change, data)?;
        if let Some(pad) = (offset / 4).checked_sub(1) {
            self.bend(pad as usize);
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.pads.strays()
    }
}
