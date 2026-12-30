//! The serial port of the ATmega328P (data sheet, §20 and §21), unit `atmega328p-usart-lab-v0`: it sends and receives
//! characters of 5 to 9 bits, with a clock of its own on each side, with a common one, or as the master of an SPI bus.
//!
//! The owner says how the pins RXD and XCK stand, and lets each cycle of the clock pass with [`Usart::cycle`].
//! [`Usart::pins`] says what the port decides for its three pins.
//!
//! A character that is written waits in a buffer until the one before it has left. One that arrives goes to a buffer
//! for two, with its errors. A third one waits where it was received, and is lost when a fourth one begins.
//!
//! A store takes effect when its cycle ends, after what the port itself does there. A read of `UDR0` takes the
//! character out of the buffer at once.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `PHASE`: the clocks of the two directions come from one counter, which runs all the time. A frame begins with the
//!   next clock of the transmitter after its character was written.
//! - `LOAD`: a character for an idle transmitter leaves the buffer at once, so there is room for the next one all the
//!   time.
//! - `OFF-WRITE`: a character that is written while the transmitter is off waits until it is on.
//! - `SET-AND-CLEAR`: a frame that ends in the cycle in which TXC0 is cleared sets it again.
//! - `FIRST-LOW`: a line that is low when the receiver starts is no start bit. It has to be high first.
//! - `OVERRUN-WHEN`: the flag comes with the first character after the lost ones, and not while older ones are unread.
//! - `EMPTY-READ`: without a character in the buffer `UDR0`, RXB8 and the errors read 0.
//! - `CHANGE`: a frame on its way keeps its format, and another rate counts at once. Where the SPI mode begins or ends,
//!   nothing stays on its way.
//! - `RESERVED`: the character sizes 4 to 6 are 8 bits, parity mode 1 is none, and mode 2 is the asynchronous one.
//! - `CLOCK-RUNS`: as the master of a common clock the port lets it run all the time.
//! - `SPI-RESERVED`: in the SPI mode the bits that it has no use for keep what is written.
use crate::atmega328p_bus::{kept, left, Registers};
use std::collections::VecDeque;

// Where the registers are, among the data.
/// The Control and Status Register A.
pub const UCSR0A: u16 = 0xC0;
/// The Control and Status Register B.
pub const UCSR0B: u16 = 0xC1;
/// The Control and Status Register C.
pub const UCSR0C: u16 = 0xC2;
/// The low byte of the Baud Rate Register.
pub const UBRR0L: u16 = 0xC4;
/// Its high byte.
pub const UBRR0H: u16 = 0xC5;
/// The Data Register.
pub const UDR0: u16 = 0xC6;

// The flags in `UCSR0A`, which are the interrupts too.
/// RXC0: a character has come.
pub const RECEIVED: u8 = 1 << 7;
/// TXC0: everything has been sent.
pub const SENT: u8 = 1 << 6;
/// UDRE0: there is room for another byte.
pub const EMPTY: u8 = 1 << 5;
/// The errors of the next character.
const FRAME: u8 = 1 << 4;
const OVERRUN: u8 = 1 << 3;
const PARITY: u8 = 1 << 2;
/// U2X0 and MPCM0: eight samples for a bit in place of sixteen, and only frames with an address.
const DOUBLE: u8 = 1 << 1;
const ADDRESSES: u8 = 1;
/// In `UCSR0B`, whose upper three bits enable the interrupts: receiver, transmitter, a bit of the size, and the ninth
/// bits of what came and of what goes.
const RECEIVES: u8 = 1 << 4;
const SENDS: u8 = 1 << 3;
const LONG: u8 = 1 << 2;
const NINTH_IN: u8 = 1 << 1;
const NINTH_OUT: u8 = 1;
/// In `UCSR0C`: a second stop bit, and the edge of the common clock.
const TWO_STOPS: u8 = 1 << 3;
const POLARITY: u8 = 1;
/// The same register in the SPI mode: the lowest bit first, and when the data change.
const LOWEST_FIRST: u8 = 1 << 2;
const SPI_PHASE: u8 = 1 << 1;

