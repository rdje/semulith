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
    /// What `left` was when the part's clock was last brought up to the machine's.
    of: u64,
    /// The periods of the baud generator that the character time still had then.
    periods: u64,
    /// The input clock's cycles run a little behind the ticks: the part of one that had passed
    /// then, in units of 1 / [`CLOCK_HZ`].
    behind: u64,
}

impl Line {
    pub(super) fn new(recorded: &[u8]) -> Self {
        let mut part = Tl16c550c::new();
        // The terminal was ready before the reset ended, so MSR reports no change.
        part.drive(CTS | DSR | DCD);
        part.master_reset();
        let mut line = Self {
            part,
            recorded: recorded.iter().copied().collect(),
            sent: Vec::new(),
            left: 0,
            of: 0,
            periods: 0,
            behind: 0,
        };
        line.next_time();
        line
    }

    /// One tick of the machine's clock.
    pub(super) fn tick(&mut self) {
        self.left -= 1;
        if self.left == 0 {
            // Rounded up to a whole tick: the part of a cycle past the end does not count.
            self.part.clock(self.part.cycles_to(self.periods));
            self.character_time();
            self.next_time();
        }
    }

    /// A character time begins, as long as the format makes it: 8 periods of the baud generator's
    /// output for each half bit.
    fn next_time(&mut self) {
        self.periods = u64::from(half_bits(self.part.format())) * 8;
        self.behind = 0;
        self.look_ahead();
    }

    /// When will the character time have passed, at the divisor there is?
    fn look_ahead(&mut self) {
        let cycles = self.part.cycles_to(self.periods);
        self.left = (cycles * CLOCK_HZ - self.behind).div_ceil(INPUT_HZ);
        self.of = self.left;
    }

    /// Give the part the cycles of its input clock that have passed since it last had some.
    fn catch_up(&mut self) {
        let passed = (self.of - self.left) * INPUT_HZ + self.behind;
        self.behind = passed % CLOCK_HZ;
        self.periods -= self.part.clock(passed / CLOCK_HZ);
        self.of = self.left;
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
                // It may load the divisor, and the baud counter with it.
                self.catch_up();
                self.part.store(address, data as u8);
                self.look_ahead();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tl16c550c::{DATA, IER, LCR, LSR, MCR, MSR, SCR};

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
            assert_eq!(ticks_of(part), ticks, "{lcr:#x}, {divisor}");
        }
        let mut part = Tl16c550c::new();
        part.store(LCR, 0x80);
        part.store(IER, 0xFF);
        part.store(DATA, 0xFF);
        part.store(LCR, 0x1F);
        assert_eq!(ticks_of(part), 34_132_813, "the slowest there is");
    }

    /// How long a character time of this part is, from its beginning.
    fn ticks_of(part: Tl16c550c) -> u64 {
        let mut line = Line::new(&[]);
        line.part = part;
        line.next_time();
        line.left
    }

    /// The line looks ahead and brings the part's clock up to date only when it must. Counting
    /// every cycle of the input clock comes to the same, whatever is loaded and whenever.
    #[test]
    fn looking_ahead_is_counting_every_cycle() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % below
        };
        let mut line = Line::new(&vec![0; 100_000]);
        let mut counting = line.part.clone();
        let (mut fraction, mut periods, mut ended, mut loads) = (0, 7 * 16, 0, 0);
        for tick in 0..3_000_000 {
            line.tick();
            fraction += INPUT_HZ;
            if fraction >= CLOCK_HZ {
                fraction -= CLOCK_HZ;
                periods -= counting.clock(1);
            }
            if periods == 0 {
                (fraction, periods) = (0, u64::from(half_bits(counting.format())) * 8);
                ended += 1;
            }
            assert_eq!(100_000 - line.unread(), ended, "tick {tick}");
            read(&mut line, DATA);
            if random(1000) == 0 {
                line.access(SCR.into(), AccessWidth::B, Some(0)).unwrap();
            }
            if random(1000) == 0 {
                let [low, format] = [random(40), random(64)];
                let (latch, data) = [(DATA, low), (IER, 0)][random(2) as usize];
                for (address, data) in [(LCR, 0x80), (latch, data), (LCR, format)] {
                    line.access(address.into(), AccessWidth::B, Some(data))
                        .unwrap();
                    counting.store(address, data as u8);
                }
                loads += 1;
            }
        }
        assert!(ended > 500 && loads > 2_500, "{ended}, {loads}");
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
