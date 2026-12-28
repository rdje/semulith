//! What each board says of itself: its hardware description (`schema/hardware.sexp`), as it was when this program was built.
//!
//! A board's map and its description are generated from one definition, the board's `board.sexp`, so a program that is
//! checked against the description is checked against the machine.

macro_rules! descriptions {
    ($($board:literal),+ $(,)?) => {
        &[$((
            $board,
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../generated/profiles/", $board, "/hardware.sexp")),
        )),+]
    };
}

/// The boards that have a description, each with its text.
pub const DESCRIPTIONS: &[(&str, &str)] = descriptions![
    "netboard-lab-v0",
    "virtboard-lab-v0",
    "computer-lab-v0",
    "oddboard-lab-v0",
    "clockboard-lab-v0",
];

/// The description of `board`, if it has one.
#[must_use]
pub fn description(board: &str) -> Option<&'static str> {
    let mut all = DESCRIPTIONS.iter();
    all.find(|(name, _)| *name == board).map(|(_, text)| *text)
}

#[cfg(test)]
mod tests;
