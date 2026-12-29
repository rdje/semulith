//! A design in an event-driven simulator, beside a model of this project or in its place.
//!
//! The simulator is a child process. It has one design with named inputs and outputs, and answers one line of text
//! with others. The book has the messages and their rules in its chapter "A design beside a model".
//!
//! - [`Simulator`] speaks the messages and holds every answer against the rules ([`Rule`]).
//! - [`Process`] is the simulator as a child process with a limit on its silence. [`Link`] is what it needs to be.
//! - [`Clocked`] makes the clock: it samples the outputs just before an edge, and changes the inputs behind it.
//! - [`Bus`] does a read or a write with a request and a ready signal, and counts the edges.
//! - [`standin`] is a small simulator for designs written in Rust, so that tests need no other one.
//!
//! [`timer`] is the first part that both sides have built, and its comparison. [`order`] asks a simulator for the two rules that no single answer can break. [`pair`]
//! compares two simulators with the same design, whatever it is.
//!
//! An unknown bit is an error where it is sampled, and never a 0.

mod clock;
mod link;
pub mod order;
pub mod pair;
mod simulator;
pub mod standin;
pub mod timer;
mod value;

pub use clock::{Bus, Clock, Clocked, Done, Signals};
pub use link::{Link, Process, Repeated};
pub use simulator::{
    Answers, Change, Error, Port, Ran, Request, Rule, Simulator, Way, MOST_TOGETHER,
};
pub use value::Value;

#[cfg(test)]
mod tests;
