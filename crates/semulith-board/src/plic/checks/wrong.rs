//! Interrupt controllers that each break one of the contract's 30 obligations, for its negative checks.
use super::super::*;
use std::cmp::Reverse;

/// An interrupt controller that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The thresholds are eight bytes apart.
    ContextsTogether,
    /// The block serves one source more than its machine has.
    OneMoreSource,
    /// The block serves one context more than its machine has.
    OneMoreContext,
    /// The enable bit of source 0 can be set.
    EnablesSource0,
    /// A store changes 16 bits.
    StoresHalfAWord,
    /// A byte is answered.
    AnswersBytes,
    /// A reserved offset reads all ones.
    OnesInTheGaps,
    /// The smaller priority comes first.
    SmallerFirst,
    /// A priority keeps all 32 bits.
    PriorityKeepsEveryBit,
    /// Of equal priorities the greatest number comes first.
    LastOfEquals,
    /// A source that is on asks again at once after its claim.
    AsksAfterTheClaim,
    /// A line that goes off takes its request back.
    TakesTheRequestBack,
    /// After a completion a source asks again only when its line goes on anew.
    WaitsForAnEdge,
    /// A gateway counts an edge that comes before the completion.
    CountsEdges,
    /// A claim leaves the pending bit.
    ClaimLeavesPending,
    /// A store changes the pending bits.
    WritablePending,
    /// The enable bits mask nothing.
    ServesTheDisabled,
    /// The enable bit of source 1 is always set.
    HardwiredEnable,
    /// A priority equal to the threshold notifies.
    EqualIsEnough,
    /// A threshold keeps all 32 bits.
    ThresholdKeepsEveryBit,
    /// After a claim no context is notified before the completion.
    ClaimSilencesTheRest,
    /// Only the first context that could be notified is.
    NotifiesOne,
    /// A notification follows its cause with the next access.
    LateNotification,
    /// A claim returns the lowest number, whatever the priorities.
    ClaimsTheLowest,
    /// A claim does not return what the threshold masks.
    ThresholdMasksClaims,
    /// A claim returns a source of priority 0.
    ClaimsPriority0,
    /// A completion does nothing.
    NeverCompletes,
    /// A completion counts for a source that is not enabled.
    CompletesTheDisabled,
    /// A completion of a source that was not claimed takes its request away.
    CompletionTakesTheRequest,
    /// A reset leaves the enable bits.
    ResetKeepsEnables,
}

/// The block under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: Plic,
    wrong: Option<Wrong>,
    /// What a wrong device remembers and the model does not.
    memory: u64,
}

impl Port {
    pub fn new(shape: Shape, wrong: Option<Wrong>) -> Self {
        let more = |this| usize::from(wrong == Some(this));
        let mut port = Self {
            part: Plic::new(Shape {
                sources: shape.sources + more(Wrong::OneMoreSource),
                contexts: shape.contexts + more(Wrong::OneMoreContext),
                ..shape
            }),
            wrong,
            memory: 0,
        };
        port.wire();
        port
    }

    /// The bit that [`Wrong::HardwiredEnable`] never lets go.
    fn wire(&mut self) {
        if self.wrong == Some(Wrong::HardwiredEnable) {
            self.part.contexts[0].enabled[0] |= 2;
        }
    }

    /// The register and the context an access reaches on this block, if it is a claim/complete register.
    fn claims_at(&self, offset: u64, width: AccessWidth) -> Option<usize> {
        match self.part.register(offset, width) {
            Ok(Register::Claim(context)) => Some(context),
            _ => None,
        }
    }

    /// Where an offset is on this block.
    fn place(&self, offset: u64) -> u64 {
        match (self.wrong, offset.checked_sub(THRESHOLD)) {
            (Some(Wrong::ContextsTogether), Some(distance)) => {
                THRESHOLD + distance / 8 * CONTEXT_STRIDE + distance % 8
            }
            _ => offset,
        }
    }

    /// The notifications as they are now, one bit for each context.
    fn levels(&self) -> u64 {
        let contexts = 0..self.part.shape.contexts;
        contexts.fold(0, |bits, n| bits | u64::from(self.part.notifies(n)) << n)
    }

    /// The source that a claim of this block returns, where its choice is what is wrong.
    fn choice(&self, context: usize) -> Option<usize> {
        let held = &self.part.contexts[context];
        let waiting = self.part.sources.iter().enumerate().filter(|(n, source)| {
            let enabled = held.enabled[n / 32] >> (n % 32) & 1 != 0;
            source.pending
                && (enabled || self.wrong == Some(Wrong::ServesTheDisabled))
                && (source.priority > 0 || self.wrong == Some(Wrong::ClaimsPriority0))
                && (source.priority > held.threshold
                    || self.wrong != Some(Wrong::ThresholdMasksClaims))
        });
        let waiting = waiting.map(|(n, source)| (source.priority, n));
        let first = match self.wrong {
            Some(Wrong::SmallerFirst) => waiting.min(),
            Some(Wrong::LastOfEquals) => waiting.max(),
            Some(Wrong::ClaimsTheLowest) => waiting.min_by_key(|(_, n)| *n),
            _ => waiting.max_by_key(|(priority, n)| (*priority, Reverse(*n))),
        };
        first.map(|(_, n)| n)
    }

