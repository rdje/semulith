//! Device models for Semulith's boards.
//!
//! A device here is what a guest sees through loads and stores, and nothing below that: no
//! wire timing, no pins. Each one is written from its unit's dossier under `profiles/`, and
//! judged by expected values that were derived from the datasheet before the model existed.
//!
//! What a datasheet leaves open is the board's decision, recorded in its `board.sexp`. A model
//! never settles such a point silently: the rule is named where it is applied.
//!
//! [`uart`] is the first device, the serial console of `netboard-lab-v0`. Nothing composes it
//! with a processor yet.
#![forbid(unsafe_code)]

pub mod uart;
