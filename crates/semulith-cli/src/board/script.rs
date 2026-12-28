//! What is typed on a board's serial port while its program runs (`P6-LINUX.4`).
//!
//! A script is a text file with one act a line, done in order:
//!
//! - `wait TEXT` — until the console has shown `TEXT`, after what the `wait` before it found;
//! - `at STEP` — until the program has taken `STEP` steps;
//! - `type TEXT` — type `TEXT` and the Enter key;
//! - `keys HEX` — type these bytes and nothing more, two hexadecimal digits each: `03` is Ctrl-C.
//!
//! An empty line does nothing, and neither does one that starts with `#`. The console is looked at
//! every so many steps of the program and never by a clock of the host, so one program and one
//! script always give the same run.
use semulith_board::carried;
use semulith_board::carry::{Carrier, Carry, Damaged};
use std::collections::VecDeque;

const ENTER: u8 = b'\r';

#[derive(Debug, PartialEq, Eq)]
enum Act {
    Wait(String),
    At(u64),
    Keys(Vec<u8>),
}
impl Default for Act {
    fn default() -> Self {
        Self::Keys(Vec::new())
    }
}

impl Carry for Act {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let (mut what, mut text, mut step, mut keys) = match std::mem::take(self) {
            Self::Wait(text) => (0u8, text, 0, Vec::new()),
            Self::At(step) => (1, String::new(), step, Vec::new()),
            Self::Keys(keys) => (2, String::new(), 0, keys),
        };
        what.carry(by)?;
        text.carry(by)?;
        step.carry(by)?;
        keys.carry(by)?;
        *self = match what {
            0 => Self::Wait(text),
            1 => Self::At(step),
            2 => Self::Keys(keys),
            _ => return Err(Damaged("an act of the script")),
        };
        Ok(())
    }
}

/// The acts that are still to be done.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Script {
    acts: VecDeque<Act>,
    /// Where on the console the next `wait` starts to look.
    from: usize,
    /// How much of the console the present `wait` has seen in vain.
    seen: usize,
}
carried!(Script { acts, from, seen });

impl Script {
    /// Read a script.
    ///
    /// # Errors
    /// The first line that is no act, by its number.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut acts = VecDeque::new();
        for (number, line) in (1..).zip(text.lines()) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (act, rest) = line.split_once(' ').unwrap_or((line, ""));
            let read = match act {
                "wait" if !rest.is_empty() => Some(Act::Wait(rest.to_owned())),
                "at" => rest.parse().ok().map(Act::At),
                "type" => Some(Act::Keys([rest.as_bytes(), &[ENTER]].concat())),
                "keys" => hexadecimal(rest).map(Act::Keys),
                _ => None,
            };
            let wanted = "is not `wait TEXT`, `at STEP`, `type TEXT` or `keys HEX`";
            acts.push_back(read.ok_or_else(|| format!("line {number} {wanted}: {line}"))?);
        }
        Ok(Self {
            acts,
            ..Self::default()
        })
    }

    /// The program has taken `step` steps and its console shows `said`: the bytes to type now.
    pub fn look(&mut self, step: u64, said: &[u8]) -> Vec<u8> {
        let mut keys = Vec::new();
        while let Some(act) = self.acts.front_mut() {
            match act {
                Act::At(due) if step < *due => break,
                Act::At(_) => {}
                Act::Keys(more) => keys.append(more),
                Act::Wait(text) => {
                    let start = self.from.max(self.seen);
                    let text = text.as_bytes();
                    let found = said[start..].windows(text.len()).position(|w| w == text);
                    let Some(at) = found else {
                        // The text may have begun in what is there.
                        self.seen = start.max((said.len() + 1).saturating_sub(text.len()));
                        break;
                    };
                    self.from = start + at + text.len();
                }
            }
            self.acts.pop_front();
        }
        keys
    }

    /// The machine starts again, with an empty console.
    pub fn starts_again(&mut self) {
        (self.from, self.seen) = (0, 0);
    }

    /// `next` goes on where this script ended: its first `wait` starts to look behind what the last one found.
    ///
    /// # Errors
    /// What this script is still waiting for.
    pub fn goes_on_with(&mut self, next: Self) -> Result<(), String> {
        match self.left() {
            Some(left) => Err(left),
            None => {
                self.acts = next.acts;
                Ok(())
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
    pub fn left(&self) -> Option<String> {
        let next = match self.acts.front()? {
            Act::Wait(text) => format!("the console to show {text:?}"),
            Act::At(step) => format!("step {step}"),
            Act::Keys(_) => "the program to go on".to_owned(),
        };
        let more = self.acts.len() - 1;
        Some(format!(
            "the script was still waiting for {next}, and had {more} more act(s)"
        ))
    }
}

/// Bytes of two hexadecimal digits each, with spaces between them or none; at least one.
pub(super) fn hexadecimal(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = text.bytes().filter(|byte| *byte != b' ').collect();
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let pairs = digits.chunks(2).map(|pair| match pair {
        [_, _] => u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok(),
        _ => None,
    });
    pairs.collect()
}

#[cfg(test)]
mod tests {
    use super::Script;

    #[test]
    fn each_act_waits_for_the_one_before_it() {
        let text =
            "# a session\n\nwait # \ntype echo one\nwait one\nat 500\nkeys 03 0d\nkeys 1B5b41";
        let mut script = Script::read(text).unwrap();
        assert_eq!(script.look(100, b"boot"), b"");
        assert_eq!(script.look(200, b"boot # "), b"echo one\r");
        assert_eq!(script.look(300, b"boot # ech"), b"");
        // The echo of what was typed is on the console too, and it is what `wait one` finds.
        assert_eq!(script.look(400, b"boot # echo one"), b"");
        assert_eq!(
            script.left().unwrap(),
            "the script was still waiting for step 500, and had 2 more act(s)"
        );
        assert_eq!(script.look(500, b"boot # echo one"), b"\x03\r\x1b[A");
        assert_eq!((script.left(), script.look(600, b"")), (None, vec![]));
    }

    /// A text that arrives in pieces is found whole, wherever the looks cut it, and never twice.
    #[test]
    fn a_text_is_found_wherever_the_looks_cut_it() {
        let said = b"aab aab";
        for first in 0..=said.len() {
            for second in first..=said.len() {
                let mut script = Script::read("wait aab\nkeys 31\nwait aab\nkeys 32").unwrap();
                let typed: Vec<u8> = [first, second, said.len()]
                    .iter()
                    .flat_map(|&end| script.look(0, &said[..end]))
                    .collect();
                assert_eq!(typed, b"12", "looks at {first} and {second}");
            }
        }
        let mut script = Script::read("wait aab\nwait aab\nkeys 31").unwrap();
        assert_eq!(script.look(0, b"aab"), b"");
        let left =
            "the script was still waiting for the console to show \"aab\", and had 1 more act(s)";
        assert_eq!(script.left().unwrap(), left);
    }

    #[test]
    fn a_line_that_is_no_act_is_refused_by_its_number() {
        for line in [
            "wait", "wait ", "at", "at -1", "at 1 2", "keys", "keys 1", "keys 0g", "keys +1",
            "Type x", " type x",
        ] {
            let said = Script::read(&format!("type a\n{line}\n")).unwrap_err();
            assert!(
                said.starts_with("line 2 is not") && said.ends_with(line),
                "{said}"
            );
        }
        assert_eq!(Script::read("type").unwrap().look(0, b""), b"\r");
    }
}
