//! Serial ports that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// A port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The two parts of the divisor are exchanged.
    RegistersExchanged,
    /// The divisor is its whole part.
    PartIsIgnored,
    /// A pulse comes with the cycle that is next to its multiple of the divisor.
    PulsesComeEarly,
    /// A divisor of 0 is 1.
    ZeroIsOne,
    /// A divisor counts as soon as it is written.
    DivisorCountsAtOnce,
    /// A new one counts in the middle of a character.
    DivisorCutsIn,
    /// It waits for the character that goes out alone.
    DivisorWaitsForOne,
    /// The highest bit goes out first.
    HighestBitFirst,
    /// Even is odd, and odd is even.
    ParityExchanged,
    /// A new format counts in the middle of a character.
    FormatCutsIn,
    /// The port sends though it is off.
    SendsWhileOff,
    /// A character begins a pulse later.
    StartsLate,
    /// A character is cut when the port is turned off.
    OffCutsOff,
    /// A queue has 16 places.
    SixteenPlaces,
    /// The queues are always there.
    KeepsItsQueues,
    /// A character without room takes the place of the last one.
    LastOneIsReplaced,
    /// The transmit queue stays when `FEN` is cleared.
    FlushKeepsAll,
    /// The receive queue does.
    FlushKeepsReceived,
    /// No break is sent.
    BreakIsIgnored,
    /// The queue goes on while a break is sent.
    BreakTakesCharacters,
    /// Each fall of the line is a start.
    EveryFallStarts,
    /// The sample in the middle decides alone.
    MiddleAlone,
    /// A character is there when its stop bit is over.
    WaitsForTheEnd,
    /// The port hears though it is off.
    HearsWhileOff,
    /// It forgets a character when it is turned off.
    OffForgets,
    /// An empty queue gives its last character again.
    LastOneAgain,
    /// No character has a parity error.
    ParityIsNotChecked,
    /// None has a framing error.
    FramingIsNotChecked,
    /// A line that is still low begins a character, but after a break.
    LowStartsAgain,
    /// It does so after a break too.
    BreakIsManyCharacters,
    /// A break has no other error.
    BreakIsAlone,
    /// A character without room takes the place of the last one that came in.
    OverrunReplaces,
    /// A framing error of a lost character interrupts.
    LostOnesInterrupt,
    /// `UARTRSR` has the errors of the character that is read next.
    StatusOfTheNext,
    /// It is cleared by ones.
    StatusNeedsOnes,
    /// With it goes what the next character is to tell.
    ClearsTheNextOverrun,
    /// The flags of the two directions are exchanged.
    FlagsExchanged,
    /// `BUSY` ends with the last data bit.
    IdleBeforeTheEnd,
    /// `CTS` is the level of the pin.
    CtsIsTheLevel,
    /// Nobody looks at the pin.
    CtsIsIgnored,
    /// The pin has the level of `RTS`.
    RtsIsTheLevel,
    /// It goes high when the queue is full.
    RtsAtTheEnd,
    /// Without the queues it stays low.
    RtsStaysLow,
    /// The two levels are exchanged.
    LevelsExchanged,
    /// A level without a meaning is the first one.
    ReservedLevelIsZero,
    /// A new level interrupts if the queue is above it.
    LevelInterrupts,
    /// The receive interrupt comes with the character after the level.
    InterruptIsOneLate,
    /// Each character above the level interrupts.
    EveryCharacterInterrupts,
    /// An empty transmit queue interrupts.
    EmptyInterrupts,
    /// A character that goes past the empty room does not.
    PassingIsQuiet,
    /// The time-out comes after 31 bits.
    TimeoutIsShort,
    /// It shows without its mask.
    TimeoutWithoutMask,
    /// A time-out that is over before its mask is set never shows.
    MaskHidesForEver,
    /// A read of a character begins a new period.
    ReadingBeginsAgain,
    /// The parity and the framing interrupt are exchanged.
    ErrorsExchanged,
    /// Only a fall of nUARTCTS interrupts.
    CtsFallsAlone,
    /// Every cause interrupts.
    MaskIsIgnored,
    /// A write to `UARTICR` clears all.
    ClearsAll,
    /// A read of it gives the causes.
    ClearReadsTheCauses,
    /// The three registers without an old value are written at their first place alone.
    OtherPlacesIgnored,
    /// `LBE` does nothing.
    LoopbackIsIgnored,
    /// While it is set the transmit pin stays high.
    LoopbackHidesThePin,
    /// The inputs of the modem signals are low.
    ModemInputsAreLow,
    /// The infrared mode takes the transmit pin.
    InfraredTakesTheLine,
    /// A single character is asked for at the level.
    ReceiveRequestAtTheLevel,
    /// A single one is wanted when the queue is empty.
    SendRequestWhenEmpty,
    /// A burst is not asked for at the level itself.
    BurstBeyondTheLevel,
    /// The port asks though it is off.
    AsksWhileOff,
    /// An error holds nothing.
    ErrorsDoNotHold,
    /// The block is an older one.
    AnOlderRevision,
    /// The port is on after a reset.
    ResetEnables,
}

