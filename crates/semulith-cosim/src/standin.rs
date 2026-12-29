//! A small simulator for designs that are written in Rust. It keeps the rules of the messages, and has no other use
//! than to stand at the other end in a test, or as an example for whoever writes the real one.
//!
//! A [`Design`] says at a time what its outputs are, and when it wants to be asked again.
use crate::{Port, Value, Way};
use std::collections::BTreeMap;

mod order;
mod timer;
pub use order::Order;
pub use timer::Timer;

/// What a design does at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    /// The value of each output, in the order of the ports.
    pub outputs: Vec<Value>,
    /// When it wants to be asked again, if nobody sets an input before. That can be the same time once more.
    pub wakes: Option<u64>,
    /// It ends itself, and whether that is a failure.
    pub ends: Option<bool>,
}

/// A design.
pub trait Design {
    /// Its ports.
    fn ports(&self) -> Vec<Port>;

    /// It is asked at the start, whenever an input has changed, and at the time at which it wants to be. `inputs` has the
    /// value of each input, in the order of the ports. An input that nobody has set is unknown.
    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction;

    /// Whether its inputs cannot hold an unknown bit.
    fn has_two_states(&self) -> bool {
        false
    }
}

/// A name, and how the design with this name is made.
pub type Entry = (&'static str, fn() -> Box<dyn Design>);

/// So often a design may want to be asked again at the same time.
const MOST_ROUNDS: u32 = 10_000;

struct Opened {
    design: Box<dyn Design>,
    ports: Vec<Port>,
    values: Vec<Value>,
    told: Vec<Option<Value>>,
    /// The inputs that were set for a time.
    sets: BTreeMap<u64, Vec<(usize, Value)>>,
    latest: u64,
    wakes: Option<u64>,
    now: u64,
    has_begun: bool,
    is_finished: bool,
}

/// The simulator.
pub struct Server {
    designs: Vec<Entry>,
    opened: Option<Opened>,
    is_greeted: bool,
    is_broken: bool,
    /// The farewell has been said.
    pub is_done: bool,
}

/// A code and a text for people.
type Refusal = (&'static str, String);

fn refuses<T>(code: &'static str, text: impl Into<String>) -> Result<T, Refusal> {
    Err((code, text.into()))
}

fn time(text: &str) -> Result<u64, Refusal> {
    let is_number = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    match text.parse() {
        Ok(time) if is_number => Ok(time),
        Err(_) if is_number => refuses("limit", text),
        _ => refuses("syntax", text),
    }
}

impl Server {
    /// A simulator that has these designs.
    #[must_use]
    pub fn new(designs: Vec<Entry>) -> Self {
        Self {
            designs,
            opened: None,
            is_greeted: false,
            is_broken: false,
            is_done: false,
        }
    }

    /// The lines of the answer to one request.
    pub fn answer(&mut self, request: &str) -> Vec<String> {
        let fields: Vec<&str> = request.split(' ').collect();
        if fields[..] == ["bye"] {
            self.is_done = true;
            return vec!["ok".to_owned()];
        }
        let answer = if self.is_broken {
            refuses("syntax", "only bye is taken after an error")
        } else {
            self.obeys(&fields)
        };
        answer.unwrap_or_else(|(code, text)| {
            self.is_broken = true;
            vec![format!("error {code} {text}")]
        })
    }

    fn obeys(&mut self, fields: &[&str]) -> Result<Vec<String>, Refusal> {
        match (fields, &mut self.opened) {
            (["hello", version], None) if !self.is_greeted => {
                if *version != "0" {
                    return refuses("version", *version);
                }
                self.is_greeted = true;
                let release = env!("CARGO_PKG_VERSION");
                Ok(vec![format!("ok 0 semulith-standin {release}")])
            }
            (["open", name], None) if self.is_greeted => {
                let found = self.designs.iter().find(|(of, _)| of == name);
                let Some((_, make)) = found else {
                    return refuses("name", *name);
                };
                let opened = Opened::new(make());
                let line = |port: &Port| {
                    let way = if port.way == Way::In { "in" } else { "out" };
                    format!("port {} {way} {}", port.name, port.width)
                };
                let mut lines: Vec<String> = opened.ports.iter().map(line).collect();
                lines.push("ok".to_owned());
                self.opened = Some(opened);
                Ok(lines)
            }
            (["get", names @ ..], Some(opened)) if !names.is_empty() => opened.get(names),
            (_, Some(opened)) if opened.is_finished => refuses("syntax", "the design has ended"),
            (["set", at, inputs @ ..], Some(opened)) if !inputs.is_empty() => {
                opened.set(time(at)?, inputs)
            }
            (["run", until], Some(opened)) => opened.run(time(until)?),
            _ => refuses("syntax", fields.join(" ")),
        }
    }
}

impl Opened {
    fn new(design: Box<dyn Design>) -> Self {
        let ports = design.ports();
        Self {
            design,
            values: ports
                .iter()
                .map(|port| Value::unknown(port.width))
                .collect(),
            told: vec![None; ports.len()],
            ports,
            sets: BTreeMap::new(),
            latest: 0,
            wakes: None,
            now: 0,
            has_begun: false,
            is_finished: false,
        }
    }

    fn port(&self, name: &str) -> Result<usize, Refusal> {
        let at = self.ports.iter().position(|port| port.name == name);
        at.map_or_else(|| refuses("name", name), Ok)
    }

    fn get(&self, names: &[&str]) -> Result<Vec<String>, Refusal> {
        let mut lines = Vec::new();
        for name in names {
            lines.push(format!("value {name} {}", self.values[self.port(name)?]));
        }
        lines.push(format!("ok now {}", self.now));
        Ok(lines)
    }

    fn set(&mut self, at: u64, inputs: &[&str]) -> Result<Vec<String>, Refusal> {
        if at < self.latest {
            return refuses("past", format!("{at} is before {}", self.latest));
        }
        let mut found = Vec::new();
        for input in inputs {
            let Some((name, value)) = input.split_once('=') else {
                return refuses("syntax", *input);
            };
            let port = self.port(name)?;
            let Some(value) = Value::parse(value) else {
                return refuses("syntax", *input);
            };
            if self.ports[port].way != Way::In {
                return refuses("direction", name);
            }
            if value.width() != self.ports[port].width {
                return refuses("width", *input);
            }
            if value.number().is_none() && self.design.has_two_states() {
                return refuses("state", *input);
            }
            found.push((port, value));
        }
        self.latest = at;
        self.sets.entry(at).or_default().extend(found);
        Ok(vec!["ok".to_owned()])
    }

    /// The design is asked until it is at rest at this time.
    fn settles(&mut self) -> Result<Option<bool>, Refusal> {
        for _ in 0..MOST_ROUNDS {
            let ports = self.ports.iter().zip(&self.values);
            let inputs: Vec<Value> = ports
                .filter(|(port, _)| port.way == Way::In)
                .map(|(_, value)| *value)
                .collect();
            let reaction = self.design.react(self.now, &inputs);
            let outputs = self.ports.iter().zip(&mut self.values);
            let outputs = outputs.filter(|(port, _)| port.way == Way::Out);
            for ((_, value), new) in outputs.zip(reaction.outputs) {
                *value = new;
            }
            self.wakes = reaction.wakes;
            if reaction.ends.is_some() || self.wakes != Some(self.now) {
                return Ok(reaction.ends);
            }
        }
        refuses("unsettled", format!("the time {} does not end", self.now))
    }

    fn run(&mut self, until: u64) -> Result<Vec<String>, Refusal> {
        if until < self.now {
            return refuses("past", format!("{until} is before {}", self.now));
        }
        let mut lines = Vec::new();
        loop {
            let first = self.sets.keys().next().copied();
            let start = (!self.has_begun).then_some(0);
            let next = [start, first, self.wakes].into_iter().flatten().min();
            let Some(at) = next.filter(|at| *at <= until) else {
                self.now = until;
                self.latest = self.latest.max(until);
                let next = next.map_or("none".to_owned(), |next| next.to_string());
                lines.push(format!("ok now {until} next {next}"));
                return Ok(lines);
            };
            self.now = at;
            let mut ends = None;
            if !self.has_begun || self.wakes == Some(at) {
                self.has_begun = true;
                ends = self.settles()?;
            }
            // What is set at a time comes behind the design's own work at that time.
            if let (None, Some(sets)) = (ends, self.sets.remove(&at)) {
                for (port, value) in sets {
                    self.values[port] = value;
                }
                ends = self.settles()?;
            }
            for (number, port) in self.ports.iter().enumerate() {
                let value = self.values[number];
                if port.way == Way::Out && self.told[number] != Some(value) {
                    self.told[number] = Some(value);
                    lines.push(format!("change {at} {} {value}", port.name));
                }
            }
            match ends {
                Some(true) => return refuses("fatal", format!("the design failed at {at}")),
                Some(false) => {
                    self.is_finished = true;
                    lines.push(format!("ok now {at} finished"));
                    return Ok(lines);
                }
                None => {}
            }
        }
    }
}

/// The designs of the program `semulith-standin`.
#[must_use]
pub fn designs() -> Vec<Entry> {
    vec![
        ("order", || Box::new(Order::default())),
        ("register", || Box::new(Register::default())),
        ("timer", || Box::new(Timer::default())),
    ]
}

/// A register of eight bits with a reset, as a first example. `sum` is what it has and what comes next, added without a clock.
#[derive(Debug, Default)]
pub struct Register {
    was_high: bool,
    held: Option<u128>,
}

impl Design for Register {
    fn ports(&self) -> Vec<Port> {
        let port = |name: &str, way, width| Port {
            name: name.to_owned(),
            way,
            width,
        };
        vec![
            port("clk", Way::In, 1),
            port("rst_n", Way::In, 1),
            port("next", Way::In, 8),
            port("held", Way::Out, 8),
            port("sum", Way::Out, 8),
        ]
    }

    fn react(&mut self, _: u64, inputs: &[Value]) -> Reaction {
        let is_high = inputs[0].number() == Some(1);
        if is_high && !self.was_high {
            self.held = match inputs[1].number() {
                Some(0) => Some(0),
                Some(_) => inputs[2].number(),
                None => None,
            };
        }
        self.was_high = is_high;
        let sum = self.held.zip(inputs[2].number());
        let shows = |number: Option<u128>| {
            let value = number.and_then(|number| Value::of(8, number & 0xFF));
            value.unwrap_or(Value::unknown(8))
        };
        Reaction {
            outputs: vec![shows(self.held), shows(sum.map(|(a, b)| a + b))],
            wakes: None,
            ends: None,
        }
    }
}
