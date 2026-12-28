//! Clocks that each break one of the contract's 29 obligations, for its negative checks.
use super::super::*;

/// A clock that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// CLEAR_INTERRUPT is at 0x10, as in the older description, and IRQ_ENABLED at 0x1C.
    OlderMap,
    /// The word at 0x24 reads as 0.
    AnswersBehindItsEnd,
    /// The word at 0x20 reads as ones.
    OnesInTheGap,
    /// A 0 in ALARM_STATUS stops the alarm.
    StatusCanBeWritten,
    /// One byte can be read.
    AnswersBytes,
    /// The time is in microseconds.
    CountsMicroseconds,
    /// The time moves on when a microsecond is full.
    MovesByTheMicrosecond,
    /// The board's date is not taken.
    BeginsWithZero,
    /// TIME_HIGH gives the half of the moment at which it is read.
    HighHalfOfNow,
    /// Before the first read TIME_HIGH gives the half of the date at which the machine was switched on.
    KeepsTheStart,
    /// The half that is not written becomes 0.
    ClearsTheOtherHalf,
    /// A write of the time moves the alarm that waits.
    AlarmFollowsTheTime,
    /// A write of ALARM_HIGH sets the alarm.
    HighHalfSets,
    /// A write of ALARM_LOW does not set the alarm.
    LowHalfDoesNotSet,
    /// The alarm rings a nanosecond after its time.
    RingsOneLater,
    /// An alarm for the past or the present never rings.
    NeverRingsForThePast,
    /// Whether an alarm is for the past is decided on signed numbers.
    ComparesSigned,
    /// An alarm that is centuries ahead rings at once.
    RingsWhenFar,
    /// Setting the alarm ends the request of the one before.
    SettingClearsTheRequest,
    /// The alarm time reads as 0 when nothing waits.
    ForgetsWhatRang,
    /// ALARM_STATUS stays 1 when the alarm has rung.
    StatusStays,
    /// A due alarm rings when a program reads a register.
    RingsWhenRead,
    /// The line shows the request whether or not interrupts are enabled.
    IgnoresTheEnable,
    /// IRQ_ENABLED reads as it was written.
    KeepsEveryBit,
    /// A request that comes while interrupts are not enabled is lost.
    ForgetsWhileDisabled,
    /// CLEAR_ALARM ends the request too.
    StopEndsTheRequest,
    /// CLEAR_INTERRUPT looks at bit 0 of what is written.
    ClearsWithAOneOnly,
    /// A reset leaves the alarm waiting.
    AlarmOutlivesTheReset,
    /// A reset starts the time from the board's date.
    ResetStartsTheTime,
}

/// The clock under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: Goldfish,
    wrong: Option<Wrong>,
    date: u64,
    /// What a wrong clock remembers and the model does not.
    memory: u64,
    was_read: bool,
    late: bool,
}

impl Port {
    pub fn new(date: u64, wrong: Option<Wrong>) -> Self {
        let begins = match wrong {
            Some(Wrong::BeginsWithZero) => 0,
            _ => date,
        };
        Self {
            part: Goldfish::new(begins),
            wrong,
            date,
            memory: 0,
            was_read: false,
            late: false,
        }
    }

    pub fn line(&self) -> bool {
        match self.wrong {
            Some(Wrong::IgnoresTheEnable) => self.part.pending,
            _ => self.part.line(),
        }
    }

    pub fn reset(&mut self) {
        let waits = self.part.waits;
        self.part.reset();
        match self.wrong {
            Some(Wrong::AlarmOutlivesTheReset) => self.part.waits = waits,
            Some(Wrong::ResetStartsTheTime) => self.part.time = self.date,
            _ => {}
        }
    }

