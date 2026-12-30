//! A boot program for the model, `rom.s`, written from the data sheet (§2.8).
//!
//! The one in the real chip may be read, but a part of it may be used on a real RP2040 only. So the project holds no copy of it, and who
//! has one gives it to [`super::Made::rom`] instead of this.

use semulith_armv6m::asm::{assemble, Program};

/// The text.
pub const TEXT: &str = include_str!("rom.s");

/// The program, with the addresses of its names.
///
/// # Panics
/// Never: a test assembles it.
#[must_use]
pub fn own() -> Program {
    assemble(0, TEXT).expect("the text is a program")
}
