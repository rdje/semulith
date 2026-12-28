//! The serial line of the board: the part, and the terminal at the other end (`D-VIRT-UART-WIRE`).
use super::CLOCK_HZ;
use crate::tl16c550c::{Ear, Frame, Leaving, Notes, Tl16c550c, CTS, DCD, DLAB, DSR, LCR};
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;

/// The input clock of this board's part, in Hz. The baud rate is a sixteenth of it, divided by the divisor.
const INPUT_HZ: u64 = 3_686_400;

/// Ticks after which the line is looked at when nothing is due on it.
const NOTHING_DUE: u64 = 1 << 32;

/// The other end of the line. It sends a recording and keeps what it receives, in the part's own
/// format and at its speed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Terminal {
    /// What has not arrived. While the terminal sends, the first of them is on the line.
    recorded: VecDeque<u8>,
    /// The guest has set a format, so the terminal knows how to send.
    ready: bool,
    sending: Option<Leaving>,
    ear: Ear,
    sent: Vec<u8>,
}

carried!(Terminal {
    recorded,
    ready,
    sending,
    ear,
    sent
});

impl Terminal {
    /// The periods until it does something by itself.
    fn next_change(&self) -> Option<u16> {
        let sending = self.sending.map(|leaving| leaving.next());
        [sending, self.ear.next()].into_iter().flatten().min()
    }

    /// `periods` pass, no more than [`Terminal::next_change`]. A character that arrives with an
    /// error is not shown, and neither is a break.
    fn pass(&mut self, periods: u16) {
        if let Some((character, 0)) = self.ear.pass(periods) {
            self.sent.push(character);
        }
        if let Some(leaving) = &mut self.sending {
            leaving.pass(periods);
            if periods > 0 && leaving.arrives() {
                self.recorded.pop_front();
            }
        }
        self.sending = self.sending.filter(|leaving| leaving.left() > 0);
    }

    /// Whether it marks. A new character begins if the one before has left and the part has a place.
    fn marks(&mut self, part: &Tl16c550c) -> bool {
        if self.ready && self.sending.is_none() && part.has_a_place() {
            let character = self.recorded.front();
            self.sending = character.map(|c| Leaving::new(Frame::new(*c, part.format())));
        }
        self.sending.is_none_or(|leaving| leaving.marks())
    }
}

/// The serial port with its line: a recording that arrives, and a console that keeps what is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Ticks in a second, and cycles of the part's input clock in one.
    clock_hz: u64,
    input_hz: u64,
    part: Tl16c550c,
    terminal: Terminal,
    /// Ticks until something happens on the line.
    left: u64,
    /// What `left` was when the part's clock was last brought up to the machine's.
    of: u64,
    /// The input clock's cycles run a little behind the ticks: the part of one that had passed
    /// then, in units of 1 / `clock_hz`.
    behind: u64,
}

carried!(Line {
    clock_hz,
    input_hz,
    part,
    terminal,
    left,
    of,
    behind
});

impl Line {
    pub(crate) fn new(recorded: &[u8]) -> Self {
        Self::at(CLOCK_HZ, INPUT_HZ, recorded)
    }

    /// [`Line::new`], where a second has `clock_hz` ticks and `input_hz` cycles of the part's input clock.
    pub(crate) fn at(clock_hz: u64, input_hz: u64, recorded: &[u8]) -> Self {
        let mut part = Tl16c550c::new();
        // The terminal was ready before the reset ended, so MSR reports no change.
        part.drive(CTS | DSR | DCD);
        part.master_reset();
        let mut line = Self {
            clock_hz,
            input_hz,
            part,
            terminal: Terminal {
                recorded: recorded.iter().copied().collect(),
                ready: false,
                sending: None,
                ear: Ear::default(),
                sent: Vec::new(),
            },
            left: 0,
            of: 0,
            behind: 0,
        };
        line.settle();
        line
    }

    /// One tick of the machine's clock.
    pub(crate) fn tick(&mut self) {
        self.left -= 1;
        if self.left == 0 {
            self.catch_up();
            self.settle();
        }
    }

