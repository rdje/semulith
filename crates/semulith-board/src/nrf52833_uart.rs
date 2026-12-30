//! The older serial port of the nRF52833 (product specification, §6.31), unit `nrf52833-uart-lab-v0`. A program gives it each
//! byte that it sends, and fetches each one that arrives. The newer port [`crate::nrf52833_uarte`] has the same address.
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
//! - `SWITCH-OTHER`: with any other value than 4 in `ENABLE` the port is off.
//! - `SWITCH-TASKS`: a task and a byte do nothing while the port is off.
//! - `SWITCH-BUSY`: a port that is turned off stops at once and without an event, and its queue is empty.
//! - `PINS-WHEN`: another pin counts at once.
//! - `PINS-NONE`: without a pin RXD is 1, and CTS is 0, so nothing arrives and nothing waits.
//! - `BAUD`: a bit takes 2^32 / `BAUDRATE` cycles, without the remainder. This gives every actual rate of the table.
//! - `BAUD-OTHER`: every value of `BAUDRATE` follows the same rule, and 0 is like 1.
//! - `FRAME`: the lowest bit comes first.
//! - `CHANGE`: a byte that is on its way keeps its format and its speed.
//! - `PARITY-OTHER`: only 7 adds a bit.
//! - `START-TIME`: a start takes 16 cycles, the typical microsecond.
//! - `SEND-EARLY`, `SEND-OFF`: a byte that is written before the last one has been sent, or while the transmitter is stopped, is
//!   lost. [`Port::lost`] counts them.
//! - `SEND-AGAIN`, `RECEIVE-AGAIN`: a second start does nothing.
//! - `STOP-BYTE`: a `STOPTX` in the middle of a byte makes the line 1 at once, and `TXDRDY` does not happen.
//! - `CTS-FIRST`: if CTS is 1 when flow control is turned on, `NCTS` happens.
//! - `RTS-OFF`: without flow control RTS is 0.
//! - `READ-EMPTY`: while no byte is there `RXD` reads the last one once more.
//! - `READ-WHEN`: the next `RXDRDY` happens with the read of `RXD`.
//! - `OVERRUN-WHICH`: the new byte takes the place of the last of the six, when it is complete.
//! - `STOP-TIME`: the receiver goes on for the time of four bytes.
//! - `STOPPED`: `STOPRX` makes `RXTO` even if there was nothing to stop.
//! - `STOP-START`: a `STARTRX` before `RXTO` takes the stop back.
//! - `SUSPEND-BYTE`: a byte that CTS keeps back is sent after the next `STARTTX`.
//! - `SUSPEND-START`: a `STARTTX` while the last byte is still on its way takes the `SUSPEND` back.
//! - `SAMPLE`, `LINE-LOW`: as [`crate::nrf52_line`] says. A 0 that is over in the middle of the first bit is no byte.
//! - `PARITY-BYTE`, `FRAMING-BYTE`: a byte with a wrong parity comes to `RXD`, one with a wrong stop bit does not.
//! - `SECOND-STOP`: the second stop bit is not looked at.
//! - `ERRORS-GO-ON`: the receiver goes on after an error.
//! - `ERRORS-CLEAR`: a 1 clears a bit of `ERRORSRC`, and a 0 leaves it.
//! - `SEND-READ`: `TXD` reads 0.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};
use crate::nrf52_line::{Ear, Format, Heard, Sending, FLOW, ODD, OVERRUN, PARITY, TWO_STOPS};
use crate::nrf52_line::{BREAK, FRAMING, WRONG_PARITY};

/// The task that starts the receiver.
pub const STARTRX: u32 = 0;
/// That stops the receiver.
pub const STOPRX: u32 = 1;
/// That starts the transmitter.
pub const STARTTX: u32 = 2;
/// That stops the transmitter.
pub const STOPTX: u32 = 3;
/// That stops both, after the byte that is on its way.
pub const SUSPEND: u32 = 7;

/// The event of CTS that becomes 0.
pub const CTS: u32 = 0;
/// Of CTS that becomes 1.
pub const NCTS: u32 = 1;
/// Of a byte that has come to `RXD`.
pub const RXDRDY: u32 = 2;
/// Of a byte that has been sent.
pub const TXDRDY: u32 = 7;
/// Of an error on the line.
pub const ERROR: u32 = 9;
/// Of a receiver that has stopped.
pub const RXTO: u32 = 17;

