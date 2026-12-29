//! The first part that is compared: a timer with a bus port. Its text is in the book, in the chapter "A design beside a model", and whoever
//! simulates it builds it from that text alone. Here is the model of this project ([`Timer`]) and the comparison with a design ([`compare`]).
//!
//! The model knows accesses and how much time has passed. The design has signals, and a clock that rises.
use crate::{Change, Clock, Clocked, Error, Link, Simulator, Value};
use std::fmt;

/// A register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register {
    /// COUNT, at address 0.
    Count,
    /// COMPARE, at address 1.
    Compare,
    /// CTRL, at address 2: bit 0 lets it count, bit 1 lets it interrupt.
    Control,
    /// STATUS, at address 3: bit 0 says that the counter has reached COMPARE. Writing a 1 there clears it.
    Status,
}

impl Register {
    /// All of them, in the order of their addresses.
    pub const ALL: [Self; 4] = [Self::Count, Self::Compare, Self::Control, Self::Status];
}

/// The timer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    count: u32,
    compare: u32,
    counts: bool,
    interrupts: bool,
    has_hit: bool,
}

/// The timer behind a reset.
impl Default for Timer {
    fn default() -> Self {
        Self {
            count: 0,
            compare: u32::MAX,
            counts: false,
            interrupts: false,
            has_hit: false,
        }
    }
}

impl Timer {
    /// So many edges pass at which no access is taken.
    pub fn pass(&mut self, edges: u64) {
        if !self.counts {
            return;
        }
        let left = match self.compare.wrapping_sub(self.count) {
            0 => 1 << 32,
            left => left.into(),
        };
        self.has_hit |= edges >= left;
        self.count = self.count.wrapping_add(edges as u32);
    }

    /// An edge at which a read is taken: what it gives.
    pub fn read(&mut self, register: Register) -> u32 {
        let answer = match register {
            Register::Count => self.count,
            Register::Compare => self.compare,
            Register::Control => u32::from(self.counts) | u32::from(self.interrupts) << 1,
            Register::Status => self.has_hit.into(),
        };
        self.pass(1);
        answer
    }

    /// An edge at which a write is taken.
    pub fn write(&mut self, register: Register, data: u32) {
        match register {
            Register::Count => self.count = data,
            Register::Compare => {
                self.pass(1);
                self.compare = data;
            }
            Register::Control => {
                self.pass(1);
                self.counts = data & 1 != 0;
                self.interrupts = data & 2 != 0;
            }
            Register::Status => {
                self.has_hit &= data & 1 == 0;
                self.pass(1);
            }
        }
    }

    /// The level of the interrupt line.
    #[must_use]
    pub const fn line(&self) -> bool {
        self.has_hit && self.interrupts
    }
}

/// What a program does with the timer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// So many edges without an access.
    Wait(u32),
    /// So many edges with a reset.
    Reset(u32),
    /// A read. It takes two edges.
    Read(Register),
    /// A write. It takes two edges.
    Write(Register, u32),
    /// A write whose second edge is one with a reset. The request stays for that edge and for one more with a reset, at which it is not taken.
    Cut(Register, u32),
}

/// What the outputs are behind an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Outputs {
    ready: bool,
    answer: u32,
    line: bool,
}

/// What a comparison has seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Compared {
    /// So many edges, and behind each one all outputs were the same.
    pub edges: u64,
    /// So many reads among them.
    pub reads: u64,
    /// So often the interrupt line rose.
    pub rises: u64,
}

/// Why a comparison ends early.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unequal {
    /// An output of the design is not what the model says.
    Output {
        /// The number of the edge behind which it is so.
        edge: u64,
        /// The name of the output.
        name: &'static str,
        /// What the design has.
        design: Value,
        /// What the model has.
        model: u32,
    },
    /// An output has changed although no edge came.
    Stray(Change),
    /// The simulator fails.
    Simulator(Error),
}

impl From<Error> for Unequal {
    fn from(error: Error) -> Self {
        Self::Simulator(error)
    }
}

impl fmt::Display for Unequal {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Output {
                edge,
                name,
                design,
                model,
            } => {
                write!(
                    to,
                    "behind edge {edge} the design has {name} = {design}, and the model {model:#x}"
                )
            }
            Self::Stray(change) => write!(to, "an output changes without an edge: {change:?}"),
            Self::Simulator(error) => error.fmt(to),
        }
    }
}

impl std::error::Error for Unequal {}

/// The design and the model, side by side.
struct Pair<L> {
    pins: Clocked<L>,
    model: Timer,
    /// What the outputs have to be behind the last edge.
    wanted: Option<Outputs>,
    seen: Compared,
}

impl<L: Link> Pair<L> {
    fn drives(&mut self, name: &str, width: u32, number: u32) -> Result<(), Error> {
        let value = Value::of(width, number.into());
        let value = value.ok_or_else(|| Error::Asked(format!("{number:#x} for {name}")))?;
        self.pins.drive(name, value)
    }