/// The port behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    uart: Uart,
    wrong: Option<Wrong>,
    /// What else a broken rule has to remember.
    memory: u32,
    /// How many pulses it has to wait.
    wait: u32,
}

const SHAPE: Shape = Shape {
    plain: (UARTIBRD, 0xFFFF),
    written: &[
        (UARTILPR, 0xFF),
        (UARTIBRD, 0xFFFF),
        (UARTFBRD, 0x3F),
        (UARTLCR_H, 0xFF),
        (UARTCR, 0xFF87),
        (UARTIFLS, 0x3F),
        (UARTIMSC, 0x7FF),
        (UARTDMACR, 7),
    ],
    gaps: &[0x08, 0x14, 0x1C, 0x4C, 0x80, 0xFDC],
    read_only: &[
        (UARTFR, u32::MAX),
        (UARTRIS, u32::MAX),
        (UARTMIS, u32::MAX),
        (UARTPERIPHID0, u32::MAX),
        (UARTPCELLID3, u32::MAX),
    ],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            uart: Uart::new(),
            wrong,
            memory: 0,
            wait: 0,
        };
        odd.is_reset();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Uart;
    fn deref(&self) -> &Uart {
        &self.uart
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Uart {
        &mut self.uart
    }
}

impl Odd {
    fn is_reset(&mut self) {
        if self.wrong == Some(Wrong::ResetEnables) {
            self.uart.control |= UARTEN;
        }
    }

    pub fn reset(&mut self) {
        self.uart.reset();
        self.is_reset();
    }

    /// Let a cycle pass.
    pub fn cycle(&mut self) {
        let (control, line, rx) = (self.uart.control, self.uart.line, self.uart.rx);
        let mut before = self.uart.clone();
        match self.wrong {
            Some(Wrong::SendsWhileOff) => self.uart.control |= UARTEN | TXE,
            Some(Wrong::HearsWhileOff) => self.uart.control |= UARTEN | RXE,
            Some(Wrong::CtsIsIgnored) => self.uart.control &= !CTSEN,
            Some(Wrong::LoopbackIsIgnored) => self.uart.control &= !LBE,
            Some(Wrong::BreakTakesCharacters) if line & BRK != 0 => _ = self.uart.given.pop_front(),
            Some(Wrong::StartsLate) if self.wait > 0 => {
                self.uart.control &= !TXE;
                self.wait -= 1;
            }
            Some(Wrong::EveryFallStarts) => {
                if let Some(hearing) = &mut self.uart.hearing {
                    if hearing.pulses < MIDDLE_AFTER {
                        hearing.votes = 0;
                        self.uart.rx = false;
                    }
                }
            }
            Some(Wrong::MiddleAlone) => {
                if let Some(hearing) = &mut self.uart.hearing {
                    match hearing.pulses % BIT {
                        MIDDLE_BEFORE => hearing.votes = 0,
                        MIDDLE => hearing.votes *= 2,
                        _ => {}
                    }
                    before.hearing = Some(*hearing);
                }
            }
            _ => {}
        }
        self.uart.advance(1);
        if self.wrong == Some(Wrong::MiddleAlone) {
            // the sample behind the middle would only add to it
            if let (Some(old), Some(new)) = (before.hearing, &mut self.uart.hearing) {
                if old.pulses % BIT == MIDDLE && old.votes == 0 {
                    new.bits &= !(1 << (old.pulses / BIT));
                }
            }
        }
        (self.uart.control, self.uart.rx) = (control, rx);
        self.has_heard(&before);
    }