/// How the pins stand that the port looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inputs {
    /// RXD.
    pub receive: bool,
    /// XCK.
    pub clock: bool,
    /// The bit of XCK in `DDRD`: the port gives the common clock, and does not get it.
    pub gives_clock: bool,
}

/// What the port decides for its pins (§14.3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pins {
    /// TXD is an output with this level.
    pub transmit: Option<bool>,
    /// RXD is an input.
    pub receives: bool,
    /// XCK has this level, if `DDRD` makes it an output.
    pub clock: Option<bool>,
}

/// UMSEL01 and UMSEL00.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Asynchronous,
    Synchronous,
    Spi,
}

/// What a frame consists of beside its start bit and the first stop bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Format {
    size: u32,
    /// With a parity bit, and whether that makes the number of ones odd.
    parity: Option<bool>,
    two_stops: bool,
}

/// A frame on its way out: its bits, the first one lowest, and how many are left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frame {
    bits: u16,
    left: u32,
}

/// A character in the buffer: its bits, and its errors as in `UCSR0A`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Character {
    bits: u16,
    errors: u8,
}

/// The receiver.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Receiver {
    /// How the line stood at the last sample.
    was_high: bool,
    /// The number of the sample in its bit, from 1 on. 0 is a line on which nothing has begun.
    sample: u32,
    /// How many of the three samples in the middle were high.
    votes: u32,
    /// The format of the frame that is being received, its bits so far, and their number.
    frame: Option<(Format, u16, u32)>,
    /// The buffer for two.
    buffer: VecDeque<Character>,
    /// The third character, where it was received.
    third: Option<Character>,
    /// Characters were lost since the last one that was kept.
    has_lost: bool,
}

impl Receiver {
    /// A new frame begins, and takes the place of a character that nobody could store.
    fn begin(&mut self, format: Format) {
        self.has_lost |= self.third.take().is_some();
        self.frame = Some((format, 0, 0));
    }

    /// A character is complete.
    fn keep(&mut self, mut character: Character) {
        if std::mem::take(&mut self.has_lost) {
            character.errors |= OVERRUN;
        }
        if self.buffer.len() < 2 {
            self.buffer.push_back(character);
        } else {
            self.third = Some(character);
        }
    }

    /// The program takes the next character.
    fn take(&mut self) -> Character {
        let character = self.buffer.pop_front().unwrap_or_default();
        self.buffer.extend(self.third.take());
        character
    }

    /// One more bit of a frame, if one is being received. Whether it was the last one.
    fn bit(&mut self, level: bool, only_addresses: bool) -> Option<bool> {
        let (format, bits, count) = self.frame.as_mut()?;
        *bits |= u16::from(level) << *count;
        *count += 1;
        let with_parity = format.size + u32::from(format.parity.is_some());
        if *count <= with_parity {
            return Some(false);
        }
        let (size, parity, bits) = (format.size, format.parity, *bits);
        self.frame = None;
        let data = bits & ((1 << size) - 1);
        let is_odd = (bits & ((1 << with_parity) - 1)).count_ones() % 2 != 0;
        let mut errors = if level { 0 } else { FRAME };
        if parity.is_some_and(|wants_odd| wants_odd != is_odd) {
            errors |= PARITY;
        }
        // The kind of a frame is in its ninth bit, or in the stop bit of a shorter one.
        let is_address = if size == 9 { data >> 8 != 0 } else { level };
        if is_address || !only_addresses {
            self.keep(Character { bits: data, errors });
        }
        Some(true)
    }

    /// What was on its way is given up.
    fn stop(&mut self) {
        (self.frame, self.sample, self.votes) = (None, 0, 0);
    }
}

