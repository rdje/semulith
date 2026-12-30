//! The two-wire serial interface of the ATmega328P (data sheet, §22), unit `atmega328p-twi-lab-v0`: a bus of two wires
//! to which many chips can be connected. Its other name is I2C.
//!
//! No chip drives a wire high. Each one can only pull it low, and a resistor makes it high when nobody does. A chip
//! that wants to speak makes a START, sends the address of another one, and then the two exchange bytes. A ninth bit
//! after each byte is the answer of the one that received it.
//!
//! The interface does one step of this and then stops: it sets TWINT, holds the wire SCL low, and has a number in
//! `TWSR` that says what has happened. The program writes to `TWCR` what comes next.
//!
//! [`Twi::cycle`] gets the levels of the two wires in one cycle, and [`Twi::pulls`] says which of them this chip pulls
//! low afterwards.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `HALVES`: SCL is low for half of its period and high for the other half.
//! - `RATE-CHANGE`: another rate counts from the next half on.
//! - `START-TIME`: the bus is free for half a period before a START, and each step of a START or STOP takes half a period.
//! - `UNKNOWN-BUS`: a bus on which no START was seen since TWEN became 1 is free if both wires are high.
//! - `DATA-TIME`: SDA changes in the cycle in which SCL is seen low.
//! - `RELEASE`: a slave lets SCL go in the cycle in which TWINT is cleared.
//! - `LOST-CLOCK`: a master that has lost makes no more clock.
//! - `ENABLE-TIME`: TWEA counts as it is when the ninth bit begins, and for a slave that sends, when it ends.
//! - `CALL-READ`: a general call that wants to read is for nobody.
//! - `CALL-FIRST`: if the mask makes address 0 the own one, a general call is a general call.
//! - `NO-ROW`: a master goes on with the next byte where the tables have no row for that.
//! - `ERROR-OTHERS`: a chip that takes no part in a transfer sees no error in it.
//! - `ERROR-LEAVE`: an error is over when TWINT is cleared, also without TWSTO.
//! - `OFF-FLAG`: with TWEN at 0, TWINT is 0 too.
use crate::atmega328p_bus::Registers;

// Where the registers are, among the data.
/// The Bit Rate Register.
pub const TWBR: u16 = 0xB8;
/// The Status Register.
pub const TWSR: u16 = 0xB9;
/// The Address Register.
pub const TWAR: u16 = 0xBA;
/// The Data Register.
pub const TWDR: u16 = 0xBB;
/// The Control Register.
pub const TWCR: u16 = 0xBC;
/// The Address Mask Register.
pub const TWAMR: u16 = 0xBD;

/// `TWCR`: TWINT, TWEA, TWSTA, TWSTO, TWWC, TWEN and TWIE.
const FLAG: u8 = 1 << 7;
const ANSWERS: u8 = 1 << 6;
const START: u8 = 1 << 5;
const STOP: u8 = 1 << 4;
const COLLISION: u8 = 1 << 3;
const ENABLE: u8 = 1 << 2;
const INTERRUPTS: u8 = 1;
/// `TWSR`: TWPS. The five upper bits are the number of what has happened.
const SCALE: u8 = 0b11;
/// `TWAR`: TWGCE.
const GENERAL: u8 = 1;

/// Nothing has happened.
const NOTHING: u8 = 0xF8;
/// A START or a STOP came where none may be.
const ERROR: u8 = 0x00;
const LOST: u8 = 0x38;
/// A slave has seen the end of the transfer.
const ENDED: u8 = 0xA0;

/// The two wires, true for high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines {
    /// SCL.
    pub clock: bool,
    /// SDA.
    pub data: bool,
}

/// Which wires the chip pulls low.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pulls {
    /// SCL.
    pub clock: bool,
    /// SDA.
    pub data: bool,
}

/// What a byte is for this chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A master sends an address, sends data, or receives them.
    Call,
    Send,
    Receive,
    /// An address comes from another master. This one may have lost while it sent its own.
    Listen {
        has_lost: bool,
    },
    /// The address is the own one, and the ninth bit says so. This number is for the program then.
    Called(u8),
    /// A slave receives, after a general call or not, or sends.
    Take {
        is_general: bool,
    },
    Give,
    /// A master has lost, and nobody has called it.
    Lost,
}

