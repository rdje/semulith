//! Reset controllers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A reset controller that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The first two registers are exchanged.
    RegistersExchanged,
    /// The bits stand for the parts in the reverse order.
    PartsReversed,
    /// A part is held while its bit is 0.
    HeldWhileClear,
    /// `RESET_DONE` says which parts are held.
    DoneMeansHeld,
    /// A part is out of reset at the second look.
    DoneLater,
    /// The watchdog resets every part.
    WatchdogResetsAll,
    /// The watchdog resets a part and lets it go at once.
    WatchdogLetsGo,
    /// The watchdog clears its own choice.
    WatchdogForgets,
    /// A power-up holds nothing.
    StartsFree,
}

const SHAPE: Shape = Shape {
    plain: (WDSEL, PARTS),
    written: &[(RESET, PARTS), (WDSEL, PARTS)],
    gaps: &[0xC, 0x10, 0x800, 0xFFC],
    read_only: &[(0x08, 0x1FFF_FFFF)],
};

/// The block under examination: the model, or the model with one thing wrong.
pub struct Odd {
    resets: Resets,
    wrong: Option<Wrong>,
    /// Loads of `RESET_DONE` since the last store.
    looks: u32,
}

/// The same behind the bus.
pub struct Port(Bent<Odd>);

impl Deref for Port {
    type Target = Bent<Odd>;
    fn deref(&self) -> &Bent<Odd> {
        &self.0
    }
}

impl DerefMut for Port {
    fn deref_mut(&mut self) -> &mut Bent<Odd> {
        &mut self.0
    }
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            resets: Resets::new(),
            wrong,
            looks: 0,
        };
        odd.starts();
        Self(Bent::new(odd, SHAPE, fault))
    }

    pub fn reset(&mut self) {
        self.block.resets.reset();
        self.block.starts();
    }

    pub fn is_held(&self, part: Part) -> bool {
        let resets = &self.block.resets;
        match self.block.wrong {
            Some(Wrong::PartsReversed) => resets.reset >> (28 - part as u8) & 1 != 0,
            Some(Wrong::HeldWhileClear) => !resets.is_held(part),
            _ => resets.is_held(part),
        }
    }

    /// The watchdog fires. The answer has a bit for each part that it reset.
    pub fn watchdog_fires(&mut self) -> u32 {
        let Odd { resets, wrong, .. } = &mut self.block;
        let before = resets.reset;
        if *wrong == Some(Wrong::WatchdogResetsAll) {
            resets.reset = PARTS;
        }
        resets.watchdog_fires();
        let put_back = resets.reset & !before;
        match wrong {
            Some(Wrong::WatchdogLetsGo) => resets.reset = before,
            Some(Wrong::WatchdogForgets) => resets.wdsel = 0,
            _ => {}
        }
        put_back
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn starts(&mut self) {
        if self.is(Wrong::StartsFree) {
            self.resets.reset = 0;
        }
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            RESET | WDSEL if self.is(Wrong::RegistersExchanged) => offset ^ WDSEL,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let value = self.resets.read(self.place(offset))?;
        if offset != RESET_DONE {
            return Some(value);
        }
        self.looks += 1;
        match self.wrong {
            Some(Wrong::DoneMeansHeld) => Some(!value & PARTS),
            Some(Wrong::DoneLater) if self.looks == 1 => Some(0),
            _ => Some(value),
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        self.looks = 0;
        self.resets.write(self.place(offset), change, data)
    }

    fn strays(&mut self) -> &mut u64 {
        self.resets.strays()
    }
}
