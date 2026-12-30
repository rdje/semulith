//! A serial port of the nRF52833 (product specification, §6.32), unit `nrf52833-uarte-lab-v0`. It fetches what it sends from
//! the memory and stores there what it receives, without the processor.
//!
//! The model works on levels. [`Port::tx`] and [`Port::rts`] are what it gives its two outputs, and [`Port::set_rx`] and
//! [`Port::set_cts`] tell it those of its inputs. [`Port::outputs`] and [`Port::inputs`] say at which pins of the chip they
//! are. [`Port::advance`] lets cycles of 16 MHz pass.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes, but those of the four registers for the pins keep what is written.
//! - `SWITCH-OTHER`: with any other value than 8 in `ENABLE` the port is off.
//! - `SWITCH-TASKS`: a task does nothing while the port is off.
//! - `SWITCH-BUSY`: a port that is turned off stops at once and without an event, and its queue is empty.
//! - `PINS-WHEN`: another pin counts at once.
//! - `PINS-NONE`: without a pin RXD is 1, and CTS is 0, so nothing arrives and nothing waits.
//! - `BAUD`: a bit takes 2^32 / `BAUDRATE` cycles, without the remainder. This gives every actual rate of the table.
//! - `BAUD-OTHER`: every value of `BAUDRATE` follows the same rule, and 0 is like 1.
//! - `CHANGE`: a byte that is on its way keeps its format and its speed.
//! - `PARITY-OTHER`: only 7 adds a bit.
//! - `START-TIME`: a start takes 16 cycles, the typical microsecond. The registers of a buffer to be sent are read at its beginning, and
//!   those of a buffer to be filled at its end.
//! - `AMOUNT-WHEN`: `AMOUNT` changes with `ENDTX` or `ENDRX`.
//! - `EMPTY`: a buffer of no bytes ends as soon as it has started.
//! - `FETCH-WHEN`: the first byte is read from the memory when the start begins, and every other one when its first bit goes on the line.
//! - `SEND-AGAIN`, `RECEIVE-AGAIN`: a second start while a buffer is in use does nothing.
//! - `CTS-FIRST`: if CTS is 1 when flow control is turned on, `NCTS` happens.
//! - `STOP-BYTE`: the byte that is being sent is sent to its end.
//! - `RTS-OFF`: without flow control RTS is 0.
//! - `SAMPLE`: each bit is read in its middle, and in the middle of the first stop bit the byte is there.
//! - `LINE-LOW`: a byte begins when RXD falls. A 0 that is over in the middle of the first bit is none.
//! - `QUEUE-SIZE`: six bytes.
//! - `RTS-AGAIN`: RTS is 0 again when the queue is empty.
//! - `STOP-START`: a start after `STOPRX` begins a buffer, and the receiver stops all the same.
//! - `FLUSH-WHEN`: `FLUSHRX` does nothing while the receiver runs. `FLUSH-EVENT`: it gives no `RXSTARTED`.
//! - `LOST-READY`: a byte that is not kept gives no `RXDRDY`.
//! - `SECOND-STOP`: the second stop bit is not looked at.
//! - `OUTSIDE`: as [`crate::nrf52_dma`] says.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};
use crate::nrf52_dma::{Buffer, Ram};
use crate::nrf52_line::{Ear, Format, Heard, Sending, FLOW, ODD, OVERRUN, PARITY, TWO_STOPS};
use crate::nrf52_line::{BREAK, FRAMING, WRONG_PARITY};

/// The task that starts the receiver, or gives it the next buffer.
pub const STARTRX: u32 = 0;
/// That stops the receiver.
pub const STOPRX: u32 = 1;
/// That sends a buffer.
pub const STARTTX: u32 = 2;
/// That stops the transmitter.
pub const STOPTX: u32 = 3;
/// That empties the queue of a receiver that has stopped.
pub const FLUSHRX: u32 = 11;

/// The event of CTS that becomes 0.
pub const CTS: u32 = 0;
/// Of CTS that becomes 1.
pub const NCTS: u32 = 1;
/// Of a byte that has arrived.
pub const RXDRDY: u32 = 2;
/// Of a buffer that the receiver is done with.
pub const ENDRX: u32 = 4;
/// Of a byte that has been sent.
pub const TXDRDY: u32 = 7;
/// Of a buffer that has been sent.
pub const ENDTX: u32 = 8;
/// Of an error on the line.
pub const ERROR: u32 = 9;
/// Of a receiver that has stopped.
pub const RXTO: u32 = 17;
/// Of a buffer with which the receiver begins.
pub const RXSTARTED: u32 = 19;
/// Of one with which the transmitter begins.
pub const TXSTARTED: u32 = 20;
/// Of a transmitter that has stopped.
pub const TXSTOPPED: u32 = 22;

