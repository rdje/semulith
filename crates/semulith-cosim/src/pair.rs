//! Two simulators with the same design, side by side: both get the same random inputs, and at each edge their outputs have to be the same.
//!
//! Nothing here knows what the design does. So it finds that two descriptions of a design differ, and not which of them is wrong.
//!
//! Random inputs reach most of a design only if some of them are not quite random. A counter of 32 bits never meets a random number. So a
//! wide input often gets what an output or another input has just had, or a number beside it, and a single bit is mostly 0 for a while,
//! then mostly 1. The same seed gives the same inputs.
use crate::{Clock, Clocked, Error, Link, Port, Simulator, Value, Way};
use std::collections::VecDeque;
use std::fmt;

/// How a pair is run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The clock, and the input that gets it.
    pub clock: Clock,
    /// The name of that input.
    pub pin: String,
    /// The input for the reset, and its level during one. It is held for the first two edges, and for one or two now and then.
    pub reset: Option<(String, bool)>,
    /// So many edges.
    pub edges: u64,
    /// What the inputs depend on.
    pub seed: u64,
}

/// So many edges the first reset has.
const FIRST_RESET: u64 = 2;
/// So many edges are told before a difference.
const TOLD: usize = 4;
/// So many edges the densities of the single bits stay the same.
const PHASE: u64 = 32;

/// An output that both designs have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watched {
    /// Its name.
    pub name: String,
    /// So often it had another value than at the edge before.
    pub changes: u64,
    /// At so many of the compared edges it had an unknown bit, at both sides.
    pub unknown: u64,
}

/// What a comparison without a difference has seen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Agreed {
    /// The edges at which the outputs were compared.
    pub edges: u64,
    /// The outputs that were.
    pub outputs: Vec<Watched>,
}

/// The signals just before an edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// The number of the edge.
    pub edge: u64,
    /// The inputs.
    pub inputs: Vec<(String, Value)>,
    /// The outputs that both have, with what each side says.
    pub outputs: Vec<(String, [Value; 2])>,
}

/// Why a comparison ends early.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Apart {
    /// The two designs cannot be compared.
    Ports(String),
    /// An output is not the same. The last moment is the one of the difference.
    Outputs(Vec<Moment>),
    /// One of the simulators fails: the first or the second.
    Simulator(usize, Error),
}

/// The names of the two sides.
pub const SIDES: [&str; 2] = ["a", "b"];

impl fmt::Display for Moment {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "edge {}:", self.edge)?;
        for (name, value) in &self.inputs {
            write!(to, " {name}={}", Short(value))?;
        }
        for (name, [a, b]) in &self.outputs {
            if a == b {
                write!(to, "\n    {name} = {}", Short(a))?;
            } else {
                write!(to, "\n  * {name} = {} in a, {} in b", Short(a), Short(b))?;
            }
        }
        Ok(())
    }
}

/// A value as a number, or bit by bit if one of its bits is unknown.
struct Short<'a>(&'a Value);

impl fmt::Display for Short<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.number() {
            Some(number) if self.0.width() > 1 => write!(to, "{number:#x}"),
            _ => self.0.fmt(to),
        }
    }
}

impl fmt::Display for Apart {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ports(why) => to.write_str(why),
            Self::Outputs(moments) => {
                let edge = moments.last().map_or(0, |moment| moment.edge);
                write!(to, "the two differ just before edge {edge}")?;
                moments
                    .iter()
                    .try_for_each(|moment| write!(to, "\n{moment}"))
            }
            Self::Simulator(side, error) => write!(to, "{}: {error}", SIDES[*side]),
        }
    }
}

impl std::error::Error for Apart {}

/// The ports of two designs, sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared {
    /// The inputs, which both have.
    pub inputs: Vec<Port>,
    /// The outputs that both have.
    pub outputs: Vec<Port>,
    /// The outputs that only the first or only the second one has.
    pub alone: [Vec<Port>; 2],
}