/// A byte on its way, or the next one if TWINT is 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frame {
    kind: Kind,
    /// The bits that have been seen, up to nine.
    bits: u8,
    /// The ninth bit was low.
    is_answered: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Work {
    /// Nobody has called this chip.
    #[default]
    Rest,
    /// SDA goes high for a second START, and it is low for one.
    Again,
    Starting {
        is_again: bool,
    },
    Stopping,
    Byte(Frame),
}

/// The interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twi {
    rate: u8,
    scale: u8,
    address: u8,
    mask: u8,
    data: u8,
    /// `TWCR` without its two flags.
    control: u8,
    /// TWINT and TWWC.
    is_set: bool,
    has_collided: bool,
    status: u8,
    /// The number that `TWSR` gets with the next cycle.
    coming: Option<u8>,
    /// The wires in the last cycle.
    seen: Lines,
    /// There was a START, and no STOP yet.
    is_busy: bool,
    pulls: Pulls,
    work: Work,
    /// The cycles that are left of this half of the clock.
    left: u16,
    /// What a program writes in this cycle, and where.
    written: Option<(u16, u8)>,
}

impl Default for Twi {
    fn default() -> Self {
        Self::new()
    }
}

/// A byte whose first bit comes next.
const fn first(kind: Kind) -> Work {
    Work::Byte(Frame {
        kind,
        bits: 0,
        is_answered: false,
    })
}

