//! Tick generators that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// Tick generators that break one obligation and are the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// `CTRL` and `CYCLES` of each group are exchanged.
    RegistersExchanged,
    /// The ticks of the two timers are exchanged.
    TimersExchanged,
    /// A tick takes a cycle more.
    TickIsOneLonger,
    /// A length that is written counts for every group.
    OneLengthForAll,
    /// The first tick comes with the first cycle.
    FirstTickAtOnce,
    /// `COUNT` has the cycles that have passed.
    CountsUp,
    /// `COUNT` still has a number when the ticks are stopped.
    CountStays,
    /// With 0 cycles a tick comes in each.
    ZeroIsOne,
    /// A new length counts from the next interval on.
    IntervalGoesOn,
    /// Each write to `CTRL` begins an interval.
    WriteBeginsAnew,
    /// `RUNNING` is `ENABLE`.
    RunningIsEnable,
    /// Every group is started after a power-up.
    StartsEnabled,
}

/// The block behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    ticks: Ticks,
    wrong: Option<Wrong>,
    /// What else a broken rule has to remember of each group.
    memory: [u32; 6],
}

const SHAPE: Shape = Shape {
    plain: (CYCLES, LONGEST),
    written: &[
        (0x0, ENABLE),
        (0x4, LONGEST),
        (0x3C, ENABLE),
        (0x40, LONGEST),
    ],
    gaps: &[0x48, 0x4C, 0x100, 0xFFC],
    read_only: &[(0x0, RUNNING), (0x8, LONGEST), (0x44, LONGEST)],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut ticks = Ticks::new();
        if wrong == Some(Wrong::StartsEnabled) {
            ticks
                .groups
                .iter_mut()
                .for_each(|group| group.is_enabled = true);
        }
        let odd = Odd {
            ticks,
            wrong,
            memory: [0; 6],
        };
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Ticks;
    fn deref(&self) -> &Ticks {
        &self.ticks
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Ticks {
        &mut self.ticks
    }
}

impl Odd {
    pub fn cycle(&mut self) -> Due {
        let before = self.ticks.clone();
        let Due(mut due) = self.ticks.cycle();
        match self.wrong {
            Some(Wrong::TimersExchanged) => {
                due = due & !0b1100 | (due & 0b0100) << 1 | (due & 0b1000) >> 1
            }
            Some(Wrong::ZeroIsOne) => {
                for (place, group) in before.groups.iter().enumerate() {
                    due |= u8::from(group.is_enabled && group.cycles == 0) << place;
                }
            }
            Some(Wrong::TickIsOneLonger) => {
                for (place, was) in before.groups.iter().enumerate() {
                    if due >> place & 1 == 0 {
                        continue;
                    }
                    self.memory[place] ^= 1;
                    if self.memory[place] == 1 {
                        self.ticks.groups[place] = *was;
                        due &= !(1 << place);
                    }
                }
            }
            _ => {}
        }
        Due(due)
    }

    fn place(&self, offset: u64) -> u64 {
        match offset % EACH {
            CTRL | CYCLES if self.wrong == Some(Wrong::RegistersExchanged) => {
                offset / EACH * EACH + (CYCLES - offset % EACH)
            }
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let value = self.ticks.read(self.place(offset))?;
        let group = self.ticks.groups[(offset / EACH) as usize];
        Some(match (self.wrong, offset % EACH) {
            (Some(Wrong::CountsUp), COUNT) if group.is_running() => group.cycles - value,
            (Some(Wrong::CountStays), COUNT) if !group.is_running() => {
                self.memory[(offset / EACH) as usize]
            }
            (Some(Wrong::RunningIsEnable), CTRL) if group.is_enabled => RUNNING | ENABLE,
            _ => value,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let place = (offset / EACH) as usize;
        let before = self.ticks.groups.get(place).copied();
        self.ticks.write(self.place(offset), change, data)?;
        let (before, now) = (before?, &mut self.ticks.groups[place]);
        match (self.wrong, offset % EACH) {
            (Some(Wrong::OneLengthForAll), CYCLES) => {
                let cycles = now.cycles;
                self.ticks.groups.iter_mut().for_each(|group| {
                    group.cycles = cycles;
                    group.begin();
                });
            }
            (Some(Wrong::FirstTickAtOnce), CTRL) if now.is_running() && !before.is_enabled => {
                now.left = 1
            }
            (Some(Wrong::CountStays), CTRL) if before.is_running() => {
                self.memory[place] = before.left
            }
            (Some(Wrong::IntervalGoesOn), CYCLES) if before.is_running() && now.is_running() => {
                now.left = before.left
            }
            (Some(Wrong::WriteBeginsAnew), CTRL) => now.begin(),
            _ => {}
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.ticks.strays()
    }
}