/// What two designs have in common.
///
/// # Errors
/// If an input is missing in one of them, if a port has two widths, or if there is no output to compare.
pub fn shared(sides: [&[Port]; 2]) -> Result<Shared, Apart> {
    let mut all = Shared::default();
    for (side, other) in [(0, 1), (1, 0)] {
        for port in sides[side] {
            let twin = sides[other].iter().find(|twin| twin.name == port.name);
            match (twin, port.way) {
                (Some(twin), _) if twin != port => {
                    return Err(Apart::Ports(format!(
                        "{} is no port of the same kind in both designs: {:?} of {} bits in {}, {:?} of {} bits in {}",
                        port.name, port.way, port.width, SIDES[side], twin.way, twin.width, SIDES[other]
                    )))
                }
                (None, Way::In) => {
                    return Err(Apart::Ports(format!(
                        "the input {} is only in {}",
                        port.name, SIDES[side]
                    )))
                }
                (None, Way::Out) => all.alone[side].push(port.clone()),
                (Some(_), _) if side == 1 => {}
                (Some(_), Way::In) => all.inputs.push(port.clone()),
                (Some(_), Way::Out) => all.outputs.push(port.clone()),
            }
        }
    }
    if all.outputs.is_empty() {
        return Err(Apart::Ports("no output is in both designs".to_owned()));
    }
    Ok(all)
}

/// Random numbers, the same ones for the same seed.
struct Random(u64);

