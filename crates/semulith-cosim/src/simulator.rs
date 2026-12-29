//! The requests, and what an answer has to keep.
use crate::{Link, Value};
use std::fmt;
use std::time::Duration;

/// The version of the messages.
const VERSION: &str = "0";
/// More lines than this for one request are no answer.
const MOST_LINES: usize = 1 << 20;

/// What the messages ask of an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    /// Each line has the words that the request asks for, and the last one says `ok` or `error`.
    Form,
    /// The answer to the greeting names the version that was asked for.
    Version,
    /// Every port has a name of its own without a space or a `=`, a way, and a width that there is.
    Ports,
    /// A value has one character for each bit of its port.
    Width,
    /// Only an output is told of.
    Outputs,
    /// Changes come in the order of time, then of the ports, and none before the last run or after the end of this one.
    Order,
    /// A change differs from what was told before.
    Differs,
    /// The first run tells every output.
    First,
    /// Behind a run the time is the one that was asked for.
    Now,
    /// The next event is later than now.
    Next,
    /// A design that ends itself does so within the run.
    Finish,
    /// A value that is asked for is the one that was told or set last.
    Same,
    /// The same requests give the same answers.
    Repeats,
}

/// Why it does not go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The simulator could not be started.
    Start(String),
    /// It has ended without a farewell.
    Ended,
    /// It said nothing for so long.
    Silent(Duration),
    /// It answered with an error: a code, and a text for people.
    Refused(String, String),
    /// Its answer breaks a rule: the line, or what is missing.
    Breaks(Rule, String),
    /// What was to be asked makes no sense: a name, a width or a time that is not there. Nothing was sent.
    Asked(String),
    /// After an error, or after the design's own end, nothing goes on.
    Over,
    /// The design ended itself at this time.
    Finished(u64),
    /// An output has no level where it is sampled: its name, its value and the number of the edge.
    Unknown(String, Value, u64),
    /// A bus access was not answered within so many edges.
    NoReady(u32),
}

impl Error {
    pub(crate) fn breaks(rule: Rule, line: impl Into<String>) -> Self {
        Self::Breaks(rule, line.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start(why) => write!(to, "the simulator does not start: {why}"),
            Self::Ended => to.write_str("the simulator has ended"),
            Self::Silent(limit) => write!(to, "the simulator said nothing for {limit:?}"),
            Self::Refused(code, text) => write!(to, "the simulator refuses ({code}): {text}"),
            Self::Breaks(rule, line) => write!(to, "the answer breaks the rule {rule:?}: {line}"),
            Self::Asked(why) => write!(to, "this cannot be asked: {why}"),
            Self::Over => to.write_str("nothing goes on after an error or an end"),
            Self::Finished(time) => write!(to, "the design ended itself at {time} fs"),
            Self::Unknown(name, value, edge) => {
                write!(to, "{name} is {value} at edge {edge}")
            }
            Self::NoReady(edges) => write!(to, "no answer from the design in {edges} edges"),
        }
    }
}

impl std::error::Error for Error {}

/// Whether a port goes into the design or out of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// It is set from outside.
    In,
    /// The design drives it.
    Out,
}

/// A port of the design.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// Its name.
    pub name: String,
    /// Its direction.
    pub way: Way,
    /// Its bits.
    pub width: u32,
}

/// An output has another value from a time on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The time in femtoseconds.
    pub time: u64,
    /// The number of the port in [`Simulator::ports`].
    pub port: usize,
    /// The value after everything has settled at that time.
    pub value: Value,
}

/// What happened in a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    /// The outputs that changed.
    pub changes: Vec<Change>,
    /// When something happens next, unless somebody sets an input. It is a hint.
    pub next: Option<u64>,
    /// When the design ended itself.
    pub finished: Option<u64>,
}

/// A design in a simulator.
#[derive(Debug)]
pub struct Simulator<L> {
    link: L,
    program: String,
    ports: Vec<Port>,
    /// What each port has: an output as it was told, an input as it was set.
    values: Vec<Option<Value>>,
    /// Inputs that were set for a time that has not come.
    waits: Vec<(u64, usize, Value)>,
    now: u64,
    has_run: bool,
    is_over: bool,
    is_finished: bool,
}

fn fields(line: &str) -> Vec<&str> {
    line.split(' ').collect()
}

/// A time as it has to be written: digits without a leading 0.
fn time(text: &str) -> Option<u64> {
    let time: u64 = text.parse().ok()?;
    (time.to_string() == text).then_some(time)
}

/// The ports that the design has, one for each line.
fn ports(lines: &[String]) -> Result<Vec<Port>, Error> {
    let mut ports: Vec<Port> = Vec::new();
    for line in lines {
        let ["port", name, way, width] = fields(line)[..] else {
            return Err(Error::breaks(Rule::Form, line));
        };
        let way = match way {
            "in" => Way::In,
            "out" => Way::Out,
            _ => return Err(Error::breaks(Rule::Form, line)),
        };
        let width = time(width).ok_or_else(|| Error::breaks(Rule::Form, line))?;
        let is_new = ports.iter().all(|port| port.name != name);
        let is_there = (1..=u64::from(Value::WIDEST)).contains(&width);
        if name.is_empty() || name.contains('=') || !is_new || !is_there {
            return Err(Error::breaks(Rule::Ports, line));
        }
        ports.push(Port {
            name: name.to_owned(),
            way,
            width: width as u32,
        });
    }
    Ok(ports)
}

