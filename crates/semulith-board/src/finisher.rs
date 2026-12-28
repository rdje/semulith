//! The device by which a program ends its run, unit `sifive-test-lab-v0`: QEMU's test finisher, the
//! `sifive,test1` of its RISC-V machine.
//!
//! One register, which is only written. A write asks the machine to stop, with an exit status, or to
//! start again; the board sees the request ([`Finisher::asked`]) and acts on it.
//!
//! The sources leave three points open. A board that composes the device answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `RESET-REACH`: the machine's reset reaches the device ([`Finisher::reset`]), so its request is over.
//! - `WIDTH-OTHER`: a misaligned access is refused as such, and one of 1 or 8 bytes with an access fault.
//! - `STOP`: the first request counts. When to stop is the board's.
use crate::carry::{Carrier, Carry, Damaged};
use semulith_core::env::{AccessWidth, Failure};

/// The status of a write that ends the run.
pub const PASS: u16 = 0x5555;
/// The status of a write that ends the run as a failure.
pub const FAIL: u16 = 0x3333;
/// The status of a write that resets the machine.
pub const RESET: u16 = 0x7777;

/// What a program has asked of the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// End the run, with this exit status.
    Pass(u16),
    /// End the run as a failure, with this exit status.
    Fail(u16),
    /// Start again.
    Reset,
}

impl Carry for Option<Ask> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let (mut what, mut status) = match *self {
            None => (0, 0),
            Some(Ask::Pass(status)) => (1u8, status),
            Some(Ask::Fail(status)) => (2, status),
            Some(Ask::Reset) => (3, 0),
        };
        what.carry(by)?;
        status.carry(by)?;
        *self = match what {
            0 => None,
            1 => Some(Ask::Pass(status)),
            2 => Some(Ask::Fail(status)),
            3 => Some(Ask::Reset),
            _ => return Err(Damaged("a request to the test device")),
        };
        Ok(())
    }
}

/// One device: the request it holds until the board acts on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finisher {
    asked: Option<Ask>,
    ignored: u64,
}

carried!(Finisher { asked, ignored });

impl Finisher {
    /// The device after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The machine's reset: the request is over. What was counted for the user stays.
    pub fn reset(&mut self) {
        self.asked = None;
    }

    /// What the program has asked for, if anything.
    #[must_use]
    pub fn asked(&self) -> Option<Ask> {
        self.asked
    }

    /// Writes that asked for nothing (`REQ-D-FINISH-STATUS-OTHER`, `-OFFSET-OTHER`), which a program cannot
    /// see.
    #[must_use]
    pub fn ignored(&self) -> u64 {
        self.ignored
    }

    /// A guest load of `width` at `offset`: always 0.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for a width of 1 or 8 bytes.
    pub fn load(&self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        taken(offset, width).map(|()| 0)
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Finisher::load`]; a refused store asks for nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        taken(offset, width)?;
        let code = match width {
            AccessWidth::W => (data >> 16) as u16,
            _ => 0,
        };
        let ask = match (offset, data as u16) {
            (0, PASS) => Ask::Pass(code),
            (0, FAIL) => Ask::Fail(code),
            (0, RESET) => Ask::Reset,
            _ => {
                self.ignored += 1;
                return Ok(());
            }
        };
        self.asked.get_or_insert(ask);
        Ok(())
    }
}

/// Whether the device takes an access.
fn taken(offset: u64, width: AccessWidth) -> Result<(), Failure> {
    if !offset.is_multiple_of(width.bytes()) {
        return Err(Failure::Misaligned);
    }
    match width {
        AccessWidth::H | AccessWidth::W => Ok(()),
        AccessWidth::B | AccessWidth::D => Err(Failure::AccessFault),
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
