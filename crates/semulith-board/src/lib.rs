//! Device models for Semulith's boards.
//!
//! A device here is what a guest sees through loads and stores, and nothing below that: no
//! wire timing, no pins. Each one is written from its unit's dossier under `profiles/`, and
//! judged by expected values that were derived from the datasheet before the model existed.
//!
//! What a datasheet leaves open is the board's decision, recorded in its `board.sexp`. A model
//! never settles such a point silently: the rule is named where it is applied.
//!
//! [`uart`] is the serial console of `netboard-lab-v0` and [`lan9118`] its network chip.
//! [`netboard`] is that board: its memory, its address map and its devices, as the processor
//! sees them. [`probe`] runs the board's firmware probes and says whose fault a failure is.
//! [`tl16c550c`], [`clint`] and [`finisher`] are the next board's serial port, its timer and the device by
//! which a program ends its run. No board composes them yet.
#![forbid(unsafe_code)]

pub mod clint;
#[cfg(test)]
mod contract;
#[cfg(test)]
mod expectations;
pub mod finisher;
pub mod lan9118;
pub mod netboard;
pub mod probe;
mod ram;
pub mod tl16c550c;
pub mod uart;
