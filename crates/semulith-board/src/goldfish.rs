//! The goldfish real-time clock of QEMU's RISC-V machine, unit `goldfish-rtc-lab-v0`: the date in
//! nanoseconds, and an alarm.
//!
//! The model never asks the computer on which it runs for the time. The board says at which date it is
//! switched on ([`Goldfish::new`]) and how much time has passed ([`Goldfish::pass`]), and it sees the
//! interrupt line ([`Goldfish::line`]).
//!
//! The source leaves six points open. A board that composes the device answers each in its description;
//! until one does, the model does this:
//!
//! - `WIDTH-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `GRAIN`: the time moves by what the board says, at once.
//! - `START`: the board's date.
//! - `READ-HIGH-FIRST`: 0.
//! - `ALARM-FAR`: such an alarm waits, like any other.
//! - `RING-DELAY`: none. It rings in the [`Goldfish::pass`] that reaches its time.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the low half of the time. A read keeps the high half.
pub const TIME_LOW: u64 = 0x00;
/// Offset of the high half of the time that was kept last.
pub const TIME_HIGH: u64 = 0x04;
/// Offset of the low half of the alarm time. A write sets the alarm.
pub const ALARM_LOW: u64 = 0x08;
/// Offset of the high half of the alarm time.
pub const ALARM_HIGH: u64 = 0x0C;
/// Offset of the bit that lets a request raise the line.
pub const IRQ_ENABLED: u64 = 0x10;
/// Offset whose writes stop the alarm.
pub const CLEAR_ALARM: u64 = 0x14;
/// Offset of the bit that says that an alarm waits.
pub const ALARM_STATUS: u64 = 0x18;
/// Offset whose writes end the request.
pub const CLEAR_INTERRUPT: u64 = 0x1C;
/// How many bytes the block has.
pub const SIZE: u64 = 0x24;

/// One clock.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Goldfish {
    /// Nanoseconds since the beginning of 1970, if no program has written it.
    time: u64,
    /// The high half of the time at the last read of the low one.
    kept: u32,
    alarm: u64,
    /// The nanoseconds that an alarm has left.
    waits: Option<u64>,
    pending: bool,
    enabled: bool,
    off_map: u64,
}

carried!(Goldfish {
    time,
    kept,
    alarm,
    waits,
    pending,
    enabled,
    off_map
});

/// `whole` with `half` as its high or its low half.
fn with_half(whole: u64, high: bool, half: u32) -> u64 {
    if high {
        u64::from(half) << 32 | whole & 0xFFFF_FFFF
    } else {
        whole >> 32 << 32 | u64::from(half)
    }
}

impl Goldfish {
    /// The clock of a machine that is switched on at `date`, in nanoseconds since the beginning of 1970.
    #[must_use]
    pub fn new(date: u64) -> Self {
        Self {
            time: date,
            ..Self::default()
        }
    }

    /// A reset. The time goes on, and so does what was kept of it.
    pub fn reset(&mut self) {
        self.alarm = 0;
        self.waits = None;
        self.pending = false;
        self.enabled = false;
    }

    /// `ns` nanoseconds pass.
    pub fn pass(&mut self, ns: u64) {
        self.time = self.time.wrapping_add(ns);
        if let Some(left) = self.waits {
            if left <= ns {
                self.ring();
            } else {
                self.waits = Some(left - ns);
            }
        }
    }

    /// The time as it is now.
    #[must_use]
    pub fn time(&self) -> u64 {
        self.time
    }

    /// In how many nanoseconds the alarm rings, if one waits.
    #[must_use]
    pub fn waits(&self) -> Option<u64> {
        self.waits
    }

    /// The level of the interrupt line.
    #[must_use]
    pub fn line(&self) -> bool {
        self.pending && self.enabled
    }

    /// Whether a request may raise the line.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Accesses inside the block that reached no register, or not in this direction. A program cannot see it.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    /// A guest load of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits and behind the end of the block.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        inside(offset, width)?;
        Ok(match offset {
            TIME_LOW => {
                self.kept = (self.time >> 32) as u32;
                self.time & 0xFFFF_FFFF
            }
            TIME_HIGH => self.kept.into(),
            ALARM_LOW => self.alarm & 0xFFFF_FFFF,
            ALARM_HIGH => self.alarm >> 32,
            IRQ_ENABLED => self.enabled.into(),
            ALARM_STATUS => self.waits.is_some().into(),
            _ => {
                self.off_map += 1;
                0
            }
        })
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Goldfish::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        inside(offset, width)?;
        let word = data as u32;
        match offset {
            TIME_LOW | TIME_HIGH => self.time = with_half(self.time, offset == TIME_HIGH, word),
            ALARM_HIGH => self.alarm = with_half(self.alarm, true, word),
            ALARM_LOW => {
                self.alarm = with_half(self.alarm, false, word);
                match self.alarm.checked_sub(self.time) {
                    None | Some(0) => self.ring(),
                    later => self.waits = later,
                }
            }
            IRQ_ENABLED => self.enabled = word & 1 != 0,
            CLEAR_ALARM => self.waits = None,
            CLEAR_INTERRUPT => self.pending = false,
            _ => self.off_map += 1,
        }
        Ok(())
    }

    fn ring(&mut self) {
        self.waits = None;
        self.pending = true;
    }
}

/// Hold an access to a word inside the block.
fn inside(offset: u64, width: AccessWidth) -> Result<(), Failure> {
    one_word(offset, width)?;
    if offset < SIZE {
        Ok(())
    } else {
        Err(Failure::AccessFault)
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
