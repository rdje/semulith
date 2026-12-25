//! The serial line of the board: the part, what is at the other end, and the time a character takes
//! (`D-VIRT-UART-WIRE`).
use super::CLOCK_HZ;
use crate::tl16c550c::{half_bits, Frame, Notes, Tl16c550c, BI, CTS, DCD, DSR, FIFO_DEPTH};
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;

/// The part's input clock, in Hz. The baud rate is a sixteenth of it, divided by the divisor.
const INPUT_HZ: u64 = 3_686_400;

/// The serial port with its line: a recording that arrives, and a console that keeps what is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    part: Tl16c550c,
    recorded: VecDeque<u8>,
    sent: Vec<u8>,
    /// Ticks until the next character time has passed.
    left: u64,
}

impl Line {
    pub(super) fn new(recorded: &[u8]) -> Self {
        let mut part = Tl16c550c::new();
        // The terminal was ready before the reset ended, so MSR reports no change.
        part.drive(CTS | DSR | DCD);
        part.master_reset();
        let left = character_ticks(&part);
        Self {
            part,
            recorded: recorded.iter().copied().collect(),
            sent: Vec::new(),
            left,
        }
    }

    /// One tick of the machine's clock.
    pub(super) fn tick(&mut self) {
        self.left -= 1;
        if self.left == 0 {
            self.character_time();
            self.left = character_ticks(&self.part);
        }
    }

    /// A character time has passed: one character may leave, and one may arrive.
    fn character_time(&mut self) {
        self.transmit();
        if self.part.has_a_place() {
            if let Some(character) = self.recorded.pop_front() {
                self.part.arrive(Frame::new(character, self.part.format()));
            }
        }
    }

    /// The terminal has the part's own format, so it reads what was sent. A break shows nothing.
    fn transmit(&mut self) {
        let format = self.part.format();
        let shown = self.part.character_time().map(|f| f.received(format));
        self.sent
            .extend(shown.and_then(|(character, errors)| (errors & BI == 0).then_some(character)));
    }

    /// A load, or a store of `data`, of one byte: the registers are one byte apart.
    pub(super) fn access(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        if width != AccessWidth::B {
            return Err(Failure::AccessFault);
        }
        let address = offset as u8;
        Ok(match data {
            None => self.part.load(address).into(),
            Some(data) => {
                self.part.store(address, data as u8);
                0
            }
        })
    }

    /// The run is over: the characters in the transmitter leave, and the console is whole.
    pub(super) fn finish(&mut self) -> &[u8] {
        for _ in 0..=FIFO_DEPTH {
            self.transmit();
        }
        &self.sent
    }

    /// The other end sends `characters` too, after what it is still sending.
    pub(super) fn will_arrive(&mut self, characters: &[u8]) {
        self.recorded.extend(characters);
    }

    /// What the other end has still to send. It sends that no more.
    pub(super) fn take_input(&mut self) -> Vec<u8> {
        self.recorded.drain(..).collect()
    }

    /// What the guest has sent so far.
    #[must_use]
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// Recorded characters that have not arrived.
    #[must_use]
    pub fn unread(&self) -> usize {
        self.recorded.len()
    }

    /// What the guest did that no register reports.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.part.notes()
    }
}

/// How many ticks of the machine's clock one character takes, rounded up.
fn character_ticks(part: &Tl16c550c) -> u64 {
    let divisor = u64::from(part.divisor().max(1));
    // A character has half_bits / 2 bit times, and a bit time 16 * divisor cycles of the input clock.
    (u64::from(half_bits(part.format())) * 8 * divisor * CLOCK_HZ).div_ceil(INPUT_HZ)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tl16c550c::{DATA, IER, LCR, LSR, MCR, MSR};

    /// The start bit, the word, its parity and the stop bits, at a divisor.
    #[test]
    fn a_character_takes_as_long_as_its_format_and_divisor_make_it() {
        // (LCR, divisor, bit times, ticks): 8 data bits, no parity, one stop bit, then others.
        for (lcr, divisor, ticks) in [
            (0x03, 1, 435),    // 10 bits at 230,400 baud: 43.4 us
            (0x03, 0, 435),    // a divisor of 0 counts as 1
            (0x03, 2, 869),    // at 115,200 baud: 86.8 us
            (0x03, 24, 10417), // at 9,600 baud: 1041.7 us
            (0x1F, 1, 521),    // 8 bits, even parity, two stop bits: 12
            (0x00, 1, 304),    // 5 bits, one stop bit: 7
            (0x04, 1, 326),    // 5 bits, one and a half: 7.5
            (0x05, 1, 391),    // 6 bits, two: 9
        ] {
            let mut part = Tl16c550c::new();
            part.store(LCR, 0x80);
            part.store(DATA, divisor);
            part.store(IER, 0);
            part.store(LCR, lcr);
            assert_eq!(character_ticks(&part), ticks, "{lcr:#x}, {divisor}");
        }
        let mut part = Tl16c550c::new();
        part.store(LCR, 0x80);
        part.store(IER, 0xFF);
        part.store(DATA, 0xFF);
        part.store(LCR, 0x1F);
        assert_eq!(character_ticks(&part), 34_132_813, "the slowest there is");
    }

    fn read(line: &mut Line, address: u8) -> u64 {
        line.access(address.into(), AccessWidth::B, None).unwrap()
    }

    /// The other end holds CTS, DSR and DCD active. Characters arrive whole, one character time
    /// apart to the tick, and without an error.
    #[test]
    fn a_recording_arrives_one_character_time_apart() {
        let mut line = Line::new(&[1, 2]);
        // All eight bits: nothing has changed since the reset.
        assert_eq!(read(&mut line, MSR), u64::from(CTS | DSR | DCD));
        for character in [1, 2] {
            for _ in 0..303 {
                line.tick();
            }
            assert_eq!(read(&mut line, LSR), 0x60, "one tick early");
            line.tick();
            assert_eq!(read(&mut line, LSR), 0x61);
            assert_eq!(read(&mut line, DATA), character);
        }
    }

    /// In loop-back the part does not hear the line, so the recording waits.
    #[test]
    fn a_recording_waits_through_loop_back() {
        let mut line = Line::new(&[1]);
        line.access(MCR.into(), AccessWidth::B, Some(0x10)).unwrap();
        for _ in 0..1000 {
            line.tick();
        }
        assert_eq!((line.unread(), read(&mut line, LSR)), (1, 0x60));
        line.access(MCR.into(), AccessWidth::B, Some(0)).unwrap();
        for _ in 0..304 {
            line.tick();
        }
        assert_eq!((line.unread(), read(&mut line, DATA)), (0, 1));
    }

    /// A break is on the line for as long as LCR asks, with a character behind it or not, and the
    /// console shows none of it.
    #[test]
    fn a_break_shows_nothing_on_the_console() {
        let mut line = Line::new(&[]);
        for (address, data) in [(LCR, 0x03), (DATA, b'a'), (LCR, 0x43), (DATA, b'b')] {
            line.part.store(address, data);
            line.character_time();
        }
        line.character_time();
        line.part.store(LCR, 0x03);
        line.part.store(DATA, b'c');
        assert_eq!(line.finish(), b"ac");
    }
}
