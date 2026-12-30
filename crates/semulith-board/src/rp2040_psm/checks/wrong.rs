//! State machines that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A machine that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The registers that force are exchanged.
    RegistersExchanged,
    /// The bus fabric comes before the ROM and the memories.
    BusBeforeTheMemories,
    /// Every part comes at once.
    NobodyWaits,
    /// The ring oscillator is done though it is not stable.
    RoscIsDoneAtOnce,
    /// The crystal oscillator is not done.
    XoscIsNeverDone,
    /// Each step takes two cycles.
    StepsTakeTwo,
    /// The memories come after the ROM.
    MemoriesWaitForTheRom,
    /// `SIO` comes with the bus fabric.
    SioComesWithTheBus,
    /// The second processor stays in reset.
    SecondProcessorWaits,
    /// `DONE` has all bits.
    DoneIsEverything,
    /// The ring oscillator has to stay stable.
    StoppingItResets,
    /// `FRCE_OFF` does nothing.
    OffIsIgnored,
    /// A part takes no other one with it into reset.
    OthersStayOut,
    /// `FRCE_ON` does nothing.
    OnIsIgnored,
    /// A part that is forced both ways is out of reset.
    OnWins,
    /// A part waits for all that come earlier.
    WaitsForAll,
    /// The watchdog resets the parts that are selected, and no more.
    OnlyTheSelected,
    /// It resets all parts.
    WatchdogResetsAll,
    /// It clears the registers.
    WatchdogClears,
    /// Everything is out of reset from the beginning.
    StartsReady,
}

/// The machine behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    psm: Psm,
    wrong: Option<Wrong>,
    is_second: bool,
}

const SHAPE: Shape = Shape {
    plain: (WDSEL, PARTS),
    written: &[(FRCE_ON, PARTS), (FRCE_OFF, PARTS), (WDSEL, PARTS)],
    gaps: &[0x10, 0x100, 0xFFC],
    read_only: &[(DONE, u32::MAX)],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            psm: Psm::new(),
            wrong,
            is_second: false,
        };
        odd.is_reset();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Psm;
    fn deref(&self) -> &Psm {
        &self.psm
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Psm {
        &mut self.psm
    }
}

impl Odd {
    fn is_reset(&mut self) {
        if self.wrong == Some(Wrong::StartsReady) {
            self.psm.out = PARTS;
            self.psm.is_stable = true;
        }
    }

    pub fn reset(&mut self) {
        self.psm.reset();
        self.is_reset();
    }

    /// Let a cycle pass.
    pub fn cycle(&mut self, is_stable: bool) {
        let before = self.psm.clone();
        let is_stable = is_stable || self.wrong == Some(Wrong::RoscIsDoneAtOnce);
        self.is_second ^= true;
        if self.wrong == Some(Wrong::StepsTakeTwo) && self.is_second {
            return;
        }
        self.psm.advance(1, is_stable);
        let psm = &mut self.psm;
        let has_come = |part: u32| psm.out & part != 0 && before.out & part == 0;
        match self.wrong {
            Some(Wrong::BusBeforeTheMemories) if has_come(ROM) => {
                psm.out = psm.out & !(ROM | SRAMS) | BUSFABRIC;
            }
            Some(Wrong::NobodyWaits) if psm.is_stable => psm.out = PARTS & !psm.off,
            Some(Wrong::XoscIsNeverDone) => psm.out &= ROSC | XOSC,
            Some(Wrong::MemoriesWaitForTheRom) if has_come(ROM) => psm.out &= !SRAMS,
            Some(Wrong::SioComesWithTheBus) if has_come(BUSFABRIC) => psm.out |= SIO,
            Some(Wrong::SecondProcessorWaits) => psm.out &= !PROC1,
            Some(Wrong::StoppingItResets) if !is_stable => {
                psm.is_stable = false;
                psm.settle(false);
            }
            _ => {}
        }
    }

    pub fn fire(&mut self) {
        let before = self.psm.clone();
        self.psm.fire();
        let psm = &mut self.psm;
        match self.wrong {
            Some(Wrong::OnlyTheSelected) => psm.out = before.out & !psm.selected,
            Some(Wrong::WatchdogResetsAll) => psm.out = 0,
            Some(Wrong::WatchdogClears) => psm.selected = 0,
            _ => {}
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let offset = match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), FRCE_ON) => FRCE_OFF,
            (Some(Wrong::RegistersExchanged), FRCE_OFF) => FRCE_ON,
            _ => offset,
        };
        let word = self.psm.read(offset)?;
        let is_all = self.wrong == Some(Wrong::DoneIsEverything) && offset == DONE;
        Some(if is_all { PARTS } else { word })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.psm.clone();
        let done = self.psm.write(offset, change, data);
        let psm = &mut self.psm;
        match self.wrong {
            Some(Wrong::OffIsIgnored) if offset == FRCE_OFF => psm.out = before.out,
            Some(Wrong::OthersStayOut) if offset == FRCE_OFF => psm.out = before.out & !psm.off,
            Some(Wrong::OnIsIgnored) if offset == FRCE_ON => psm.out = before.out,
            Some(Wrong::OnWins) => psm.out |= psm.on,
            Some(Wrong::WaitsForAll) => {
                // what is forced on stands alone while a part before it is in reset
                let missing = STEPS.iter().position(|step| psm.out & step != *step);
                let later = STEPS[missing.unwrap_or(STEPS.len())..]
                    .iter()
                    .fold(0, |parts, step| parts | step);
                psm.out &= !later | psm.on;
            }
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.psm.strays()
    }
}
