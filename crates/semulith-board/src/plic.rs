//! The platform-level interrupt controller (PLIC) of the RISC-V specification 1.0.0, unit
//! `riscv-plic-lab-v0`: it brings the interrupts of a machine's devices to its harts.
//!
//! Each source has a gateway. It turns the level of the source's line into a request, and forwards no
//! other before the last one is completed. The core holds the requests as pending bits, notifies each
//! context of what it may take, and gives a source to the context that claims it. Whoever composes the
//! block drives the lines ([`Plic::drive`]) and shows each hart its notification ([`Plic::notifies`]).
//!
//! The specification leaves thirteen points open. A board that composes the block answers each in its
//! `board.sexp`. The model alone does this:
//!
//! - `SOURCES`, `CONTEXTS`: as many as [`Shape`] says. Which device and which hart each one is, is the
//!   board's to say.
//! - `PRIORITY-BITS`, `THRESHOLD-BITS`: the low bits that [`Shape`] says, the same for all; the others
//!   read 0.
//! - `REQUEST-EDGE`: every source is level-sensitive.
//! - `ENABLE-FIXED`: no enable bit is hardwired, but for those of sources that do not exist.
//! - `NOTIFY-DELAY`: none.
//! - `CLAIM-PRIORITY-0`: a claim does not return a source of priority 0.
//! - `REQUEST-AGAIN`: a gateway forwards the next request at once after a completion, or as many steps
//!   later as [`Plic::resting`] was told. The board counts the steps ([`Plic::pass`]).
//! - `COMPLETE-UNCLAIMED`: a completion for a source of which no claim is open does nothing.
//! - `PENDING-WRITE`: nothing, and [`Plic::off_map`] counts the store.
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width than 32 bits with
//!   an access fault.
//! - `RESERVED`: the offset reads 0 and ignores writes, and [`Plic::off_map`] counts the access. So do
//!   the registers of absent sources and contexts.
//! - `RESET`: everything is 0, so nothing interrupts before a program has set it up.
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the priority of source 0, which does not exist. The others follow, four bytes apart.
pub const PRIORITY: u64 = 0x00_0000;
/// Offset of the first word of the pending bits.
pub const PENDING: u64 = 0x00_1000;
/// Offset of the first word of context 0's enable bits.
pub const ENABLE: u64 = 0x00_2000;
/// The bytes from the enable bits of one context to those of the next.
pub const ENABLE_STRIDE: u64 = 0x80;
/// Offset of context 0's threshold.
pub const THRESHOLD: u64 = 0x20_0000;
/// The bytes from the threshold of one context to that of the next.
pub const CONTEXT_STRIDE: u64 = 0x1000;
/// From a context's threshold to its claim/complete register.
pub const CLAIM: u64 = 4;
/// The most sources the map has room for.
pub const MOST_SOURCES: usize = 1023;
/// The most contexts the map has room for.
pub const MOST_CONTEXTS: usize = 15872;

/// How much of the map a machine's block has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The sources are numbered from 1 to this.
    pub sources: usize,
    /// The contexts are numbered from 0.
    pub contexts: usize,
    /// How many low bits of a priority and of a threshold can be written.
    pub priority_bits: u32,
}

carried!(Shape {
    sources,
    contexts,
    priority_bits
});

/// What the block holds for one source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Source {
    /// The level of its line.
    asserted: bool,
    /// Its request waits for a claim.
    pending: bool,
    /// It was claimed, and its gateway waits for the completion.
    claimed: bool,
    priority: u32,
}

carried!(Source {
    asserted,
    pending,
    claimed,
    priority
});

impl Source {
    /// The gateway forwards a request if the line is on and none is under way.
    fn ask(&mut self) {
        self.pending |= self.asserted && !self.claimed;
    }
}

/// What the block holds for one context.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Context {
    /// One bit for each source.
    enabled: Vec<u32>,
    threshold: u32,
}

carried!(Context { enabled, threshold });

/// A source that was completed and may not ask yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rest {
    source: usize,
    left: u32,
}

carried!(Rest { source, left });