    /// What a claim does on this block, if its choice is what is wrong.
    fn claim(&mut self, context: usize) -> Option<u64> {
        let chooses = matches!(
            self.wrong?,
            Wrong::ServesTheDisabled
                | Wrong::ClaimsPriority0
                | Wrong::ThresholdMasksClaims
                | Wrong::SmallerFirst
                | Wrong::LastOfEquals
                | Wrong::ClaimsTheLowest
        );
        if !chooses {
            return None;
        }
        let Some(source) = self.choice(context) else {
            return Some(0);
        };
        self.part.sources[source].pending = false;
        self.part.sources[source].claimed = true;
        Some(source as u64)
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let offset = self.place(offset);
        if self.wrong == Some(Wrong::LateNotification) {
            self.memory = self.levels();
        }
        if self.wrong == Some(Wrong::AnswersBytes) && width == AccessWidth::B {
            let word = self.part.load(offset & !3, AccessWidth::W)?;
            return Ok(word >> (8 * (offset % 4)) & 0xFF);
        }
        let claims = self.claims_at(offset, width);
        if let Some(source) = claims.and_then(|context| self.claim(context)) {
            return Ok(source);
        }
        let value = self.part.load(offset, width)?;
        if claims.is_some() && value != 0 {
            let source = &mut self.part.sources[value as usize];
            match self.wrong {
                Some(Wrong::AsksAfterTheClaim) => {
                    source.claimed = false;
                    source.ask();
                }
                Some(Wrong::ClaimLeavesPending) => source.pending = true,
                Some(Wrong::ClaimSilencesTheRest) => self.memory = 1,
                _ => {}
            }
        }
        if self.wrong == Some(Wrong::OnesInTheGaps) && self.part.off_map != self.memory {
            self.memory = self.part.off_map;
            return Ok(u32::MAX.into());
        }
        Ok(value)
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let offset = self.place(offset);
        let register = self.part.register(offset, width)?;
        let before = self.part.clone();
        let mut data = data;
        if self.wrong == Some(Wrong::LateNotification) {
            self.memory = self.levels();
        }
        if self.wrong == Some(Wrong::StoresHalfAWord) && !matches!(register, Register::Claim(_)) {
            data = data & 0xFFFF | self.part.clone().load(offset, width)? & 0xFFFF_0000;
        }
        self.part.store(offset, width, data)?;
        self.wire();
        let word = data as u32;
        match (self.wrong, register) {
            (Some(Wrong::EnablesSource0), Register::Enable(context, 0)) => {
                self.part.contexts[context].enabled[0] |= word & 1;
            }
            (Some(Wrong::PriorityKeepsEveryBit), Register::Priority(source)) => {
                self.part.sources[source].priority = word;
            }
            (Some(Wrong::ThresholdKeepsEveryBit), Register::Threshold(context)) => {
                self.part.contexts[context].threshold = word;
            }
            (Some(Wrong::WritablePending), Register::Pending(0)) => {
                for (n, source) in self.part.sources.iter_mut().enumerate().skip(1).take(31) {
                    source.pending = word >> n & 1 != 0;
                }
            }
            (Some(wrong), Register::Claim(_)) => self.completed(wrong, &before, word as usize),
            _ => {}
        }
        Ok(())
    }

    /// What is different after a completion on a wrong block.
    fn completed(&mut self, wrong: Wrong, before: &Plic, number: usize) {
        let Some(was) = before.sources.get(number) else {
            return;
        };
        let source = &mut self.part.sources[number];
        match wrong {
            Wrong::NeverCompletes => *source = *was,
            Wrong::WaitsForAnEdge => source.pending = was.pending,
            Wrong::CountsEdges => {
                source.pending |= was.claimed && !source.claimed && self.memory != 0;
                self.memory = 0;
            }
            Wrong::ClaimSilencesTheRest => self.memory = 0,
            Wrong::CompletesTheDisabled => {
                source.claimed = false;
                source.ask();
            }
            Wrong::CompletionTakesTheRequest => source.pending &= was.claimed,
            _ => {}
        }
    }

    pub fn drive(&mut self, number: usize, asserted: bool) {
        let was = self.part.sources[number];
        self.part.drive(number, asserted);
        match self.wrong {
            Some(Wrong::TakesTheRequestBack) if !asserted => {
                self.part.sources[number].pending = false;
            }
            Some(Wrong::CountsEdges) => {
                self.memory |= u64::from(was.claimed && asserted && !was.asserted);
            }
            _ => {}
        }
    }

    pub fn reset(&mut self) {
        let before = self.part.clone();
        self.part.reset();
        if self.wrong == Some(Wrong::ResetKeepsEnables) {
            for (context, was) in self.part.contexts.iter_mut().zip(before.contexts) {
                context.enabled = was.enabled;
            }
        }
        self.wire();
    }

    pub fn notifies(&self, context: usize) -> bool {
        let level = self.part.notifies(context);
        match self.wrong {
            Some(Wrong::EqualIsEnough) => self.part.first(context).is_some_and(|source| {
                self.part.sources[source].priority >= self.part.contexts[context].threshold
            }),
            Some(Wrong::ServesTheDisabled) => self.choice(context).is_some_and(|source| {
                self.part.sources[source].priority > self.part.contexts[context].threshold
            }),
            Some(Wrong::ClaimSilencesTheRest) => level && self.memory == 0,
            Some(Wrong::NotifiesOne) => self.levels().trailing_zeros() as usize == context,
            Some(Wrong::LateNotification) => self.memory >> context & 1 != 0,
            _ => level,
        }
    }
}
