//! The registers of the floating-point unit, who may use them, and how they are saved when an exception begins (Armv7-M, §B1.5.7 and §B1.6).
//!
//! An exception leaves room in its frame for S0 to S15 and FPSCR if the program that it interrupts has used the unit. The processor writes them
//! there only when another program uses the unit: until then FPCCR says that they wait, and FPCAR where their place is.

use crate::processor::{Fault, Processor, Stop};
use semulith_core::env::{ContractViolation, Environment};

/// The bits of FPSCR that there are: the flags N, Z, C and V, how to work, and what happened.
const STATUS: u32 = 0xF7C0_009F;
/// Those that say how to work, and that a new context takes from FPDSCR.
const WAYS: u32 = 0x07C0_0000;
/// FPCCR.ASPEN: an instruction for the unit marks its program with CONTROL.FPCA.
const AUTOMATIC: u32 = 1 << 31;
/// FPCCR.LSPEN: the registers wait in the unit until it is used again.
const LAZY: u32 = 1 << 30;
/// FPCCR.MONRDY, BFRDY, MMRDY and HFRDY: these exceptions could have begun when the frame was made.
const MONITOR_READY: u32 = 1 << 8;
const BUS_READY: u32 = 1 << 6;
const PROTECTED_READY: u32 = 1 << 5;
const HARD_READY: u32 = 1 << 4;
/// FPCCR.THREAD and USER: which program was interrupted.
const THREAD: u32 = 1 << 3;
const USER: u32 = 1 << 1;
/// FPCCR.LSPACT: registers wait.
const WAITING: u32 = 1;
const CONTROL: u32 = AUTOMATIC
    | LAZY
    | MONITOR_READY
    | BUS_READY
    | PROTECTED_READY
    | HARD_READY
    | THREAD
    | USER
    | WAITING;
/// The size of what a frame has besides its first eight words: S0 to S15, FPSCR, and a word that nobody uses.
pub(crate) const ROOM: u32 = 0x48;
/// The cycles for these seventeen words: the difference between the 29 cycles of an entry with them and the 12 without (Cortex-M4 manual, §3.9.2).
const CYCLES: u32 = 17;

/// What the unit holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unit {
    /// S0 to S31. D0 is S1 and S0, and so on.
    pub(crate) s: [u32; 32],
    /// FPSCR.
    pub(crate) status: u32,
    /// CONTROL.FPCA: the program that runs has used the unit.
    pub(crate) active: bool,
    /// CPACR's fields for the coprocessors 10 and 11, which are this unit.
    access: u32,
    /// FPCCR.
    control: u32,
    /// FPCAR.
    place: u32,
    /// FPDSCR.
    first: u32,
}

impl Unit {
    /// After a reset. What is UNKNOWN there is zero.
    pub(crate) fn new(is_there: bool) -> Self {
        Self {
            s: [0; 32],
            status: 0,
            active: false,
            access: 0,
            control: if is_there { AUTOMATIC | LAZY } else { 0 },
            place: 0,
            first: 0,
        }
    }

    /// The seventeen words that a frame has room for.
    fn words(&self) -> [u32; 17] {
        let mut words = [self.status; 17];
        words[..16].copy_from_slice(&self.s[..16]);
        words
    }
}

impl Processor {
    /// `CheckVFPEnabled`: whether the program may use the unit. Without one, nobody may.
    #[inline]
    pub(crate) fn may_use_float(&self) -> Result<(), Stop> {
        self.may_have_float(self.privileged())
    }

    /// The same for a program with or without privilege.
    fn may_have_float(&self, privileged: bool) -> Result<(), Stop> {
        match self.float.access {
            0b1111 => Ok(()),
            0b0101 if privileged => Ok(()),
            0b0000 | 0b0101 => Err(Stop::Fault(Fault::NoCoprocessor)),
            // The two fields must be the same, and 0b10 is reserved (§B3.2.20).
            _ => Err(Stop::Unpredictable),
        }
    }

