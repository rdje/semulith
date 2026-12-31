//! The runner of the `hazard3-lab-v0` guests (`MCU-RP2350.1`): each tracked guest on the engine, with the Hazard3's hart.
//!
//! It is the runner of the other 32-bit hart, [`crate::run_e31`]. A record says what the specifications and the chip's data
//! sheet ask for, step by step (`scripts/derive_hazard3_expectations.py`).

use semulith_core::hart::Hart;
use semulith_core::state_hazard3::ArchitecturalState;

use crate::guests_hazard3::Guest;
use crate::run_e31::run_over;
use crate::run_rv64gc::Trace;

/// Run one guest from reset, for as many steps as its record has.
#[must_use]
pub fn run_guest(guest: &Guest) -> Trace {
    let hart = ArchitecturalState::zeroed_at(guest.entry);
    run_over(guest, hart, ArchitecturalState::insns())
}

#[cfg(test)]
mod tests;
