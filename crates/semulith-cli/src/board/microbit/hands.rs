//! What a hand does to the micro:bit while its program runs.
//!
//! The file of `--serial-script` can have these lines for this board, between the ones for the keyboard:
//!
//! - `press PLACE` and `release PLACE` — a finger is on a place, or goes away: `a` and `b` are the buttons, `logo` is the logo above the
//!   lights, `ring0`, `ring1` and `ring2` are the rings at the edge;
//! - `tilt X Y Z` — the board is held or moved in another way: what a program of the maker reads along the three axes, in thousandths of g.
//!   `tilt 0 0 -1000` is a board on a table. The sensor itself has its Y the other way round;
//! - `pause MILLISECONDS` — nothing happens for so long, in the time of the board.
//!
//! Every line waits for the one before it.
use super::super::script::Script;
use super::MILLISECOND;
use semulith_board::lsm303agr::Surroundings;
use semulith_board::microbit::{Microbit, Touch};
use std::collections::VecDeque;
use std::fmt::Display;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Press(Touch),
    Release(Touch),
    Tilt([i32; 3]),
    Pause(u64),
}

/// The places for a finger, by their names.
const PLACES: [(&str, Touch); 6] = [
    ("a", Touch::A),
    ("b", Touch::B),
    ("logo", Touch::Logo),
    ("ring0", Touch::Ring(0)),
    ("ring1", Touch::Ring(1)),
    ("ring2", Touch::Ring(2)),
];

/// What the sensor can tell from each other at most, in thousandths of g.
const MOST: i32 = 16_000;

/// The first words of the lines that [`Script`] knows.
const TYPED: [&str; 4] = ["wait", "at", "type", "keys"];

impl Act {
    /// The act of this line. `None` if it is something else.
    fn read(line: &str) -> Option<Self> {
        let (act, rest) = line.split_once(' ')?;
        let place = || {
            let named = PLACES.iter().find(|(name, _)| *name == rest);
            named.map(|(_, touch)| *touch)
        };
        match act {
            "press" => place().map(Self::Press),
            "release" => place().map(Self::Release),
            "pause" => rest.parse().ok().map(Self::Pause),
            "tilt" => {
                let numbers: Result<Vec<i32>, _> = rest.split(' ').map(str::parse).collect();
                let axes: [i32; 3] = numbers.ok()?.try_into().ok()?;
                let is_right = axes.iter().all(|axis| (-MOST..=MOST).contains(axis));
                is_right.then_some(Self::Tilt(axes))
            }
            _ => None,
        }
    }
}

impl Display for Act {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = |touch: &Touch| {
            let place = PLACES.iter().find(|(_, place)| place == touch);
            place.map_or("a place", |(name, _)| name)
        };
        match self {
            Self::Press(touch) => write!(f, "press {}", name(touch)),
            Self::Release(touch) => write!(f, "release {}", name(touch)),
            Self::Tilt([x, y, z]) => write!(f, "tilt {x} {y} {z}"),
            Self::Pause(long) => write!(f, "pause {long}"),
        }
    }
}

/// What is still to be done, each act with what is typed after it.
#[derive(Debug, Default)]
pub struct Hands {
    acts: VecDeque<(Act, Script)>,
    /// When the present pause began.
    since: Option<u64>,
}

impl Hands {
    /// Read a script: what is typed before a hand does anything, and the rest.
    ///
    /// # Errors
    /// The first line that is no act, by its number.
    pub fn read(text: &str) -> Result<(Script, Self), String> {
        // Lines of another part stay empty, so that a number is that of the line in the file.
        let mut part = String::new();
        let mut parts = Vec::new();
        for (number, line) in (1..).zip(text.lines()) {
            let first = line.split(' ').next().unwrap_or_default();
            if line.is_empty() || line.starts_with('#') || TYPED.contains(&first) {
                part += line;
            } else {
                let act = Act::read(line).ok_or_else(|| {
                    format!("line {number} is not `wait TEXT`, `at STEP`, `pause MILLISECONDS`, `type TEXT`, `keys HEX`, `press PLACE`, `release PLACE` or `tilt X Y Z`: {line}")
                })?;
                parts.push((act, std::mem::replace(&mut part, "\n".repeat(number - 1))));
            }
            part += "\n";
        }
        let mut typed = Vec::new();
        let mut acts = Vec::new();
        for (act, before) in parts {
            typed.push(Script::read(&before)?);
            acts.push(act);
        }
        typed.push(Script::read(&part)?);
        let mut typed = typed.into_iter();
        let begin = typed.next().unwrap_or_default();
        let acts = acts.into_iter().zip(typed).collect();
        Ok((begin, Self { acts, since: None }))
    }

    /// The hand does what is next, if all that comes before it has been typed. `script` gets what is typed after it.
    pub fn look(&mut self, script: &mut Script, board: &mut Microbit) {
        while script.is_done() {
            let Some((act, _)) = self.acts.front() else {
                return;
            };
            match *act {
                Act::Press(touch) => board.touch(touch, true),
                Act::Release(touch) => board.touch(touch, false),
                Act::Tilt([x, y, z]) => {
                    let around = *board.sensor().surroundings();
                    board.moves(Surroundings {
                        acceleration: [x, -y, z],
                        ..around
                    });
                }
                Act::Pause(long) => {
                    let now = board.time();
                    let since = *self.since.get_or_insert(now);
                    if (now - since) / MILLISECOND < long {
                        return;
                    }
                    self.since = None;
                }
            }
            if let Some((_, next)) = self.acts.pop_front() {
                // It takes over where this one has ended.
                let _ = script.goes_on_with(next);
            }
        }
    }

    /// Whether every act is done.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.acts.is_empty()
    }

    /// The run is over: what the script was still waiting for, if anything.
    #[must_use]
    pub fn left(&self, script: &Script) -> Option<String> {
        let count = self.acts.len();
        match (script.left(), self.acts.front()) {
            (left, None) => left,
            (Some(left), Some(_)) => {
                Some(format!("{left}; {count} act(s) of a hand come after that"))
            }
            (None, Some((act, _))) => Some(format!(
                "the script was still at `{act}`, and {} act(s) of a hand come after that",
                count - 1
            )),
        }
    }
}

#[cfg(test)]
mod tests;
