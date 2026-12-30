//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `TWBR` and `TWAMR` are exchanged.
    RegistersExchanged,
    /// A one is low on SDA, and a zero is high.
    SendsTheOpposite,
    /// The port keeps the pins.
    NeverTakesThePins,
    /// TWPS does nothing.
    ScaleIsLeftOut,
    /// SCL is low for longer than it is high.
    LowIsLonger,
    /// Another rate begins a new half.
    RateChangesAtOnce,
    /// A master does not see that another one pulls SCL low.
    CountsFromItsOwnEdges,
    /// A master takes SCL for high when it lets it go.
    DoesNotWaitForTheWire,
    /// A START does not wait for a STOP.
    StartsOnABusyBus,
    /// A step of a START takes two cycles.
    StartIsShort,
    /// The bus is busy when TWEN becomes 1.
    WaitsForAStopFirst,
    /// Every START has the number 0x08.
    AgainIsTheFirst,
    /// A master makes a STOP before each START.
    StopsBeforeItStarts,
    /// Bit 0 of a byte comes first.
    LowestBitFirst,
    /// A no after an address counts as a yes.
    NobodyIsSomebody,
    /// A no after a byte counts as a yes.
    TheAnswerIsAlwaysYes,
    /// A master never says yes.
    TheMasterSaysNo,
    /// A master makes a STOP where the tables have no row.
    NoRowIsAStop,
    /// TWINT is 1 after a STOP.
    StopSetsTheFlag,
    /// TWSTA goes away with a STOP.
    StopForgetsTheStart,
    /// A master does not see that SDA is low.
    NeverLoses,
    /// A master that has lost does not look at the address.
    LoserDoesNotListen,
    /// A master that has lost still pulls SCL low.
    LoserKeepsTheClock,
    /// The own address is the one after that in `TWAR`.
    AnswersToTheNext,
    /// An address does not need TWEA.
    AlwaysAnswers,
    /// TWGCE does nothing.
    GeneralCallIsIgnored,
    /// A general call may be for reading.
    GeneralCallMayRead,
    /// A general call to the own address has the number 0x60.
    OwnAddressIsFirst,
    /// `TWAMR` does nothing.
    MaskIsIgnored,
    /// A byte after a general call has the number 0x80.
    GeneralIsAsOwn,
    /// A slave that said no goes on.
    StaysASlave,
    /// A slave does not see the end of a transfer.
    DoesNotSeeTheEnd,
    /// A slave goes on after a no.
    GivesAnotherByte,
    /// A slave does not mind that its byte was the last one.
    LastIsAsTheOthers,
    /// TWEA counts as it was when TWINT was cleared.
    EnableCountsEarly,
    /// SCL is not held.
    DoesNotHoldTheWire,
    /// A slave lets SCL go four cycles later.
    ReleasesLater,
    /// SDA changes three cycles later.
    DataComesLater,
    /// A zero clears TWINT too.
    ZeroClearsTheFlag,
    /// The interrupt does not need TWIE.
    AsksWithoutTwie,
    /// `TWSR` keeps its number.
    StatusStays,
    /// `TWSR` has its number together with TWINT.
    StatusIsThereAtOnce,
    /// `TWDR` can be written at any time.
    WritesAtAnyTime,
    /// `TWDR` keeps the byte of a master that has lost.
    LoserKeepsItsByte,
    /// Errors on the bus are not seen.
    ErrorsAreNotSeen,
    /// Errors in every transfer are seen.
    SeesTheErrorsOfOthers,
    /// TWSTO makes a STOP after an error.
    ErrorMakesAStop,
    /// TWINT stays after an error if TWSTO is 0.
    ErrorStaysWithoutStop,
    /// TWSTO does nothing in a slave.
    SlaveKeepsTheStop,
    /// TWEN counts when a byte is over.
    FinishesTheByte,
    /// TWINT does not change with TWEN.
    OffKeepsTheFlag,
    /// A reset does not change `TWBR`.
    RateSurvivesAReset,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken, on a bus with somebody else.
pub struct Odd {
    pub twi: Twi,
    wrong: Option<Wrong>,
    /// What the other one pulls low.
    pub other: Pulls,
    /// How often there was a START and a STOP on the wires.
    pub starts: u32,
    pub stops: u32,
    /// For so many cycles SCL is pulled low by mistake.
    late: u32,
    /// What SDA was in the last three cycles.
    old: [bool; 3],
    /// TWEA and `TWDR` when TWINT was cleared.
    answers: u8,
    byte: u8,
    /// The bits since the last START, up to nine.
    bits: u8,
}