/// Offset of the errors that have happened.
pub const ERRORSRC: u64 = 0x480;
/// Of the switch of the port.
pub const ENABLE: u64 = 0x500;
/// Of the pin for RTS. Those for TXD, CTS and RXD follow.
pub const PSEL: u64 = 0x508;
/// Of the speed.
pub const BAUDRATE: u64 = 0x524;
/// Of the address of the buffer for what is received. Its size and the number of bytes follow.
pub const RXD_PTR: u64 = 0x534;
/// Of that for what is sent.
pub const TXD_PTR: u64 = 0x544;
/// Of the format.
pub const CONFIG: u64 = 0x56C;

/// The value of `ENABLE` for this port. The older one at the same address has another.
const ON: u32 = 8;
/// Which of the four registers for pins is whose.
const RTS_PIN: usize = 0;
const TXD_PIN: usize = 1;
const CTS_PIN: usize = 2;
const RXD_PIN: usize = 3;

/// Cycles from a start until a buffer is in use.
const START: u64 = 16;
/// The bytes that fit into the queue of the receiver.
const QUEUE: usize = 6;
/// With as much room as this RTS is 1.
const RESERVE: usize = 4;

/// What the transmitter does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sender {
    Rests,
    /// It begins with a buffer in so many cycles.
    Starts(u64),
    /// It has a byte to send, and CTS is 1.
    Waits,
    /// A byte is on its way.
    Sends(Sending),
}

/// Whether the receiver listens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Listens {
    No,
    Yes,
    /// It has been stopped, and does so for as many cycles more.
    For(u64),
}

/// A serial port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    signals: Signals,
    enable: u32,
    errors: u32,
    /// `PSEL`: RTS, TXD, CTS and RXD.
    pins: [u32; 4],
    baud: u32,
    config: u32,

    sender: Sender,
    outgoing: Buffer,
    /// The first byte of the buffer, from the beginning of the start until it goes on the line.
    first: Option<u8>,
    /// The transmitter stops after the byte that is on its way.
    ends: bool,

    listens: Listens,
    incoming: Buffer,
    /// Cycles until the receiver begins with a buffer.
    starts: Option<u64>,
    /// The queue is to be emptied.
    flushes: bool,
    queue: [u8; QUEUE],
    waiting: usize,
    /// The queue has been too full for RTS, and not empty since.
    is_crowded: bool,
    ear: Ear,

    rx: bool,
    cts: bool,
    /// The level of CTS of which programs know.
    seen: bool,
}

impl Default for Port {
    fn default() -> Self {
        Self::new()
    }
}