    /// The state after a pulse once more, by the broken rule.
    fn has_heard(&mut self, before: &Uart) {
        let level = self.uart.receive_level();
        let has_come = self.uart.taken.len() > before.taken.len();
        let is_lost = self.uart.has_overrun
            && self.uart.silence == 0
            && !has_come
            && before.hearing.is_some();
        let uart = &mut self.uart;
        match self.wrong {
            Some(Wrong::DivisorWaitsForOne) if uart.sending.is_none_or(|new| new.pulses <= 1) => {
                if let Some(divisor) = uart.next.take() {
                    uart.divisor = divisor;
                }
            }
            Some(Wrong::SixteenPlaces) if has_come && uart.taken.len() > 16 => {
                _ = uart.taken.pop_back()
            }
            Some(Wrong::WaitsForTheEnd) if has_come => {
                self.memory = uart.taken.pop_back().unwrap();
                self.wait = 7;
            }
            Some(Wrong::WaitsForTheEnd) if self.wait > 0 => {
                self.wait -= 1;
                if self.wait == 0 {
                    uart.taken.push_back(self.memory);
                }
            }
            Some(Wrong::LowStartsAgain)
                if uart.taken.back().is_none_or(|word| word & 0x400 == 0) =>
            {
                uart.needs_a_mark = false;
            }
            Some(Wrong::BreakIsManyCharacters) => uart.needs_a_mark = false,
            Some(Wrong::OverrunReplaces) if is_lost => {
                let bits = before.hearing.unwrap().bits >> 1;
                *uart.taken.back_mut().unwrap() = bits & 0xFF;
            }
            Some(Wrong::LostOnesInterrupt) if is_lost && !uart.rx => {
                uart.raised |= FE << ERRORS_IN_RIS
            }
            Some(Wrong::InterruptIsOneLate) if has_come && uart.taken.len() == level => {
                uart.raised &= !RX
            }
            Some(Wrong::InterruptIsOneLate) if has_come && uart.taken.len() == level + 1 => {
                uart.raised |= RX
            }
            Some(Wrong::EveryCharacterInterrupts) if has_come && uart.taken.len() > level => {
                uart.raised |= RX
            }
            Some(Wrong::TimeoutIsShort) if has_come => uart.silence = BIT,
            Some(Wrong::MaskHidesForEver) if uart.enabled & RT == 0 => uart.raised &= !RT,
            _ => {}
        }
    }

    pub fn set_cts(&mut self, level: bool) {
        let before = self.uart.raised;
        self.uart.set_cts(level);
        if self.wrong == Some(Wrong::CtsFallsAlone) && level {
            self.uart.raised = before;
        }
    }

    pub fn tx(&self) -> bool {
        let is_hidden = match self.wrong {
            Some(Wrong::LoopbackHidesThePin) => self.uart.control & LBE != 0,
            Some(Wrong::InfraredTakesTheLine) => self.uart.control & 2 != 0,
            _ => false,
        };
        self.uart.tx() || is_hidden
    }

    pub fn rts(&self) -> bool {
        let has_flow = self.uart.control & RTSEN != 0;
        let has_queues = self.uart.line & FEN != 0;
        match self.wrong {
            Some(Wrong::RtsIsTheLevel) if !has_flow => !self.uart.rts(),
            Some(Wrong::RtsAtTheEnd) if has_flow => self.uart.taken.len() == DEPTH,
            Some(Wrong::RtsStaysLow) if has_flow && !has_queues => false,
            _ => self.uart.rts(),
        }
    }

    pub fn is_requested(&self) -> bool {
        match self.wrong {
            Some(Wrong::MaskIsIgnored) => self.uart.raised != 0,
            _ => self.uart.is_requested(),
        }
    }

