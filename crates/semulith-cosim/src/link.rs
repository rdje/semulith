//! The way to the simulator and back, line by line.
use crate::simulator::{Error, Rule};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Who takes the requests and gives the answers.
pub trait Link {
    /// Sends one line, without its end.
    ///
    /// # Errors
    /// If nobody takes it.
    fn send(&mut self, line: &str) -> Result<(), Error>;

    /// Sends several lines together, so that the other side is only woken once.
    ///
    /// # Errors
    /// If nobody takes them.
    fn send_all(&mut self, lines: &[String]) -> Result<(), Error> {
        lines.iter().try_for_each(|line| self.send(line))
    }

    /// The next line of the answer, without its end.
    ///
    /// # Errors
    /// If none comes, or if it is no text.
    fn receive(&mut self) -> Result<String, Error>;

    /// The simulator has said its farewell.
    ///
    /// # Errors
    /// If it does not end as it should.
    fn end(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

/// The longest line. A port has at most 128 bits, so an honest one is far shorter.
const LONGEST: u64 = 1 << 16;
/// So many lines may wait before the simulator has to.
const WAITING: usize = 1 << 10;

/// The simulator as a child process. It is ended when this is dropped.
#[derive(Debug)]
pub struct Process {
    child: Child,
    requests: Option<ChildStdin>,
    answers: Receiver<Result<String, Error>>,
    limit: Duration,
}

impl Process {
    /// Starts it. `limit` is how long it may be silent while an answer is due.
    ///
    /// # Errors
    /// If it cannot be started.
    pub fn start(command: &mut Command, limit: Duration) -> Result<Self, Error> {
        let start = |why: std::io::Error| Error::Start(why.to_string());
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(start)?;
        let requests = child.stdin.take();
        let output = child.stdout.take().ok_or(Error::Ended)?;
        let (tell, answers) = sync_channel(WAITING);
        // It ends when the child closes its output, or when nobody listens any more.
        std::thread::spawn(move || {
            let mut output = BufReader::new(output);
            while let Some(line) = line_of(&mut output) {
                if tell.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            requests,
            answers,
            limit,
        })
    }
}

/// One line without its end. None behind the last one.
fn line_of(from: &mut impl BufRead) -> Option<Result<String, Error>> {
    let mut line = Vec::new();
    let count = from.take(LONGEST).read_until(b'\n', &mut line).ok()?;
    if count == 0 {
        return None;
    }
    let begin: String = String::from_utf8_lossy(&line).chars().take(80).collect();
    if line.pop() != Some(b'\n') || !line.iter().all(|byte| (b' '..=b'~').contains(byte)) {
        return Some(Err(Error::breaks(Rule::Form, begin)));
    }
    Some(Ok(line.into_iter().map(char::from).collect()))
}

impl Link for Process {
    fn send(&mut self, line: &str) -> Result<(), Error> {
        self.send_all(&[line.to_owned()])
    }

    fn send_all(&mut self, lines: &[String]) -> Result<(), Error> {
        let requests = self.requests.as_mut().ok_or(Error::Ended)?;
        let text: String = lines.iter().flat_map(|line| [line, "\n"]).collect();
        let sent = requests.write_all(text.as_bytes());
        sent.and_then(|()| requests.flush())
            .map_err(|_| Error::Ended)
    }

    fn receive(&mut self) -> Result<String, Error> {
        match self.answers.recv_timeout(self.limit) {
            Ok(line) => line,
            Err(RecvTimeoutError::Timeout) => Err(Error::Silent(self.limit)),
            Err(RecvTimeoutError::Disconnected) => Err(Error::Ended),
        }
    }

    fn end(&mut self) -> Result<(), Error> {
        self.requests = None;
        let begin = Instant::now();
        while begin.elapsed() < self.limit {
            match self.child.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(None) => std::thread::sleep(Duration::from_millis(1)),
                _ => return Err(Error::Ended),
            }
        }
        Err(Error::Silent(self.limit))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Both fail only for a process that has ended already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A link that is held against an earlier run: the same requests have to give the same answers.
#[derive(Debug)]
pub struct Repeated<L> {
    link: L,
    /// What was said the first time: a request with `>`, and a line of an answer with `<`.
    earlier: VecDeque<String>,
    /// What has been said this time.
    pub said: Vec<String>,
    is_compared: bool,
}

impl<L: Link> Repeated<L> {
    /// The first run. It only writes down what is said.
    pub fn first(link: L) -> Self {
        Self {
            link,
            earlier: VecDeque::new(),
            said: Vec::new(),
            is_compared: false,
        }
    }

    /// Another run, and what was said in the first one.
    pub fn again(link: L, earlier: Vec<String>) -> Self {
        Self {
            link,
            earlier: earlier.into(),
            said: Vec::new(),
            is_compared: true,
        }
    }

    fn notes(&mut self, sign: char, line: &str) -> Result<(), Error> {
        let line = format!("{sign}{line}");
        if self.is_compared && self.earlier.pop_front().as_ref() != Some(&line) {
            return Err(Error::breaks(Rule::Repeats, line));
        }
        self.said.push(line);
        Ok(())
    }
}

impl<L: Link> Link for Repeated<L> {
    fn send(&mut self, line: &str) -> Result<(), Error> {
        self.notes('>', line)?;
        self.link.send(line)
    }

    fn send_all(&mut self, lines: &[String]) -> Result<(), Error> {
        lines.iter().try_for_each(|line| self.notes('>', line))?;
        self.link.send_all(lines)
    }

    fn receive(&mut self) -> Result<String, Error> {
        let line = self.link.receive()?;
        self.notes('<', &line)?;
        Ok(line)
    }

    fn end(&mut self) -> Result<(), Error> {
        self.link.end()
    }
}

#[cfg(test)]
mod tests {
    use super::{line_of, LONGEST};
    use crate::{Error, Rule};

    #[test]
    fn lines_and_what_is_none() {
        let mut from = &b"ok now 5\n\nlast"[..];
        assert_eq!(line_of(&mut from), Some(Ok("ok now 5".to_owned())));
        assert_eq!(line_of(&mut from), Some(Ok(String::new())));
        let broken = |text: &str| Some(Err(Error::Breaks(Rule::Form, text.to_owned())));
        // The output ends within a line.
        assert_eq!(line_of(&mut from), broken("last"));
        assert_eq!(line_of(&mut from), None);
        for (bytes, text) in [
            (&b"o\xFFk\n"[..], "o\u{FFFD}k\n"),
            (b"o\tk\n", "o\tk\n"),
            (b"ok\r\n", "ok\r\n"),
            (b"\x7F\n", "\x7F\n"),
        ] {
            assert_eq!(line_of(&mut &bytes[..]), broken(text));
        }
        let long = "a".repeat(LONGEST as usize);
        assert_eq!(line_of(&mut long.as_bytes()), broken(&long[..80]));
        let over = format!("{long}\n");
        assert_eq!(line_of(&mut over.as_bytes()), broken(&long[..80]));
        let fits = format!("{}\n", &long[1..]);
        assert_eq!(line_of(&mut fits.as_bytes()).unwrap().unwrap(), long[1..]);
    }
}
