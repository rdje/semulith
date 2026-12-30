//! Banks of pins that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A bank that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The registers of the pins 8 and 9 are exchanged.
    RegistersExchanged,
    /// The functions 1 and 2 are exchanged.
    FunctionsExchanged,
    /// 31 is a function.
    NullIsSio,
    /// A number without a name is one.
    OthersAreSio,
    /// `OUTOVER` does nothing.
    OutoverIgnored,
    /// `OEOVER` does nothing.
    OeoverIgnored,
    /// `INOVER` does nothing.
    InoverIgnored,
    /// `STATUS` shows a signal after its change where it should show it before.
    BeforeIsAfter,
    /// The processors see a pin only if it has their function.
    NeedsTheFunction,
    /// Of several pins, the last one counts.
    LastPinWins,
    /// An input without a pin is high.
    NoneIsHigh,
    /// A level stays in `INTR`.
    LevelStays,
    /// An edge does not.
    EdgePasses,
    /// Any write clears an edge.
    ZeroClears,
    /// Only the first place clears it.
    OnePlaceClears,
    /// The second edge in a row is missed.
    SecondChangeMissed,
    /// `IRQOVER` does nothing.
    IrqoverIgnored,
    /// A new `IRQOVER` makes no edge.
    OverrideMakesNoEdge,
    /// The enables hold back a forced interrupt too.
    ForceIsMasked,
    /// What is enabled for processor 0 is enabled for all.
    EnablesShared,
    /// Only the first eight pins interrupt.
    OnlyTheFirstWord,
    /// The pins belong to the processors after a reset.
    StartsAsSio,
}

/// A bank behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    bank: Bank,
    wrong: Option<Wrong>,
    /// Every level that there has been.
    seen: [u32; WORDS],
}

