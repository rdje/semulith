//! Timer blocks that each break one of the contract's 18 obligations, for its negative checks.
use super::super::*;

/// A timer block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The `msip` registers are eight bytes apart.
    MsipEightApart,
    /// The block serves one hart more than its machine has.
    ServesOneMore,
    /// `msip` keeps all 32 bits.
    KeepsEveryBit,
    /// `msip` raises nothing.
    NeverPending,
    /// Only the first hart's `msip` can be written.
    OnlyTheFirst,
    /// A reset leaves `msip`.
    KeepsMsip,
    /// `mtime` ignores writes.
    ReadOnlyTime,
    /// A reset leaves `mtime`.
    KeepsTime,
    /// `mtime` stops at its last value.
    StopsAtTheEnd,
    /// Each access is a tick.
    TicksOnAccess,
    /// One `mtimecmp` serves every hart.
    OneCompare,
    /// A reset sets `mtimecmp` to its last value.
    ResetsCompare,
    /// The comparison is signed.
    SignedComparison,
    /// MTIP follows a write of `mtimecmp` with the next tick.
    LateLevel,
    /// A 64-bit store changes the low half.
    StoresOneHalf,
    /// A 32-bit store clears the other half.
    ClearsTheOtherHalf,
    /// A byte is answered.
    AnswersBytes,
    /// A reserved offset reads all ones.
    OnesInTheGaps,
}

/// The block under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: Clint,
    wrong: Option<Wrong>,
    /// What a wrong device remembers and the model does not.
    memory: u64,
}

impl Port {
    pub fn new(harts: usize, wrong: Option<Wrong>) -> Self {
        let more = usize::from(wrong == Some(Wrong::ServesOneMore));
        Self {
            part: Clint::new(harts + more),
            wrong,
            memory: 0,
        }
    }

    /// Where an offset is on this block.
    fn place(&self, offset: u64) -> u64 {
        match (self.wrong, offset) {
            (Some(Wrong::MsipEightApart), 0..MTIMECMP) if offset.is_multiple_of(8) => offset / 2,
            (Some(Wrong::MsipEightApart), 0..MTIMECMP) => MTIMECMP - 4,
            (Some(Wrong::OneCompare), MTIMECMP..MTIME) => MTIMECMP + offset % 8,
            _ => offset,
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let offset = self.place(offset);
        let mut value = match self.wrong {
            Some(Wrong::AnswersBytes) if width == AccessWidth::B => {
                self.part.load(offset & !3, AccessWidth::W)? >> (8 * (offset % 4)) & 0xFF
            }
            _ => self.part.load(offset, width)?,
        };
        match self.wrong {
            Some(Wrong::KeepsEveryBit) if offset == MSIP => value |= self.memory,
            Some(Wrong::OnesInTheGaps) if self.part.off_map != self.memory => {
                self.memory = self.part.off_map;
                value = mask(width);
            }
            Some(Wrong::TicksOnAccess) => self.part.tick(1),
            _ => {}
        }
        Ok(value)
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let offset = self.place(offset);
        let mut data = data;
        match (self.wrong, offset) {
            (Some(Wrong::KeepsEveryBit), MSIP) => self.memory = data & !1,
            (Some(Wrong::OnlyTheFirst), 1..MTIMECMP) | (Some(Wrong::ReadOnlyTime), MTIME..) => {
                return Ok(());
            }
            (Some(Wrong::StoresOneHalf), MTIMECMP..) if width == AccessWidth::D => {
                data = (self.part.load(offset, width)? & !mask(AccessWidth::W))
                    | (data & mask(AccessWidth::W));
            }
            (Some(Wrong::ClearsTheOtherHalf), MTIMECMP..) if width == AccessWidth::W => {
                self.part.store(offset & !7, AccessWidth::D, 0)?;
            }
            (Some(Wrong::LateLevel), MTIMECMP..MTIME) => {
                self.memory = 1 + u64::from(self.part.timer_pending(0));
            }
            _ => {}
        }
        self.part.store(offset, width, data)
    }

    pub fn tick(&mut self, count: u64) {
        match self.wrong {
            Some(Wrong::StopsAtTheEnd) => {
                self.part.mtime = self.part.mtime.saturating_add(count);
                return;
            }
            Some(Wrong::LateLevel) => self.memory = 0,
            _ => {}
        }
        self.part.tick(count);
    }

    pub fn reset(&mut self) {
        let before = self.part.clone();
        self.part.reset();
        match self.wrong {
            Some(Wrong::KeepsMsip) => self.part.harts = before.harts,
            Some(Wrong::KeepsTime) => self.part.mtime = before.mtime,
            Some(Wrong::ResetsCompare) => self.part.harts[0].mtimecmp = u64::MAX,
            _ => {}
        }
    }

    pub fn software_pending(&self, hart: usize) -> bool {
        self.wrong != Some(Wrong::NeverPending) && self.part.software_pending(hart)
    }

    pub fn timer_pending(&self, hart: usize) -> bool {
        let compare = self.part.harts[hart].mtimecmp;
        match self.wrong {
            Some(Wrong::OneCompare) => self.part.timer_pending(0),
            Some(Wrong::SignedComparison) => self.part.mtime.cast_signed() >= compare.cast_signed(),
            Some(Wrong::LateLevel) if self.memory != 0 => self.memory == 2,
            _ => self.part.timer_pending(hart),
        }
    }
}