impl Port {
    /// The port after a reset, with both of its inputs 1.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            signals: Signals::new(),
            enable: 0,
            errors: 0,
            pins: [u32::MAX; 4],
            baud: 0x0400_0000,
            config: 0,
            sender: Sender::Rests,
            outgoing: Buffer::new(),
            first: None,
            ends: false,
            listens: Listens::No,
            incoming: Buffer::new(),
            starts: None,
            flushes: false,
            queue: [0; QUEUE],
            waiting: 0,
            is_crowded: false,
            ear: Ear::new(),
            rx: true,
            cts: true,
            seen: false,
        }
    }

    /// The chip is reset. The levels of the inputs stay.
    pub fn reset(&mut self) {
        *self = Self {
            rx: self.rx,
            cts: self.cts,
            ..Self::new()
        };
    }

    /// Whether the port is on.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.enable == ON
    }

    /// The pins for RTS and for TXD with their levels, by their numbers in the chip: those of the second port follow 31.
    #[must_use]
    pub fn outputs(&self) -> [Option<(u32, bool)>; 2] {
        [(RTS_PIN, self.rts()), (TXD_PIN, self.tx())]
            .map(|(which, level)| Some((self.pin(which)?, level)))
    }

    /// The pins for CTS and for RXD.
    #[must_use]
    pub fn inputs(&self) -> [Option<u32>; 2] {
        [CTS_PIN, RXD_PIN].map(|which| self.pin(which))
    }

    fn pin(&self, which: usize) -> Option<u32> {
        let pin = self.pins[which];
        (self.is_on() && pin >> 31 == 0).then_some(pin & 0x3F)
    }

    /// Whether something goes on that ends with an event.
    #[must_use]
    pub fn is_working(&self) -> bool {
        self.flushes || !self.ear.is_idle() || self.quiet() != u64::MAX
    }

    /// Whether the receiver listens.
    #[must_use]
    pub fn is_listening(&self) -> bool {
        self.listens != Listens::No
    }

    /// The level that it gives TXD.
    #[must_use]
    pub const fn tx(&self) -> bool {
        match self.sender {
            Sender::Sends(byte) => byte.level(),
            _ => true,
        }
    }

    /// The level that it gives RTS. A 0 asks for more.
    #[must_use]
    pub fn rts(&self) -> bool {
        self.config & FLOW != 0 && (self.listens != Listens::Yes || self.is_crowded)
    }

    /// The level of RXD.
    pub fn set_rx(&mut self, level: bool) {
        self.rx = level;
    }

    /// The level of CTS.
    pub fn set_cts(&mut self, level: bool) {
        self.cts = level;
        self.look();
    }

    /// How many bytes went to or came from a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.outgoing.strays() + self.incoming.strays()
    }

    /// Cycles of 16 MHz pass.
    pub fn advance(&mut self, cycles: u64, ram: &mut dyn Ram) {
        let mut left = cycles;
        loop {
            self.settle(ram);
            if left == 0 {
                break;
            }
            let now = self.quiet().min(left);
            self.pass(now, ram);
            left -= now;
        }
    }

    /// What needs no time.
    fn settle(&mut self, ram: &mut dyn Ram) {
        if matches!(self.sender, Sender::Starts(_)) && !self.outgoing.is_open() {
            self.outgoing.begin();
            if !self.outgoing.is_done() {
                self.first = Some(self.outgoing.peek(ram));
            }
        }
        if self.sender == Sender::Waits && !self.seen {
            self.send(ram);
        }
        if std::mem::take(&mut self.flushes) {
            self.incoming.begin();
            self.empty(ram);
            self.close();
        }
        if self.listens != Listens::No {
            self.ear.look(self.hears(), self.format());
        }
    }

    /// Cycles until something happens by itself, at least one.
    fn quiet(&self) -> u64 {
        let sender = match self.sender {
            Sender::Starts(left) => Some(left),
            Sender::Sends(byte) => Some(byte.left()),
            Sender::Rests | Sender::Waits => None,
        };
        let stop = match self.listens {
            Listens::For(left) => Some(left),
            _ => None,
        };
        [sender, stop, self.ear.left(), self.starts]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(u64::MAX)
    }

    /// So many cycles pass, at most [`Port::quiet`]. What begins at their end has its whole time before it.
    fn pass(&mut self, cycles: u64, ram: &mut dyn Ram) {
        let is_over = |left: &mut u64| {
            *left -= cycles;
            *left == 0
        };
        let (begins, is_sent) = match &mut self.sender {
            Sender::Starts(left) => (is_over(left), false),
            Sender::Sends(byte) => (false, byte.pass(cycles)),
            Sender::Rests | Sender::Waits => (false, false),
        };
        let starts = self.starts.as_mut().is_some_and(is_over);
        let stops = match &mut self.listens {
            Listens::For(left) => is_over(left),
            Listens::No | Listens::Yes => false,
        };
        if begins {
            self.happen(TXSTARTED);
            self.send(ram);
        }
        if is_sent {
            self.happen(TXDRDY);
            if self.ends {
                self.stop_sending();
            } else {
                self.send(ram);
            }
        }
        if self.listens != Listens::No {
            if let Some(heard) = self.ear.pass(cycles, self.hears()) {
                self.take(heard, ram);
            }
        }
        if starts {
            self.starts = None;
            self.receive(ram);
        }
        if stops {
            self.close();
            self.silence();
            self.happen(RXTO);
        }
    }

    /// The format that the registers give the next byte.
    fn format(&self) -> Format {
        Format::of(self.baud, self.config)
    }

    /// The next byte is sent, if there is one and CTS lets it.
    fn send(&mut self, ram: &mut dyn Ram) {
        self.sender = if self.outgoing.is_done() {
            self.outgoing.end();
            self.happen(ENDTX);
            Sender::Rests
        } else if self.seen {
            Sender::Waits
        } else {
            let byte = if let Some(first) = self.first.take() {
                self.outgoing.skip();
                first
            } else {
                self.outgoing.get(ram)
            };
            Sender::Sends(Sending::new(byte, self.format()))
        };
    }

    /// The transmitter stops.
    fn stop_sending(&mut self) {
        (self.ends, self.first) = (false, None);
        if self.sender != Sender::Rests {
            if !self.outgoing.is_open() {
                self.outgoing.begin();
            }
            self.outgoing.end();
            self.sender = Sender::Rests;
            self.happen(ENDTX);
        }
        self.happen(TXSTOPPED);
    }

    /// The level that the receiver hears.
    fn hears(&self) -> bool {
        self.rx || self.pin(RXD_PIN).is_none()
    }

    /// The receiver listens no more.
    fn silence(&mut self) {
        self.listens = Listens::No;
        self.ear = Ear::new();
    }

    /// The receiver has found something on the line.
    fn take(&mut self, heard: Heard, ram: &mut dyn Ram) {
        let (byte, is_wrong) = match heard {
            Heard::Byte(byte, is_wrong) => (byte, is_wrong),
            Heard::Framing => return self.fails(FRAMING),
            Heard::Break => return self.fails(BREAK),
        };
        if is_wrong {
            self.fails(WRONG_PARITY);
        }
        if self.waiting == QUEUE {
            return self.fails(OVERRUN);
        }
        self.queue[self.waiting] = byte;
        self.waiting += 1;
        self.is_crowded |= QUEUE - self.waiting <= RESERVE;
        self.happen(RXDRDY);
        self.empty(ram);
    }

    fn fails(&mut self, error: u32) {
        self.errors |= error;
        self.happen(ERROR);
    }

    /// The receiver begins with the next buffer.
    fn receive(&mut self, ram: &mut dyn Ram) {
        if self.listens == Listens::No {
            self.listens = Listens::Yes;
        }
        self.incoming.begin();
        self.happen(RXSTARTED);
        self.empty(ram);
    }

    /// The queue goes into the buffer, as far as there is room. A full buffer is closed.
    fn empty(&mut self, ram: &mut dyn Ram) {
        while self.incoming.is_open() {
            if self.incoming.is_done() {
                self.close();
            } else if self.waiting > 0 {
                self.incoming.put(ram, self.queue[0]);
                self.queue.rotate_left(1);
                self.waiting -= 1;
            } else {
                break;
            }
        }
        self.is_crowded &= self.waiting > 0;
    }

    /// The receiver is done with its buffer, if it has one.
    fn close(&mut self) {
        if self.incoming.is_open() {
            self.incoming.end();
            self.happen(ENDRX);
        }
    }

    /// The port has been turned on or off, or CTS may have changed.
    fn look(&mut self) {
        if !self.is_on() {
            self.sender = Sender::Rests;
            self.outgoing.forget();
            self.incoming.forget();
            (self.ends, self.flushes, self.first) = (false, false, None);
            (self.starts, self.waiting) = (None, 0);
            self.silence();
        }
        // Without flow control it is as if CTS were 0, and nothing is said about it.
        let counts = self.config & FLOW != 0 && self.pin(CTS_PIN).is_some();
        let before = std::mem::replace(&mut self.seen, counts && self.cts);
        if counts && before != self.seen {
            self.happen(if self.seen { NCTS } else { CTS });
        }
    }
}

