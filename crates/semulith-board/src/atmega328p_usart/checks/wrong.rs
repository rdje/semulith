//! Serial ports that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `UBRR0L` and `UBRR0H` are exchanged.
    RegistersExchanged,
    /// The highest bit goes first.
    HighestFirst,
    /// Every character has 8 bits.
    AlwaysEightBits,
    /// Even and odd parity are exchanged.
    ParitiesExchanged,
    /// There is never a second stop bit.
    OneStopBit,
    /// The rate is divided by what is in `UBRR0`, and not by one more.
    DividesByTheRegister,
    /// U2X0 does nothing.
    NeverDoubles,
    /// A new rate waits for the end of the old count.
    WaitsForTheOldCount,
    /// A frame begins with the next clock of the baud rate.
    BeginsAtOnce,
    /// The line rests for a bit between two frames.
    Pauses,
    /// The buffer is full until the start bit begins.
    LeavesWithTheStartBit,
    /// A character that is written to a full buffer takes the place of the one there.
    TakesAnotherWhenFull,
    /// TXC0 is set when the last character leaves the buffer.
    SentWithTheBuffer,
    /// Clearing TXC0 wins over a frame that ends.
    ClearingWins,
    /// TXC0 stays when its interrupt is taken.
    TakingLeavesTheFlag,
    /// The transmitter stops in the middle of a frame.
    StopsAtOnce,
    /// A character that is written while the transmitter is off is lost.
    LosesWhatIsWrittenWhileOff,
    /// The ninth bit is taken when the character leaves the buffer.
    TakesTheNinthBitLater,
    /// Every low sample begins a frame.
    TakesEverySpike,
    /// One sample decides.
    TakesTheMiddleSample,
    /// The next start bit is looked for after the whole stop bit.
    HearsAWholeStopBit,
    /// A line that is low when the receiver starts is a start bit.
    TakesALowLine,
    /// FE0 reads 0.
    HasNoFrameErrors,
    /// UPE0 reads 0.
    HasNoParityErrors,
    /// The receiver waits for the second stop bit too.
    WaitsForTwoStops,
    /// The buffer has room for one character.
    HoldsOneCharacter,
    /// A third character is lost at once.
    LosesTheThird,
    /// DOR0 reads 0.
    SaysNothingOfALoss,
    /// DOR0 is set while older characters are unread.
    SaysItAtOnce,
    /// An empty buffer reads as the last character.
    ReadsTheLastOne,
    /// RXB80 reads 0.
    ForgetsTheNinthBit,
    /// The buffer stays when the receiver is switched off.
    KeepsTheBuffer,
    /// MPCM0 does nothing.
    HearsEverything,
    /// A frame on its way takes a new format.
    ChangesAFrame,
    /// Mode 2 has no clock.
    ReservedModeStops,
    /// The common clock has half the rate.
    HalvesTheCommonRate,
    /// UCPOL0 has the opposite meaning.
    EdgesExchanged,
    /// The clock from outside is seen a cycle earlier.
    SeesTheClockEarly,
    /// The common clock runs while a frame is sent only.
    ClockStopsWhenIdle,
    /// TXD belongs to the port.
    LeavesThePin,
    /// UDORD0 has the opposite meaning.
    OrdersExchanged,
    /// UCPHA0 has the opposite meaning.
    PhasesExchanged,
    /// DOR0 is there in the SPI mode too.
    SpiHasErrors,
    /// The receiver alone makes a clock.
    ReceiverMakesAClock,
    /// In the SPI mode the bits without a use read 0.
    SpiClearsTheRest,
    /// A reset leaves the format as it is.
    KeepsTheFormat,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub port: Usart,
    wrong: Option<Wrong>,
    /// No bit of the frame has been sent.
    is_fresh: bool,
    /// Clocks of the baud rate for which the receiver does not listen.
    is_deaf: u8,
    /// The last character that was read.
    last: u8,
    is_second: bool,
    /// XCK in the last cycles.
    history: u8,
}

