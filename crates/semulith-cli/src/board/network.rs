//! Who is at the other end of the network of `computer-lab-v0` (`P7-COMPUTER.4`): another program, a
//! recording, or nobody.
//!
//! **The other machine is a program** (`--other-machine`), and the two talk in lines. The command says
//!
//! ```text
//! start 1            the machine starts, for the first time; its time is 0
//! packet 1077 0253…  this packet left the machine at this tick
//! now 2000           nothing else has left it until this tick
//! ```
//!
//! and after each `now` it waits for the answer:
//!
//! ```text
//! packet 2077 ffff…  this packet reaches the machine at this tick
//! wait 50000         that is all; ask again at this tick, even if nothing has left the machine
//! wait               that is all; there is nothing to say before something has left it
//! ```
//!
//! A packet needs at least 1,000 ticks from one end to the other ([`WIRE_TICKS`]), so the answer to one
//! that left at 1,077 arrives at 2,077 or later. The command asks once in 1,000 ticks, and no such
//! answer comes too late. Neither side sees the other's clock, so the run is the same however fast this
//! computer is. When the run is over the program's input ends, and its exit status counts: a program
//! that has not received what it should have says so with it.
//!
//! **A recording** (`--network-record`) holds both directions, `sent` and `arrives`, a line for each
//! packet. `--network-replay` plays it without the program: the same packets arrive at the same ticks,
//! and whatever the machine sends has to be what it sent then. One thing can differ. A program that
//! waits for ever is found out as soon as nothing more is recorded, and not only when the other machine
//! has said that it has nothing to say.
use semulith_board::assembled::Assembled;
use semulith_board::carried;
use semulith_board::carry::{Carrier, Carry, Damaged};
#[cfg(doc)]
use semulith_board::computer::WIRE_TICKS;
use semulith_board::computer::{Computer, NotOnTheWire, Passage};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The other machine, as a program.
struct Other {
    child: Child,
    to: BufWriter<ChildStdin>,
    from: BufReader<ChildStdout>,
    /// When it wants to be asked, though nothing was sent.
    wait: Option<u64>,
}

/// One start of the machine, in a recording.
#[derive(Default, Debug, PartialEq, Eq)]
struct Start {
    arrives: Vec<Passage>,
    sent: VecDeque<Passage>,
}
carried!(Start { arrives, sent });

enum End {
    Nobody,
    Program(Other),
    Recording(Vec<Start>),
}

pub struct Network {
    end: End,
    record: Option<File>,
    /// How often the machine has started.
    starts: usize,
    /// The packets that have left it.
    sent: u64,
}
/// Nobody at the other end, or what is left of a recording. A run with another program there has no snapshot,
/// and neither has one that is being recorded: the options refuse both.
impl Carry for Network {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let Self {
            end,
            record: _,
            starts,
            sent,
        } = self;
        let mut recording = match end {
            End::Nobody => None,
            End::Recording(starts) => Some(std::mem::take(starts)),
            End::Program(_) => return Err(Damaged("another machine that is a program")),
        };
        recording.carry(by)?;
        *end = recording.map_or(End::Nobody, End::Recording);
        starts.carry(by)?;
        sent.carry(by)
    }
}

impl Network {
    /// The other end as the options name it: a command, its words with spaces between them; a recording
    /// to be played; and a new file for a recording.
    ///
    /// # Errors
    /// The option and what is wrong with it.
    pub fn open(
        command: Option<&str>,
        replay: Option<&str>,
        record: Option<&str>,
    ) -> Result<Self, (String, String)> {
        let end = if let Some(path) = replay {
            let text = std::fs::read_to_string(path);
            let text = text.map_err(|why| (path.to_owned(), why.to_string()))?;
            End::Recording(read(&text).map_err(|why| (path.to_owned(), why))?)
        } else if let Some(command) = command {
            let other = Other::begin(command);
            End::Program(other.map_err(|why| (command.to_owned(), why.to_string()))?)
        } else {
            End::Nobody
        };
        let record = match record {
            None => None,
            Some(path) => {
                let file = File::create_new(path);
                let file = file.map_err(|why| (path.to_owned(), why.to_string()))?;
                Some(file)
            }
        };
        Ok(Self {
            end,
            record,
            starts: 0,
            sent: 0,
        })
    }

    /// Whether the other end may still send something, though the machine sends nothing. What is on its
    /// way already is the board's to say.
    pub fn may_begin(&self) -> bool {
        matches!(&self.end, End::Program(Other { wait: Some(_), .. }))
    }