    pub fn requests(&self) -> Requests {
        let mut uart = self.uart.clone();
        let (given, taken) = (uart.given.len(), uart.taken.len());
        let (low, high) = (uart.transmit_level(), uart.receive_level());
        match self.wrong {
            Some(Wrong::AsksWhileOff) => uart.control |= UARTEN,
            Some(Wrong::ErrorsDoNotHold) => uart.dma &= !DMAONERR,
            _ => {}
        }
        let mut asks = uart.requests();
        match self.wrong {
            Some(Wrong::ReceiveRequestAtTheLevel) => asks.receive &= taken >= high,
            Some(Wrong::SendRequestWhenEmpty) => asks.transmit &= given == 0,
            Some(Wrong::BurstBeyondTheLevel) => {
                asks.receive_burst &= taken > high;
                asks.transmit_burst &= given < low;
            }
            _ => {}
        }
        asks
    }

    /// The level that a code of `UARTIFLS` stands for in a broken port.
    fn has_levels(&mut self) {
        let (send, receive) = (self.uart.levels & 7, self.uart.levels >> 3);
        let of = |code: u32| if code > 4 { 0 } else { code };
        self.memory = self.uart.levels;
        match self.wrong {
            Some(Wrong::LevelsExchanged) => self.uart.levels = send << 3 | receive,
            Some(Wrong::ReservedLevelIsZero) => self.uart.levels = of(receive) << 3 | of(send),
            Some(Wrong::LevelInterrupts) if self.uart.taken.len() >= self.uart.receive_level() => {
                self.uart.raised |= RX;
            }
            _ => {}
        }
    }

    /// A write to `UARTLCR_H` once more, by the broken rule.
    fn has_a_line(&mut self, before: &Uart) {
        let uart = &mut self.uart;
        match self.wrong {
            Some(Wrong::PartIsIgnored) => uart.divisor &= !(ONE - 1),
            Some(Wrong::PulsesComeEarly) => uart.phase = ONE / 2,
            Some(Wrong::ZeroIsOne) if uart.divisor < ONE => uart.divisor = ONE,
            Some(Wrong::DivisorCutsIn) => {
                if let Some(divisor) = uart.next.take() {
                    uart.divisor = divisor;
                }
            }
            Some(Wrong::ParityExchanged) if uart.line & PEN != 0 => uart.line ^= EPS,
            Some(Wrong::FormatCutsIn) => {
                let format = Format::of(uart.line);
                if let Some(sending) = &mut uart.sending {
                    sending.count = format.bits(0).1;
                }
                if let Some(hearing) = &mut uart.hearing {
                    hearing.format = format;
                }
            }
            Some(Wrong::KeepsItsQueues) => uart.line |= FEN,
            Some(Wrong::FlushKeepsAll) => uart.given.clone_from(&before.given),
            Some(Wrong::FlushKeepsReceived) => uart.taken.clone_from(&before.taken),
            Some(Wrong::BreakIsIgnored) => uart.line &= !BRK,
            _ => {}
        }
    }

    /// The same of a character that was given.
    fn has_a_character(&mut self, before: &Uart, data: u32) {
        let is_free = before.sending.is_none() && before.given.is_empty();
        let uart = &mut self.uart;
        match self.wrong {
            Some(Wrong::StartsLate) if is_free => self.wait = 1,
            Some(Wrong::SixteenPlaces) if uart.given.len() > 16 => _ = uart.given.pop_back(),
            Some(Wrong::LastOneIsReplaced) if uart.lost > before.lost => {
                *uart.given.back_mut().unwrap() = data as u8;
            }
            Some(Wrong::PassingIsQuiet) if uart.line & FEN == 0 && is_free => {
                uart.raised = before.raised
            }
            _ => {}
        }
    }

