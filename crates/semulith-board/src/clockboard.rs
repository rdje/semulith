//! `clockboard-lab-v0`: the second board with an interrupt controller and a clock that knows the date.
//!
//! Its definition (`profiles/clockboard-lab-v0/board.sexp`) is all there is of it: [`map::PLAN`] is
//! generated from there, and [`Assembled`](crate::assembled::Assembled) is the machine. What is in this
//! file beside it are the tests that the machine keeps what the definition promises.

/// The board's address map and its plan, generated from its definition.
pub mod map {
    use crate::assembled::*;
    use crate::bus::Region;
    use crate::plic::Shape;
    use crate::registers::*;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/profiles/clockboard-lab-v0/map.rs"
    ));
}

#[cfg(test)]
mod tests;