    /// Hand over what the machine has sent, and bring it what comes back. `begins`: the machine has just
    /// started. Otherwise its time has gone on by at most [`WIRE_TICKS`] since the last look.
    ///
    /// # Errors
    /// Why the run cannot go on.
    pub fn look(&mut self, board: &mut impl Networked, begins: bool) -> Result<(), String> {
        let now = board.now();
        if begins {
            self.starts += 1;
            self.write_down(&format!("start {}", self.starts))?;
        }
        let sent = board.take_sent();
        for passage in &sent {
            self.write_down(&line("sent", passage))?;
        }
        let first = self.sent + 1;
        self.sent += sent.len() as u64;
        match &mut self.end {
            End::Nobody => {}
            End::Program(other) => {
                let wanted = other.wait.is_some_and(|tick| tick <= now);
                if !begins && sent.is_empty() && !wanted {
                    return Ok(());
                }
                let answer = other.ask(begins.then_some(self.starts), &sent, now);
                for passage in answer.map_err(|why| format!("the other machine {why}"))? {
                    let line = line("arrives", &passage);
                    bring(board, passage).map_err(|why| format!("the other machine's {why}"))?;
                    self.write_down(&line)?;
                }
            }
            End::Recording(starts) => {
                let mut start = starts.get_mut(self.starts - 1);
                if let (true, Some(start)) = (begins, &mut start) {
                    for passage in std::mem::take(&mut start.arrives) {
                        bring(board, passage).map_err(|why| format!("the recording's {why}"))?;
                    }
                }
                for (number, passage) in (first..).zip(sent) {
                    let recorded = start.as_mut().and_then(|start| start.sent.pop_front());
                    if recorded.as_ref() != Some(&passage) {
                        let tick = passage.tick;
                        return Err(format!(
                            "packet {number}, sent at tick {tick}, is not in the recording"
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// The run is over, and the board has been looked at. Returns what there is to say about the other
    /// end.
    ///
    /// # Errors
    /// The other machine is not content.
    pub fn ends(self) -> Result<Option<String>, String> {
        match self.end {
            End::Nobody if self.sent > 0 => Ok(Some(format!(
                "packets sent, and nobody was at the other end: {}",
                self.sent
            ))),
            End::Nobody => Ok(None),
            End::Program(other) => other.end().map(|()| None),
            End::Recording(starts) => {
                let left: usize = starts.iter().map(|start| start.sent.len()).sum();
                Ok((left > 0).then(|| format!("recorded packets that were not sent: {left}")))
            }
        }
    }

    fn write_down(&mut self, line: &str) -> Result<(), String> {
        let Some(record) = &mut self.record else {
            return Ok(());
        };
        writeln!(record, "{line}")
            .map_err(|why| format!("the network cannot be written down: {why}"))
    }
}

impl Other {
    fn begin(command: &str) -> std::io::Result<Self> {
        let mut words = command.split_whitespace();
        let program = words.next().unwrap_or_default();
        let mut child = Command::new(program)
            .args(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let (to, from) = (child.stdin.take(), child.stdout.take());
        Ok(Self {
            to: BufWriter::new(to.expect("its input is piped")),
            from: BufReader::new(from.expect("its output is piped")),
            child,
            wait: None,
        })
    }

    /// One question and its answer: the packets that arrive.
    fn ask(
        &mut self,
        start: Option<usize>,
        sent: &[Passage],
        now: u64,
    ) -> Result<Vec<Passage>, String> {
        let gone = |why: std::io::Error| format!("does not listen: {why}");
        if let Some(number) = start {
            writeln!(self.to, "start {number}").map_err(gone)?;
        }
        for passage in sent {
            writeln!(self.to, "{}", line("packet", passage)).map_err(gone)?;
        }
        writeln!(self.to, "now {now}").map_err(gone)?;
        self.to.flush().map_err(gone)?;
        let mut arrives = Vec::new();
        loop {
            let mut said = String::new();
            let read = self.from.read_line(&mut said);
            if read.map_err(|why| format!("cannot be read: {why}"))? == 0 {
                return Err(format!("has ended, asked at tick {now}"));
            }
            let words: Vec<&str> = said.split_whitespace().collect();
            match words[..] {
                ["packet", tick, digits] => {
                    arrives.push(passage(tick, digits).ok_or_else(|| meaningless(&said))?);
                }
                ["wait"] => {
                    self.wait = None;
                    return Ok(arrives);
                }
                ["wait", tick] => {
                    self.wait = Some(tick.parse().map_err(|_| meaningless(&said))?);
                    return Ok(arrives);
                }
                _ => return Err(meaningless(&said)),
            }
        }
    }

    /// Nothing more will be said to it. It ends, and tells whether it is content.
    fn end(mut self) -> Result<(), String> {
        drop(self.to);
        let status = self.child.wait();
        let status =
            status.map_err(|why| format!("the other machine cannot be waited for: {why}"))?;
        if status.success() {
            return Ok(());
        }
        Err(format!("the other machine is not content: {status}"))
    }
}

/// A board with a network card, as its other end sees it.
pub trait Networked {
    /// The board's time.
    fn now(&self) -> u64;
    /// What the card has sent since this was last asked.
    fn take_sent(&mut self) -> Vec<Passage>;
    /// `passage` is on its way to the card.
    fn bring(&mut self, passage: Passage) -> Result<(), NotOnTheWire>;
}

macro_rules! networked {
    ($($board:ty),*) => {$(
        impl Networked for $board {
            fn now(&self) -> u64 {
                <$board>::now(self)
            }

            fn take_sent(&mut self) -> Vec<Passage> {
                <$board>::take_sent(self)
            }

            fn bring(&mut self, passage: Passage) -> Result<(), NotOnTheWire> {
                <$board>::bring(self, passage)
            }
        }
    )*};
}
networked!(Computer, Assembled);

/// `passage` is on its way to the machine.
fn bring(board: &mut impl Networked, passage: Passage) -> Result<(), String> {
    let (tick, bytes, now) = (passage.tick, passage.packet.len(), board.now());
    board.bring(passage).map_err(|why| match why {
        NotOnTheWire::TooLate => {
            format!("packet for tick {tick} comes too late: it is tick {now}, or a later one is on its way")
        }
        NotOnTheWire::NoFrame => format!("packet for tick {tick} has {bytes} bytes, not 14 to 1514"),
    })
}

/// What a line that means nothing began with.
fn meaningless(said: &str) -> String {
    let some: String = said.trim_end().chars().take(60).collect();
    format!("says {some:?}, which means nothing")
}

fn line(what: &str, passage: &Passage) -> String {
    let digits: String = passage
        .packet
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{what} {} {digits}", passage.tick)
}

fn passage(tick: &str, digits: &str) -> Option<Passage> {
    Some(Passage {
        tick: tick.parse().ok()?,
        packet: super::script::hexadecimal(digits)?,
    })
}

/// A recording, start by start.
fn read(text: &str) -> Result<Vec<Start>, String> {
    let mut starts: Vec<Start> = Vec::new();
    for (number, said) in (1..).zip(text.lines()) {
        let words: Vec<&str> = said.split_whitespace().collect();
        let count = starts.len();
        let known = match (&words[..], starts.last_mut()) {
            ([], _) => true,
            (["start", which], _) if *which == (count + 1).to_string() => {
                starts.push(Start::default());
                true
            }
            (["sent", tick, digits], Some(start)) => passage(tick, digits)
                .map(|passage| start.sent.push_back(passage))
                .is_some(),
            (["arrives", tick, digits], Some(start)) => passage(tick, digits)
                .map(|passage| start.arrives.push(passage))
                .is_some(),
            _ => false,
        };
        if !known {
            return Err(format!("line {number}: no packet of a recording"));
        }
    }
    Ok(starts)
}

#[cfg(test)]
mod tests {
    use super::{line, read, Passage};

    #[test]
    fn a_recording_is_read_as_it_is_written() {
        let packet = |tick, seed| Passage {
            tick,
            packet: vec![seed; 14],
        };
        let lines = [
            "start 1".to_owned(),
            line("sent", &packet(1077, 0xAB)),
            line("arrives", &packet(2077, 1)),
            "start 2".to_owned(),
            line("arrives", &packet(9, 2)),
        ];
        let starts = read(&(lines.join("\n") + "\n")).unwrap();
        assert_eq!(starts.len(), 2);
        assert_eq!(starts[0].sent, [packet(1077, 0xAB)]);
        assert_eq!(starts[0].arrives, [packet(2077, 1)]);
        assert_eq!(starts[1].arrives, [packet(9, 2)]);
        assert!(starts[1].sent.is_empty());
    }

    #[test]
    fn a_line_that_is_no_packet_is_refused_by_number() {
        for (text, number) in [
            ("sent 1 00", 1),
            ("start 2", 1),
            ("start 1\nstart 1", 2),
            ("start 1\n\nsent 1 0", 3),
            ("start 1\nsent x 00", 2),
            ("start 1\narrives 5", 2),
        ] {
            let said = read(text).unwrap_err();
            assert_eq!(
                said,
                format!("line {number}: no packet of a recording"),
                "{text}"
            );
        }
    }
}