impl<L: Link> Simulator<L> {
    /// Greets the simulator and opens a design.
    ///
    /// # Errors
    /// If it cannot be reached, refuses, or breaks a rule.
    pub fn open(link: L, design: &str) -> Result<Self, Error> {
        let mut it = Self {
            link,
            program: String::new(),
            ports: Vec::new(),
            values: Vec::new(),
            waits: Vec::new(),
            now: 0,
            has_run: false,
            is_over: false,
            is_finished: false,
        };
        let (lines, last) = it.ask(&format!("hello {VERSION}"))?;
        it.has_no_lines(&lines)?;
        let [version, name, release] = fields(&last)[..] else {
            return Err(Error::breaks(Rule::Form, last));
        };
        if version != VERSION {
            return Err(Error::breaks(Rule::Version, last));
        }
        it.program = format!("{name} {release}");
        if design.is_empty() || !design.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(Error::Asked(format!("a design with the name {design:?}")));
        }
        let (lines, last) = it.ask(&format!("open {design}"))?;
        it.is_plain(&last)?;
        it.ports = ports(&lines)?;
        it.values = vec![None; it.ports.len()];
        Ok(it)
    }

    /// The name of the simulator and its version.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    /// The ports in the order in which the design has them.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// The time in femtoseconds since the start.
    #[must_use]
    pub const fn now(&self) -> u64 {
        self.now
    }

    /// The way to the simulator.
    #[must_use]
    pub const fn link(&self) -> &L {
        &self.link
    }

    /// Sends a request, and gives the lines of its answer and what the last one says behind `ok`.
    fn ask(&mut self, request: &str) -> Result<(Vec<String>, String), Error> {
        if self.is_over {
            return Err(Error::Over);
        }
        // Whatever goes wrong from here on, nothing goes on after it.
        self.is_over = true;
        self.link.send(request)?;
        let mut lines = Vec::new();
        loop {
            let line = self.link.receive()?;
            let (word, rest) = line.split_once(' ').unwrap_or((&line, ""));
            match word {
                "ok" => {
                    self.is_over = false;
                    return Ok((lines, rest.to_owned()));
                }
                "error" => {
                    let (code, text) = rest.split_once(' ').unwrap_or((rest, ""));
                    return Err(Error::Refused(code.to_owned(), text.to_owned()));
                }
                _ if lines.len() == MOST_LINES => return Err(Error::breaks(Rule::Form, line)),
                _ => lines.push(line),
            }
        }
    }

    /// An answer has broken a rule, and nothing goes on.
    fn broken<T>(&mut self, rule: Rule, line: &str) -> Result<T, Error> {
        self.is_over = true;
        Err(Error::breaks(rule, line))
    }

    fn has_no_lines(&mut self, lines: &[String]) -> Result<(), Error> {
        match lines.first() {
            Some(line) => self.broken(Rule::Form, line),
            None => Ok(()),
        }
    }

    fn is_plain(&mut self, last: &str) -> Result<(), Error> {
        if last.is_empty() {
            Ok(())
        } else {
            self.broken(Rule::Form, last)
        }
    }

    /// The number of the port with this name.
    ///
    /// # Errors
    /// If there is none.
    pub fn port(&self, name: &str) -> Result<usize, Error> {
        let at = self.ports.iter().position(|port| port.name == name);
        at.ok_or_else(|| Error::Asked(format!("a port with the name {name}")))
    }

    /// Records inputs that change together at `time`. A run carries it out, behind everything that the design does then.
    ///
    /// # Errors
    /// If a port is no input or has another width, or if the time is over.
    pub fn set(&mut self, at: u64, inputs: &[(usize, Value)]) -> Result<(), Error> {
        let earliest = self.waits.last().map_or(self.now, |(time, _, _)| *time);
        if at < earliest || self.is_finished {
            return Err(Error::Asked(format!("a change at {at} fs")));
        }
        let mut request = format!("set {at}");
        for (number, value) in inputs {
            let port = self.ports.get(*number);
            let Some(port) = port.filter(|port| port.way == Way::In) else {
                return Err(Error::Asked(format!("an input with the number {number}")));
            };
            if port.width != value.width() {
                return Err(Error::Asked(format!("{value} for {}", port.name)));
            }
            request += &format!(" {}={value}", port.name);
        }
        let (lines, last) = self.ask(&request)?;
        self.has_no_lines(&lines)?;
        self.is_plain(&last)?;
        let waits = inputs.iter().map(|(number, value)| (at, *number, *value));
        self.waits.extend(waits);
        Ok(())
    }

    /// Lets the design work up to `until`, with everything at that time.
    ///
    /// # Errors
    /// If the time is over, or if the answer breaks a rule.
    pub fn run(&mut self, until: u64) -> Result<Ran, Error> {
        if until < self.now || self.is_finished {
            return Err(Error::Asked(format!("a run to {until} fs")));
        }
        let (lines, last) = self.ask(&format!("run {until}"))?;
        let mut ran = Ran::default();
        for line in &lines {
            let change = match self.change(line, until, ran.changes.last()) {
                Ok(change) => change,
                Err(rule) => return self.broken(rule, line),
            };
            self.values[change.port] = Some(change.value);
            ran.changes.push(change);
        }
        let mut outputs = self.ports.iter().zip(&self.values);
        let untold = outputs.find(|(port, value)| port.way == Way::Out && value.is_none());
        if let Some(name) = untold.map(|(port, _)| port.name.clone()) {
            return self.broken(Rule::First, &name);
        }
        self.has_run = true;
        let latest = ran.changes.last().map_or(self.now, |change| change.time);
        match fields(&last)[..] {
            ["now", now, "next", next] => {
                let later = time(next);
                if later.is_none() && next != "none" {
                    return self.broken(Rule::Form, &last);
                }
                if time(now) != Some(until) {
                    return self.broken(Rule::Now, &last);
                }
                if later.is_some_and(|later| later <= until) {
                    return self.broken(Rule::Next, &last);
                }
                (self.now, ran.next) = (until, later);
            }
            ["now", now, "finished"] => {
                let Some(now) = time(now).filter(|now| (latest..=until).contains(now)) else {
                    return self.broken(Rule::Finish, &last);
                };
                (self.now, ran.finished, self.is_finished) = (now, Some(now), true);
            }
            _ => return self.broken(Rule::Form, &last),
        }
        let now = self.now;
        for (_, number, value) in self.waits.iter().filter(|(time, _, _)| *time <= now) {
            self.values[*number] = Some(*value);
        }
        self.waits.retain(|(time, _, _)| *time > now);
        Ok(ran)
    }

    /// A line that tells a change, behind `before` in the same run.
    fn change(&self, line: &str, until: u64, before: Option<&Change>) -> Result<Change, Rule> {
        let ["change", at, name, value] = fields(line)[..] else {
            return Err(Rule::Form);
        };
        let at = time(at).ok_or(Rule::Form)?;
        let port = self.port(name).map_err(|_| Rule::Form)?;
        let value = Value::parse(value).ok_or(Rule::Form)?;
        if self.ports[port].way != Way::Out {
            return Err(Rule::Outputs);
        }
        if value.width() != self.ports[port].width {
            return Err(Rule::Width);
        }
        let is_behind = match before {
            Some(before) => (at, port) > (before.time, before.port),
            None => at >= self.now,
        };
        if !is_behind || at > until {
            return Err(Rule::Order);
        }
        if self.values[port] == Some(value) {
            return Err(Rule::Differs);
        }
        Ok(Change {
            time: at,
            port,
            value,
        })
    }

    /// The values of these ports now.
    ///
    /// # Errors
    /// If there is no such port, if nothing has run yet, or if the answer breaks a rule.
    pub fn get(&mut self, wanted: &[usize]) -> Result<Vec<Value>, Error> {
        if wanted.is_empty() || !self.has_run {
            return Err(Error::Asked("a value before the first run".to_owned()));
        }
        let mut request = "get".to_owned();
        for number in wanted {
            let Some(port) = self.ports.get(*number) else {
                return Err(Error::Asked(format!("a port with the number {number}")));
            };
            request += &format!(" {}", port.name);
        }
        let (lines, last) = self.ask(&request)?;
        if fields(&last)[..] != ["now", &self.now.to_string()] {
            return self.broken(Rule::Now, &last);
        }
        if lines.len() != wanted.len() {
            return self.broken(Rule::Form, &format!("{} lines", lines.len()));
        }
        let mut values = Vec::new();
        for (line, number) in lines.iter().zip(wanted) {
            let port = &self.ports[*number];
            let value = match fields(line)[..] {
                ["value", name, value] if name == port.name => Value::parse(value),
                _ => None,
            };
            let Some(value) = value else {
                return self.broken(Rule::Form, line);
            };
            if value.width() != port.width {
                return self.broken(Rule::Width, line);
            }
            if self.values[*number].is_some_and(|told| told != value) {
                return self.broken(Rule::Same, line);
            }
            values.push(value);
        }
        Ok(values)
    }

    /// Says farewell. This works after an error too.
    ///
    /// # Errors
    /// If the simulator does not end as it should.
    pub fn bye(mut self) -> Result<L, Error> {
        self.is_over = false;
        let (lines, last) = self.ask("bye")?;
        self.has_no_lines(&lines)?;
        self.is_plain(&last)?;
        self.link.end()?;
        Ok(self.link)
    }
}