/// Offset of the errors that have happened.
pub const ERRORSRC: u64 = 0x480;
/// Of the switch of the port.
pub const ENABLE: u64 = 0x500;
/// Of the pin for RTS. Those for TXD, CTS and RXD follow.
pub const PSEL: u64 = 0x508;
/// Of the byte that has arrived.
pub const RXD: u64 = 0x518;
/// Of the byte that is to be sent.
pub const TXD: u64 = 0x51C;
/// Of the speed.
pub const BAUDRATE: u64 = 0x524;
/// Of the format.
pub const CONFIG: u64 = 0x56C;

/// The value of `ENABLE` for this port. The newer one at the same address has another.
const ON: u32 = 4;
/// Which of the four registers for pins is whose.
const RTS_PIN: usize = 0;
const TXD_PIN: usize = 1;
const CTS_PIN: usize = 2;
const RXD_PIN: usize = 3;

/// Cycles that a start takes.
const START: u64 = 16;
/// The bytes that can wait for the program, the one in `RXD` among them.
const QUEUE: usize = 6;
/// With as much room as this RTS is 1.
const RESERVE: usize = 4;

/// What the transmitter does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sender {
    Rests,
    /// It has started in so many cycles.
    Starts(u64),
    /// It has no byte to send, or CTS is 1.
    Waits,
    /// A byte is on its way.
    Sends(Sending),
}