const SHAPE: Shape = Shape {
    absent: &[(UBRR0H, 0xF0)],
    read_only: &[
        (UCSR0A, RECEIVED | EMPTY | FRAME | OVERRUN | PARITY),
        (UCSR0B, NINTH_IN),
    ],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            port: Usart::new(),
            wrong,
            is_fresh: false,
            is_deaf: 0,
            last: 0,
            is_second: false,
            history: 0,
        };
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// Let one cycle pass.
    pub fn cycle(&mut self, mut inputs: Inputs) {
        let was = self.port.clone();
        let port = &mut self.port;
        let mode = port.mode();
        match self.wrong {
            Some(Wrong::ReservedModeStops) if port.format >> 6 == 2 && port.store.is_none() => {
                return
            }
            Some(Wrong::HalvesTheCommonRate)
                if mode != Mode::Asynchronous && port.store.is_none() =>
            {
                self.is_second = !self.is_second;
                if self.is_second {
                    return;
                }
            }
            Some(Wrong::Pauses) if was.frame.is_some_and(|frame| frame.left == 0) => {
                port.buffer = None
            }
            Some(Wrong::HearsAWholeStopBit | Wrong::WaitsForTwoStops) if self.is_deaf > 0 => {
                inputs.receive = true;
                self.is_deaf -= u8::from(was.down == 0);
            }
            Some(Wrong::SeesTheClockEarly) => {
                self.history = self.history << 1 | u8::from(inputs.clock);
                port.clock_was = self.history;
            }
            Some(Wrong::ReceiverMakesAClock)
                if mode == Mode::Spi && port.receives() && !port.is_on =>
            {
                port.buffer = Some(0xFF);
                port.is_on = true;
            }
            _ => {}
        }
        port.cycle(inputs);
        let begins = port.frame.is_some() && was.frame.is_none();
        self.is_fresh = begins || self.is_fresh && port.frame == was.frame;
        let stops = was.control & !port.control;
        let starts = port.control & !was.control;
        let middle = u32::from(port.samples()) / 2 + 1;
        match self.wrong {
            Some(Wrong::Pauses) if was.frame.is_some_and(|frame| frame.left == 0) => {
                if port.frame.is_none() && was.buffer.is_some() {
                    port.is_sent = was.is_sent;
                    port.frame = None;
                    port.buffer = was.buffer;
                    port.is_on = true;
                } else if port.buffer.is_none() {
                    port.buffer = was.buffer;
                }
            }
            Some(Wrong::WaitsForTheOldCount) if matches!(was.store, Some((UBRR0L, ..))) => {
                port.down = if was.down == 0 {
                    was.divisor
                } else {
                    was.down - 1
                };
            }
            Some(Wrong::BeginsAtOnce) if begins => port.clocks = 15,
            Some(Wrong::SentWithTheBuffer) if begins => port.is_sent = true,
            Some(Wrong::ClearingWins) if matches!(was.store, Some((UCSR0A, data, _)) if data & SENT != 0) => {
                port.is_sent = false
            }
            Some(Wrong::StopsAtOnce) if stops & SENDS != 0 => {
                (port.frame, port.buffer) = (None, None);
                (port.is_on, port.line) = (false, true);
            }
            Some(Wrong::TakesTheNinthBitLater) => {
                let ninth = u16::from(port.control & NINTH_OUT) << 8;
                port.buffer = port.buffer.map(|character| character & 0xFF | ninth);
            }
            Some(Wrong::TakesEverySpike) if port.receiver.frame.is_none() => {
                port.receiver.votes = 0
            }
            Some(Wrong::TakesTheMiddleSample) if port.receiver.sample == middle => {
                port.receiver.votes = if port.receiver.was_high { 2 } else { 0 };
            }
            Some(Wrong::HearsAWholeStopBit)
                if was.receiver.frame.is_some() && port.receiver.frame.is_none() =>
            {
                self.is_deaf = port.samples() / 2 - 2;
            }
            Some(Wrong::WaitsForTwoStops)
                if port.format & TWO_STOPS != 0
                    && was.receiver.frame.is_some()
                    && port.receiver.frame.is_none() =>
            {
                self.is_deaf = port.samples() * 3 / 2 - 2;
            }
            Some(Wrong::TakesALowLine) if starts & RECEIVES != 0 => port.receiver.was_high = true,
            Some(Wrong::HoldsOneCharacter) if port.receiver.buffer.len() == 2 => {
                port.receiver.third = port.receiver.buffer.pop_back();
            }
            Some(Wrong::LosesTheThird) => {
                port.receiver.has_lost |= port.receiver.third.take().is_some()
            }
            Some(Wrong::KeepsTheBuffer) if stops & RECEIVES != 0 => {
                port.receiver.buffer = was.receiver.buffer
            }
            Some(Wrong::ChangesAFrame) => {
                let now = port.frame_format();
                if let Some((format, ..)) = &mut port.receiver.frame {
                    *format = now;
                }
            }
            _ => {}
        }
    }

    pub fn requests(&self) -> u8 {
        self.port.requests()
    }

    pub fn taken(&mut self, interrupts: u8) {
        if !self.is(Wrong::TakingLeavesTheFlag) {
            self.port.taken(interrupts);
        }
    }

    pub fn pins(&self) -> Pins {
        let pins = self.port.pins();
        match self.wrong {
            Some(Wrong::LeavesThePin) => Pins {
                transmit: None,
                ..pins
            },
            Some(Wrong::ClockStopsWhenIdle)
                if self.port.mode() == Mode::Synchronous && self.port.frame.is_none() =>
            {
                Pins {
                    clock: Some(false),
                    ..pins
                }
            }
            _ => pins,
        }
    }

    pub fn reset(&mut self) {
        let format = self.port.format;
        self.port.reset();
        if self.is(Wrong::KeepsTheFormat) {
            self.port.format = format;
        }
    }

    /// The register that this address reaches.
    fn place(&self, at: u16) -> u16 {
        match (self.wrong, at) {
            (Some(Wrong::RegistersExchanged), UBRR0L) => UBRR0H,
            (Some(Wrong::RegistersExchanged), UBRR0H) => UBRR0L,
            _ => at,
        }
    }
}

impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let is_spi = self.port.mode() == Mode::Spi;
        let receiver = &self.port.receiver;
        let is_empty = receiver.buffer.is_empty();
        let errors = receiver.buffer.front().map_or(0, |next| next.errors);
        let was_lost = receiver.has_lost
            || receiver
                .buffer
                .iter()
                .any(|character| character.errors & OVERRUN != 0);
        let value = self.port.read(self.place(at))?;
        Some(match (self.wrong, at) {
            (Some(Wrong::LeavesWithTheStartBit), UCSR0A) if self.is_fresh => value & !EMPTY,
            (Some(Wrong::HasNoFrameErrors), UCSR0A) => value & !FRAME,
            (Some(Wrong::HasNoParityErrors), UCSR0A) => value & !PARITY,
            (Some(Wrong::SaysNothingOfALoss), UCSR0A) => value & !OVERRUN,
            (Some(Wrong::SaysItAtOnce), UCSR0A) if was_lost => value | OVERRUN,
            (Some(Wrong::SpiHasErrors), UCSR0A) if is_spi => value | errors,
            (Some(Wrong::SpiClearsTheRest), UCSR0A) if is_spi => value & !(DOUBLE | ADDRESSES),
            (Some(Wrong::ForgetsTheNinthBit), UCSR0B) => value & !NINTH_IN,
            (Some(Wrong::ReadsTheLastOne), UDR0) if is_empty => self.last,
            (_, UDR0) => {
                self.last = value;
                value
            }
            _ => value,
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let is_spi = data >> 6 == 3;
        let Format { size, .. } = self.port.frame_format();
        let data = match (self.wrong, at) {
            (Some(Wrong::HighestFirst), UDR0) if size < 9 => data.reverse_bits() >> (8 - size),
            (Some(Wrong::AlwaysEightBits), UCSR0C) if !is_spi => data | 0b110,
            (Some(Wrong::ParitiesExchanged), UCSR0C) if data & 1 << 5 != 0 && !is_spi => {
                data ^ 1 << 4
            }
            (Some(Wrong::OneStopBit), UCSR0C) => data & !TWO_STOPS,
            (Some(Wrong::DividesByTheRegister), UBRR0L) => data.saturating_sub(1),
            (Some(Wrong::NeverDoubles), UCSR0A) => data & !DOUBLE,
            (Some(Wrong::HearsEverything), UCSR0A) => data & !ADDRESSES,
            (Some(Wrong::EdgesExchanged), UCSR0C) if !is_spi => data ^ POLARITY,
            (Some(Wrong::OrdersExchanged), UCSR0C) if is_spi => data ^ LOWEST_FIRST,
            (Some(Wrong::PhasesExchanged), UCSR0C) if is_spi => data ^ SPI_PHASE,
            _ => data,
        };
        if at == UDR0 {
            match self.wrong {
                Some(Wrong::TakesAnotherWhenFull) => self.port.buffer = None,
                Some(Wrong::LosesWhatIsWrittenWhileOff) if self.port.control & SENDS == 0 => {
                    return Some(())
                }
                _ => {}
            }
        }
        self.port.write(self.place(at), data, bits)
    }
}
