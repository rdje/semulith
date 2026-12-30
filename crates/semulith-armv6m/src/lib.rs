//! The Armv6-M processor of Semulith: the architecture of Arm's Cortex-M0 and Cortex-M0+ (`MCU-RP2040.1`).
//!
//! The instructions are data. `definitions/arm/v6m.sexp` holds one row per encoding, in the notation of the manual (Arm DDI 0419E),
//! and `scripts/gen_thumb.py` makes one function of each row ([`definition`]). What is not an instruction is written here: the
//! registers and the memory accesses ([`processor`]), exceptions ([`exceptions`]), the special registers ([`special`]), and the
//! registers at `0xE000_E000` with the interrupt controller, the timer and the memory protection unit ([`system`], [`protection`]).
//!
//! The architecture leaves choices to a processor. They are [`Options`]: how many interrupts, whether there is a memory protection
//! unit, and so on. One engine therefore is a Cortex-M0+ as it stands in a certain chip, or a Cortex-M0.
//!
//! The processor asks for memory with [`semulith_core::env::Request`] and nothing else, so a board holds it as it holds a RISC-V
//! hart. Interrupts and time come from outside: [`Processor::drive`] and [`Processor::reference_ticks`].
//!
//! [`asm`] makes programs from text, and text from instructions, with the same table.

pub mod arith;
pub mod asm;
pub mod decode;
pub mod definition;
pub mod exceptions;
#[cfg(test)]
mod guests;
pub mod processor;
pub mod protection;
pub mod special;
pub mod system;
#[cfg(test)]
mod testing;

pub use processor::{Options, Processor, Sleep, Step};