impl Random {
    fn new(seed: u64) -> Self {
        // The state must not be 0.
        Self(seed.wrapping_mul(2) ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, limit: u64) -> u64 {
        (self.next() >> 32) % limit
    }

    fn wide(&mut self) -> u128 {
        u128::from(self.next()) << 64 | u128::from(self.next())
    }
}

/// What the inputs are at the next edge.
struct Inputs {
    random: Random,
    /// The ports besides the clock and the reset, with the value they have.
    ports: Vec<(Port, u128)>,
    /// How many of 16 ones each of them has now, if it is a single bit.
    densities: Vec<u64>,
    /// The numbers of the wide ports a moment ago.
    seen: Vec<u128>,
    /// The edges that are left of a reset.
    reset: u64,
}

impl Inputs {
    /// The next edge begins: the numbers for all ports, and whether the reset is on.
    fn next(&mut self, edge: u64) -> bool {
        if edge % PHASE == 1 {
            for density in &mut self.densities {
                *density = [0, 1, 4, 8, 12, 15, 16][self.random.below(7) as usize];
            }
        }
        if self.reset > 0 {
            self.reset -= 1;
        } else if self.random.below(256) == 0 {
            self.reset = self.random.below(2) + 1;
        }
        let random = &mut self.random;
        for ((port, value), density) in self.ports.iter_mut().zip(&self.densities) {
            if port.width == 1 {
                *value = (random.below(16) < *density).into();
                continue;
            }
            let picked = match self.seen.len() as u64 {
                0 => 0,
                count => self.seen[random.below(count) as usize],
            };
            let number = match random.below(16) {
                0..=3 => *value,
                4..=6 => picked,
                7 | 8 => picked.wrapping_add(u128::from(random.below(4))),
                9 => picked.wrapping_sub(u128::from(random.below(4))),
                10 | 11 => random.below(8).into(),
                12 => u128::MAX - u128::from(random.below(4)),
                13 => 1 << random.below(port.width.into()),
                _ => random.wide(),
            };
            *value = number & (u128::MAX >> (Value::WIDEST - port.width));
        }
        self.reset > 0
    }
}

/// The two designs.
struct Pair<L> {
    sides: [Clocked<L>; 2],
}

impl<L: Link> Pair<L> {
    /// The same for both, and who failed.
    fn both<T>(
        &mut self,
        mut act: impl FnMut(&mut Clocked<L>) -> Result<T, Error>,
    ) -> Result<[T; 2], Apart> {
        let [a, b] = &mut self.sides;
        let a = act(a).map_err(|why| Apart::Simulator(0, why))?;
        let b = act(b).map_err(|why| Apart::Simulator(1, why))?;
        Ok([a, b])
    }
}

/// Runs both and compares every output that both have, just before each edge. With a reset the comparison begins behind the first one, for what a
/// register has before that is nobody's promise. An unknown bit is the same as an unknown bit, and as nothing else.
///
/// # Errors
/// At the first difference, if the designs cannot be compared, or if a simulator fails.
pub fn compare<L: Link>(simulators: [Simulator<L>; 2], plan: &Plan) -> Result<Agreed, Apart> {
    let [a, b] = simulators;
    let shared = shared([a.ports(), b.ports()])?;
    let is_input = |name: &str| {
        shared
            .inputs
            .iter()
            .any(|port| port.name == name && port.width == 1)
    };
    let reset = plan.reset.as_ref();
    for name in std::iter::once(&plan.pin).chain(reset.map(|(name, _)| name)) {
        if !is_input(name) {
            return Err(Apart::Ports(format!("there is no input {name} of one bit")));
        }
    }
    let others = shared
        .inputs
        .iter()
        .filter(|port| port.name != plan.pin && reset.is_none_or(|(name, _)| port.name != *name));
    let ports: Vec<(Port, u128)> = others.map(|port| (port.clone(), 0)).collect();
    let mut inputs = Inputs {
        random: Random::new(plan.seed),
        densities: vec![8; ports.len()],
        ports,
        seen: Vec::new(),
        reset: if reset.is_some() { FIRST_RESET + 1 } else { 0 },
    };
    // Zero for all, and the reset on: what they are before the first edge is set a moment later.
    let zero = |width| Value::of(width, 0).unwrap_or(Value::bit(false));
    let mut first: Vec<(&str, Value)> = inputs
        .ports
        .iter()
        .map(|(port, _)| (port.name.as_str(), zero(port.width)))
        .collect();
    first.extend(reset.map(|(name, level)| (name.as_str(), Value::bit(*level))));
    let open = |side: usize, it| {
        Clocked::new(it, plan.clock, &plan.pin, &first).map_err(|why| Apart::Simulator(side, why))
    };
    let mut pair = Pair {
        sides: [open(0, a)?, open(1, b)?],
    };
    let mut agreed = Agreed {
        edges: 0,
        outputs: shared
            .outputs
            .iter()
            .map(|port| Watched {
                name: port.name.clone(),
                changes: 0,
                unknown: 0,
            })
            .collect(),
    };
    let from = if reset.is_some() { FIRST_RESET } else { 0 };
    let mut told: VecDeque<Moment> = VecDeque::new();
    for edge in 1..=plan.edges {
        let is_reset = inputs.next(edge);
        let mut values: Vec<(String, Value)> = Vec::new();
        if let Some((name, level)) = reset {
            values.push((name.clone(), Value::bit(is_reset == *level)));
        }
        for (port, number) in &inputs.ports {
            let value = Value::of(port.width, *number).unwrap_or(zero(port.width));
            values.push((port.name.clone(), value));
        }
        pair.both(|side| {
            values
                .iter()
                .try_for_each(|(name, value)| side.drive(name, *value))?;
            side.edge()
        })?;
        let mut outputs = Vec::new();
        for port in &shared.outputs {
            outputs.push((port.name.clone(), pair.both(|side| side.seen(&port.name))?));
        }
        let wide = outputs.iter().filter(|(_, [a, _])| a.width() > 1);
        inputs.seen = wide.filter_map(|(_, [a, _])| a.number()).collect();
        let wide = inputs.ports.iter().filter(|(port, _)| port.width > 1);
        inputs.seen.extend(wide.map(|(_, number)| *number));
        let moment = Moment {
            edge,
            inputs: values,
            outputs,
        };
        let is_compared = edge > from;
        if is_compared {
            agreed.edges += 1;
            for (at, (watched, (_, [a, _]))) in
                agreed.outputs.iter_mut().zip(&moment.outputs).enumerate()
            {
                watched.unknown += u64::from(a.number().is_none());
                let before = told.back().map(|moment| moment.outputs[at].1[0]);
                watched.changes += u64::from(agreed.edges > 1 && before != Some(*a));
            }
        }
        let is_apart = moment.outputs.iter().any(|(_, [a, b])| a != b);
        told.push_back(moment);
        if is_compared && is_apart {
            return Err(Apart::Outputs(told.into()));
        }
        if told.len() == TOLD {
            told.pop_front();
        }
    }
    let [a, b] = pair.sides;
    a.bye().map_err(|why| Apart::Simulator(0, why))?;
    b.bye().map_err(|why| Apart::Simulator(1, why))?;
    Ok(agreed)
}

#[cfg(test)]
mod tests;