/// One block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plic {
    shape: Shape,
    /// Source 0 is among them and never does anything.
    sources: Vec<Source>,
    contexts: Vec<Context>,
    /// The steps from the completion of a source to its next request, and the sources that wait for them.
    rest: u32,
    resting: Vec<Rest>,
    off_map: u64,
}

carried!(Plic {
    shape,
    sources,
    contexts,
    rest,
    resting,
    off_map
});

/// What an offset reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Register {
    Priority(usize),
    Pending(usize),
    Enable(usize, usize),
    Threshold(usize),
    Claim(usize),
    Reserved,
}

impl Plic {
    /// The block of a machine, after a reset, with every line off.
    ///
    /// # Panics
    /// If the map has no room for the shape, or it has no source or context.
    #[must_use]
    pub fn new(shape: Shape) -> Self {
        assert!((1..=MOST_SOURCES).contains(&shape.sources), "{shape:?}");
        assert!((1..=MOST_CONTEXTS).contains(&shape.contexts), "{shape:?}");
        assert!(shape.priority_bits <= 32, "{shape:?}");
        Self {
            shape,
            sources: vec![Source::default(); shape.sources + 1],
            contexts: vec![
                Context {
                    enabled: vec![0; shape.sources / 32 + 1],
                    threshold: 0,
                };
                shape.contexts
            ],
            rest: 0,
            resting: Vec::new(),
            off_map: 0,
        }
    }

    /// This block, with `rest` steps from the completion of a source to its next request.
    #[must_use]
    pub fn resting(mut self, rest: u32) -> Self {
        self.rest = rest;
        self
    }

    /// One step has passed. Returns whether a source may ask again.
    pub fn pass(&mut self) -> bool {
        if self.resting.is_empty() {
            return false;
        }
        for rest in &mut self.resting {
            rest.left -= 1;
            if rest.left == 0 {
                self.sources[rest.source].claimed = false;
                self.sources[rest.source].ask();
            }
        }
        let waiting = self.resting.len();
        self.resting.retain(|rest| rest.left > 0);
        self.resting.len() < waiting
    }

    /// Whether a source that was completed is still waiting to ask again.
    #[must_use]
    pub fn is_resting(&self) -> bool {
        !self.resting.is_empty()
    }

    /// A reset. The lines are the devices', so they stay, and one that is on asks at once.
    pub fn reset(&mut self) {
        let lines: Vec<bool> = self.sources.iter().map(|source| source.asserted).collect();
        *self = Self {
            rest: self.rest,
            off_map: self.off_map,
            ..Self::new(self.shape)
        };
        for (number, asserted) in lines.into_iter().enumerate().skip(1) {
            self.drive(number, asserted);
        }
    }

    /// The line of `source` has this level from now on.
    ///
    /// # Panics
    /// If the block has no such source.
    pub fn drive(&mut self, source: usize, asserted: bool) {
        assert!(
            (1..=self.shape.sources).contains(&source),
            "source {source}"
        );
        self.sources[source].asserted = asserted;
        self.sources[source].ask();
    }

    /// Whether `context` is notified: MEIP of a hart in machine mode, SEIP in supervisor mode.
    ///
    /// # Panics
    /// If the block has no such context.
    #[must_use]
    pub fn notifies(&self, context: usize) -> bool {
        self.first(context)
            .is_some_and(|source| self.sources[source].priority > self.contexts[context].threshold)
    }

    /// Accesses that reach no register, and stores to the pending bits, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The source that a claim of `context` returns now.
    fn first(&self, context: usize) -> Option<usize> {
        let enabled = &self.contexts[context].enabled;
        let candidates = self.sources.iter().enumerate().filter(|(number, source)| {
            source.pending && source.priority > 0 && enabled[number / 32] >> (number % 32) & 1 != 0
        });
        // Of equal priorities the lowest number comes first, and `max_by_key` takes the last.
        candidates
            .rev()
            .max_by_key(|(_, source)| source.priority)
            .map(|(number, _)| number)
    }