static KIND: Kind = Kind {
    tasks: 1 << STARTRX | 1 << STOPRX | 1 << STARTTX | 1 << STOPTX | 1 << FLUSHRX,
    events: 1 << CTS
        | 1 << NCTS
        | 1 << RXDRDY
        | 1 << ENDRX
        | 1 << TXDRDY
        | 1 << ENDTX
        | 1 << ERROR
        | 1 << RXTO
        | 1 << RXSTARTED
        | 1 << TXSTARTED
        | 1 << TXSTOPPED,
    shortcuts: &[
        Shortcut {
            bit: 5,
            event: ENDRX,
            task: STARTRX,
        },
        Shortcut {
            bit: 6,
            event: ENDRX,
            task: STOPRX,
        },
    ],
    has_inten: true,
};

impl Block for Port {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        if !self.is_on() {
            return;
        }
        match task {
            STARTRX if self.starts.is_none() && !self.incoming.is_open() => {
                self.starts = Some(START);
            }
            STOPRX => match self.listens {
                Listens::No if self.starts.is_none() => self.happen(RXTO),
                Listens::For(_) => {}
                _ => self.listens = Listens::For(4 * self.format().time()),
            },
            STARTTX if self.sender == Sender::Rests => self.sender = Sender::Starts(START),
            STOPTX if matches!(self.sender, Sender::Sends(_)) => self.ends = true,
            STOPTX => self.stop_sending(),
            FLUSHRX if self.listens == Listens::No && self.starts.is_none() => self.flushes = true,
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            ERRORSRC => Some(self.errors),
            ENABLE => Some(self.enable),
            PSEL..=0x514 => Some(self.pins[(offset - PSEL) as usize / 4]),
            BAUDRATE => Some(self.baud),
            RXD_PTR..=0x53C => self.incoming.read(offset - RXD_PTR),
            TXD_PTR..=0x54C => self.outgoing.read(offset - TXD_PTR),
            CONFIG => Some(self.config),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            ERRORSRC => self.errors &= !data,
            ENABLE => self.enable = data & 0xF,
            PSEL..=0x514 => self.pins[(offset - PSEL) as usize / 4] = data,
            BAUDRATE => self.baud = data,
            RXD_PTR..=0x53C => return self.incoming.write(offset - RXD_PTR, data),
            TXD_PTR..=0x54C => return self.outgoing.write(offset - TXD_PTR, data),
            CONFIG => self.config = data & (FLOW | PARITY | TWO_STOPS | ODD),
            _ => return None,
        }
        self.look();
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
