//! The random number generator of the nRF52833 (product specification, §6.19), unit `nrf52833-rng-lab-v0`: after its
//! start it puts one number of eight bits after the other into a register, and each makes an event.
//!
//! On the chip the numbers come from thermal noise. Here they come from a sequence that begins at a seed, so a run can
//! be repeated. **A key or a password that a program makes from them is not a secret.**
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `NUMBERS`: the high bytes of SplitMix64, from the seed on. A reset does not begin the sequence again.
//! - `BIAS`: the numbers without the correction lean to no side either.
//! - `TIME`: every number takes the typical time, 30 µs without the correction and 120 µs with it.
//! - `START-AGAIN`: a second `START` does nothing.
//! - `STOP-HALF`: the number that was in the making is lost, and the last one stays in its register.
//! - `CONFIG-WHEN`: a new setting counts from the next number on.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};

/// The task that starts the generator.
pub const START: u32 = 0;
/// That stops it.
pub const STOP: u32 = 1;
/// The event of a new number.
pub const VALRDY: u32 = 0;

/// Offset of the register that turns the correction on.
pub const CONFIG: u64 = 0x504;
/// Of the number.
pub const VALUE: u64 = 0x508;

/// Microseconds from the start until the first number is begun.
const BEFORE_THE_FIRST: u32 = 128;
/// For a number without the correction.
const RAW: u32 = 30;
/// And with it.
const CORRECTED: u32 = 120;

/// The random number generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RandomNumbers {
    signals: Signals,
    /// Where the sequence stands.
    sequence: u64,
    /// `CONFIG`: the correction is on.
    corrects: bool,
    value: u8,
    /// Microseconds until the next number, while the generator runs.
    left: Option<u32>,
}

impl RandomNumbers {
    /// The generator after a reset. Its numbers follow from `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self {
            signals: Signals::new(),
            sequence: seed,
            corrects: false,
            value: 0,
            left: None,
        }
    }

    /// The generator after one more reset. The sequence goes on.
    #[must_use]
    pub const fn after_a_reset(&self) -> Self {
        Self::new(self.sequence)
    }

    /// A microsecond.
    pub fn step(&mut self) {
        let Some(left) = self.left else { return };
        self.left = Some(left - 1);
        if left == 1 {
            self.value = self.number();
            self.left = Some(self.time());
            self.happen(VALRDY);
        }
    }

    /// Whether it is making numbers.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.left.is_some()
    }

    /// Microseconds for the next number.
    const fn time(&self) -> u32 {
        if self.corrects {
            CORRECTED
        } else {
            RAW
        }
    }

    /// The next number of the sequence, SplitMix64.
    fn number(&mut self) -> u8 {
        self.sequence = self.sequence.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.sequence;
        mixed = (mixed ^ mixed >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        // The last step of the sequence, `mixed ^ mixed >> 31`, leaves these eight bits as they are.
        (mixed >> 56) as u8
    }
}

static KIND: Kind = Kind {
    tasks: 1 << START | 1 << STOP,
    events: 1 << VALRDY,
    shortcuts: &[Shortcut {
        bit: 0,
        event: VALRDY,
        task: STOP,
    }],
    has_inten: false,
};

impl Block for RandomNumbers {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        match task {
            STOP => self.left = None,
            _ if self.is_running() => {}
            _ => self.left = Some(BEFORE_THE_FIRST + self.time()),
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            CONFIG => Some(self.corrects.into()),
            VALUE => Some(self.value.into()),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            CONFIG => self.corrects = data & 1 != 0,
            // The number can only be read.
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
