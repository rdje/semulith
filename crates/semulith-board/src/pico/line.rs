//! The other end of a serial line, by its levels: a terminal at an adapter, 8 bits, no parity, one stop bit.

use std::collections::VecDeque;

const SECOND: u64 = 1_000_000_000_000;

/// Time in picoseconds, exact to the last cycle whatever clock counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Time {
    picoseconds: u64,
    hz: u64,
    /// What is left of a picosecond, in parts of a cycle of `hz`.
    part: u64,
}

impl Time {
    /// So many cycles pass, `hz` of which make a second.
    pub fn passes(&mut self, cycles: u64, hz: u64) {
        if self.hz != hz {
            // Less than a picosecond is lost when a program changes its clock.
            (self.hz, self.part) = (hz, 0);
        }
        let parts = self.part + cycles * SECOND;
        self.picoseconds += parts / hz;
        self.part = parts % hz;
    }

    /// The picoseconds since the beginning.
    #[must_use]
    pub const fn now(&self) -> u64 {
        self.picoseconds
    }
}

/// A character that is on its way to the terminal.
#[derive(Clone, Copy, Debug)]
struct Coming {
    start: u64,
    /// So many bits have been read, the first one into bit 0.
    count: u32,
    bits: u32,
}

/// The terminal.
#[derive(Clone, Debug)]
pub struct Line {
    /// How long a bit lasts.
    bit: u64,
    /// The level that comes, and since when.
    level: bool,
    since: u64,
    comes: Option<Coming>,
    heard: Vec<u8>,
    /// Characters without an end where one belongs, and how long the shortest level has lasted, disturbances aside.
    broken: u64,
    shortest: u64,
    /// What it still has to send, and the character that goes, with its beginning.
    waiting: VecDeque<u8>,
    goes: Option<(u64, u8)>,
    /// Since when somebody has listened.
    listened: Option<u64>,
}

impl Line {
    /// A terminal at `rate` bits a second.
    #[must_use]
    pub fn new(rate: u64) -> Self {
        Self {
            bit: SECOND / rate,
            level: true,
            since: 0,
            comes: None,
            heard: Vec::new(),
            broken: 0,
            shortest: u64::MAX,
            waiting: VecDeque::new(),
            goes: None,
            listened: None,
        }
    }

    /// The line has had its last level up to now, and has `level` from now on.
    pub fn has(&mut self, now: u64, level: bool) {
        while let Some(coming) = &mut self.comes {
            // In the middle of each bit.
            if coming.start + self.bit * u64::from(coming.count) + self.bit / 2 >= now {
                break;
            }
            coming.bits |= u32::from(self.level) << coming.count;
            coming.count += 1;
            match (coming.count, self.level) {
                // It was no beginning, only a disturbance.
                (1, true) => self.comes = None,
                (10, true) => {
                    self.heard.push((coming.bits >> 1) as u8);
                    self.comes = None;
                }
                (10, false) => {
                    self.broken += 1;
                    self.comes = None;
                }
                _ => {}
            }
        }
        if level == self.level {
            return;
        }
        let lasted = now - self.since;
        if lasted >= self.bit / 16 {
            self.shortest = self.shortest.min(lasted);
        }
        if self.comes.is_none() && !level {
            self.comes = Some(Coming {
                start: now,
                count: 0,
                bits: 0,
            });
        }
        (self.level, self.since) = (level, now);
    }

    /// The level that the terminal gives its own line. A character goes only if somebody `listens`, and the first one after the line has been
    /// at rest for as long as a character lasts: a port that was switched on while its pin was low needs that to find a beginning.
    pub fn gives(&mut self, now: u64, listens: bool) -> bool {
        if let Some((start, byte)) = self.goes {
            let count = (now - start) / self.bit;
            if count < 10 {
                return (1 << 9 | u32::from(byte) << 1) >> count & 1 != 0;
            }
            self.goes = None;
        }
        self.listened = listens.then(|| self.listened.unwrap_or(now));
        if self
            .listened
            .is_some_and(|since| now - since >= 10 * self.bit)
        {
            self.goes = self.waiting.pop_front().map(|byte| (now, byte));
        }
        self.goes.is_none()
    }

    /// It has these characters to send too, after all others.
    pub fn sends(&mut self, characters: &[u8]) {
        self.waiting.extend(characters);
    }