    pub fn pass(&mut self, ns: u64) {
        let waited = self.part.waits;
        let rings = waited.is_some_and(|left| left <= ns);
        match self.wrong {
            Some(Wrong::CountsMicroseconds) => return self.part.pass(ns / 1000),
            Some(Wrong::MovesByTheMicrosecond) => {
                self.memory += ns;
                self.part.pass(self.memory / 1000 * 1000);
                self.memory %= 1000;
                return;
            }
            Some(Wrong::RingsOneLater) if waited == Some(ns) => {
                self.part.waits = Some(ns + 1);
            }
            Some(Wrong::RingsWhenRead) if rings => {
                self.part.waits = None;
                self.late = true;
            }
            Some(Wrong::ForgetsWhileDisabled) if rings && !self.part.enabled => {
                self.part.waits = None;
            }
            Some(Wrong::StatusStays) if rings => self.memory = 1,
            _ => {}
        }
        self.part.pass(ns);
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let mut offset = offset;
        match (self.wrong, offset) {
            (Some(Wrong::OlderMap), IRQ_ENABLED | CLEAR_INTERRUPT) => offset ^= 0x0C,
            (Some(Wrong::AnswersBehindItsEnd), SIZE) => return Ok(0),
            (Some(Wrong::OnesInTheGap), 0x20) => return Ok(0xFFFF_FFFF),
            (Some(Wrong::AnswersBytes), _) if width == AccessWidth::B => return Ok(0),
            (Some(Wrong::HighHalfOfNow), TIME_HIGH) => return Ok(self.part.time >> 32),
            (Some(Wrong::KeepsTheStart), TIME_HIGH) if !self.was_read => {
                return Ok(self.date >> 32);
            }
            (Some(Wrong::ForgetsWhatRang), ALARM_LOW | ALARM_HIGH) if self.part.waits.is_none() => {
                return Ok(0);
            }
            (Some(Wrong::StatusStays), ALARM_STATUS) if self.memory == 1 => return Ok(1),
            (Some(Wrong::KeepsEveryBit), IRQ_ENABLED) => return Ok(self.memory),
            (Some(Wrong::RingsWhenRead), _) if self.late => {
                self.late = false;
                self.part.pending = true;
            }
            _ => {}
        }
        self.was_read |= offset == TIME_LOW;
        self.part.load(offset, width)
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let (mut offset, before) = (offset, self.part.clone());
        match (self.wrong, offset) {
            (Some(Wrong::OlderMap), IRQ_ENABLED | CLEAR_INTERRUPT) => offset ^= 0x0C,
            (Some(Wrong::StatusCanBeWritten), ALARM_STATUS) if data & 1 == 0 => {
                offset = CLEAR_ALARM;
            }
            (Some(Wrong::ClearsWithAOneOnly), CLEAR_INTERRUPT) if data & 1 == 0 => return Ok(()),
            (Some(Wrong::KeepsEveryBit), IRQ_ENABLED) => self.memory = data & 0xFFFF_FFFF,
            _ => {}
        }
        self.part.store(offset, width, data)?;
        let part = &mut self.part;
        match (self.wrong, offset) {
            (Some(Wrong::ClearsTheOtherHalf), TIME_LOW) => part.time &= 0xFFFF_FFFF,
            (Some(Wrong::ClearsTheOtherHalf), TIME_HIGH) => part.time = part.time >> 32 << 32,
            (Some(Wrong::AlarmFollowsTheTime), TIME_LOW | TIME_HIGH) if part.waits.is_some() => {
                part.waits = Some(part.alarm.saturating_sub(part.time));
            }
            (Some(Wrong::HighHalfSets), ALARM_HIGH) => {
                let low = part.alarm & 0xFFFF_FFFF;
                part.store(ALARM_LOW, AccessWidth::W, low)?;
            }
            (Some(Wrong::LowHalfDoesNotSet), ALARM_LOW) => {
                part.waits = before.waits;
                part.pending = before.pending;
            }
            (Some(Wrong::NeverRingsForThePast), ALARM_LOW) if part.waits.is_none() => {
                part.pending = before.pending;
            }
            (Some(Wrong::ComparesSigned), ALARM_LOW) if (part.alarm as i64) < part.time as i64 => {
                part.ring();
            }
            (Some(Wrong::RingsWhenFar), ALARM_LOW) if part.waits > Some(1 << 63) => part.ring(),
            (Some(Wrong::SettingClearsTheRequest), ALARM_LOW) if part.waits.is_some() => {
                part.pending = false;
            }
            (Some(Wrong::ForgetsWhileDisabled), ALARM_LOW) if !part.enabled => part.pending = false,
            (Some(Wrong::StopEndsTheRequest), CLEAR_ALARM) => part.pending = false,
            _ => {}
        }
        Ok(())
    }
}