/// The port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usart {
    /// U2X0 and MPCM0, `UCSR0B` without RXB8, `UCSR0C`, and `UBRR0`.
    status: u8,
    control: u8,
    format: u8,
    divisor: u16,
    /// TXC0.
    is_sent: bool,
    /// The store of this cycle.
    store: Option<(u16, u8, u8)>,
    /// The counter of the baud rate, and that of its clocks, which divides them further.
    down: u16,
    clocks: u8,
    /// The buffer of the transmitter, with the ninth bit.
    buffer: Option<u16>,
    frame: Option<Frame>,
    /// The transmitter has its pin.
    is_on: bool,
    /// The level at TXD.
    line: bool,
    receiver: Receiver,
    /// XCK in the last three cycles, the last one in bit 0.
    clock_was: u8,
    /// Half periods of the SPI clock since the transfer began.
    half: Option<u8>,
}

impl Default for Usart {
    fn default() -> Self {
        Self::new()
    }
}

impl Usart {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: 0,
            control: 0,
            format: 0b110,
            divisor: 0,
            is_sent: false,
            store: None,
            down: 0,
            clocks: 0,
            buffer: None,
            frame: None,
            is_on: false,
            line: true,
            receiver: Receiver::default(),
            clock_was: 0,
            half: None,
        }
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    const fn mode(&self) -> Mode {
        match self.format >> 6 {
            1 => Mode::Synchronous,
            3 => Mode::Spi,
            _ => Mode::Asynchronous,
        }
    }

    const fn frame_format(&self) -> Format {
        let code = self.format >> 1 & 0b11;
        let size = if self.control & LONG == 0 {
            code as u32 + 5
        } else if code == 3 {
            9
        } else {
            8
        };
        let parity = match self.format >> 4 & 0b11 {
            2 => Some(false),
            3 => Some(true),
            _ => None,
        };
        Format {
            size,
            parity,
            two_stops: self.format & TWO_STOPS != 0,
        }
    }

    const fn receives(&self) -> bool {
        self.control & RECEIVES != 0
    }

    /// Let one cycle of the clock pass, with the pins as they stand in it.
    pub fn cycle(&mut self, inputs: Inputs) {
        let was_sent = std::mem::take(&mut self.is_sent);
        let is_clock = self.down == 0;
        self.down = if is_clock {
            self.divisor
        } else {
            self.down - 1
        };
        if is_clock {
            self.clocks = (self.clocks + 1) % 16;
        }
        match self.mode() {
            Mode::Asynchronous => {
                if is_clock {
                    self.sample(inputs.receive);
                    if self.clocks.is_multiple_of(self.samples()) {
                        self.send();
                    }
                }
            }
            Mode::Synchronous => {
                let edge = if inputs.gives_clock {
                    is_clock.then_some(self.clocks & 1 != 0)
                } else {
                    let (now, before) = (self.clock_was >> 1 & 1, self.clock_was >> 2 & 1);
                    (now != before).then_some(now != 0)
                };
                match edge {
                    Some(is_rising) if is_rising != (self.format & POLARITY != 0) => {
                        self.send();
                    }
                    Some(_) => self.sample_once(inputs.receive),
                    None => {}
                }
            }
            Mode::Spi => {
                if is_clock {
                    self.transfer(inputs.receive);
                }
            }
        }
        self.clock_was = self.clock_was << 1 | u8::from(inputs.clock);
        let is_sent = std::mem::replace(&mut self.is_sent, was_sent);
        if let Some((at, data, bits)) = self.store.take() {
            self.land(at, data, bits);
        }
        self.is_sent |= is_sent;
        if self.control & SENDS != 0 {
            self.is_on = true;
        } else if self.buffer.is_none() && self.frame.is_none() {
            self.is_on = false;
        }
        if self.is_on && self.frame.is_none() {
            self.load();
        }
    }

    /// Samples of a bit, which is also what the transmitter divides the clock by.
    const fn samples(&self) -> u8 {
        if self.status & DOUBLE != 0 {
            8
        } else {
            16
        }
    }

    /// The next character goes from the buffer to the shift register, if there is one.
    fn load(&mut self) {
        let Some(character) = self.buffer.take() else {
            return;
        };
        self.frame = Some(if self.mode() == Mode::Spi {
            let byte = character as u8;
            let first_lowest = if self.format & LOWEST_FIRST != 0 {
                byte
            } else {
                byte.reverse_bits()
            };
            Frame {
                bits: first_lowest.into(),
                left: 8,
            }
        } else {
            let Format {
                size,
                parity,
                two_stops,
            } = self.frame_format();
            let data = character & ((1 << size) - 1);
            // The start bit, the data, the parity, and ones from there on.
            let (mut bits, mut left) = (data << 1, size + 1);
            if let Some(is_odd) = parity {
                bits |= u16::from((data.count_ones() % 2 != 0) != is_odd) << left;
                left += 1;
            }
            bits |= u16::MAX << left;
            Frame {
                bits,
                left: left + 1 + u32::from(two_stops),
            }
        });
    }

    /// A clock of the transmitter: the next bit goes to the line. Whether there was one.
    fn send(&mut self) -> bool {
        if self.frame.is_some_and(|frame| frame.left == 0) {
            // The last bit has had its time.
            self.frame = None;
            self.load();
            self.is_sent |= self.frame.is_none();
        }
        let Some(frame) = &mut self.frame else {
            self.line = true;
            return false;
        };
        self.line = frame.bits & 1 != 0;
        frame.bits >>= 1;
        frame.left -= 1;
        true
    }

    /// One of the samples that make a bit when each side has a clock of its own.
    fn sample(&mut self, level: bool) {
        if !self.receives() {
            return;
        }
        let was_high = std::mem::replace(&mut self.receiver.was_high, level);
        let samples = u32::from(self.samples());
        if self.receiver.sample == 0 {
            // The first low sample after a high one has the number 1.
            self.receiver.sample = u32::from(was_high && !level);
            return;
        }
        self.receiver.sample = self.receiver.sample % samples + 1;
        let middle = samples / 2 + 1;
        if self.receiver.sample.abs_diff(middle) <= 1 {
            self.receiver.votes += u32::from(level);
        }
        if self.receiver.sample == middle + 1 {
            let bit = std::mem::take(&mut self.receiver.votes) >= 2;
            let only_addresses = self.status & ADDRESSES != 0;
            let is_over = self.receiver.bit(bit, only_addresses).unwrap_or_else(|| {
                // This was the start bit, unless it is high.
                if !bit {
                    let format = self.frame_format();
                    self.receiver.begin(format);
                }
                bit
            });
            if is_over {
                self.receiver.sample = 0;
            }
        }
    }

    /// The one sample of a bit with a common clock.
    fn sample_once(&mut self, level: bool) {
        if !self.receives() {
            return;
        }
        let was_high = std::mem::replace(&mut self.receiver.was_high, level);
        let is_new = self
            .receiver
            .bit(level, self.status & ADDRESSES != 0)
            .is_none();
        if is_new && was_high && !level {
            let format = self.frame_format();
            self.receiver.begin(format);
        }
    }

    /// Half a period of the SPI clock is over. The even ones begin with new data, and with the odd ones a sample is taken.
    fn transfer(&mut self, level: bool) {
        let half = self.half.map_or(0, |half| (half + 1) % 16);
        if half & 1 == 0 {
            let goes_on = self.send();
            self.half = goes_on.then_some(half);
            if goes_on && half == 0 && self.receives() {
                // Only its bits are looked at.
                let format = self.frame_format();
                self.receiver.begin(format);
            }
            return;
        }
        self.half = Some(half);
        if let Some((_, bits, _)) = &mut self.receiver.frame {
            *bits |= u16::from(level) << (half / 2);
        }
        if let Some((_, bits, _)) = self.receiver.frame.take_if(|_| half == 15) {
            let byte = bits as u8;
            let bits = if self.format & LOWEST_FIRST != 0 {
                byte
            } else {
                byte.reverse_bits()
            };
            self.receiver.keep(Character {
                bits: bits.into(),
                errors: 0,
            });
        }
    }

    /// What the store of this cycle does.
    fn land(&mut self, at: u16, data: u8, bits: u8) {
        match at {
            UCSR0A => {
                self.status = kept(self.status, data, bits) & (DOUBLE | ADDRESSES);
                self.is_sent = left(u8::from(self.is_sent) << 6, data, bits) != 0;
            }
            UCSR0B => {
                self.control = kept(self.control, data, bits) & !NINTH_IN;
                if !self.receives() {
                    self.receiver = Receiver::default();
                }
            }
            UCSR0C => {
                let was_spi = self.mode() == Mode::Spi;
                self.format = kept(self.format, data, bits);
                if was_spi != (self.mode() == Mode::Spi) {
                    (self.half, self.frame) = (None, None);
                    self.receiver.stop();
                }
            }
            UBRR0H => {
                let upper = kept((self.divisor >> 8) as u8, data, bits) & 0b1111;
                self.divisor = u16::from(upper) << 8 | self.divisor & 0xFF;
            }
            UBRR0L => {
                self.divisor =
                    self.divisor & 0xF00 | u16::from(kept(self.divisor as u8, data, bits));
                self.down = self.divisor;
            }
            // A full buffer takes nothing.
            _ => {
                self.buffer
                    .get_or_insert(u16::from(self.control & NINTH_OUT) << 8 | u16::from(data));
            }
        }
    }

    /// The flags, set or not.
    fn flags(&self) -> u8 {
        let flag = |is_set, bit| if is_set { bit } else { 0 };
        flag(!self.receiver.buffer.is_empty(), RECEIVED)
            | flag(self.is_sent, SENT)
            | flag(self.buffer.is_none(), EMPTY)
    }

    /// Something is left to send: a character on its way, or one that waits.
    #[must_use]
    pub fn is_sending(&self) -> bool {
        self.buffer.is_some() || self.frame.is_some()
    }

    /// The interrupts that are asked for, with the bits of the flags.
    #[must_use]
    pub fn requests(&self) -> u8 {
        self.flags() & self.control
    }

    /// The processor has taken these interrupts. Only [`SENT`] goes away with that.
    pub fn taken(&mut self, interrupts: u8) {
        self.is_sent &= interrupts & SENT == 0;
    }

    /// What the port decides for its pins.
    #[must_use]
    pub fn pins(&self) -> Pins {
        let idle = self.format & POLARITY != 0;
        Pins {
            transmit: self.is_on.then_some(self.line),
            receives: self.receives(),
            clock: match self.mode() {
                Mode::Asynchronous => None,
                Mode::Synchronous => Some(self.clocks & 1 != 0),
                Mode::Spi => {
                    let phase = u8::from(self.format & SPI_PHASE != 0);
                    Some(idle != self.half.is_some_and(|half| half & 1 != phase))
                }
            },
        }
    }
}

impl Registers for Usart {
    fn read(&mut self, at: u16) -> Option<u8> {
        let next = self.receiver.buffer.front().copied().unwrap_or_default();
        Some(match at {
            UCSR0A => {
                self.flags()
                    | self.status
                    | if self.mode() == Mode::Spi {
                        0
                    } else {
                        next.errors
                    }
            }
            UCSR0B => self.control | if next.bits >> 8 != 0 { NINTH_IN } else { 0 },
            UCSR0C => self.format,
            UBRR0L => self.divisor as u8,
            UBRR0H => (self.divisor >> 8) as u8,
            UDR0 => self.receiver.take().bits as u8,
            _ => return None,
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let is_there = matches!(at, UCSR0A..=UCSR0C | UBRR0L..=UDR0);
        is_there.then(|| self.store = Some((at, data, bits)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