    /// What it has read.
    #[must_use]
    pub fn heard(&self) -> &[u8] {
        &self.heard
    }

    /// Characters that did not end where they should, and the rate in bits a second at which the shortest level would be one bit.
    #[must_use]
    pub const fn broken(&self) -> (u64, u64) {
        (self.broken, SECOND / self.shortest)
    }

    /// How many characters it has not sent yet, with the one that is on its way.
    #[must_use]
    pub fn left(&self) -> usize {
        self.waiting.len() + usize::from(self.goes.is_some())
    }

    /// A character is on the line, in one direction or the other.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.comes.is_some() || self.goes.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line at 100,000 bits a second, so that a bit lasts 10 microseconds, and the levels at the other end.
    fn listens(levels: &[(u64, bool)]) -> Line {
        let mut line = Line::new(100_000);
        // One that lasts half a microsecond.
        line.has(100, false);
        line.has(500_100, true);
        for (at, level) in levels {
            line.has(at * 1_000_000, *level);
        }
        line
    }

    #[test]
    fn it_reads_in_the_middle_of_each_bit() {
        // 0x55: a level for each bit.
        let mut levels: Vec<_> = (0..10).map(|n| (100 + 10 * n, n % 2 == 1)).collect();
        levels.push((300, true));
        assert_eq!(listens(&levels).heard(), b"U");
        // Each edge may come almost half a bit too early or too late.
        for (late, wanted) in [(4, &b"U"[..]), (6, &[])] {
            let moved: Vec<_> = levels
                .iter()
                .enumerate()
                .map(|(n, (at, level))| (at + if n % 2 == 1 { late } else { 0 }, *level))
                .collect();
            let line = listens(&moved);
            assert!(line.heard() == wanted, "{late}: {:?}", line.heard());
        }
    }

    #[test]
    fn what_is_no_character() {
        // Two microseconds are a disturbance.
        let line = listens(&[(10, false), (12, true), (300, true)]);
        assert_eq!(
            (line.heard(), line.broken().0, line.is_busy()),
            (&[][..], 0, false)
        );
        // The line stays low for longer than a character: one that does not end, and no other one.
        let line = listens(&[(10, false), (400, true), (600, true)]);
        assert_eq!((line.heard(), line.broken().0), (&[][..], 1));
        // A character at twice the rate, and what it says about that.
        let mut levels: Vec<_> = (0..10).map(|n| (100 + 5 * n, n % 2 == 1)).collect();
        levels.extend([(150, false), (260, true), (500, true)]);
        assert_eq!(listens(&levels).broken(), (1, 200_000));
    }

    #[test]
    fn it_sends_when_somebody_listens() {
        let mut line = Line::new(100_000);
        line.sends(b"A\x80");
        assert!(line.gives(5, false));
        assert_eq!((line.left(), line.is_busy()), (2, false));
        // It waits as long as a character lasts, again if the listener was away.
        let (begin, bit) = (1_000_000, 10_000_000);
        assert!(line.gives(begin, true) && line.gives(begin + 9 * bit, true));
        assert!(line.gives(begin + 10 * bit - 1, false));
        let start = begin + 21 * bit;
        assert!(line.gives(start - 10 * bit, true) && line.gives(start - 1, true));
        assert_eq!((line.left(), line.is_busy()), (2, false));
        assert!(!line.gives(start, true));
        assert_eq!((line.left(), line.is_busy()), (2, true));
        let mut other = Line::new(100_000);
        for at in (0..400).map(|n| start + n * 1_000_000) {
            let level = line.gives(at, true);
            other.has(at, level);
        }
        assert_eq!(other.heard(), b"A\x80");
        assert_eq!((line.left(), line.is_busy()), (0, false));
    }

    #[test]
    fn time_is_exact() {
        let mut time = Time::default();
        for _ in 0..3_000_000 {
            time.passes(1, 3_000_000);
        }
        assert_eq!(time.now(), SECOND);
        time.passes(2, 7);
        assert_eq!(time.now(), SECOND + 285_714_285_714);
        time.passes(5, 7);
        assert_eq!(time.now(), 2 * SECOND);
        time.passes(125, 125_000_000);
        assert_eq!(time.now(), 2 * SECOND + 1_000_000);
    }
}