const SHAPE: Shape = Shape {
    absent: &[(TWCR, 1 << 1), (TWSR, 1 << 2), (TWAMR, 1)],
    read_only: &[(TWCR, COLLISION), (TWSR, 0xF8)],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            twi: Twi::new(),
            wrong,
            other: Pulls::default(),
            starts: 0,
            stops: 0,
            late: 0,
            old: [false; 3],
            answers: 0,
            byte: 0,
            bits: 0,
        };
        Self::of(odd, SHAPE, fault)
    }
}

const fn kind(twi: &Twi) -> Option<Kind> {
    match twi.work {
        Work::Byte(frame) => Some(frame.kind),
        _ => None,
    }
}

const fn has_lost(twi: &Twi) -> bool {
    matches!(
        kind(twi),
        Some(Kind::Lost | Kind::Listen { has_lost: true })
    )
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn reset(&mut self) {
        let rate = self.twi.rate;
        self.twi.reset();
        if self.is(Wrong::RateSurvivesAReset) {
            self.twi.rate = rate;
        }
    }

    pub fn requests(&self) -> bool {
        self.twi.requests() || self.is(Wrong::AsksWithoutTwie) && self.twi.is_set
    }

    pub fn has_the_pins(&self) -> bool {
        self.twi.has_the_pins() && !self.is(Wrong::NeverTakesThePins)
    }

    /// What this chip pulls low.
    pub fn pulls(&self) -> Pulls {
        let mut pulls = self.twi.pulls();
        pulls.clock |= self.late > 0;
        match self.wrong {
            Some(Wrong::SendsTheOpposite) => {
                if let Work::Byte(Frame {
                    kind: Kind::Send | Kind::Call | Kind::Give,
                    bits: 0..=7,
                    ..
                }) = self.twi.work
                {
                    pulls.data = !pulls.data;
                }
            }
            Some(Wrong::DoesNotHoldTheWire) if self.twi.is_set => pulls.clock = false,
            Some(Wrong::DataComesLater) => pulls.data = self.old[2],
            _ => {}
        }
        pulls
    }

    /// The levels after the last cycle.
    pub fn lines(&self) -> Lines {
        let own = self.pulls();
        Lines {
            clock: !own.clock && !self.other.clock,
            data: !own.data && !self.other.data,
        }
    }

    pub fn cycle(&mut self) {
        let mut now = self.lines();
        let before = self.twi.clone();
        self.watch(now);
        self.bend_the_wires(&mut now);
        self.bend_the_store();
        self.bend_the_registers();
        self.old = [self.twi.pulls.data, self.old[0], self.old[1]];
        self.late = self.late.saturating_sub(1);
        self.twi.cycle(now);
        self.mend_the_registers(&before);
        self.bend_the_numbers(&before);
        self.bend_the_work(&before);
    }

    /// Count what happens on the wires.
    fn watch(&mut self, now: Lines) {
        let before = self.twi.seen;
        if before.clock && now.clock && before.data != now.data {
            if self.is(Wrong::SeesTheErrorsOfOthers) && self.twi.work == Work::Rest && self.bits > 1
            {
                (self.twi.is_set, self.twi.coming) = (true, Some(ERROR));
            }
            *(if now.data {
                &mut self.stops
            } else {
                &mut self.starts
            }) += 1;
            self.bits = 0;
        } else if !before.clock && now.clock {
            self.bits = self.bits % 9 + 1;
        }
    }

    fn bend_the_wires(&mut self, now: &mut Lines) {
        let twi = &self.twi;
        let lets_the_clock_go = twi.leads() && !twi.pulls.clock;
        match self.wrong {
            Some(Wrong::CountsFromItsOwnEdges) => now.clock |= lets_the_clock_go && twi.seen.clock,
            Some(Wrong::DoesNotWaitForTheWire) => now.clock |= lets_the_clock_go,
            Some(Wrong::NeverLoses)
                if matches!(kind(twi), Some(Kind::Call | Kind::Send)) && self.bits < 8 =>
            {
                now.data |= !twi.pulls.data;
            }
            _ => {}
        }
    }

    /// What is wrong about a store to `TWCR`.
    fn bend_the_store(&mut self) {
        let twi = &mut self.twi;
        let (leads, is_set) = (twi.leads(), twi.is_set);
        let is_in_a_byte = kind(twi).is_some() && !is_set;
        let Some((TWCR, data)) = &mut twi.written else {
            return;
        };
        if is_set && *data & FLAG != 0 {
            (self.answers, self.byte) = (*data & ANSWERS, twi.data);
        }
        match self.wrong {
            Some(Wrong::StopsBeforeItStarts) if leads && *data & START != 0 => *data |= STOP,
            Some(Wrong::NoRowIsAStop)
                if matches!(twi.status, 0x48 | 0x58) && *data & START == 0 =>
            {
                *data |= STOP
            }
            Some(Wrong::ZeroClearsTheFlag) => *data |= FLAG,
            Some(Wrong::ErrorStaysWithoutStop) if twi.status == ERROR && *data & STOP == 0 => {
                *data &= !FLAG
            }
            Some(Wrong::SlaveKeepsTheStop) if !leads => *data &= !STOP,
            Some(Wrong::FinishesTheByte) if is_in_a_byte && *data & ENABLE == 0 => {
                twi.written = None
            }
            _ => {}
        }
    }

    /// Another value in a register, for this cycle.
    fn bend_the_registers(&mut self) {
        let twi = &mut self.twi;
        let bits = if let Work::Byte(frame) = twi.work {
            frame.bits
        } else {
            0
        };
        match self.wrong {
            Some(Wrong::ScaleIsLeftOut) => twi.scale = 0,
            Some(Wrong::AnswersToTheNext) => twi.address = twi.address.wrapping_add(2),
            Some(Wrong::GeneralCallIsIgnored) => twi.address &= !GENERAL,
            Some(Wrong::MaskIsIgnored) => twi.mask = 0,
            Some(Wrong::TheMasterSaysNo) if kind(twi) == Some(Kind::Receive) => {
                twi.control &= !ANSWERS
            }
            Some(Wrong::AlwaysAnswers) if matches!(kind(twi), Some(Kind::Listen { .. })) => {
                twi.control |= ANSWERS
            }
            Some(Wrong::EnableCountsEarly) if matches!(kind(twi), Some(Kind::Take { .. })) => {
                twi.control = twi.control & !ANSWERS | self.answers;
            }
            Some(Wrong::GeneralCallMayRead) if twi.data == 1 && bits == 8 => twi.data = 0,
            Some(Wrong::StartsOnABusyBus) if twi.work == Work::Rest => twi.is_busy = false,
            Some(Wrong::StartIsShort) if matches!(twi.work, Work::Starting { .. }) => {
                twi.left = twi.left.min(2)
            }
            _ => {}
        }
    }

    /// The registers have their own values again, but for what a program has written.
    fn mend_the_registers(&mut self, before: &Twi) {
        let at = before.written.map(|(at, _)| at);
        let twi = &mut self.twi;
        match self.wrong {
            Some(Wrong::ScaleIsLeftOut) if at != Some(TWSR) => twi.scale = before.scale,
            Some(Wrong::AnswersToTheNext | Wrong::GeneralCallIsIgnored) if at != Some(TWAR) => {
                twi.address = before.address
            }
            Some(Wrong::MaskIsIgnored) if at != Some(TWAMR) => twi.mask = before.mask,
            Some(Wrong::TheMasterSaysNo | Wrong::AlwaysAnswers | Wrong::EnableCountsEarly)
                if at != Some(TWCR) =>
            {
                twi.control = twi.control & !ANSWERS | before.control & ANSWERS;
            }
            _ => {}
        }
    }

    /// Another number for the program.
    fn bend_the_numbers(&mut self, before: &Twi) {
        let twi = &mut self.twi;
        let is_own = twi.address & !twi.mask & 0xFE == 0;
        let coming = twi.coming.map(|status| match (self.wrong, status) {
            (Some(Wrong::AgainIsTheFirst), 0x10) => 0x08,
            (Some(Wrong::NobodyIsSomebody), 0x20 | 0x48) => status - 8,
            (Some(Wrong::TheAnswerIsAlwaysYes), 0x30) => 0x28,
            (Some(Wrong::OwnAddressIsFirst), 0x70) if is_own => 0x60,
            (Some(Wrong::GeneralIsAsOwn), 0x90) => 0x80,
            (Some(Wrong::LastIsAsTheOthers), 0xC8) => 0xB8,
            _ => status,
        });
        twi.coming = coming;
        match (self.wrong, coming) {
            (Some(Wrong::StatusIsThereAtOnce), Some(status)) => twi.status = status,
            (Some(Wrong::StatusStays), None) if before.is_set && !twi.is_set => {
                twi.status = before.status
            }
            (Some(Wrong::LoserKeepsItsByte), Some(LOST)) => twi.data = self.byte,
            (Some(Wrong::DoesNotSeeTheEnd), Some(ENDED))
            | (Some(Wrong::ErrorsAreNotSeen), Some(ERROR)) => {
                (twi.is_set, twi.coming, twi.pulls) = (false, None, Pulls::default());
            }
            (Some(Wrong::StaysASlave), Some(0x88)) => {
                twi.work = first(Kind::Take { is_general: false })
            }
            (Some(Wrong::GivesAnotherByte), Some(0xC0))
            | (Some(Wrong::LastIsAsTheOthers), Some(0xB8)) => {
                twi.work = first(Kind::Give);
            }
            _ => {}
        }
    }

    fn bend_the_work(&mut self, before: &Twi) {
        let twi = &mut self.twi;
        let is_stopped = before.work == Work::Stopping && twi.work == Work::Rest;
        let goes_on = before.is_set && !twi.is_set;
        let (was_low, is_low) = (before.pulls.clock, twi.pulls.clock);
        match (self.wrong, before.written) {
            (Some(Wrong::RateChangesAtOnce), Some((TWBR, _))) => twi.left = twi.half(),
            (Some(Wrong::WaitsForAStopFirst), Some((TWCR, _))) if !before.has(ENABLE) => {
                twi.is_busy = true
            }
            (Some(Wrong::WritesAtAnyTime), Some((TWDR, data))) => {
                (twi.data, twi.has_collided) = (data, false)
            }
            (Some(Wrong::SlaveKeepsTheStop), Some((TWCR, data))) if !before.leads() => {
                twi.control |= data & STOP
            }
            (Some(Wrong::OffKeepsTheFlag), Some((TWCR, data))) if data & ENABLE == 0 => {
                twi.is_set = before.is_set
            }
            (Some(Wrong::ErrorMakesAStop), Some((TWCR, data)))
                if before.status == ERROR && data & STOP != 0 =>
            {
                (twi.work, twi.left) = (Work::Stopping, twi.half());
                twi.pulls = Pulls {
                    clock: true,
                    data: true,
                };
            }
            (Some(Wrong::LowIsLonger), _) if !was_low && is_low && !twi.is_set => twi.left += 2,
            (Some(Wrong::LowIsLonger), _) if was_low && !is_low && twi.leads() => twi.left -= 2,
            (Some(Wrong::StopSetsTheFlag), _) if is_stopped => twi.is_set = true,
            (Some(Wrong::StopForgetsTheStart), _) if is_stopped => twi.control &= !START,
            (Some(Wrong::LoserDoesNotListen), _) => {
                if let Work::Byte(
                    frame @ Frame {
                        kind: Kind::Listen { has_lost: true },
                        ..
                    },
                ) = &mut twi.work
                {
                    frame.kind = Kind::Lost;
                }
            }
            (Some(Wrong::LoserKeepsTheClock), _)
                if has_lost(before) && before.seen.clock && !twi.seen.clock =>
            {
                self.late = 20
            }
            (Some(Wrong::ReleasesLater), _) if goes_on && !before.leads() => self.late = 4,
            _ => {}
        }
    }

    fn place(&self, at: u16) -> u16 {
        match at {
            TWBR if self.is(Wrong::RegistersExchanged) => TWAMR,
            TWAMR if self.is(Wrong::RegistersExchanged) => TWBR,
            _ => at,
        }
    }

    fn order(&self, at: u16, value: u8) -> u8 {
        if at == TWDR && self.is(Wrong::LowestBitFirst) {
            value.reverse_bits()
        } else {
            value
        }
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        self.twi
            .read(self.place(at))
            .map(|value| self.order(at, value))
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        self.twi.write(self.place(at), self.order(at, data), bits)?;
        self.cycle();
        Some(())
    }
}
