//! The external interrupts of the ATmega328P (data sheet, §13), unit `atmega328p-exint-lab-v0`: pins that interrupt the
//! processor.
//!
//! There are two kinds. The lines INT0 and INT1 each have an interrupt of their own, for an edge or for a low level.
//! Then 23 pins share three interrupts, one for each port, which are asked for when any of the chosen pins changes.
//!
//! The owner says how the pins stand with [`ExternalInterrupts::connect`], whoever drives them, and lets the clock run
//! with [`ExternalInterrupts::advance`]. The clock samples the pins as they stand when a cycle ends. An edge on a line
//! sets its flag there, and the change of a pin sets the flag of its group two cycles later, as Figure 13-1 draws it.
//!
//! A chip that sleeps deeply has no clock here. [`ExternalInterrupts::wakes`] tells which interrupts want it back.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `EDGE-TIME`: an edge on a line sets the flag with the end of the cycle in which it comes.
//! - `SHORT-PULSE`: what is over before the clock samples it was never there.
//! - `SET-AND-CLEAR`: an event that comes in the cycle in which its flag is cleared sets the flag again.
//! - `SENSE-CHANGE`: a write to `EICRA` alone sets no flag.
//! - `WAKE-EDGE`: an edge on a line wakes the chip from every sleep. The data sheet says both.
//! - `HALFWAY`: a change whose flag is not set yet when the clock stops wakes the chip at once.
use crate::atmega328p_bus::{kept, left, Registers};

/// Where the flags of the three groups are, among the data.
pub const PCIFR: u16 = 0x3B;
/// The flags of the two lines.
pub const EIFR: u16 = 0x3C;
/// Which line interrupts.
pub const EIMSK: u16 = 0x3D;
/// Which group interrupts.
pub const PCICR: u16 = 0x68;
/// What a line is watched for, two bits for each.
pub const EICRA: u16 = 0x69;
/// Which pins of the first group are watched. The other two groups follow.
pub const PCMSK0: u16 = 0x6B;
const PCMSK2: u16 = PCMSK0 + 2;

/// The lines, and the groups of pins.
const LINES: u8 = 2;
const GROUPS: usize = 3;
/// The pins that each group has.
const PINS: [u8; GROUPS] = [0xFF, 0x7F, 0xFF];

/// How the pins stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pins {
    /// INT0 and INT1.
    pub lines: u8,
    /// PCINT7 to PCINT0, PCINT14 to PCINT8, and PCINT23 to PCINT16.
    pub groups: [u8; GROUPS],
}

/// The external interrupts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExternalInterrupts {
    /// `EICRA`, `EIMSK` and `EIFR`.
    sense: u8,
    lines_on: u8,
    line_flags: u8,
    /// `PCICR`, the three masks, and `PCIFR`.
    groups_on: u8,
    masks: [u8; GROUPS],
    group_flags: u8,
    /// How the pins stand, and how they stood when the clock last sampled them.
    pins: Pins,
    sampled: Pins,
    /// The groups with a change one cycle ago, and two cycles ago.
    changed: u8,
    settled: u8,
}

impl ExternalInterrupts {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A reset of the chip. The pins stand as before, and that is no change.
    pub fn reset(&mut self) {
        *self = Self {
            pins: self.pins,
            sampled: self.pins,
            ..Self::default()
        };
    }

    /// Say how the pins stand from now on.
    pub fn connect(&mut self, pins: Pins) {
        self.pins = pins;
    }

    /// Let `cycles` of the clock pass, with the pins as they stand.
    pub fn advance(&mut self, cycles: u64) {
        // Nothing moves any more once a change has come through.
        (0..cycles.min(3)).for_each(|_| self.cycle());
    }

    fn cycle(&mut self) {
        self.line_flags |= self.moved();
        self.group_flags |= self.settled;
        self.settled = self.changed;
        self.changed = self.differing();
        self.sampled = self.pins;
    }

    /// The interrupts that are asked for: INT0, INT1, and the three groups, from bit 0 on, as their vectors follow.
    #[must_use]
    pub fn requests(&self) -> u8 {
        self.enabled(self.line_flags | self.low(), self.group_flags)
    }

    /// The same for a chip whose clock stands still: what is asked for, and what will be once the clock runs, if the
    /// pins still stand like this.
    #[must_use]
    pub fn wakes(&self) -> u8 {
        self.enabled(
            self.line_flags | self.low() | self.moved(),
            self.group_flags | self.settled | self.changed | self.differing(),
        )
    }

    /// The processor has taken the interrupt with this bit in [`ExternalInterrupts::requests`]. A low level goes on
    /// asking.
    pub fn taken(&mut self, interrupts: u8) {
        self.line_flags &= !interrupts;
        self.group_flags &= !(interrupts >> LINES);
    }

    fn enabled(&self, lines: u8, groups: u8) -> u8 {
        lines & self.lines_on | (groups & self.groups_on) << LINES
    }

    /// The lines for which `is` holds, which gets what a line is watched for, how it stood, and how it stands.
    fn lines(&self, is: impl Fn(u8, u8, u8) -> bool) -> u8 {
        let at = |pins: Pins, line: u8| pins.lines >> line & 1;
        let holds = |line: &u8| {
            is(
                self.sense >> (2 * line) & 3,
                at(self.sampled, *line),
                at(self.pins, *line),
            )
        };
        (0..LINES)
            .filter(holds)
            .fold(0, |all, line| all | 1 << line)
    }

    /// The lines whose level is watched.
    fn watched_for_a_level(&self) -> u8 {
        self.lines(|sense, _, _| sense == 0)
    }

    /// Those of them that are low.
    fn low(&self) -> u8 {
        self.watched_for_a_level() & !self.pins.lines
    }

    /// The lines with the edge for which they are watched, since the clock last sampled them.
    fn moved(&self) -> u8 {
        self.lines(|sense, before, now| match sense {
            1 => before != now,
            2 => before > now,
            3 => before < now,
            _ => false,
        })
    }

    /// The groups with a pin that is watched and has changed since then.
    fn differing(&self) -> u8 {
        let has_changed = |group: &usize| {
            (self.pins.groups[*group] ^ self.sampled.groups[*group]) & self.masks[*group] != 0
        };
        (0..GROUPS)
            .filter(has_changed)
            .fold(0, |all, group| all | 1 << group)
    }
}

impl Registers for ExternalInterrupts {
    fn read(&mut self, at: u16) -> Option<u8> {
        Some(match at {
            PCIFR => self.group_flags,
            EIFR => self.line_flags,
            EIMSK => self.lines_on,
            PCICR => self.groups_on,
            EICRA => self.sense,
            PCMSK0..=PCMSK2 => self.masks[usize::from(at - PCMSK0)],
            _ => return None,
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        match at {
            PCIFR => self.group_flags = left(self.group_flags, data, bits),
            EIFR => self.line_flags = left(self.line_flags, data, bits),
            EIMSK => self.lines_on = kept(self.lines_on, data, bits) & 0b11,
            PCICR => self.groups_on = kept(self.groups_on, data, bits) & 0b111,
            EICRA => {
                self.sense = kept(self.sense, data, bits) & 0b1111;
                self.line_flags &= !self.watched_for_a_level();
            }
            PCMSK0..=PCMSK2 => {
                let group = usize::from(at - PCMSK0);
                self.masks[group] = kept(self.masks[group], data, bits) & PINS[group];
            }
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
