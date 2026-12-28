//! Memories that each break one of the contract's 28 obligations, for its negative checks.
use super::super::*;

/// A memory that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The registers lie in reverse order.
    RegistersReversed,
    /// A byte is answered.
    AnswersBytes,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits of `otp_rsctrl` keep what is written.
    KeepsReservedBits,
    /// The registers have 8 bits.
    RegistersHaveEightBits,
    /// `otp_rsctrl` is 0 after a reset.
    ResetsRsctrlToZero,
    /// A reset leaves the registers without a reset value.
    ResetLeavesTheRest,
    /// A reset clears the memory.
    ResetClearsTheMemory,
    /// A memory that nobody has programmed has ones.
    EmptyIsOnes,
    /// The first byte of a word is the highest.
    HighestByteFirst,
    /// A read of 64 bits is answered.
    AnswersEightBytes,
    /// The window can be read while the lock is taken.
    LockDoesNothing,
    /// The lock is given during a read.
    LockIsAlwaysTaken,
    /// The lock cannot be given back.
    LockStays,
    /// A bit is programmed without the lock.
    NeedsNoLock,
    /// A longer phase is twice as long.
    PhasesAreDoubled,
    /// `otp_a` counts bytes.
    AddressCountsBytes,
    /// `otp_q` is 0 without `otp_oe`.
    QNeedsOe,
    /// `otp_q` reads what was written to it.
    QKeepsWrites,
    /// A bit is programmed with `otp_sel` only.
    NeedsSel,
    /// No pulse programs a bit.
    ProgramsNothing,
    /// A pulse programs every bit of `otp_d`.
    ProgramsSeveralBits,
    /// A pulse gives the word the value of `otp_d`.
    OverwritesTheWord,
    /// The length of a pulse does not matter.
    AnyPulseIsEnough,
    /// The voltages do not matter.
    NeedsNoVoltages,
    /// The registers at the end of a pulse count.
    TakesTheLastAddress,
    /// The speed of the clock does not matter.
    AnyClockIsRight,
    /// With a margin the highest bit reads 0.
    MarginLosesTheHighestBit,
}

/// The block under examination: the model, or the model with one thing wrong.
pub struct Port {
    otp: Otp,
    wrong: Option<Wrong>,
    /// The last word that was stored, and where.
    stored: (u64, u32),
}