    /// The same of what a program has turned off.
    fn has_a_control(&mut self) {
        let off = !self.uart.control;
        match self.wrong {
            Some(Wrong::OffCutsOff) if off & (UARTEN | TXE) != 0 => self.uart.sending = None,
            Some(Wrong::OffForgets) if off & (UARTEN | RXE) != 0 => self.uart.hearing = None,
            _ => {}
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let is_empty = self.uart.taken.is_empty();
        let next = self
            .uart
            .taken
            .front()
            .map_or(0, |word| word >> ERRORS_IN_DR & 7);
        let word = self.uart.read(offset)?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), UARTIBRD) => self.uart.part,
            (Some(Wrong::RegistersExchanged), UARTFBRD) => self.uart.whole,
            (Some(Wrong::LastOneAgain), UARTDR) if is_empty => self.memory,
            (Some(Wrong::LastOneAgain), UARTDR) => {
                self.memory = word;
                word
            }
            (Some(Wrong::ParityIsNotChecked), UARTDR) => word & !0x200,
            (Some(Wrong::FramingIsNotChecked), UARTDR) => word & !0x100,
            (Some(Wrong::BreakIsAlone), UARTDR) if word & 0x400 != 0 => word & !0x300,
            (Some(Wrong::ReadingBeginsAgain), UARTDR) => {
                self.uart.silence = 0;
                word
            }
            (Some(Wrong::StatusOfTheNext), UARTRSR) => word & OE | next,
            (Some(Wrong::FlagsExchanged), UARTFR) => {
                let flag = |bit: u32, to: u32| if word & bit != 0 { to } else { 0 };
                word & !0xF0
                    | flag(TXFE, RXFE)
                    | flag(RXFE, TXFE)
                    | flag(TXFF, RXFF)
                    | flag(RXFF, TXFF)
            }
            (Some(Wrong::IdleBeforeTheEnd), UARTFR) => {
                let is_ending = |sending: Sending| sending.pulses > (sending.count - 1) * BIT;
                let is_over =
                    self.uart.given.is_empty() && self.uart.sending.is_some_and(is_ending);
                if is_over {
                    word & !BUSY
                } else {
                    word
                }
            }
            (Some(Wrong::CtsIsTheLevel), UARTFR) => word ^ CTS,
            (Some(Wrong::LoopbackIsIgnored), UARTFR) => word & !CTS | u32::from(!self.uart.cts),
            (Some(Wrong::ModemInputsAreLow), UARTFR) => word | 0x106,
            (Some(Wrong::LevelsExchanged | Wrong::ReservedLevelIsZero), UARTIFLS) => self.memory,
            (Some(Wrong::EmptyInterrupts), UARTRIS) if self.uart.given.is_empty() => word | TX,
            (Some(Wrong::TimeoutWithoutMask), UARTRIS) => self.uart.raised,
            (Some(Wrong::ErrorsExchanged), UARTRIS) => {
                let (framing, parity) = (word >> 7 & 1, word >> 8 & 1);
                word & !0x180 | framing << 8 | parity << 7
            }
            (Some(Wrong::MaskIsIgnored), UARTMIS) => self.uart.raised,
            (Some(Wrong::ClearReadsTheCauses), UARTICR) => self.uart.raised,
            (Some(Wrong::AnOlderRevision), 0xFE8) => 0x24,
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.uart.clone();
        let mut data = data;
        if self.wrong == Some(Wrong::HighestBitFirst) && offset == UARTDR {
            data = u32::from((data as u8).reverse_bits()) >> (3 - (self.uart.line >> WLEN & 3));
        }
        let done = self.uart.write(offset, change, data);
        match offset {
            UARTLCR_H => self.has_a_line(&before),
            UARTDR => self.has_a_character(&before, data),
            UARTCR => self.has_a_control(),
            UARTIFLS => self.has_levels(),
            _ => {}
        }
        let has_no_old_value = [UARTDR, UARTRSR, UARTICR].contains(&offset);
        match (self.wrong, offset) {
            (Some(Wrong::DivisorCountsAtOnce), UARTIBRD | UARTFBRD) => {
                self.uart.divisor = u64::from(self.uart.whole) * ONE + u64::from(self.uart.part);
            }
            (Some(Wrong::StatusNeedsOnes), UARTRSR) => self.uart.errors = before.errors & !data,
            (Some(Wrong::ClearsTheNextOverrun), UARTRSR) => self.uart.has_overrun = false,
            (Some(Wrong::ClearsAll), UARTICR) => self.uart.raised = 0,
            (Some(Wrong::OtherPlacesIgnored), _) if has_no_old_value && change != Change::Write => {
                self.uart = before;
            }
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.uart.strays()
    }
}