    /// The rest of `ExecuteFPCheck`: the registers that wait are saved, and a program that begins to use the unit gets a context.
    #[inline]
    pub(crate) fn begin_float<E: Environment>(&mut self, env: &mut E) -> Result<(), Stop> {
        if self.float.control & WAITING != 0 {
            self.save_float(env)?;
        }
        if self.float.control & AUTOMATIC != 0 && !self.float.active {
            self.float.status = self.float.status & !WAYS | self.float.first;
            self.float.active = true;
        }
        Ok(())
    }

    /// `PreserveFPState`, with the rights that the interrupted program had. If a word cannot be written, that is an exception
    /// (`TakePreserveFPException`). It begins instead of the instruction if it may, and then the registers go on waiting; if not, it becomes
    /// pending, and what was not saved is lost.
    fn save_float<E: Environment>(&mut self, env: &mut E) -> Result<(), Stop> {
        self.cost += CYCLES;
        let (control, place) = (self.float.control, self.float.place);
        let running = self.execution_priority();
        // The priority of the interrupted program decides, not the one that runs now. The manual of Armv8-M writes this out.
        let is_urgent = control & HARD_READY == 0;
        let words = self.float.words();
        let failed = self.store_frame(env, place, &words, control & USER == 0, is_urgent);
        if let Some(fault) = failed.map_err(Stop::Violation)? {
            let fault = if fault == Fault::EntryProtected {
                Fault::SaveProtected
            } else {
                Fault::SaveBus
            };
            self.note(fault);
            let (own, others) = if fault == Fault::SaveProtected {
                (PROTECTED_READY, BUS_READY)
            } else {
                (BUS_READY, PROTECTED_READY)
            };
            let hard_ready = control & HARD_READY != 0;
            if !hard_ready && control & (own | others | MONITOR_READY) != 0 {
                return Err(Stop::Unpredictable);
            }
            if let Some(number) =
                self.after_lost_float(fault, running, control & own != 0, hard_ready)
            {
                return Err(Stop::Instead(number));
            }
        }
        self.float.control &= !WAITING;
        Ok(())
    }

    /// The part of the frame behind its first eight words, for a program that has used the unit: the registers themselves, or a note where
    /// they belong (`UpdateFPCCR`). `has_failed` says that one of those eight could not be written, and then no more are.
    pub(crate) fn push_float<E: Environment>(
        &mut self,
        env: &mut E,
        at: u32,
        privileged: bool,
        running: i16,
        has_failed: bool,
    ) -> Result<Option<Fault>, ContractViolation> {
        if self.float.control & LAZY == 0 {
            if has_failed {
                return Ok(None);
            }
            self.cost += CYCLES;
            if self.may_have_float(privileged).is_err() {
                return Ok(Some(Fault::NoCoprocessor));
            }
            let words = self.float.words();
            return self.store_frame(env, at, &words, privileged, running < 0);
        }
        self.float.place = at & !7;
        let bits = [
            (WAITING, true),
            (USER, !privileged),
            (THREAD, !self.handler()),
            (HARD_READY, running > -1),
            (
                PROTECTED_READY,
                self.could_begin(crate::exceptions::MEM_MANAGE, running),
            ),
            (
                BUS_READY,
                self.could_begin(crate::exceptions::BUS_FAULT, running),
            ),
            (
                MONITOR_READY,
                self.could_begin(crate::exceptions::DEBUG_MONITOR, running),
            ),
        ];
        let ready = bits
            .iter()
            .filter(|(_, is_so)| *is_so)
            .fold(0, |all, (bit, _)| all | bit);
        self.float.control = self.float.control & (AUTOMATIC | LAZY) | ready;
        Ok(None)
    }

    /// The registers come back from the frame at `at`, or are still where they were (`PopStack`).
    pub(crate) fn pop_float<E: Environment>(
        &mut self,
        env: &mut E,
        at: u32,
        privileged: bool,
    ) -> Result<(), Stop> {
        if self.float.control & WAITING != 0 {
            self.float.control &= !WAITING;
            return Ok(());
        }
        self.may_have_float(privileged)?;
        self.cost += CYCLES;
        let mut words = [0; 17];
        for (offset, word) in (0..).step_by(4).zip(words.iter_mut()) {
            *word = self.read_as(env, 4, at.wrapping_add(offset), privileged)?;
        }
        self.float.s[..16].copy_from_slice(&words[..16]);
        self.set_fpscr(words[16]);
        Ok(())
    }

