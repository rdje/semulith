//! Another device on the bus, for the tests of the master. It looks at the two lines in every cycle and knows nothing of the
//! master but what they say, as a real device would.
use std::collections::VecDeque;

/// The time of day of each kind of edge, and who wrote what.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diary {
    /// `S` for a START condition, `P` for a STOP condition, and each byte with `+` if it was taken or `-` if not.
    pub said: String,
    /// When they came, the bytes with the end of their answers.
    pub times: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct Other {
    /// It answers to this address.
    pub address: u8,
    /// It takes as many bytes, with its address, until a STOP condition.
    pub takes: usize,
    /// What it gives when it is read. Then it gives 0xEE.
    pub gives: VecDeque<u8>,
    /// It holds SCL at 0 for so many cycles after each byte.
    pub holds: u64,
    pub diary: Diary,
    /// Whether it lets SCL and SDA go.
    pub scl: bool,
    pub sda: bool,

    now: u64,
    before: (bool, bool),
    held: u64,
    taken: usize,
    bits: Option<Vec<bool>>,
    is_address: bool,
    is_meant: bool,
    is_read: bool,
    given: u8,
}

impl Other {
    pub fn new(address: u8) -> Self {
        Self {
            address,
            takes: usize::MAX,
            gives: VecDeque::new(),
            holds: 0,
            diary: Diary::default(),
            scl: true,
            sda: true,
            now: 0,
            before: (true, true),
            held: 0,
            taken: 0,
            bits: None,
            is_address: false,
            is_meant: false,
            is_read: false,
            given: 0,
        }
    }

    fn notes(&mut self, what: &str) {
        self.diary.said += what;
        self.diary.times.push(self.now);
    }

    /// What it has seen since the last call.
    pub fn said(&mut self) -> String {
        self.diary.times.clear();
        std::mem::take(&mut self.diary.said)
    }

    /// The lines have these levels in the cycle that goes by.
    pub fn sees(&mut self, scl: bool, sda: bool) {
        let before = std::mem::replace(&mut self.before, (scl, sda));
        self.held = self.held.saturating_sub(1);
        self.scl |= self.held == 0;
        match (before, (scl, sda)) {
            ((true, true), (true, false)) => {
                self.notes("S");
                (self.bits, self.is_address, self.taken) = (Some(vec![]), true, 0);
            }
            ((true, false), (true, true)) => {
                self.notes("P");
                (self.bits, self.sda) = (None, true);
            }
            ((false, _), (true, _)) => {
                if let Some(bits) = &mut self.bits {
                    bits.push(sda);
                }
            }
            ((true, _), (false, _)) => self.falls(),
            _ => {}
        }
        self.now += 1;
    }

    /// SCL has fallen: it is time for another level of SDA.
    fn falls(&mut self) {
        let Some(bits) = self.bits.clone() else {
            return;
        };
        let is_mine = !self.is_address && self.is_meant && self.is_read;
        let byte = bits
            .iter()
            .take(8)
            .fold(0, |byte, bit| byte << 1 | u8::from(*bit));
        match bits.len() {
            8 => {
                if self.is_address {
                    (self.is_meant, self.is_read) = (byte >> 1 == self.address, byte & 1 != 0);
                }
                self.sda = is_mine || !self.is_meant || self.taken >= self.takes;
                self.taken += usize::from(!self.sda);
            }
            9 => {
                let is_taken = !bits[8];
                self.notes(&format!("{byte:02x}{}", if is_taken { '+' } else { '-' }));
                (self.is_address, self.bits) = (false, Some(vec![]));
                self.is_meant &= is_taken;
                if self.holds > 0 {
                    (self.scl, self.held) = (false, self.holds);
                }
                self.sda = true;
                if self.is_meant && self.is_read {
                    self.given = self.gives.pop_front().unwrap_or(0xEE);
                    self.sda = self.given & 0x80 != 0;
                }
            }
            n if is_mine => self.sda = self.given << n & 0x80 != 0,
            _ => {}
        }
    }
}
