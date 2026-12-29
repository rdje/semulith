//! A block that stands beside a board and whose inside is somewhere else: in another simulator, for one.
//!
//! [`Design`] is what the board knows of it: words that can be read and written, an interrupt line, and a clock. [`Beside`] is a machine
//! from a board's description ([`Assembled`]) with such a block at an address where the board has nothing.
//!
//! The clock of the block is the board's: one edge for each step of the hart. An access takes as many edges as the block makes the processor
//! wait, and the whole board goes on for as many steps. Everything outside the block looks at its interrupt line at an edge and
//! sees what it was just before, so the line reaches the interrupt controller one step after it changed.
use crate::assembled::{Assembled, Part, Plan};
use crate::bus::{self, Region};
use crate::virtboard::Stop;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::HartObserver;
use semulith_core::state_rv64gc::ArchitecturalState;
use std::collections::VecDeque;

/// A block with a bus of 32-bit words. Whatever goes wrong inside is told in words, and ends the run.
pub trait Design {
    /// How many bytes of the address space it takes: a power of 2, and 4 at least.
    fn size(&self) -> u64;

    /// An edge of its clock at which nothing is asked of it. `line` gets what its interrupt line was just before.
    ///
    /// # Errors
    /// If the block fails.
    fn edge(&mut self, line: &mut VecDeque<bool>) -> Result<(), String>;

    /// A read of the word with that `number`, or a write of `data` to it, for as many edges as it takes: one at least. `line` gets what the
    /// interrupt line was just before each of them. A write gives 0.
    ///
    /// # Errors
    /// If the block fails, or if it never answers.
    fn access(
        &mut self,
        number: u64,
        data: Option<u32>,
        line: &mut VecDeque<bool>,
    ) -> Result<u32, String>;

    /// The reset that it has had when it is made. The board's time does not go on.
    ///
    /// # Errors
    /// If the block fails.
    fn reset(&mut self) -> Result<(), String>;
}

/// Whether a block can stand at `region` beside the board of `plan`, with its line at `source` of the interrupt controller.
///
/// # Errors
/// What is in the way.
pub fn fits(plan: &Plan, region: Region, source: Option<usize>) -> Result<(), String> {
    let Region { base, size } = region;
    if !size.is_power_of_two() || size < 4 || !base.is_multiple_of(size) {
        return Err(format!(
            "{size} bytes at {base:#x}: a block of a power of 2, at a multiple of its size"
        ));
    }
    let last = base
        .checked_add(size - 1)
        .ok_or("the addresses end before the block does")?;
    for place in plan.places {
        let there = place.region;
        if base < there.base + there.size && there.base <= last {
            return Err(format!("{base:#x} to {last:#x}: {} is there", place.name));
        }
    }
    let Some(source) = source else { return Ok(()) };
    let sources = plan.places.iter().find_map(|place| match place.part {
        Part::Controller { shape, .. } => Some(shape.sources),
        _ => None,
    });
    let sources = sources.ok_or_else(|| format!("{} has no interrupt controller", plan.board))?;
    if source == 0 || source > sources {
        return Err(format!("source {source}: there are 1 to {sources}"));
    }
    let taken = plan
        .places
        .iter()
        .find(|place| place.part.source() == Some(source));
    taken.map_or(Ok(()), |place| {
        Err(format!("source {source}: {} has it", place.name))
    })
}

/// A machine with a block beside it.
pub struct Beside {
    board: Assembled,
    region: Region,
    source: Option<usize>,
    design: Box<dyn Design>,
    /// What the line was at the edges that the block has had in this step and the board has not.
    line: VecDeque<bool>,
    /// What the controller has seen last.
    level: bool,
    failed: Option<String>,
    accesses: u64,
    /// The edges for which the processor waited, beside the one that every step has.
    waited: u64,
}

impl Beside {
    /// `design` at `base` beside `board`, with its line at `source` of the interrupt controller.
    ///
    /// # Errors
    /// What [`fits`] says.
    pub fn new(
        board: Assembled,
        design: Box<dyn Design>,
        base: u64,
        source: Option<usize>,
    ) -> Result<Self, String> {
        let region = Region {
            base,
            size: design.size(),
        };
        fits(board.plan(), region, source)?;
        Ok(Self {
            board,
            region,
            source,
            design,
            line: VecDeque::new(),
            level: false,
            failed: None,
            accesses: 0,
            waited: 0,
        })
    }

    /// The board.
    #[must_use]
    pub const fn board(&self) -> &Assembled {
        &self.board
    }

    /// The board, to change it.
    pub fn board_mut(&mut self) -> &mut Assembled {
        &mut self.board
    }

    /// The board alone, for what is left on it.
    #[must_use]
    pub fn into_board(self) -> Assembled {
        self.board
    }

    /// Whether the block can interrupt the hart.
    #[must_use]
    pub const fn interrupts(&self) -> bool {
        self.source.is_some()
    }

    /// The accesses to the block, and the steps that the processor waited for them.
    #[must_use]
    pub const fn uses(&self) -> [u64; 2] {
        [self.accesses, self.waited]
    }

    /// Both after a cold reset, as [`Assembled::restarted`] has it.
    #[must_use]
    pub fn restarted(mut self, serial_input: &[u8]) -> Self {
        self.failed = self.design.reset().err();
        Self {
            board: self.board.restarted(serial_input),
            line: VecDeque::new(),
            level: false,
            ..self
        }
    }

    /// Runs `hart` for at most `steps` steps, and reports the hart's own events to `seen`.
    ///
    /// # Errors
    /// What the block says that went wrong. What the program would have done with the answer is not known: the run is over.
    pub fn run_heard(
        &mut self,
        hart: &mut ArchitecturalState,
        steps: u64,
        seen: &mut dyn HartObserver,
    ) -> Result<Stop, String> {
        hart.drive(self.board.inputs());
        for _ in 0..steps {
            if let Some(ask) = self.board.asked() {
                return Ok(Stop::Asked(ask));
            }
            if let Err(error) = bus::step(self, hart, seen) {
                return Ok(Stop::Failed(error));
            }
            if self.line.is_empty() && self.failed.is_none() {
                self.failed = self.design.edge(&mut self.line).err();
            }
            if let Some(why) = &self.failed {
                return Err(why.clone());
            }
            self.waited += self.line.len() as u64 - 1;
            while let Some(level) = self.line.pop_front() {
                self.board.between(hart);
                if let Some(source) = self.source.filter(|_| level != self.level) {
                    self.board.drives(source, level);
                }
                self.level = level;
            }
            hart.drive(self.board.inputs());
        }
        Ok(self.board.asked().map_or(Stop::Steps, Stop::Asked))
    }
}

impl Environment for Beside {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width) = bus::target(request)?;
        let Some(offset) = self.region.offset(addr, width.bytes()) else {
            return self.board.request(request);
        };
        let data = match request {
            Request::Load { .. } => None,
            Request::Store { data, .. } => Some(data as u32),
            _ => return Err(Failure::AccessFault.into()),
        };
        if width != AccessWidth::W {
            return Err(Failure::AccessFault.into());
        }
        self.accesses += 1;
        let answer = self.design.access(offset / 4, data, &mut self.line);
        let answer = answer.unwrap_or_else(|why| {
            self.failed = Some(why);
            0
        });
        Ok(data.map_or(Response::Load(answer.into()), |_| Response::StoreDone))
    }
}

#[cfg(test)]
mod tests;
