//! A boot program for the model, `rom.s`, written from the data sheet (§5.2 to §5.4, §5.9).
//!
//! It takes the second processor to where a program sends it, goes on where the watchdog's words say, and looks for a program in the first
//! 4 KiB of the flash memory or in a part of the memories. A program finds seven functions
//! through the table, `SR`, `FC`, `RA`, `XM`, `IF`, `CX` and `RB`, and with `XF` what sets the way to read the flash memory again.
//!
//! Without a program it stays at `usb`, where a real chip shows itself as a drive, and with one for the Arm processors at `arm`, where a real
//! chip begins again with those. Not here: signatures and hashes, partitions, load maps, what the memory that is written once can ask for,
//! the power manager's words, the functions that write the flash memory, and those for floating point, which only the Arm side has.
//!
//! The one in the real chip is not copied into this project. Who has one gives it to [`super::Made::rom`] instead of this.

use semulith_core::asm::{assemble, Program};
use semulith_core::state_hazard3::ArchitecturalState;

/// The text.
#[must_use]
pub fn text() -> String {
    include_str!("rom.s").into()
}

/// The program, with the addresses of its names.
///
/// # Panics
/// Never: a test assembles it.
#[must_use]
pub fn own() -> Program {
    assemble(&ArchitecturalState::zeroed_at(0), 0, &text()).expect("the text is a program")
}