    /// Give both ends the time that has passed since they last had some.
    fn catch_up(&mut self) {
        let passed = (self.of - self.left) * self.input_hz + self.behind;
        self.behind = passed % self.clock_hz;
        self.of = self.left;
        self.clock(passed / self.clock_hz);
    }

    /// `cycles` of the input clock pass, no more than to the next change at either end.
    fn clock(&mut self, cycles: u64) {
        let periods = self.part.clock(cycles);
        if self.terminal.next_change().is_some() {
            self.terminal.pass(periods as u16);
        }
    }

    /// Something may have changed at one end. Tell the other, and look when the next change is due.
    fn settle(&mut self) {
        let marks = self.terminal.marks(&self.part);
        self.part.line_in(marks);
        self.terminal
            .ear
            .hear(self.part.line_out(), self.part.format());
        // Rounded up to a whole tick. The rest of it counts for the next change.
        self.left = self.cycles_to_change().map_or(NOTHING_DUE, |cycles| {
            (cycles * self.clock_hz - self.behind).div_ceil(self.input_hz)
        });
        self.of = self.left;
    }

    /// The cycles of the input clock until something changes at either end.
    fn cycles_to_change(&self) -> Option<u64> {
        [self.part.next_change(), self.terminal.next_change()]
            .into_iter()
            .flatten()
            .min()
            .map(|periods| self.part.cycles_to(periods.into()))
    }

    /// A load, or a store of `data`, of one byte: the registers are one byte apart.
    pub(crate) fn access(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        if width != AccessWidth::B {
            return Err(Failure::AccessFault);
        }
        let address = offset as u8;
        self.catch_up();
        let value = match data {
            None => self.part.load(address).into(),
            Some(data) => {
                self.part.store(address, data as u8);
                self.terminal.ready |= address & 7 == LCR && data as u8 & DLAB == 0;
                0
            }
        };
        self.settle();
        Ok(value)
    }

    /// The run is over: the other end stops sending, the characters in the transmitter leave, and the
    /// console is whole.
    pub(crate) fn finish(&mut self) -> &[u8] {
        self.catch_up();
        self.terminal.ready = false;
        self.terminal.sending = None;
        self.settle();
        while self.part.sends() || self.terminal.ear.hears() {
            let Some(cycles) = self.cycles_to_change() else {
                break;
            };
            self.clock(cycles);
            self.settle();
        }
        &self.terminal.sent
    }

    /// The other end sends `characters` too, after what it is still sending.
    pub(crate) fn will_arrive(&mut self, characters: &[u8]) {
        self.terminal.recorded.extend(characters);
        self.catch_up();
        self.settle();
    }

    /// The run is over: what has not arrived, first the character that was on the line.
    pub(crate) fn take_input(&mut self) -> Vec<u8> {
        self.terminal.recorded.drain(..).collect()
    }

    /// The part asks for the hart's attention: the level of its pin INTRPT.
    #[must_use]
    pub fn interrupt(&self) -> bool {
        self.part.interrupt()
    }

    /// Nothing is due on the line: until the guest or the other end begins something, it stays as it is.
    #[must_use]
    pub fn rests(&self) -> bool {
        self.cycles_to_change().is_none()
    }

    /// What the guest has sent so far.
    #[must_use]
    pub fn sent(&self) -> &[u8] {
        &self.terminal.sent
    }

