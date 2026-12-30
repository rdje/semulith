//! The Armv7-M processor of Semulith: the architecture of Arm's Cortex-M3 and Cortex-M4 (`ARM-ALL.2`).
//!
//! The instructions are data. `definitions/arm/v7m/` holds one row per encoding, in the notation of the manual (Arm DDI 0403E.e),
//! and `scripts/gen_thumb2.py` makes one function of each row ([`definition`]). What is not an instruction is written here: the
//! registers and the memory accesses ([`processor`]), exceptions ([`exceptions`]), the special registers ([`special`]), and the
//! registers at `0xE000_E000` with the interrupt controller, the timer and the memory protection unit ([`system`], [`protection`]).
//!
//! What Armv6-M has too comes from `semulith-armv6m`: the arithmetic of its instructions and the timer.
//!
//! The architecture leaves choices to a processor. They are [`Options`]: how many interrupts, how many bits a priority has, whether there
//! is a memory protection unit, and so on.
//!
//! The processor asks for memory with [`semulith_core::env::Request`] and nothing else, so a board holds it as it holds a RISC-V
//! hart. Interrupts and time come from outside: [`Processor::drive`] and [`Processor::reference_ticks`].
//!
//! Not in it yet: most instructions of the DSP extension, the floating-point unit, and the registers for tracing and debugging.

pub mod arith;
pub mod decode;
pub mod definition;
pub mod exceptions;
pub mod numbers;
pub mod processor;
pub mod protection;
pub mod special;
pub mod system;
#[cfg(test)]
mod testing;

pub use processor::{Fault, Options, Processor, Sleep, Step};
