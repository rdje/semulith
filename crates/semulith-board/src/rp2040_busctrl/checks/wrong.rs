//! Arbiters that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// Each counter stands after its selection.
    RegistersExchanged,
    /// Everybody is let through.
    AllAreGranted,
    /// All masters have the same priority.
    PriorityIsIgnored,
    /// The master with the lowest number comes first.
    LowestFirst,
    /// The DMA controller has the first turn.
    DmaFirst,
    /// There is one order of turns for all ports.
    PortsShareTheirTurns,
    /// The arbiters never know the priorities.
    AckStaysClear,
    /// They know them always.
    AckIsAlwaysSet,
    /// The memories are counted from `SRAM0` on.
    PortsInAnotherOrder,
    /// Every access counts as one that was delayed.
    EveryAccessIsContested,
    /// A counter goes round.
    CountersWrap,
    /// Only the bits are cleared that are written as 1.
    OnlyOnesClear,
    /// Only the first of the four places clears.
    AliasesDoNotClear,
    /// A selection without an event counts everything.
    SpareSelectionsCountAll,
    /// A new selection clears the counter.
    SelectionClears,
    /// After a reset the counters count the accesses to the peripherals.
    CountsFromTheStart,
}

/// The block behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    fabric: Fabric,
    wrong: Option<Wrong>,
}

const SHAPE: Shape = Shape {
    plain: (PERFSEL0, EVENTS),
    written: &[
        (BUS_PRIORITY, PRIORITIES),
        (PERFSEL0, EVENTS),
        (0x14, EVENTS),
        (0x1C, EVENTS),
        (PERFSEL3, EVENTS),
    ],
    gaps: &[0x28, 0x100, 0xFFC],
    read_only: &[(BUS_PRIORITY_ACK, u32::MAX)],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            fabric: Fabric::new(),
            wrong,
        };
        odd.is_reset();
        Self::new(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is_wrong(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn is_reset(&mut self) {
        match self.wrong {
            Some(Wrong::DmaFirst) => self.fabric.last = [1; 10],
            Some(Wrong::CountsFromTheStart) => self.fabric.selections = [1; 4],
            _ => {}
        }
    }

    pub fn reset(&mut self) {
        self.fabric.reset();
        self.is_reset();
    }

    pub fn advance(&mut self) {
        self.fabric.advance();
    }

    pub fn grant(&mut self, port: Target, wants: u32) -> u32 {
        let before = self.fabric.clone();
        let port = match (self.wrong, port) {
            (Some(Wrong::PortsInAnotherOrder), Target::Sram0) => Target::Sram5,
            (Some(Wrong::PortsInAnotherOrder), Target::Sram5) => Target::Sram0,
            _ => port,
        };
        match self.wrong {
            Some(Wrong::PriorityIsIgnored) => self.fabric.priority = 0,
            Some(Wrong::LowestFirst) => self.fabric.last = [3; 10],
            Some(Wrong::EveryAccessIsContested) => self.fabric.waiting = [0xF; 10],
            _ => {}
        }
        let granted = self.fabric.grant(port, wants);
        self.fabric.priority = before.priority;
        if self.is_wrong(Wrong::PortsShareTheirTurns) {
            self.fabric.last = [self.fabric.last[port as usize]; 10];
        }
        if granted != 0 {
            for n in 0..4 {
                let counter = &mut self.fabric.counters[n];
                match self.wrong {
                    Some(Wrong::CountersWrap) if before.counters[n] == MOST => *counter = 0,
                    Some(Wrong::SpareSelectionsCountAll) if before.selections[n] >= 20 => {
                        *counter += 1
                    }
                    _ => {}
                }
            }
        }
        if self.is_wrong(Wrong::AllAreGranted) {
            wants
        } else {
            granted
        }
    }

    fn place(&self, offset: u64) -> u64 {
        let is_pair = (PERFCTR0..=PERFSEL3).contains(&offset);
        offset
            ^ if is_pair && self.is_wrong(Wrong::RegistersExchanged) {
                4
            } else {
                0
            }
    }

    /// Bring a counter near its end.
    pub fn nearly_full(&mut self, counter: usize) {
        self.fabric.counters[counter] = MOST - 1;
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.fabric.read(self.place(offset))?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::AckStaysClear), BUS_PRIORITY_ACK) => 0,
            (Some(Wrong::AckIsAlwaysSet), BUS_PRIORITY_ACK) => 1,
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.fabric.counters;
        let offset = self.place(offset);
        let done = self.fabric.write(offset, change, data);
        let is_pair = (PERFCTR0..=PERFSEL3).contains(&offset);
        let (n, is_counter) = (
            (offset / 8).wrapping_sub(1) as usize,
            offset.is_multiple_of(8),
        );
        if !is_pair {
            return done;
        }
        match self.wrong {
            Some(Wrong::OnlyOnesClear) if is_counter => self.fabric.counters[n] = before[n] & !data,
            Some(Wrong::AliasesDoNotClear) if is_counter && change != Change::Write => {
                self.fabric.counters[n] = before[n];
            }
            Some(Wrong::SelectionClears) if !is_counter => self.fabric.counters[n] = 0,
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.fabric.strays()
    }
}