impl Port {
    pub fn new(content: &[u8], wrong: Option<Wrong>) -> Self {
        let mut otp = Otp::new(content);
        if wrong == Some(Wrong::EmptyIsOnes) && content.is_empty() {
            otp.words.fill(u32::MAX);
        }
        let stored = (0, 0);
        let mut port = Self { otp, wrong, stored };
        port.after_reset();
        port
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn set(&mut self, offset: u64, value: u32) -> u32 {
        std::mem::replace(&mut self.otp.registers[offset as usize / 4], value)
    }

    pub fn off_map(&self) -> u64 {
        self.otp.off_map()
    }

    pub fn reset(&mut self) {
        let before = self.otp.registers;
        self.otp.reset();
        self.after_reset();
        match self.wrong {
            Some(Wrong::ResetClearsTheMemory) => self.otp.words.fill(0),
            Some(Wrong::ResetLeavesTheRest) => {
                for offset in [CK, OE, SEL, WE, MR, MRR, MPP, VPPEN, A, D] {
                    self.set(offset, before[offset as usize / 4]);
                }
            }
            _ => {}
        }
    }

    fn after_reset(&mut self) {
        if self.is(Wrong::ResetsRsctrlToZero) {
            self.set(RSCTRL, 0);
        }
    }

    pub fn advance(&mut self, cycles: u64, hz: u64) {
        if self.is(Wrong::AnyClockIsRight) {
            let right = 16_000_000;
            self.otp.advance((cycles * right).div_ceil(hz), right);
        } else {
            self.otp.advance(cycles, hz);
        }
    }

    pub fn cycles(&self) -> u64 {
        let rsctrl = self.otp.register(RSCTRL);
        match self.wrong {
            Some(Wrong::PhasesAreDoubled) => {
                u64::from(3 + (rsctrl >> 3 & 0b111).count_ones()) << (rsctrl & 0b111)
            }
            _ => self.otp.cycles(),
        }
    }

    pub fn read(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if self.wrong.is_none() {
            return self.otp.read(offset, width);
        }
        if width == AccessWidth::D && self.is(Wrong::AnswersEightBytes) {
            return Ok(0);
        }
        let lock = self.otp.register(LOCK);
        if self.is(Wrong::LockDoesNothing) {
            self.set(LOCK, 0);
        }
        let value = self.otp.read(offset, width);
        self.set(LOCK, lock);
        let value = value?;
        Ok(if self.is(Wrong::HighestByteFirst) {
            value.swap_bytes() >> (64 - 8 * width.bytes())
        } else {
            value
        })
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if self.wrong.is_none() {
            return self.otp.load(offset, width);
        }
        let offset = self.at(offset);
        if width == AccessWidth::B && self.is(Wrong::AnswersBytes) {
            return Ok(0);
        }
        let strays = self.otp.off_map();
        let address = self.bytes();
        let value = self.otp.load(offset, width);
        self.set(A, address);
        let value = if offset == A { address } else { value? as u32 };
        let value = match (self.wrong, offset) {
            (Some(Wrong::OnesInTheGaps), _) if self.otp.off_map() > strays => u32::MAX,
            (Some(Wrong::KeepsReservedBits), RSCTRL) => value | self.stored.1 & 0xC0,
            (Some(Wrong::RegistersHaveEightBits), CK..=D) => value & 0xFF,
            (Some(Wrong::QNeedsOe), Q) if self.otp.register(OE) == 0 => 0,
            (Some(Wrong::QKeepsWrites), Q) if self.stored.0 == Q => self.stored.1,
            (Some(Wrong::MarginLosesTheHighestBit), Q) if self.otp.register(MRR) >= 9 => {
                value & u32::MAX >> 1
            }
            _ => value,
        };
        Ok(value.into())
    }

    /// Take the address for one of bytes, if this is what is wrong. Gives the register.
    fn bytes(&mut self) -> u32 {
        let address = self.otp.register(A);
        let wrong = self.is(Wrong::AddressCountsBytes);
        self.set(A, if wrong { address / 4 } else { address })
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        if self.wrong.is_none() {
            return self.otp.store(offset, width, data);
        }
        let offset = self.at(offset);
        let pulse = self.otp.pulse;
        match self.wrong {
            Some(Wrong::LockStays) if offset == LOCK && data == 0 => return Ok(()),
            Some(Wrong::LockIsAlwaysTaken) if offset == LOCK => self.otp.busy = 0,
            _ => {}
        }
        if offset == CK {
            self.clock(width, data)?;
        } else {
            self.otp.store(offset, width, data)?;
            if self.is(Wrong::TakesTheLastAddress) {
                self.otp.pulse = pulse;
            }
        }
        self.stored = (offset, data as u32);
        Ok(())
    }

    /// The clock of the memory as the wrong block understands it.
    fn clock(&mut self, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let kept = self.otp.registers;
        let was_high = kept[CK as usize / 4] & 1 != 0;
        let (settled, place) = (self.otp.settled, self.otp.place());
        let bits = self.otp.register(D);
        match self.wrong {
            Some(Wrong::NeedsNoLock) => {
                self.set(LOCK, 1);
            }
            Some(Wrong::ProgramsSeveralBits) if !was_high && bits != 0 => {
                self.set(D, 1);
            }
            Some(Wrong::NeedsNoVoltages) => {
                for (offset, value) in VOLTAGES {
                    self.set(offset, value);
                }
                self.otp.settled = u64::MAX;
            }
            Some(Wrong::AnyPulseIsEnough) => self.otp.pulse = self.otp.pulse.map(|_| u64::MAX),
            Some(Wrong::ProgramsNothing) => self.otp.pulse = None,
            _ => {}
        }
        let is_done = was_high && data & 1 == 0 && self.otp.pulse.is_some_and(|time| time >= PULSE);
        self.bytes();
        let answer = self.otp.store(CK, width, data);
        let clock = self.otp.register(CK);
        self.otp.registers = kept;
        self.set(CK, clock);
        self.otp.settled = settled;
        match self.wrong {
            Some(Wrong::NeedsSel) if self.otp.register(SEL) == 0 => self.otp.pulse = None,
            Some(Wrong::OverwritesTheWord) if is_done => self.otp.words[place] = bits,
            _ => {}
        }
        answer
    }

    fn at(&self, offset: u64) -> u64 {
        if self.is(Wrong::RegistersReversed) && offset <= RSCTRL {
            RSCTRL - offset
        } else {
            offset
        }
    }
}