impl Twi {
    /// After a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            rate: 0,
            scale: 0,
            address: 0xFE,
            mask: 0,
            data: 0xFF,
            control: 0,
            is_set: false,
            has_collided: false,
            status: NOTHING,
            coming: None,
            seen: Lines {
                clock: true,
                data: true,
            },
            is_busy: false,
            pulls: Pulls {
                clock: false,
                data: false,
            },
            work: Work::Rest,
            left: 0,
            written: None,
        }
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    const fn has(&self, bit: u8) -> bool {
        self.control & bit != 0
    }

    /// Half a period of SCL, in cycles (§22.5.2 and Table 22-7).
    fn half(&self) -> u16 {
        8 + (u16::from(self.rate) << (2 * self.scale))
    }

    /// Whether the interface is a master, or becomes one.
    #[must_use]
    pub const fn leads(&self) -> bool {
        match self.work {
            Work::Rest => false,
            Work::Byte(frame) => matches!(frame.kind, Kind::Call | Kind::Send | Kind::Receive),
            _ => true,
        }
    }

    /// Let one cycle pass, with these levels of the wires.
    pub fn cycle(&mut self, now: Lines) {
        let before = std::mem::replace(&mut self.seen, now);
        if let Some(status) = self.coming.take() {
            self.status = status;
        }
        if self.has(ENABLE) {
            if before.clock && now.clock {
                if before.data != now.data {
                    self.is_busy = before.data;
                    self.mark();
                }
            } else if now.clock {
                self.rise(now.data);
            } else if before.clock {
                self.fall();
            }
            self.count(before, now);
        }
        if let Some((at, data)) = self.written.take() {
            self.land(at, data);
        }
    }

    /// The program has to say what comes next.
    fn tell(&mut self, status: u8, next: Work) {
        (self.is_set, self.coming, self.work) = (true, Some(status), next);
        self.pulls = Pulls {
            clock: true,
            data: false,
        };
    }

    /// SDA has changed while SCL was high: a START if the bus is busy now, and a STOP if it is not.
    fn mark(&mut self) {
        let next = if self.is_busy {
            first(Kind::Listen { has_lost: false })
        } else {
            Work::Rest
        };
        self.left = self.half();
        match self.work {
            Work::Rest => self.work = next,
            Work::Starting { .. } => {}
            Work::Again => self.begin(true),
            Work::Stopping => {
                self.control &= !STOP;
                self.work = Work::Rest;
            }
            Work::Byte(Frame { kind, bits, .. }) => match kind {
                Kind::Listen { .. } if bits <= 1 => self.work = next,
                Kind::Take { .. } | Kind::Give if bits == 1 => self.tell(ENDED, next),
                _ => self.tell(ERROR, Work::Rest),
            },
        }
    }

    /// SCL has become high, so SDA has a bit.
    fn rise(&mut self, bit: bool) {
        let Work::Byte(frame) = &mut self.work else {
            return;
        };
        // Only a wire that this chip lets go can be a surprise.
        let is_other = !bit && !self.pulls.data;
        if frame.bits < 8 {
            self.data = self.data << 1 | u8::from(bit);
            match frame.kind {
                Kind::Call if is_other => frame.kind = Kind::Listen { has_lost: true },
                Kind::Send if is_other => frame.kind = Kind::Lost,
                _ => {}
            }
        } else {
            frame.is_answered = !bit;
            if is_other && frame.kind == Kind::Receive {
                frame.kind = Kind::Lost;
            }
        }
        frame.bits += 1;
    }

    /// SCL has become low, so SDA may change.
    fn fall(&mut self) {
        match self.work {
            Work::Starting { is_again } => {
                self.tell(if is_again { 0x10 } else { 0x08 }, first(Kind::Call))
            }
            Work::Byte(frame) => match frame.bits {
                8 => self.answer(frame),
                9 => self.end(frame),
                _ => self.show(frame.kind),
            },
            _ => {}
        }
    }

    /// The next bit of a byte that this chip sends.
    fn show(&mut self, kind: Kind) {
        let sends = matches!(kind, Kind::Call | Kind::Send | Kind::Give);
        self.pulls.data = sends && self.data >> 7 == 0;
    }

    /// The ninth bit begins.
    fn answer(&mut self, mut frame: Frame) {
        self.pulls.data = match frame.kind {
            Kind::Receive | Kind::Take { .. } => self.has(ANSWERS),
            Kind::Listen { has_lost } => {
                let status = self.is_called(has_lost).filter(|_| self.has(ANSWERS));
                frame.kind = match status {
                    Some(status) => Kind::Called(status),
                    None if has_lost => Kind::Lost,
                    None => {
                        self.work = Work::Rest;
                        return;
                    }
                };
                self.work = Work::Byte(frame);
                status.is_some()
            }
            _ => false,
        };
    }

    /// The number for the program if the address in `TWDR` is one of this chip.
    fn is_called(&self, has_lost: bool) -> Option<u8> {
        if self.data == 0 && self.address & GENERAL != 0 {
            return Some(if has_lost { 0x78 } else { 0x70 });
        }
        let reads = self.data & 1 != 0;
        ((self.data ^ self.address) & !self.mask & 0xFE == 0).then_some(match (reads, has_lost) {
            (false, false) => 0x60,
            (false, true) => 0x68,
            (true, false) => 0xA8,
            (true, true) => 0xB0,
        })
    }

    /// The ninth bit is over.
    fn end(&mut self, frame: Frame) {
        let answered = |yes, no| if frame.is_answered { yes } else { no };
        let (status, next) = match frame.kind {
            Kind::Call if self.data & 1 == 0 => (answered(0x18, 0x20), first(Kind::Send)),
            Kind::Call => (answered(0x40, 0x48), first(Kind::Receive)),
            Kind::Send => (answered(0x28, 0x30), first(Kind::Send)),
            Kind::Receive => (answered(0x50, 0x58), first(Kind::Receive)),
            Kind::Called(status @ (0xA8 | 0xB0)) => (status, first(Kind::Give)),
            Kind::Called(status) => {
                let is_general = status >= 0x70;
                (status, first(Kind::Take { is_general }))
            }
            Kind::Take { is_general } => {
                let status = answered(0x80, 0x88) + if is_general { 0x10 } else { 0 };
                (
                    status,
                    if frame.is_answered {
                        first(frame.kind)
                    } else {
                        Work::Rest
                    },
                )
            }
            Kind::Give if frame.is_answered && self.has(ANSWERS) => (0xB8, first(Kind::Give)),
            Kind::Give => (answered(0xC8, 0xC0), Work::Rest),
            Kind::Lost | Kind::Listen { .. } => (LOST, Work::Rest),
        };
        self.tell(status, next);
    }

    /// Pull SDA low: a START.
    fn begin(&mut self, is_again: bool) {
        (self.pulls.data, self.left) = (true, self.half());
        self.work = Work::Starting { is_again };
    }

    /// The clock of a master, and the time between two transfers.
    fn count(&mut self, before: Lines, now: Lines) {
        if self.is_set {
            return;
        }
        if self.work == Work::Rest {
            if self.is_busy || !now.clock || !now.data {
                self.left = self.half();
            } else if self.has(START) {
                self.left -= 1;
                if self.left == 0 {
                    self.begin(false);
                }
            }
            return;
        }
        if !self.leads() {
            return;
        }
        // All masters count from the edges of the wire, so the shortest high half and the longest low one win.
        if before.clock && !now.clock && !self.pulls.clock {
            (self.pulls.clock, self.left) = (true, self.half());
        }
        if self.pulls.clock == now.clock {
            return;
        }
        self.left -= 1;
        if self.left > 0 {
            return;
        }
        self.left = self.half();
        if self.pulls.clock {
            self.pulls.clock = false;
            return;
        }
        match self.work {
            Work::Again => self.begin(true),
            Work::Stopping => self.pulls.data = false,
            _ => self.pulls.clock = true,
        }
    }

    fn land(&mut self, at: u16, data: u8) {
        match at {
            TWBR => self.rate = data,
            TWSR => self.scale = data & SCALE,
            TWAR => self.address = data,
            TWAMR => self.mask = data & !1,
            TWDR => {
                self.has_collided = !self.is_set;
                if self.is_set {
                    self.data = data;
                }
            }
            _ => self.steer(data),
        }
    }

    /// A store to `TWCR`.
    fn steer(&mut self, data: u8) {
        self.control = data & (ANSWERS | START | STOP | ENABLE | INTERRUPTS);
        if !self.has(ENABLE) {
            (self.is_set, self.is_busy, self.coming, self.status) = (false, false, None, NOTHING);
            (self.pulls, self.work) = (Pulls::default(), Work::Rest);
            return;
        }
        if self.is_set && data & FLAG != 0 {
            self.go_on();
        }
        if !self.is_set && !self.leads() && self.has(STOP) {
            self.control &= !STOP;
            (self.pulls, self.work) = (Pulls::default(), Work::Rest);
        }
        if self.work == Work::Rest {
            self.left = self.half();
        }
    }

    /// The program has cleared TWINT.
    fn go_on(&mut self) {
        (self.is_set, self.coming, self.status) = (false, None, NOTHING);
        if self.leads() {
            self.left = self.half();
            if self.has(STOP) {
                (self.work, self.pulls.data) = (Work::Stopping, true);
                return;
            }
            if self.has(START) {
                self.work = Work::Again;
                return;
            }
        } else {
            self.pulls.clock = false;
        }
        if let Work::Byte(frame) = self.work {
            self.show(frame.kind);
        }
    }

    /// Which wires this chip pulls low.
    #[must_use]
    pub const fn pulls(&self) -> Pulls {
        self.pulls
    }

    /// Whether the interface has the two pins, and their port does not.
    #[must_use]
    pub const fn has_the_pins(&self) -> bool {
        self.has(ENABLE)
    }

    /// Whether the interface asks for its interrupt. It does so until the program clears TWINT.
    #[must_use]
    pub const fn requests(&self) -> bool {
        self.is_set && self.has(INTERRUPTS)
    }
}

impl Registers for Twi {
    fn read(&mut self, at: u16) -> Option<u8> {
        let flag = |is: bool, bit| if is { bit } else { 0 };
        Some(match at {
            TWBR => self.rate,
            TWSR => self.status | self.scale,
            TWAR => self.address,
            TWDR => self.data,
            TWCR => self.control | flag(self.is_set, FLAG) | flag(self.has_collided, COLLISION),
            TWAMR => self.mask,
            _ => return None,
        })
    }

    /// SBI and CBI reach none of the registers, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        matches!(at, TWBR..=TWAMR).then(|| self.written = Some((at, data)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