    /// Register S`n`.
    ///
    /// # Panics
    /// If `n` is more than 31.
    #[must_use]
    pub fn s(&self, n: usize) -> u32 {
        self.float.s[n]
    }

    /// Register S`n` becomes `value`.
    ///
    /// # Panics
    /// If `n` is more than 31.
    pub fn set_s(&mut self, n: usize, value: u32) {
        self.float.s[n] = value;
    }

    /// Whether the program that runs has used the floating-point unit (CONTROL.FPCA).
    #[must_use]
    pub fn uses_float(&self) -> bool {
        self.float.active
    }

    /// Whether the registers of an interrupted program are still in the unit and wait to be saved (FPCCR.LSPACT).
    #[must_use]
    pub fn waits_to_save(&self) -> bool {
        self.float.control & WAITING != 0
    }

    /// Who may use the unit, as CPACR says it for the coprocessors 10 and 11: 0 nobody, 1 a program with privilege, 3 everybody.
    #[must_use]
    pub fn float_access(&self) -> u32 {
        self.float.access & 3
    }

    /// The Floating-point Status and Control Register.
    #[must_use]
    pub fn fpscr(&self) -> u32 {
        self.float.status
    }

    /// Write that register, as VMSR does.
    pub fn set_fpscr(&mut self, value: u32) {
        self.float.status = value & STATUS;
    }

    /// The flags N, Z, C and V of FPSCR, from the word's highest bits.
    #[inline]
    pub(crate) fn set_float_flags(&mut self, flags: u32) {
        self.float.status = self.float.status & !(0xF << 28) | flags;
    }

    /// Read `count` words, for registers that follow each other.
    pub(crate) fn load_singles<E: Environment>(
        &mut self,
        env: &mut E,
        count: u32,
        addr: u32,
    ) -> Result<[u32; 32], Stop> {
        let mut values = [0; 32];
        for (i, value) in (0..count).zip(values.iter_mut()) {
            *value = self.load_aligned(env, 4, addr.wrapping_add(4 * i))?;
        }
        Ok(values)
    }

    /// Write `count` registers from S`first` on.
    pub(crate) fn store_singles<E: Environment>(
        &mut self,
        env: &mut E,
        first: u32,
        count: u32,
        addr: u32,
    ) -> Result<(), Stop> {
        for i in 0..count {
            let value = self.float.s[(first + i) as usize];
            self.store_aligned(env, 4, addr.wrapping_add(4 * i), value)?;
        }
        Ok(())
    }

    /// `count` registers from S`first` on get their values.
    pub(crate) fn set_singles(&mut self, first: u32, count: u32, values: &[u32; 32]) {
        let (first, count) = (first as usize, count as usize);
        self.float.s[first..first + count].copy_from_slice(&values[..count]);
    }

    /// The unit's registers among those from `0xE000_E000` (§B3.2.20 to §B3.2.23). They are there only with the unit.
    pub(crate) fn float_register(&self, offset: u32) -> u32 {
        match offset {
            _ if !self.options.float => 0,
            0xD88 => self.float.access << 20,
            0xF34 => self.float.control,
            0xF38 => self.float.place,
            0xF3C => self.float.first,
            // MVFR0 and MVFR1: what the unit can do (Cortex-M4 manual, table 7-4).
            0xF40 => 0x1011_0021,
            0xF44 => 0x1100_0011,
            _ => 0,
        }
    }

    pub(crate) fn set_float_register(&mut self, offset: u32, value: u32) {
        match offset {
            _ if !self.options.float => {}
            0xD88 => self.float.access = value >> 20 & 0xF,
            0xF34 => self.float.control = value & CONTROL,
            0xF38 => self.float.place = value & !7,
            0xF3C => self.float.first = value & WAYS,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
