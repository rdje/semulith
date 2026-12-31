//! A device that is addressed on two wires, the bus that is called I2C.
//!
//! It watches the levels of SCL and SDA, and all it can do itself is to make SDA 0 or to let it go. What it does with an address and with
//! bytes is the affair of its [`Registers`]. One that also holds SCL back is not needed yet.

/// What is behind the wires.
pub trait Registers {
    /// A transfer begins, for this address of seven bits. Whether the device answers.
    fn is_called(&mut self, address: u8, is_read: bool) -> bool;
    /// A byte has come. Whether the device answers.
    fn takes(&mut self, byte: u8) -> bool;
    /// The next byte is asked for.
    fn gives(&mut self) -> u8;
    /// A STOP or another START: the transfer that there was, if there was one, is over.
    fn ends(&mut self) {}
}

/// What a device does with the bits that come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// Nothing before the next START.
    Rests,
    Address,
    Takes,
    Gives,
}

/// The bit after the eight of a byte is its answer.
const ANSWER: u8 = 8;

/// The wires' side of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    /// The levels of SCL and SDA that it saw last.
    levels: (bool, bool),
    state: State,
    /// How many times SCL has risen in this byte.
    count: u8,
    byte: u8,
    /// The answer that the master gave to the last byte: it wants no more.
    is_enough: bool,
    lets_go: bool,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            levels: (true, true),
            state: State::Rests,
            count: 0,
            byte: 0,
            is_enough: false,
            lets_go: true,
        }
    }
}

impl Target {
    /// Whether it lets SDA go. If not, SDA is 0.
    #[must_use]
    pub const fn sda(&self) -> bool {
        self.lets_go
    }

    /// The wires have these levels now.
    pub fn sees(&mut self, scl: bool, sda: bool, registers: &mut impl Registers) {
        let before = std::mem::replace(&mut self.levels, (scl, sda));
        match (before, self.levels) {
            ((true, true), (true, false)) => {
                registers.ends();
                self.state = State::Address;
                self.count = 0;
            }
            ((true, false), (true, true)) => {
                registers.ends();
                self.state = State::Rests;
            }
            ((false, _), (true, _)) => self.rises(sda),
            ((true, _), (false, _)) => self.falls(registers),
            _ => {}
        }
    }

    fn rises(&mut self, sda: bool) {
        if self.count < ANSWER && self.state != State::Gives {
            self.byte = self.byte << 1 | u8::from(sda);
        }
        self.is_enough = sda;
        self.count = (self.count + 1).min(ANSWER + 1);
    }

    /// While SCL is 0, SDA gets its next level.
    fn falls(&mut self, registers: &mut impl Registers) {
        self.lets_go = true;
        let byte = self.byte;
        match (self.state, self.count) {
            (State::Address, ANSWER) => {
                if registers.is_called(byte >> 1, byte & 1 != 0) {
                    self.lets_go = false;
                } else {
                    self.state = State::Rests;
                }
            }
            (State::Takes, ANSWER) => self.lets_go = !registers.takes(byte),
            (State::Address | State::Takes, 9) => {
                self.count = 0;
                let gives = self.state == State::Address && byte & 1 != 0;
                self.state = if gives { State::Gives } else { State::Takes };
                if gives {
                    self.next(registers);
                }
            }
            (State::Gives, ..ANSWER) => self.lets_go = byte >> (7 - self.count) & 1 != 0,
            // The answer to a byte that it gave is the master's.
            (State::Gives, ANSWER) => {}
            (State::Gives, 9) if self.is_enough => self.state = State::Rests,
            (State::Gives, 9) => self.next(registers),
            _ => {}
        }
    }

    fn next(&mut self, registers: &mut impl Registers) {
        self.count = 0;
        self.byte = registers.gives();
        self.lets_go = self.byte & 0x80 != 0;
    }
}

#[cfg(test)]
pub(crate) mod tests;
