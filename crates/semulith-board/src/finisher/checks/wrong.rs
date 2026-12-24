//! Test devices that each break one of the contract's 13 obligations, for its negative checks.
use super::super::*;

/// A test device that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The register is at offset 4.
    RegisterAtFour,
    /// The status is the high half, and the code the low one.
    HalvesSwapped,
    /// A pass is reported as a failure.
    PassFails,
    /// A failure loses its code.
    FailureHasNoCode,
    /// A reset ends the run.
    ResetEnds,
    /// The machine's reset leaves the request.
    KeepsItsRequest,
    /// A status with no meaning ends the run.
    AnyStatusEnds,
    /// A read returns the last value written.
    ReadsBack,
    /// Every offset is the register.
    EveryOffsetEnds,
    /// Two bytes are refused.
    RefusesHalfwords,
    /// Two bytes carry the code that the source register holds above them.
    HalfwordHasACode,
    /// One byte is taken, and does nothing.
    TakesBytes,
    /// The last request counts.
    LastCounts,
}

/// The device under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: Finisher,
    wrong: Option<Wrong>,
    /// What a wrong device remembers and the model does not.
    memory: u64,
}

impl Port {
    pub fn new(wrong: Option<Wrong>) -> Self {
        Self {
            part: Finisher::new(),
            wrong,
            memory: 0,
        }
    }

    pub fn asked(&self) -> Option<Ask> {
        match (self.wrong, self.part.asked()) {
            (Some(Wrong::PassFails), Some(Ask::Pass(code))) => Some(Ask::Fail(code)),
            (Some(Wrong::FailureHasNoCode), Some(Ask::Fail(_))) => Some(Ask::Fail(0)),
            (Some(Wrong::ResetEnds), Some(Ask::Reset)) => Some(Ask::Pass(0)),
            (_, asked) => asked,
        }
    }

    pub fn reset(&mut self) {
        if self.wrong != Some(Wrong::KeepsItsRequest) {
            self.part.reset();
        }
    }

    pub fn load(&self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        match (self.wrong, width) {
            (Some(Wrong::RefusesHalfwords), AccessWidth::H) => Err(Failure::AccessFault),
            (Some(Wrong::TakesBytes), AccessWidth::B) => Ok(0),
            _ => self.part.load(offset, width).map(|zero| zero | self.memory),
        }
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let (mut offset, mut width, mut data) = (offset, width, data);
        match (self.wrong, width) {
            (Some(Wrong::RegisterAtFour), _) if offset < 8 => offset ^= 4,
            (Some(Wrong::HalvesSwapped), AccessWidth::W) => {
                data = u64::from((data as u32).rotate_left(16));
            }
            (Some(Wrong::AnyStatusEnds), _) if ![PASS, FAIL, RESET].contains(&(data as u16)) => {
                data = u64::from(PASS);
            }
            (Some(Wrong::ReadsBack), _) => self.memory = data,
            (Some(Wrong::EveryOffsetEnds), _) => offset = 0,
            (Some(Wrong::RefusesHalfwords), AccessWidth::H) => return Err(Failure::AccessFault),
            (Some(Wrong::HalfwordHasACode), AccessWidth::H) if offset == 0 => {
                width = AccessWidth::W
            }
            (Some(Wrong::TakesBytes), AccessWidth::B) => return Ok(()),
            (Some(Wrong::LastCounts), _) => self.part.reset(),
            _ => {}
        }
        self.part.store(offset, width, data)
    }
}
