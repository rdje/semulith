//! The runner of the `e31-lab-v0` guests (`MCU-FE310.1`): each tracked guest on the engine, with the 32-bit hart.
//!
//! The run loop, the laboratory's memory and the rule that compares a run with its record are the ones of
//! [`crate::run_rv64gc`]; only the hart differs. A record says what the specification asks for, step by step
//! (`scripts/derive_e31_expectations.py`).

use semulith_core::hart::Hart;
use semulith_core::state_e31::ArchitecturalState;

use crate::guests_e31::Guest;
use crate::run_rv64gc::{guest_env, run_from_over, Trace};

/// Run one guest from reset, for as many steps as its record has.
#[must_use]
pub fn run_guest(guest: &Guest) -> Trace {
    let hart = ArchitecturalState::zeroed_at(guest.entry);
    run_over(guest, hart, ArchitecturalState::insns())
}

/// [`run_guest`] for any hart, with an instruction table: a test plants a fault in one.
pub(crate) fn run_over<H: Hart>(
    guest: &Guest,
    mut hart: H,
    table: &[semulith_core::definition_rv64gc::InsnDef],
) -> Trace {
    let mut env = guest_env(guest);
    run_from_over(
        &mut env,
        &mut hart,
        guest.executed_steps,
        guest.refusals,
        table,
    )
}

#[cfg(test)]
pub(crate) mod tests;
