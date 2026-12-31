//! PLLs that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A PLL that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The power and the factor are exchanged.
    RegistersExchanged,
    /// Only the first of the last two dividers divides.
    OneLastDivider,
    /// The lock is never seen.
    NeverLocked,
    /// The lock is seen at the second look.
    LocksLater,
    /// Any setting locks.
    AnySettingLocks,
    /// A divider of 0 divides by 1.
    NoDividerIsOne,
    /// A last divider of 0 divides by 1.
    NoLastDividerIsOne,
    /// It runs without power.
    RunsWithoutPower,
    /// The last dividers need no power.
    DividesWithoutPower,
    /// The modulator has to run.
    NeedsTheModulator,
    /// The bypass passes the reference on behind its divider.
    BypassIsDivided,
    /// The bypass needs the oscillator.
    BypassNeedsTheOscillator,
    /// The bypass works without any power.
    BypassNeedsNoPower,
    /// Without a reference it runs at a rate of its own.
    RunsWithoutReference,
    /// A lost lock is not noted.
    LossUnnoticed,
    /// The flag is set as long as there is no lock.
    SetWithoutALock,
    /// A PLL that a program powers down loses no lock.
    PowerDownIsNoLoss,
    /// Any write clears the flag.
    AnyWriteClears,
    /// `CS` has a flag of its own.
    TwoFlags,
    /// Only a write at the first place clears the flag.
    OnePlaceClears,
    /// An interrupt without the flag needs to be enabled.
    ForceIsMasked,
    /// It is powered up after a reset.
    StartsPowered,
}

const SHAPE: Shape = Shape {
    plain: (FBDIV_INT, 0xFFF),
    written: &[
        (CS, 0x13F),
        (PWR, 0x2D),
        (FBDIV_INT, 0xFFF),
        (PRIM, 0x7_7000),
        (INTE, 1),
        (INTF, 1),
    ],
    gaps: &[0x20, 0x24, 0x80, 0xFFC],
    read_only: &[(CS, 0x8000_0000), (INTS, 1)],
};

/// The PLL under examination: the model, or the model with one thing wrong.
pub struct Odd {
    pub pll: Pll,
    wrong: Option<Wrong>,
    looks: u32,
    flag_of_cs: bool,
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
            pll: Pll::new(),
            wrong,
            looks: 0,
            flag_of_cs: false,
        };
        odd.begins();
        Self(Bent::new(odd, SHAPE, fault))
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        if self.is(Wrong::StartsPowered) {
            self.pll.pwr = 0;
        }
        self.pll.has_lost = self.is(Wrong::SetWithoutALock);
    }

    pub fn set_reference(&mut self, hz: Option<u64>) {
        let before = self.pll.has_lost;
        self.pll.set_reference(hz);
        self.settles(before);
    }

    /// What a wrong PLL makes of its flag after something has happened. It was `before`.
    fn settles(&mut self, before: bool) {
        match self.wrong {
            Some(Wrong::LossUnnoticed) => self.pll.has_lost = false,
            Some(Wrong::SetWithoutALock) => self.pll.has_lost |= !self.pll.is_locked(),
            _ => {}
        }
        self.flag_of_cs |= self.pll.has_lost && !before;
    }

    /// Whether the PLL requests its interrupt.
    pub fn interrupt(&self) -> bool {
        if self.is(Wrong::ForceIsMasked) {
            return self.pll.enabled & (u32::from(self.pll.has_lost) | self.pll.forced) != 0;
        }
        self.pll.interrupt()
    }

    pub fn reset(&mut self) {
        self.pll.reset();
        self.begins();
    }

    /// The model, as it would be with the settings that a wrong PLL believes in.
    fn believed(&self) -> Pll {
        let mut pll = self.pll.clone();
        let divide = pll.cs & REFDIV;
        match self.wrong {
            Some(Wrong::NoDividerIsOne) if divide == 0 => pll.cs |= 1,
            Some(Wrong::NoLastDividerIsOne) => {
                for low in [12, 16] {
                    if pll.prim >> low & 7 == 0 {
                        pll.prim |= 1 << low;
                    }
                }
            }
            Some(Wrong::RunsWithoutPower) => pll.pwr &= !(PD | VCOPD),
            Some(Wrong::DividesWithoutPower) => pll.pwr &= !POSTDIVPD,
            Some(Wrong::NeedsTheModulator) if pll.pwr & DSMPD != 0 => pll.pwr |= PD,
            Some(Wrong::BypassNeedsTheOscillator) if pll.pwr & VCOPD != 0 => pll.pwr |= PD,
            Some(Wrong::BypassNeedsNoPower) if pll.cs & BYPASS != 0 => pll.pwr = 0,
            Some(Wrong::RunsWithoutReference) if pll.reference.is_none() => {
                pll.reference = Some(12 * MHZ);
            }
            Some(Wrong::OneLastDivider) => pll.prim = pll.prim & !(7 << 12) | 1 << 12,
            _ => {}
        }
        pll
    }

    pub fn is_locked(&self) -> bool {
        self.is(Wrong::AnySettingLocks) || self.believed().is_locked()
    }

    pub fn output(&self) -> Option<u64> {
        let pll = self.believed();
        let divide = u64::from(pll.cs & REFDIV);
        match self.wrong {
            Some(Wrong::BypassIsDivided) if pll.cs & BYPASS != 0 => Some(pll.output()? / divide),
            Some(Wrong::AnySettingLocks) => {
                let last = u64::from((pll.prim >> 16 & 7) * (pll.prim >> 12 & 7));
                Some(pll.reference? * u64::from(pll.fbdiv) / (divide * last))
            }
            _ => pll.output(),
        }
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            PWR | FBDIV_INT if self.is(Wrong::RegistersExchanged) => PWR + FBDIV_INT - offset,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let value = self.pll.read(self.place(offset))?;
        if offset == INTS {
            return Some(self.interrupt().into());
        }
        if offset != CS {
            return Some(value);
        }
        self.looks += 1;
        let is_locked = match self.wrong {
            None | Some(Wrong::Bus(_)) => return Some(value),
            Some(Wrong::TwoFlags) if self.flag_of_cs => return Some(value | LOCK_N),
            Some(Wrong::TwoFlags) => return Some(value & !LOCK_N),
            Some(Wrong::NeverLocked) => false,
            Some(Wrong::LocksLater) => self.looks > 1 && self.is_locked(),
            _ => self.is_locked(),
        };
        Some(value & !LOCK | if is_locked { LOCK } else { 0 })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        self.looks = 0;
        let before = self.pll.has_lost;
        self.pll.write(self.place(offset), change, data)?;
        match (offset, self.wrong) {
            (CS, Some(Wrong::TwoFlags)) => {
                self.flag_of_cs &= data & LOCK_N == 0;
                self.pll.has_lost |= before;
            }
            (PWR, Some(Wrong::PowerDownIsNoLoss)) => self.pll.has_lost = before,
            (CS | INTR, Some(Wrong::AnyWriteClears)) => self.pll.has_lost = false,
            (CS | INTR, Some(Wrong::OnePlaceClears)) if change != Change::Write => {
                self.pll.has_lost = before;
            }
            _ => {}
        }
        self.settles(before);
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.pll.strays()
    }
}
