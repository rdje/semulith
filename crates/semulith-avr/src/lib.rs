//! The AVR processor of Semulith: the core that Microchip calls AVRe+, as it stands in the ATmega328P (`MCU-AVR.1`).
//!
//! The instructions are data. `definitions/avr/avre-plus.sexp` holds one row per encoding, with the opcode and the flag formulas of the manual
//! (DS40002198B), and `scripts/gen_avr.py` makes one function of each row ([`definition`]). What is not an instruction is written here: the
//! registers, the stack, the interrupts and one step ([`processor`]).
//!
//! An AVR has two memories. The program is read in words of sixteen bits, and the data in bytes. The registers, the stack pointer and the status
//! register also have addresses among the data; the processor answers those itself. Everything else, the devices and the memory, belongs to its
//! owner, who answers the questions of [`Bus`].

pub mod arith;
pub mod asm;
pub mod decode;
#[allow(clippy::nonminimal_bool)] // the formulas of the flags stand as the manual prints them
pub mod definition;
#[cfg(test)]
mod guests;
pub mod processor;
#[cfg(test)]
mod testing;

pub use processor::{Bus, Options, Processor, Step};
