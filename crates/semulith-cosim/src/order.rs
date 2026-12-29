//! Whether a simulator keeps the two rules of the messages that no single answer can break: all inputs of one time change together (rule 3),
//! and behind everything that the design does at that time by itself (rule 2).
//!
//! A design has to show it. It has the name `order`, and `examples/cosimulation/order.sv` is its text. [`standin`](crate::standin) has it too.
use crate::{Error, Link, Simulator, Value};
use std::fmt;

/// A nanosecond in femtoseconds.
const NS: u64 = 1_000_000;
/// So often each rule is tried.
const TRIES: u32 = 200;

/// What a simulator that keeps the rules has shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    /// So often two inputs have changed at one time, and no process saw them differ.
    pub together: u32,
    /// So often an input has changed when the design's own clock rose, and the design had the old value then.
    pub behind: u32,
}

/// Why the check ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Broken {
    /// A process has seen one input of a time new and another one old, in or before this try.
    Apart(u32),
    /// The design took another value of the input than the one it had before, in this try, or did not hear of the new one.
    Early(u32),
    /// The design does not see two inputs that do change one behind the other, or its clock does not rise when it should: it shows nothing.
    Blind,
    /// The simulator fails.
    Failed(Error),
}

impl From<Error> for Broken {
    fn from(why: Error) -> Self {
        Self::Failed(why)
    }
}

impl fmt::Display for Broken {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Apart(at) => write!(
                to,
                "rule 3: two inputs of one time were seen apart, by change {at}"
            ),
            Self::Early(at) => write!(
                to,
                "rule 2: an input did not change behind the design's own work, at change {at}"
            ),
            Self::Blind => {
                to.write_str("the design is not the one of the text: it cannot show the order")
            }
            Self::Failed(why) => why.fmt(to),
        }
    }
}

/// Asks the simulator with the design `order`, and says farewell.
///
/// # Errors
/// If a rule is broken, or if the simulator fails.
pub fn check<L: Link>(mut simulator: Simulator<L>) -> Result<Kept, Broken> {
    let ports = |names: [&str; 7]| -> Result<Vec<usize>, Error> {
        names.iter().map(|name| simulator.port(name)).collect()
    };
    let ports = ports(["a", "b", "d", "apart", "beat", "taken", "follows"])?;
    let [a, b, d, apart, beat, taken, follows] = ports[..] else {
        unreachable!("seven names give seven ports")
    };
    let [low, high] = [false, true].map(Value::bit);
    simulator.set(0, &[(a, low), (b, low), (d, low)])?;
    let mut now = 3;
    simulator.run(now * NS)?;

    // The own clock of the design rises at 5, 15, 25 … ns. Every third change falls together with it.
    for number in 1..=TRIES {
        now += 3;
        if number.is_multiple_of(3) {
            now += (15 - now % 10) % 10;
        }
        let level = Value::bit(number % 2 == 1);
        // One request names both, or two do, in either order.
        match number % 4 {
            0 | 1 => simulator.set(now * NS, &[(a, level), (b, level)])?,
            2 => {
                simulator.set(now * NS, &[(a, level)])?;
                simulator.set(now * NS, &[(b, level)])?;
            }
            _ => {
                simulator.set(now * NS, &[(b, level)])?;
                simulator.set(now * NS, &[(a, level)])?;
            }
        }
        // Sometimes more than one change waits for a run.
        if number % 5 != 1 {
            simulator.run(now * NS)?;
            if simulator.get(&[apart])? != [low] {
                return Err(Broken::Apart(number));
            }
        }
    }

    let first = now / 10 * 10 + 15;
    // What d is, and what the clock has taken last.
    let (mut before, mut last) = (low, low);
    for number in 1..=TRIES {
        let at = (first + 10 * u64::from(number)) * NS;
        // Two changes, then a time without one.
        let after = if number.is_multiple_of(3) || before == high {
            low
        } else {
            high
        };
        simulator.set(at, &[(d, after)])?;
        simulator.run(at - 1)?;
        if simulator.get(&[beat, taken])? != [low, last] {
            return Err(Broken::Blind);
        }
        simulator.run(at)?;
        if simulator.get(&[beat, taken, follows])? != [high, before, after] {
            return Err(Broken::Early(number));
        }
        (last, before) = (before, after);
        now = first + 10 * u64::from(number);
    }

    // What this shows is worth nothing if the design cannot see the difference.
    let other = Value::bit(TRIES.is_multiple_of(2));
    simulator.set((now + 3) * NS, &[(a, other)])?;
    simulator.set((now + 4) * NS, &[(b, other)])?;
    simulator.run((now + 4) * NS)?;
    if simulator.get(&[apart])? != [high] {
        return Err(Broken::Blind);
    }
    simulator.bye()?;
    Ok(Kept {
        together: TRIES,
        behind: TRIES,
    })
}

#[cfg(test)]
mod tests;