/// What the receiver does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Listens {
    No,
    /// It has started in so many cycles.
    Starts(u64),
    Yes,
    /// It has been stopped, and listens for as many cycles more.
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
    /// A byte that is to be sent and is not on its way yet.
    next: Option<u8>,
    /// The transmitter stops after the byte that is on its way.
    ends: bool,
    lost: u64,

    listens: Listens,
    /// The bytes that have arrived. The first one is in `RXD`.
    queue: [u8; QUEUE],
    waiting: usize,
    /// The queue has been too full for RTS, and not empty since.
    is_crowded: bool,
    /// The byte that was read last.
    last: u8,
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
            next: None,
            ends: false,
            lost: 0,
            listens: Listens::No,
            queue: [0; QUEUE],
            waiting: 0,
            is_crowded: false,
            last: 0,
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
        !self.ear.is_idle() || self.quiet() != u64::MAX
    }

    /// Whether the receiver listens.
    #[must_use]
    pub fn is_listening(&self) -> bool {
        matches!(self.listens, Listens::Yes | Listens::For(_))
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

    /// How many bytes were written while the port could not take them. A guest cannot see it.
    #[must_use]
    pub const fn lost(&self) -> u64 {
        self.lost
    }

    /// Cycles of 16 MHz pass.
    pub fn advance(&mut self, cycles: u64) {
        let mut left = cycles;
        while left > 0 {
            self.settle();
            let now = self.quiet().min(left);
            self.pass(now);
            left -= now;
        }
        self.settle();
    }

    /// What needs no time.
    fn settle(&mut self) {
        if self.sender == Sender::Waits && !self.seen {
            if let Some(byte) = self.next.take() {
                self.sender = Sender::Sends(Sending::new(byte, self.format()));
            }
        }
        if matches!(self.listens, Listens::Yes | Listens::For(_)) {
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
        let receiver = match self.listens {
            Listens::Starts(left) | Listens::For(left) => Some(left),
            Listens::No | Listens::Yes => None,
        };
        [sender, receiver, self.ear.left()]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(u64::MAX)
    }

    /// So many cycles pass, at most [`Port::quiet`].
    fn pass(&mut self, cycles: u64) {
        match &mut self.sender {
            Sender::Starts(left) if *left == cycles => self.sender = Sender::Waits,
            Sender::Starts(left) => *left -= cycles,
            Sender::Sends(byte) => {
                if byte.pass(cycles) {
                    let ends = std::mem::take(&mut self.ends);
                    self.sender = if ends { Sender::Rests } else { Sender::Waits };
                    self.happen(TXDRDY);
                }
            }
            Sender::Rests | Sender::Waits => {}
        }
        if matches!(self.listens, Listens::Yes | Listens::For(_)) {
            if let Some(heard) = self.ear.pass(cycles, self.hears()) {
                self.take(heard);
            }
        }
        match &mut self.listens {
            Listens::Starts(left) if *left == cycles => self.listens = Listens::Yes,
            Listens::For(left) if *left == cycles => {
                self.silence();
                self.happen(RXTO);
            }
            Listens::Starts(left) | Listens::For(left) => *left -= cycles,
            Listens::No | Listens::Yes => {}
        }
    }

    /// The format that the registers give the next byte.
    fn format(&self) -> Format {
        Format::of(self.baud, self.config)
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

    /// The transmitter stops at once.
    fn stop_sending(&mut self) {
        self.sender = Sender::Rests;
        self.next = None;
        self.ends = false;
    }

    /// The program writes a byte.
    fn send(&mut self, byte: u8) {
        if self.next.is_none() && matches!(self.sender, Sender::Starts(_) | Sender::Waits) {
            self.next = Some(byte);
        } else {
            self.lost += 1;
        }
    }

    /// The program reads a byte. The next one is there at once.
    fn receive(&mut self) -> u8 {
        if self.waiting > 0 {
            self.last = self.queue[0];
            self.queue.rotate_left(1);
            self.waiting -= 1;
            if self.waiting > 0 {
                self.happen(RXDRDY);
            } else {
                self.is_crowded = false;
            }
        }
        self.last
    }

    /// The receiver has found something on the line.
    fn take(&mut self, heard: Heard) {
        let (byte, is_wrong) = match heard {
            Heard::Byte(byte, is_wrong) => (byte, is_wrong),
            Heard::Framing => return self.fails(FRAMING),
            Heard::Break => return self.fails(BREAK),
        };
        if is_wrong {
            self.fails(WRONG_PARITY);
        }
        if self.waiting == QUEUE {
            self.queue[QUEUE - 1] = byte;
            return self.fails(OVERRUN);
        }
        self.queue[self.waiting] = byte;
        self.waiting += 1;
        self.is_crowded |= QUEUE - self.waiting <= RESERVE;
        if self.waiting == 1 {
            self.happen(RXDRDY);
        }
    }

    fn fails(&mut self, error: u32) {
        self.errors |= error;
        self.happen(ERROR);
    }

    /// The port has been turned on or off, or CTS may have changed.
    fn look(&mut self) {
        if !self.is_on() {
            self.stop_sending();
            self.silence();
            (self.waiting, self.is_crowded) = (0, false);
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
    tasks: 1 << STARTRX | 1 << STOPRX | 1 << STARTTX | 1 << STOPTX | 1 << SUSPEND,
    events: 1 << CTS | 1 << NCTS | 1 << RXDRDY | 1 << TXDRDY | 1 << ERROR | 1 << RXTO,
    shortcuts: &[
        Shortcut {
            bit: 3,
            event: CTS,
            task: STARTRX,
        },
        Shortcut {
            bit: 4,
            event: NCTS,
            task: STOPRX,
        },
    ],
    has_inten: false,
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
            STARTRX => match self.listens {
                Listens::No => self.listens = Listens::Starts(START),
                Listens::For(_) => self.listens = Listens::Yes,
                Listens::Starts(_) | Listens::Yes => {}
            },
            STARTTX if self.sender == Sender::Rests => self.sender = Sender::Starts(START),
            STARTTX => self.ends = false,
            STOPTX => self.stop_sending(),
            _ => {
                if task == SUSPEND {
                    self.ends = matches!(self.sender, Sender::Sends(_));
                    if !self.ends {
                        self.sender = Sender::Rests;
                    }
                }
                match self.listens {
                    Listens::No => self.happen(RXTO),
                    Listens::For(_) => {}
                    _ => self.listens = Listens::For(4 * self.format().time()),
                }
            }
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            ERRORSRC => Some(self.errors),
            ENABLE => Some(self.enable),
            PSEL..=0x514 => Some(self.pins[(offset - PSEL) as usize / 4]),
            RXD => Some(self.receive().into()),
            BAUDRATE => Some(self.baud),
            CONFIG => Some(self.config),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            ERRORSRC => self.errors &= !data,
            ENABLE => self.enable = data & 0xF,
            PSEL..=0x514 => self.pins[(offset - PSEL) as usize / 4] = data,
            TXD => {
                self.send(data as u8);
                return Some(());
            }
            BAUDRATE => self.baud = data,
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