const SHAPE: Shape = Shape {
    plain: (0x118, u32::MAX),
    written: &[
        (0x24, FIELDS),
        (0xEC, FIELDS),
        (0x10C, 0xFF_FFFF),
        (0x118, u32::MAX),
        (0x14C, 0xFF_FFFF),
    ],
    gaps: &[0x190, 0x400, 0xFFC],
    read_only: &[
        (0x00, u32::MAX),
        (0xF0, !EDGES),
        (0x120, u32::MAX),
        (0x18C, u32::MAX),
    ],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::of(Bank::user(), wrong)
    }

    pub fn of(bank: Bank, wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            bank,
            wrong,
            seen: [0; WORDS],
        };
        odd.begins();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Bank;
    fn deref(&self) -> &Bank {
        &self.bank
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Bank {
        &mut self.bank
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        if self.is(Wrong::StartsAsSio) {
            self.bank.pins.iter_mut().for_each(|pin| pin.ctrl = 5);
        }
    }

    pub fn reset(&mut self) {
        self.bank.reset();
        self.begins();
    }

    /// The field of the control registers that is ignored.
    fn ignored(&self) -> u32 {
        match self.wrong {
            Some(Wrong::OutoverIgnored) => 3 << OUTOVER,
            Some(Wrong::OeoverIgnored) => 3 << OEOVER,
            Some(Wrong::InoverIgnored) => 3 << INOVER,
            Some(Wrong::IrqoverIgnored) => 3 << IRQOVER,
            _ => 0,
        }
    }

    /// The bank as this copy sees it.
    fn view(&self) -> Bank {
        let mut bank = self.bank.clone();
        for pin in &mut bank.pins {
            pin.ctrl &= !self.ignored();
            let function = pin.ctrl & FUNCSEL;
            let instead = match (self.wrong, function) {
                (Some(Wrong::FunctionsExchanged), 1 | 2) => 3 - function,
                (Some(Wrong::NullIsSio), NULL) => 5,
                (Some(Wrong::OthersAreSio), 10..NULL) => 5,
                _ => function,
            };
            pin.ctrl = pin.ctrl & !FUNCSEL | instead;
        }
        bank
    }

    pub fn signal(&self, pin: usize) -> Option<Signal> {
        self.view().signal(pin)
    }

    pub fn drive(&mut self, does: impl Fn(usize, Signal) -> Drive) {
        let mut view = self.view();
        view.drive(does);
        for (pin, seen) in self.bank.pins.iter_mut().zip(view.pins) {
            pin.wants = seen.wants;
        }
    }

    pub fn output(&self, pin: usize) -> Drive {
        self.view().output(pin)
    }

    pub fn inputs(&self) -> u32 {
        let view = self.view();
        let has = |pin: &usize| matches!(view.signal(*pin), Some(Signal::Sio | Signal::Pio(_)));
        let mine = (0..view.pins.len())
            .filter(has)
            .fold(0, |bits, pin| bits | 1 << pin);
        view.inputs()
            & if self.is(Wrong::NeedsTheFunction) {
                mine
            } else {
                u32::MAX
            }
    }

    pub fn input(&self, signal: Signal) -> bool {
        let view = self.view();
        let last = (0..view.pins.len()).rfind(|pin| view.signal(*pin) == Some(signal));
        match (self.wrong, last) {
            (Some(Wrong::NoneIsHigh), None) => true,
            (Some(Wrong::LastPinWins), Some(pin)) => view.pins[pin].input(),
            _ => view.input(signal),
        }
    }

    pub fn set_pad(&mut self, pin: usize, level: bool) {
        let before = self.bank.pins[pin].edges;
        self.bank.set_pad(pin, level);
        if self.is(Wrong::SecondChangeMissed) && before != 0 {
            self.bank.pins[pin].edges = before;
        }
        for word in 0..self.bank.words() {
            self.seen[word] |= self.bank.raw(word) & !EDGES;
        }
    }

    pub fn interrupt(&self, to: To) -> bool {
        match self.wrong {
            Some(Wrong::OnlyTheFirstWord) => self.bank.pending(to as usize, 0) != 0,
            _ => self.bank.interrupt(to),
        }
    }

    fn place_of(&self, offset: u64) -> u64 {
        match offset {
            0x40..0x50 if self.is(Wrong::RegistersExchanged) => offset ^ 8,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let offset = self.place_of(offset);
        let value = self.bank.read(offset)?;
        if let Some(pin) = self.view().pins.get(offset as usize / 8) {
            return Some(match (offset % 8, self.wrong) {
                (CTRL, _) => value,
                (_, Some(Wrong::BeforeIsAfter)) => {
                    let after = value & (IRQTOPROC | INTOPERI | OETOPAD | OUTTOPAD);
                    let before = [
                        (IRQTOPROC, IRQFROMPAD),
                        (INTOPERI, INFROMPAD),
                        (OETOPAD, OEFROMPERI),
                        (OUTTOPAD, OUTFROMPERI),
                    ];
                    before.iter().fold(after, |word, (from, to)| {
                        word | if value & from != 0 { *to } else { 0 }
                    })
                }
                _ => pin.status(),
            });
        }
        let (kind, word) = self.bank.place(offset)?;
        let [enabled, forced] = self.bank.masks[kind.saturating_sub(1) / 3];
        Some(match (kind, self.wrong) {
            (0, Some(Wrong::LevelStays)) => value | self.seen[word],
            (0, Some(Wrong::EdgePasses)) => value & !EDGES,
            (0, Some(Wrong::IrqoverIgnored)) => self.view().raw(word) & !EDGES | value & EDGES,
            (3 | 6 | 9, Some(Wrong::ForceIsMasked)) => {
                (self.bank.raw(word) | forced[word]) & enabled[word]
            }
            _ => value,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let offset = self.place_of(offset);
        let before = self.bank.clone();
        self.bank.write(offset, change, data)?;
        let kind = self.bank.place(offset).map(|(kind, _)| kind);
        let keeps = match (kind, self.wrong) {
            (None, Some(Wrong::OverrideMakesNoEdge)) => true,
            (Some(0), Some(Wrong::OnePlaceClears)) => change != Change::Write,
            _ => false,
        };
        for (pin, before) in self.bank.pins.iter_mut().zip(before.pins) {
            if keeps {
                pin.edges = before.edges;
            }
            if kind == Some(0) && self.wrong == Some(Wrong::ZeroClears) {
                pin.edges = 0;
            }
        }
        if kind == Some(1) && self.is(Wrong::EnablesShared) {
            let enabled = self.bank.masks[0][0];
            (self.bank.masks[1][0], self.bank.masks[2][0]) = (enabled, enabled);
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.bank.strays()
    }
}