    /// A guest load at `offset`. A load of a claim/complete register is a claim.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let value = match self.register(offset, width)? {
            Register::Priority(source) => self.sources[source].priority,
            Register::Pending(word) => {
                let from = 32 * word;
                let sources = self.sources.iter().skip(from).take(32).enumerate();
                sources.fold(0, |bits, (n, source)| bits | u32::from(source.pending) << n)
            }
            Register::Enable(context, word) => self.contexts[context].enabled[word],
            Register::Threshold(context) => self.contexts[context].threshold,
            Register::Claim(context) => {
                let source = self.first(context).unwrap_or(0);
                if source != 0 {
                    self.sources[source].pending = false;
                    self.sources[source].claimed = true;
                }
                source as u32
            }
            Register::Reserved => {
                self.off_map += 1;
                0
            }
        };
        Ok(value.into())
    }

    /// A guest store of the low 32 bits of `data` at `offset`. A store to a claim/complete register is
    /// a completion.
    ///
    /// # Errors
    /// As [`Plic::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let register = self.register(offset, width)?;
        let data = data as u32;
        let priority = data
            & u32::MAX
                .checked_shr(32 - self.shape.priority_bits)
                .unwrap_or(0);
        match register {
            Register::Priority(source) => self.sources[source].priority = priority,
            Register::Enable(context, word) => {
                self.contexts[context].enabled[word] = data & self.existing(word);
            }
            Register::Threshold(context) => self.contexts[context].threshold = priority,
            Register::Claim(context) => self.complete(context, data as usize),
            Register::Pending(_) | Register::Reserved => self.off_map += 1,
        }
        Ok(())
    }

    /// `context` completes `source`. Unless it is enabled there, nothing happens (§9).
    fn complete(&mut self, context: usize, source: usize) {
        let enabled = self.contexts[context].enabled.get(source / 32);
        if enabled.is_some_and(|word| word >> (source % 32) & 1 != 0) {
            if self.rest == 0 {
                self.sources[source].claimed = false;
                self.sources[source].ask();
            } else if self.sources[source].claimed
                && !self.resting.iter().any(|r| r.source == source)
            {
                let left = self.rest;
                self.resting.push(Rest { source, left });
            }
        }
    }

    /// The bits of a word of 32 sources that belong to one.
    fn existing(&self, word: usize) -> u32 {
        let sources = (32 * word..32 * word + 32).enumerate();
        sources
            .filter(|(_, source)| (1..=self.shape.sources).contains(source))
            .fold(0, |bits, (n, _)| bits | 1 << n)
    }

    /// The register an access reaches, if the access is one the block answers.
    fn register(&self, offset: u64, width: AccessWidth) -> Result<Register, Failure> {
        if !offset.is_multiple_of(width.bytes()) {
            return Err(Failure::Misaligned);
        }
        if width != AccessWidth::W {
            return Err(Failure::AccessFault);
        }
        let at = |distance: u64| usize::try_from(distance).unwrap_or(usize::MAX);
        let words = self.shape.sources / 32 + 1;
        let contexts = self.shape.contexts;
        Ok(match offset {
            PRIORITY..PENDING => match at(offset / 4) {
                source if (1..=self.shape.sources).contains(&source) => Register::Priority(source),
                _ => Register::Reserved,
            },
            PENDING..ENABLE => match at((offset - PENDING) / 4) {
                word if word < words => Register::Pending(word),
                _ => Register::Reserved,
            },
            ENABLE..THRESHOLD => {
                let context = at((offset - ENABLE) / ENABLE_STRIDE);
                match at((offset - ENABLE) % ENABLE_STRIDE / 4) {
                    word if context < contexts && word < words => Register::Enable(context, word),
                    _ => Register::Reserved,
                }
            }
            _ => match at((offset - THRESHOLD) / CONTEXT_STRIDE) {
                context if context >= contexts => Register::Reserved,
                context => match (offset - THRESHOLD) % CONTEXT_STRIDE {
                    0 => Register::Threshold(context),
                    CLAIM => Register::Claim(context),
                    _ => Register::Reserved,
                },
            },
        })
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