    /// The next edge, behind which the outputs have to be what the model says. What they were before it is judged now.
    fn edge(&mut self, ready: bool, answer: u32) -> Result<(), Unequal> {
        self.pins.edge()?;
        if let Some(wanted) = self.wanted {
            if let Some(change) = self.pins.between().first() {
                return Err(Unequal::Stray(change.clone()));
            }
            let outputs = [
                ("ready", wanted.ready.into()),
                ("rdata", wanted.answer),
                ("irq", wanted.line.into()),
            ];
            for (name, model) in outputs {
                let design = self.pins.seen(name)?;
                if design.number() != Some(model.into()) {
                    let edge = self.pins.edges() - 1;
                    return Err(Unequal::Output {
                        edge,
                        name,
                        design,
                        model,
                    });
                }
            }
            self.seen.edges += 1;
        }
        let line = self.model.line();
        self.seen.rises += u64::from(line && self.wanted.is_some_and(|before| !before.line));
        self.wanted = Some(Outputs {
            ready,
            answer,
            line,
        });
        Ok(())
    }

    fn asks(&mut self, register: Register, data: Option<u32>) -> Result<(), Error> {
        self.drives("req", 1, 1)?;
        self.drives("we", 1, data.is_some().into())?;
        self.drives("addr", 2, register as u32)?;
        self.drives("wdata", 32, data.unwrap_or(0))
    }

    fn access(&mut self, register: Register, data: Option<u32>) -> Result<(), Unequal> {
        self.asks(register, data)?;
        let answer = match data {
            Some(data) => {
                self.model.write(register, data);
                0
            }
            None => {
                self.seen.reads += 1;
                self.model.read(register)
            }
        };
        self.edge(true, answer)?;
        self.model.pass(1);
        self.edge(false, 0)?;
        Ok(self.drives("req", 1, 0)?)
    }

    fn step(&mut self, step: Step) -> Result<(), Unequal> {
        match step {
            Step::Wait(edges) => {
                for _ in 0..edges {
                    self.model.pass(1);
                    self.edge(false, 0)?;
                }
                Ok(())
            }
            Step::Reset(edges) => {
                self.drives("rst_n", 1, 0)?;
                self.model = Timer::default();
                for _ in 0..edges {
                    self.edge(false, 0)?;
                }
                Ok(self.drives("rst_n", 1, 1)?)
            }
            Step::Read(register) => self.access(register, None),
            Step::Write(register, data) => self.access(register, Some(data)),
            Step::Cut(register, data) => {
                self.asks(register, Some(data))?;
                self.model.write(register, data);
                self.edge(true, 0)?;
                self.step(Step::Reset(2))?;
                Ok(self.drives("req", 1, 0)?)
            }
        }
    }
}

/// Runs a program on the timer in a simulator and on the model, and compares all outputs behind every edge. Two edges with a reset come before
/// the program, as the text asks.
///
/// # Errors
/// At the first difference, or if the simulator fails.
pub fn compare<L: Link>(
    simulator: Simulator<L>,
    clock: Clock,
    steps: &[Step],
) -> Result<(Compared, L), Unequal> {
    let zero = Value::bit(false);
    let nothing = |width| Value::of(width, 0).unwrap_or(zero);
    let inputs = [
        ("rst_n", zero),
        ("req", zero),
        ("we", zero),
        ("addr", nothing(2)),
        ("wdata", nothing(32)),
    ];
    let mut pair = Pair {
        pins: Clocked::new(simulator, clock, "clk", &inputs)?,
        model: Timer::default(),
        wanted: None,
        seen: Compared::default(),
    };
    pair.step(Step::Reset(2))?;
    for step in steps {
        pair.step(*step)?;
    }
    // What is behind the last edge is seen before one more.
    pair.step(Step::Wait(1))?;
    Ok((pair.seen, pair.pins.bye()?))
}

/// The program of the text's example.
pub const EXAMPLE: [Step; 9] = [
    Step::Write(Register::Compare, 3),
    Step::Write(Register::Control, 3),
    Step::Wait(2),
    Step::Read(Register::Count),
    Step::Write(Register::Status, 1),
    Step::Write(Register::Compare, 10),
    Step::Write(Register::Status, 1),
    Step::Wait(1),
    Step::Read(Register::Status),
];

/// A program of `count` random steps. The same `seed` gives the same one. Most of what it writes is close to what makes a match, or to
/// the end of the counter, so that a match often comes together with an access.
#[must_use]
pub fn random(seed: u64, count: usize) -> Vec<Step> {
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut below = |limit: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 16) % limit) as u32
    };
    let mut timer = Timer::default();
    let mut steps = Vec::with_capacity(count);
    for _ in 0..count {
        let register = Register::ALL[below(4) as usize];
        let far = [0, u32::MAX - 7, 0x8000_0000][below(3) as usize] + below(8);
        let is_far = below(4) == 0;
        // The bits above those that a register has are noise.
        let data = match register {
            Register::Count | Register::Compare if is_far => far,
            Register::Count => timer.compare.wrapping_sub(below(6)),
            Register::Compare => timer.count.wrapping_add(below(6)),
            Register::Control => below(1 << 30) << 2 | [3, 3, 1, 1, 2, 0][below(6) as usize],
            Register::Status => below(1 << 31) << 1 | u32::from(below(4) != 0),
        };
        let step = match below(64) {
            0 => Step::Reset(1 + below(3)),
            1 => Step::Cut(register, data),
            2..=20 => Step::Wait(1 + below(4)),
            21..=36 => Step::Read(register),
            _ => Step::Write(register, data),
        };
        match step {
            Step::Reset(_) | Step::Cut(..) => timer = Timer::default(),
            Step::Wait(edges) => timer.pass(edges.into()),
            Step::Read(_) => timer.pass(2),
            Step::Write(register, data) => {
                timer.write(register, data);
                timer.pass(1);
            }
        }
        steps.push(step);
    }
    steps
}

#[cfg(test)]
mod tests;