    /// Recorded characters that have not arrived.
    #[must_use]
    pub fn unread(&self) -> usize {
        self.terminal.recorded.len()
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
    use crate::tl16c550c::{DATA, FCR, IER, LSR, MCR, MSR};

    fn read(line: &mut Line, address: u8) -> u64 {
        line.access(address.into(), AccessWidth::B, None).unwrap()
    }

    fn write(line: &mut Line, stores: &[(u8, u8)]) {
        for (address, data) in stores {
            line.access((*address).into(), AccessWidth::B, Some((*data).into()))
                .unwrap();
        }
    }

    /// The ticks until `there` holds.
    fn until(line: &mut Line, there: impl Fn(&mut Line) -> bool) -> u64 {
        let mut ticks = 0;
        while !there(line) {
            line.tick();
            ticks += 1;
        }
        ticks
    }

    /// The start bit, the word, its parity and the stop bits, at a divisor. The first character
    /// arrives in the middle of its first stop bit, and the next a whole character later.
    #[test]
    fn a_character_takes_as_long_as_its_format_and_divisor_make_it() {
        // (LCR, divisor, ticks to the first arrival, ticks from there to the second).
        for (lcr, divisor, first, second) in [
            (0x03, 1, 413, 434),     // 9.5 and 10 bits at 230,400 baud: 41.2 and 43.4 us
            (0x03, 0, 413, 434),     // a divisor of 0 counts as 1
            (0x03, 2, 825, 868),     // at 115,200 baud
            (0x03, 24, 9896, 10417), // at 9,600 baud
            (0x1F, 1, 456, 521),     // 8 bits, even parity, two stop bits: 10.5 and 12
            (0x00, 1, 283, 303),     // 5 bits, one stop bit: 6.5 and 7
            (0x04, 1, 283, 325),     // 5 bits, one and a half: 6.5 and 7.5
            (0x05, 1, 326, 390),     // 6 bits, two: 7.5 and 9
        ] {
            let mut line = Line::new(&[1, 2]);
            write(&mut line, &[(LCR, 0x80), (DATA, divisor), (LCR, lcr)]);
            let arrived = |line: &mut Line| read(line, LSR) & 1 != 0;
            assert_eq!(until(&mut line, arrived), first, "{lcr:#x}, {divisor}");
            assert_eq!(read(&mut line, DATA), 1);
            let next = until(&mut line, arrived);
            assert!(next.abs_diff(second) <= 1, "{lcr:#x}, {divisor}: {next}");
            assert_eq!(read(&mut line, DATA), 2);
        }
    }

    /// The line looks ahead, and moves both ends only when something is due. Moving them at every tick
    /// comes to the same, whatever the guest does and whenever.
    #[test]
    fn looking_ahead_is_moving_at_every_tick() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % below
        };
        let recorded: Vec<u8> = (0..20_000).map(|n| (n % 251) as u8).collect();
        let mut lines = [Line::new(&recorded), Line::new(&recorded)];
        let (mut reads, mut written) = (0, 0);
        for tick in 0..2_000_000 {
            let (asked, address, data) = (random(300), random(8), random(256));
            for (number, line) in lines.iter_mut().enumerate() {
                line.tick();
                if number == 1 {
                    line.catch_up();
                    line.settle();
                }
            }
            assert_eq!(lines[0].sent().len(), lines[1].sent().len(), "tick {tick}");
            if asked > 5 {
                continue;
            }
            let (address, data) = (address as u8, data as u8);
            let stores = match (asked, address) {
                // A speed and a format, now and then with parity, more stop bits or a break.
                (0, _) => vec![
                    (LCR, 0x80),
                    (DATA, data & 3),
                    (LCR, if data < 128 { 3 } else { data & 0x7F }),
                ],
                (1, IER) => vec![(IER, 0)],
                (1, LCR) => vec![(LCR, 3)],
                (1, MCR) => vec![(MCR, data & 0x2F)],
                (1, _) => vec![(address, data)],
                (2, _) => vec![(LCR, 3), (DATA, data)],
                _ => Vec::new(),
            };
            let answers = lines.each_mut().map(|line| {
                write(line, &stores);
                read(line, address)
            });
            assert_eq!(answers[0], answers[1], "tick {tick}");
            reads += 1;
            written += u32::from(asked == 2);
        }
        let [ahead, always] = lines.each_mut().map(|line| line.finish().to_vec());
        assert_eq!(ahead, always);
        assert_eq!(lines[0].unread(), lines[1].unread());
        assert!(reads > 10_000 && written > 5_000, "{reads}, {written}");
        assert!(ahead.len() > 1_000, "{} characters shown", ahead.len());
        assert!(lines[0].unread() < 19_000, "{} unread", lines[0].unread());
    }

    /// The other end holds CTS, DSR and DCD active, and sends nothing before the guest has set a format.
    #[test]
    fn a_recording_waits_for_a_format() {
        let mut line = Line::new(&[0xFF]);
        // All eight bits: nothing has changed since the reset.
        assert_eq!(read(&mut line, MSR), u64::from(CTS | DSR | DCD));
        write(&mut line, &[(LCR, 0x83), (FCR, 1)]);
        for _ in 0..2_000 {
            line.tick();
        }
        assert_eq!((line.unread(), read(&mut line, LSR)), (1, 0x60));
        write(&mut line, &[(LCR, 3)]);
        // 9.5 bit times, of which some of the first period had passed.
        let ticks = until(&mut line, |line| read(line, LSR) == 0x61);
        assert!((410..=413).contains(&ticks), "{ticks}");
        assert_eq!((line.unread(), read(&mut line, DATA)), (0, 0xFF));
    }

    /// The other end sends while the part has a place, so nothing is overrun.
    #[test]
    fn a_recording_waits_for_a_place() {
        let text: Vec<u8> = (0..40).collect();
        let mut line = Line::new(&text);
        write(&mut line, &[(LCR, 3), (FCR, 1)]);
        for wanted in [24, 23] {
            for _ in 0..20_000 {
                line.tick();
            }
            assert_eq!((line.unread(), read(&mut line, LSR)), (wanted, 0x61));
            read(&mut line, DATA);
        }
        for character in 2..40 {
            until(&mut line, |line| read(line, LSR) == 0x61);
            assert_eq!(read(&mut line, DATA), character);
        }
    }

    /// A character has arrived in the middle of its stop bit. Until then the recording holds it.
    #[test]
    fn a_character_on_the_line_has_not_arrived() {
        // With a second stop bit the first character arrives no later, and the next one does.
        for (lcr, ticks, left) in [
            (3, 0, 3),
            (3, 412, 3),
            (3, 413, 2),
            (3, 846, 2),
            (3, 848, 1),
            (7, 412, 3),
            (7, 413, 2),
            (7, 889, 2),
            (7, 891, 1),
        ] {
            let mut line = Line::new(b"abc");
            write(&mut line, &[(FCR, 1), (LCR, lcr)]);
            for _ in 0..ticks {
                line.tick();
            }
            line.finish();
            assert_eq!(line.unread(), left, "{lcr}, after {ticks} ticks");
            assert_eq!(line.take_input(), b"abc"[3 - left..], "{lcr}, {ticks}");
        }
    }

    /// What the transmitter holds when a run ends still leaves, and nothing arrives meanwhile.
    #[test]
    fn nothing_arrives_after_the_end_of_a_run() {
        let mut line = Line::new(b"abc");
        write(&mut line, &[(FCR, 1), (LCR, 3)]);
        until(&mut line, |line| read(line, LSR) & 1 != 0);
        for character in b"a long answer" {
            write(&mut line, &[(DATA, *character)]);
        }
        assert_eq!(line.finish(), b"a long answer");
        assert_eq!(line.take_input(), b"bc");
    }

    /// In loop-back the part does not hear the line, so the recording waits.
    #[test]
    fn a_recording_waits_through_loop_back() {
        let mut line = Line::new(&[1]);
        write(&mut line, &[(MCR, 0x10), (LCR, 3)]);
        for _ in 0..1000 {
            line.tick();
        }
        assert_eq!((line.unread(), read(&mut line, LSR)), (1, 0x60));
        write(&mut line, &[(MCR, 0)]);
        until(&mut line, |line| read(line, LSR) == 0x61);
        assert_eq!((line.unread(), read(&mut line, DATA)), (0, 1));
    }

    /// A break is on the line for as long as LCR asks, with a character behind it or not, and the
    /// console shows none of it.
    #[test]
    fn a_break_shows_nothing_on_the_console() {
        let mut line = Line::new(&[]);
        for (address, data) in [(LCR, 3), (DATA, b'a'), (LCR, 0x43), (DATA, b'b'), (LCR, 3)] {
            write(&mut line, &[(address, data)]);
            for _ in 0..2_000 {
                line.tick();
            }
        }
        write(&mut line, &[(DATA, b'c')]);
        assert_eq!(line.finish(), b"ac");
    }
}
