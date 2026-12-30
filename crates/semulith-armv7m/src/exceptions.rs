//! Exceptions: which one is next, how it begins, how it ends, and what happens when that fails (Armv7-M, §B1.5).

use crate::fpu::ROOM;
use crate::numbers::{interrupts, Numbers};
use crate::processor::{is_private, Fault, Processor, Sleep, Step, Stop, ALIGN_STACK};
use semulith_core::env::{ContractViolation, Environment};

/// Exception numbers (table B1-4).
pub const NMI: u8 = 2;
/// Every fault that has no program of its own, or that comes at a bad moment.
pub const HARD_FAULT: u8 = 3;
/// The protection unit refused an access.
pub const MEM_MANAGE: u8 = 4;
/// Nothing answered an access.
pub const BUS_FAULT: u8 = 5;
/// An instruction could not run.
pub const USAGE_FAULT: u8 = 6;
/// SVC.
pub const SV_CALL: u8 = 11;
/// BKPT, if DEMCR switches this on.
pub const DEBUG_MONITOR: u8 = 12;
/// The switch of tasks that a program asks for.
pub const PEND_SV: u8 = 14;
/// The timer.
pub const SYS_TICK: u8 = 15;
/// External interrupt 0; interrupt n has the number 16 + n.
pub const EXTERNAL: u8 = 16;

/// The exceptions that no register switches off. A HardFault waits only behind an NMI whose frame could not be written,
/// or if floating-point registers were lost in the program of another one.
pub(crate) const ALWAYS: Numbers =
    Numbers::low(1 << NMI | 1 << HARD_FAULT | 1 << SV_CALL | 1 << PEND_SV | 1 << SYS_TICK);
/// The priority of a program outside of every exception; a lower number goes first.
const THREAD: i16 = 256;
/// The address at which a processor is locked up that has no instruction to repeat (§B1.5.15).
const NOWHERE: u32 = 0xFFFF_FFFE;
/// SCR.SEVONPEND.
const SEV_ON_PEND: u32 = 1 << 4;
/// SCR.SLEEPDEEP.
const SLEEP_DEEP: u32 = 1 << 2;
/// SCR.SLEEPONEXIT.
const SLEEP_ON_EXIT: u32 = 1 << 1;
/// CCR.NONBASETHRDENA: an exception may return to Thread mode while others are active.
const ANY_BASE: u32 = 1;
/// HFSR: a debug event, a fault that had to become a HardFault, and a vector that could not be read.
const DEBUG_EVENT: u32 = 1 << 31;
const FORCED: u32 = 1 << 30;
const NO_VECTOR: u32 = 1 << 1;
/// The bit of the value for a return that is 0 if the frame has room for the floating-point registers.
const FRAME_KIND: u32 = 1 << 4;
/// DFSR.BKPT.
const BREAKPOINT: u32 = 1 << 1;
/// CFSR.MMARVALID and CFSR.BFARVALID: the address register holds the address of such a fault.
const PROTECTED_ADDRESS: u32 = 1 << 7;
const BUS_ADDRESS: u32 = 1 << 15;
/// The cycles from an interrupt to its program's first instruction, those of a return, and those from the end of one exception to the
/// next, with memory that never waits (Cortex-M4 manual, §3.9.2). An instruction that ends with an exception takes its own cycles before.
const ENTRY_CYCLES: u32 = 12;
const RETURN_CYCLES: u32 = 10;
const CHAIN_CYCLES: u32 = 6;

impl Fault {
    /// Its bit in the Configurable Fault Status Register (§B3.2.15), with the one that says that the address is held.
    #[must_use]
    pub fn status(self) -> u32 {
        match self {
            Self::FetchProtected => 1,
            Self::DataProtected(_) => 1 << 1 | PROTECTED_ADDRESS,
            Self::ReturnProtected => 1 << 3,
            Self::EntryProtected => 1 << 4,
            Self::SaveProtected => 1 << 5,
            Self::FetchBus => 1 << 8,
            Self::DataBus(_) => 1 << 9 | BUS_ADDRESS,
            Self::ReturnBus => 1 << 11,
            Self::EntryBus => 1 << 12,
            Self::SaveBus => 1 << 13,
            Self::Undefined => 1 << 16,
            Self::InvalidState => 1 << 17,
            Self::InvalidReturn => 1 << 18,
            Self::NoCoprocessor => 1 << 19,
            Self::Unaligned => 1 << 24,
            Self::DivideByZero => 1 << 25,
        }
    }

    /// The exception that it is, if that is switched on and may begin.
    #[must_use]
    pub fn exception(self) -> u8 {
        match self.status() {
            0..=0xFF => MEM_MANAGE,
            0x100..=0xFFFF => BUS_FAULT,
            _ => USAGE_FAULT,
        }
    }
}

impl Processor {
    /// Begin at the vector table's first two words, with every register that has a reset value at that value (§B1.5.5).
    ///
    /// The registers for which the manual says UNKNOWN are zero.
    ///
    /// # Errors
    /// The environment broke its contract.
    pub fn reset<E: Environment>(&mut self, env: &mut E) -> Result<(), ContractViolation> {
        let (lines, nmi) = (self.lines, self.nmi);
        *self = Self::new(self.options);
        (self.lines, self.nmi, self.pending) = (lines, nmi, lines);
        self.pending.set(NMI, nmi);
        let first = Self::read(env, 4, self.vectors);
        let start = Self::read(env, 4, self.vectors.wrapping_add(4));
        match (first, start) {
            (Ok(stack), Ok(start)) => {
                self.sp[0] = stack & !3;
                self.branch_link_exchange(start);
                self.pc = self.next;
            }
            (Err(Stop::Violation(v)), _) | (_, Err(Stop::Violation(v))) => return Err(v),
            _ => {
                self.lock_up(-1, NOWHERE);
            }
        }
        Ok(())
    }

    /// The levels of the external interrupts, 32 in a word, and of the NMI from now on. An interrupt becomes pending when its line rises
    /// (§B3.4.1). Lines that this processor does not have are not looked at.
    pub fn drive(&mut self, lines: &[u32; 8], nmi: bool) {
        for (word, &levels) in (0..).zip(lines) {
            if self.lines.external(word) == levels {
                continue;
            }
            for (bit, number) in interrupts(word) {
                let is_up = levels >> bit & 1 != 0 && self.has_interrupt(number);
                if is_up && !self.lines.has(number) {
                    self.pend(number);
                }
                self.lines.set(number, is_up);
            }
        }
        if nmi && !self.nmi {
            self.pend(NMI);
        }
        self.nmi = nmi;
    }

    /// Whether this processor has the external interrupt with this exception number.
    pub(crate) fn has_interrupt(&self, number: u8) -> bool {
        u32::from(number) < u32::from(EXTERNAL) + self.options.interrupts
    }

    /// The event of another processor, or of the chip (§B1.5.18).
    pub fn send_in_event(&mut self) {
        self.event = true;
    }

    /// Whether SEV was executed since the last call; the chip passes it on to its other processors.
    pub fn take_event_sent(&mut self) -> bool {
        std::mem::take(&mut self.event_sent)
    }

    /// This exception is pending from now on.
    pub(crate) fn pend(&mut self, number: u8) {
        if self.scr & SEV_ON_PEND != 0 && !self.pending.has(number) {
            self.event = true;
        }
        self.pending.set(number, true);
    }

    // ---- priorities ---------------------------------------------------------------------------------------------------------

    /// The bits of a priority that this processor has: the upper ones of eight.
    pub(crate) fn priority_mask(&self) -> u8 {
        (0xFF00 >> self.options.priority_bits) as u8
    }

    /// The priority of an exception; the lower number goes first (§B1.5.4).
    #[must_use]
    pub fn priority_of(&self, number: u8) -> i16 {
        match number {
            0 => THREAD,
            1..=HARD_FAULT => i16::from(number) - 4,
            _ => self.priority[usize::from(number)].into(),
        }
    }

    /// The part of a priority that decides whether one exception interrupts another: the bits above AIRCR.PRIGROUP's point.
    fn group(&self, priority: i16) -> i16 {
        if priority < 0 {
            return priority;
        }
        priority & !((2 << self.grouping) - 1)
    }

    /// The group priority of the most urgent exception that is active.
    fn active_priority(&self) -> i16 {
        let most = self.active.iter().map(|n| self.priority_of(n)).min();
        self.group(most.unwrap_or(THREAD))
    }

    /// The priority up to which the mask registers hold exceptions back.
    fn boosted(&self, primask: bool) -> i16 {
        if self.faultmask {
            -1
        } else if primask {
            0
        } else if self.basepri != 0 {
            self.group(self.basepri.into())
        } else {
            THREAD
        }
    }

    /// The priority of what runs (`ExecutionPriority`): of the most urgent active exception, or what the mask registers make of it.
    #[must_use]
    pub fn execution_priority(&self) -> i16 {
        self.active_priority().min(self.boosted(self.primask))
    }

    /// The most urgent exception that is pending and switched on: the lowest priority number, then the lowest exception number.
    #[must_use]
    pub fn most_urgent(&self) -> Option<u8> {
        let ready = self.pending.both(&self.enabled);
        let first = ready.iter().min_by_key(|&n| (self.priority_of(n), n));
        first
    }

    /// Whether anything is pending that is switched on: the question of every step.
    #[inline]
    pub(crate) fn waits(&self) -> bool {
        self.pending.meets(&self.enabled)
    }

    /// The exception that the next step begins instead of an instruction, if one is more urgent than what runs.
    #[must_use]
    pub fn next_exception(&self) -> Option<u8> {
        let running = self.lockup.unwrap_or_else(|| self.execution_priority());
        self.most_urgent().filter(|&n| self.is_above(n, running))
    }

    /// Whether an exception may interrupt what has priority `running`.
    fn is_above(&self, number: u8, running: i16) -> bool {
        self.group(self.priority_of(number)) < running
    }

    /// Whether something that has come already makes the processor go on from where it stays or sleeps.
    #[must_use]
    pub fn is_called(&self) -> bool {
        match self.sleep {
            Sleep::Awake => self.next_exception().is_some(),
            Sleep::Event => self.event || self.next_exception().is_some(),
            Sleep::Interrupt => {
                let running = self.active_priority().min(self.boosted(false));
                self.most_urgent()
                    .is_some_and(|n| self.is_above(n, running))
            }
        }
    }

    /// Whether the processor would go on from where it stays or sleeps if this exception became pending: by beginning it, or by waking.
    #[must_use]
    pub fn would_go_on(&self, number: u8) -> bool {
        if self.sleep == Sleep::Event && self.scr & SEV_ON_PEND != 0 {
            return true;
        }
        let running = match self.sleep {
            Sleep::Awake | Sleep::Event => self.lockup.unwrap_or_else(|| self.execution_priority()),
            Sleep::Interrupt => self.active_priority().min(self.boosted(false)),
        };
        self.enabled.has(number) && self.is_above(number, running)
    }

    /// Whether a processor that sleeps goes on. For WFI, PRIMASK does not count: the program goes on after the WFI, and the interrupt
    /// waits until the mask is gone (§B1.5.19).
    pub(crate) fn wakes(&mut self) -> bool {
        let awake = match self.sleep {
            Sleep::Awake => true,
            Sleep::Event => std::mem::take(&mut self.event),
            Sleep::Interrupt => {
                let running = self.active_priority().min(self.boosted(false));
                self.most_urgent()
                    .is_some_and(|n| self.is_above(n, running))
            }
        };
        if awake {
            self.sleep = Sleep::Awake;
        }
        awake
    }

    /// Whether it sleeps with SCR.SLEEPDEEP, so that a chip can stop its clocks.
    #[must_use]
    pub fn sleeps_deeply(&self) -> bool {
        self.sleep != Sleep::Awake && self.scr & SLEEP_DEEP != 0
    }

    // ---- the instructions that wait -------------------------------------------------------------------------------------------

    pub(crate) fn send_event(&mut self) {
        self.event = true;
        self.event_sent = true;
    }

    pub(crate) fn wait_for_event(&mut self) {
        if !std::mem::take(&mut self.event) {
            self.sleep = Sleep::Event;
        }
    }

    pub(crate) fn wait_for_interrupt(&mut self) {
        self.sleep = Sleep::Interrupt;
    }

    // ---- the beginning ----------------------------------------------------------------------------------------------------------

    /// Begin exception `number`; the program that it interrupts goes on at `back` (§B1.5.6).
    pub(crate) fn enter<E: Environment>(
        &mut self,
        env: &mut E,
        number: u8,
        back: u32,
    ) -> Result<Step, ContractViolation> {
        self.cost += ENTRY_CYCLES;
        let running = self
            .lockup
            .take()
            .unwrap_or_else(|| self.execution_priority());
        let failed = self.push(env, back, self.privileged(), running)?;
        let value = match (self.handler(), self.spsel) {
            (true, _) => 0xFFFF_FFF1,
            (false, false) => 0xFFFF_FFF9,
            (false, true) => 0xFFFF_FFFD,
        };
        // Bit 4 is 0 if the frame has room for the floating-point registers.
        self.lr = value ^ u32::from(self.float.active) << 4;
        self.begin(env, number, failed, running)
    }

    /// The program of exception `number` begins, whose frame is written. If that has `failed`, there is an exception more. It begins
    /// instead of the first one if it is more urgent, and waits otherwise (`DerivedLateArrival`, §B1.5.11). `running` is the priority
    /// of what was interrupted.
    fn begin<E: Environment>(
        &mut self,
        env: &mut E,
        number: u8,
        failed: Option<Fault>,
        running: i16,
    ) -> Result<Step, ContractViolation> {
        let Some(fault) = failed else {
            return self.take(env, number);
        };
        self.note(fault);
        let own = fault.exception();
        let derived = if self.enabled.has(own) && self.is_above(own, running) {
            own
        } else if running < 0 {
            return Ok(self.lock_up(self.priority_of(number), NOWHERE));
        } else {
            self.hard |= FORCED;
            HARD_FAULT
        };
        let (first, second) = if self.is_above(derived, self.group(self.priority_of(number))) {
            (derived, number)
        } else {
            (number, derived)
        };
        self.pend(second);
        self.take(env, first)
    }

    /// Write the frame of what is interrupted. Bit 9 of its last word says whether 4 bytes were left free, so that it begins at a multiple
    /// of 8. The answer is the fault, if one came.
    fn push<E: Environment>(
        &mut self,
        env: &mut E,
        back: u32,
        privileged: bool,
        running: i16,
    ) -> Result<Option<Fault>, ContractViolation> {
        let before = self.r(13);
        let (gap, room) = self.frame(before, self.float.active);
        let frame = before.wrapping_sub(0x20 + room + gap);
        self.set_r(13, frame);
        let word = [
            self.low[0],
            self.low[1],
            self.low[2],
            self.low[3],
            self.low[12],
            self.lr,
            back,
            self.xpsr() | gap << 7,
        ];
        let failed = self.store_frame(env, frame, &word, privileged, running < 0)?;
        if !self.float.active {
            return Ok(failed);
        }
        let later = self.push_float(
            env,
            frame.wrapping_add(0x20),
            privileged,
            running,
            failed.is_some(),
        )?;
        Ok(failed.or(later))
    }

    /// Write words of a frame, until one cannot be written. The answer is that fault. `is_urgent` says whether the program that is interrupted
    /// has a priority below 0, for which the protection unit may not ask.
    pub(crate) fn store_frame<E: Environment>(
        &mut self,
        env: &mut E,
        at: u32,
        words: &[u32],
        privileged: bool,
        is_urgent: bool,
    ) -> Result<Option<Fault>, ContractViolation> {
        for (i, &value) in (0..).zip(words) {
            let addr = at.wrapping_add(4 * i);
            if !is_private(addr) && !self.allowed_to(addr, privileged, is_urgent) {
                return Ok(Some(Fault::EntryProtected));
            }
            match self.put(env, 4, addr, value, privileged) {
                Ok(()) => {}
                Err(Stop::Violation(v)) => return Err(v),
                Err(_) => return Ok(Some(Fault::EntryBus)),
            }
        }
        Ok(None)
    }

    /// How many bytes a frame leaves free so that it begins at a multiple of 8, if bit 2 of `odd` says that it would not, and how many it has
    /// for floating-point registers. A frame with those always begins at a multiple of 8.
    fn frame(&self, odd: u32, has_float: bool) -> (u32, u32) {
        let gap = if has_float || self.ccr & ALIGN_STACK != 0 {
            odd & 4
        } else {
            0
        };
        (gap, if has_float { ROOM } else { 0 })
    }

    /// `ExceptionTaken`: the exception is active, and its program begins at the address in the vector table. R0 to R3, R12 and the
    /// flags are UNKNOWN there by the manual; they keep their values.
    fn take<E: Environment>(&mut self, env: &mut E, number: u8) -> Result<Step, ContractViolation> {
        self.ipsr = number.into();
        self.it = 0;
        self.spsel = false;
        self.float.active = false;
        self.active.set(number, true);
        self.pending.set(number, false);
        self.event = true;
        self.exclusive = false;
        self.sleep = Sleep::Awake;
        match Self::read(env, 4, self.vectors.wrapping_add(4 * u32::from(number))) {
            Ok(start) => {
                self.branch_link_exchange(start);
                self.pc = self.next;
                Ok(Step::Exception(number))
            }
            Err(Stop::Violation(v)) => Err(v),
            Err(_) => {
                self.hard |= NO_VECTOR;
                if number <= HARD_FAULT {
                    return Ok(self.lock_up(self.priority_of(number), NOWHERE));
                }
                self.active.set(number, false);
                self.pend(number);
                self.take(env, HARD_FAULT)
            }
        }
    }

    // ---- the end ----------------------------------------------------------------------------------------------------------------

    /// `DeActivate`, and what the interrupt controller does then: an interrupt whose line is still up becomes pending again (§B3.4.1).
    fn deactivate(&mut self, number: u8) {
        // A HardFault cannot be left in any other way than by its end (§B1.5.8, the last of the integrity checks).
        if self.active.has(HARD_FAULT) && !self.active.has(NMI) {
            self.active.set(HARD_FAULT, false);
        }
        self.active.set(number, false);
        if number != NMI {
            self.faultmask = false;
        }
        if self.lines.has(number) {
            self.pend(number);
        }
    }

    /// `ExceptionReturn`: `value` says which mode and which stack the interrupted program had (§B1.5.8).
    ///
    /// The frame is read whole before anything changes. If that fails, or if `value` asks for something that does not fit the state, the
    /// exception that returns has ended, and a fault begins in its place with `value` in LR. A frame that does not fit `value` is found
    /// out only when it has been restored.
    pub(crate) fn exception_return<E: Environment>(
        &mut self,
        env: &mut E,
        value: u32,
    ) -> Result<(), Stop> {
        // A program can have put any number into a frame. Above 255 there is no exception.
        let number = u8::try_from(self.ipsr).unwrap_or(0);
        let is_known = self.active.has(number);
        self.deactivate(number);
        let is_last = self.active.count() == 0;
        // Bit 4 says what kind of frame it is. Without the unit there is only one.
        let has_float = self.options.float && value & FRAME_KIND == 0;
        let kind = if has_float { value | FRAME_KIND } else { value };
        let (thread, process) = match kind {
            0xFFFF_FFF1 => (false, false),
            0xFFFF_FFF9 => (true, false),
            0xFFFF_FFFD => (true, true),
            _ => return Err(Stop::Return(Fault::InvalidReturn, value)),
        };
        if !is_known || thread && !is_last && self.ccr & ANY_BASE == 0 {
            return Err(Stop::Return(Fault::InvalidReturn, value));
        }
        // An exception that would begin right after the return begins instead of it, and the frame stays where it is.
        if let Some(number) = self.next_exception() {
            return Err(Stop::Chain(number, value));
        }
        self.cost += RETURN_CYCLES;
        let frame = self.sp[usize::from(process)];
        let mut word = [0; 8];
        for (i, w) in (0..).zip(word.iter_mut()) {
            // These are accesses of the program that goes on: without privilege, if it has none.
            let read = self.read_as(env, 4, frame.wrapping_add(4 * i), !thread || !self.npriv);
            *w = read.map_err(|stop| match stop {
                Stop::Fault(Fault::DataProtected(_)) => Stop::Return(Fault::ReturnProtected, value),
                Stop::Violation(_) => stop,
                _ => Stop::Return(Fault::ReturnBus, value),
            })?;
        }
        let [r0, r1, r2, r3, r12, lr, pc, psr] = word;
        self.low[..4].copy_from_slice(&[r0, r1, r2, r3]);
        self.low[12] = r12;
        // If a floating-point register cannot be read, these registers have changed already.
        if has_float {
            let read = self.pop_float(env, frame.wrapping_add(0x20), !thread || !self.npriv);
            read.map_err(|stop| match stop {
                Stop::Fault(Fault::DataProtected(_)) => Stop::Return(Fault::ReturnProtected, value),
                Stop::Fault(Fault::NoCoprocessor) => Stop::Return(Fault::NoCoprocessor, value),
                Stop::Violation(_) => stop,
                _ => Stop::Return(Fault::ReturnBus, value),
            })?;
        }
        self.float.active = has_float;
        self.lr = lr;
        self.spsel = process;
        let (gap, room) = self.frame(psr >> 7, has_float);
        self.sp[usize::from(process)] = frame.wrapping_add(0x20 + room) | gap;
        self.set_flags(psr);
        if self.options.dsp {
            self.ge = (psr >> 16 & 0xF) as u8;
        }
        self.thumb = psr >> 24 & 1 != 0;
        self.next_it = (psr >> 25 & 3 | psr >> 8 & 0xFC) as u8;
        self.ipsr = (psr & 0x1FF) as u16;
        // Bit 0 of the address has no meaning by the manual; processors ignore it, and programs leave it set.
        self.next = pc & !1;
        if (psr & 0x1FF == 0) != thread {
            return Err(Stop::Frame(value));
        }
        self.event = true;
        self.exclusive = false;
        if thread && is_last && self.scr & SLEEP_ON_EXIT != 0 {
            self.sleep = Sleep::Interrupt;
        }
        Ok(())
    }

    // ---- what an instruction causes ------------------------------------------------------------------------------------------------

    /// A fault leaves its mark in the status register. Both kinds of data faults keep their address in the same register, so that it holds
    /// the last one only (Cortex-M4 manual, table 4-1).
    pub(crate) fn note(&mut self, fault: Fault) {
        if let Fault::DataProtected(addr) | Fault::DataBus(addr) = fault {
            self.fault_address = addr;
            self.faults &= !(PROTECTED_ADDRESS | BUS_ADDRESS);
        }
        self.faults |= fault.status();
    }

    /// An instruction did not end as an ordinary one.
    pub(crate) fn stopped<E: Environment>(
        &mut self,
        env: &mut E,
        stop: Stop,
    ) -> Result<Step, ContractViolation> {
        let running = self.execution_priority();
        let may_begin =
            |cpu: &Self, number| cpu.enabled.has(number) && cpu.is_above(number, running);
        let fault = match stop {
            Stop::Violation(v) => return Err(v),
            Stop::Breakpoint(number) if self.options.debugger => {
                (self.pc, self.it) = (self.next, self.next_it);
                return Ok(Step::Halted(number as u8));
            }
            Stop::Breakpoint(_) => {
                self.debug |= BREAKPOINT;
                if may_begin(self, DEBUG_MONITOR) {
                    return self.enter(env, DEBUG_MONITOR, self.pc);
                }
                if running < 0 {
                    return Ok(self.lock_up(running, self.pc));
                }
                self.hard |= DEBUG_EVENT;
                return self.enter(env, HARD_FAULT, self.pc);
            }
            Stop::SupervisorCall if running >= 0 => {
                let own = may_begin(self, SV_CALL);
                self.it = self.next_it;
                if own {
                    return self.enter(env, SV_CALL, self.next);
                }
                self.hard |= FORCED;
                return self.enter(env, HARD_FAULT, self.next);
            }
            Stop::Chain(number, value) => {
                self.cost += CHAIN_CYCLES;
                self.lr = value;
                return self.take(env, number);
            }
            Stop::Return(fault, value) => return self.instead_of_return(env, fault, value, None),
            Stop::Instead(Some(number)) => return self.enter(env, number, self.pc),
            Stop::Instead(None) => return Ok(self.lock_up(running, NOWHERE)),
            Stop::Frame(value) => {
                // The frame goes back to the stack.
                (self.pc, self.it) = (self.next, self.next_it);
                let privileged = value | FRAME_KIND == 0xFFFF_FFF1 || !self.npriv;
                let failed = self.push(env, self.pc, privileged, running)?;
                return self.instead_of_return(env, Fault::InvalidReturn, value, failed);
            }
            Stop::Fault(fault) => fault,
            Stop::Undefined | Stop::SupervisorCall => Fault::Undefined,
            Stop::Unpredictable => {
                self.unpredictable += 1;
                Fault::Undefined
            }
        };
        self.note(fault);
        let own = fault.exception();
        if may_begin(self, own) {
            return self.enter(env, own, self.pc);
        }
        if running < 0 {
            return Ok(self.lock_up(running, self.pc));
        }
        self.hard |= FORCED;
        self.enter(env, HARD_FAULT, self.pc)
    }

    /// An exception has ended, but its return failed: a fault begins at once, and LR has the value that asked for the return. `failed` is
    /// what went wrong if the frame had to be written again.
    fn instead_of_return<E: Environment>(
        &mut self,
        env: &mut E,
        fault: Fault,
        value: u32,
        failed: Option<Fault>,
    ) -> Result<Step, ContractViolation> {
        let running = self.execution_priority();
        self.note(fault);
        self.cost += CHAIN_CYCLES;
        self.lr = value;
        let own = fault.exception();
        if self.enabled.has(own) && self.is_above(own, running) {
            return self.begin(env, own, failed, running);
        }
        if running < 0 {
            // From the NMI back into a HardFault.
            failed.into_iter().for_each(|fault| self.note(fault));
            let at = if fault == Fault::InvalidReturn {
                -2
            } else {
                -1
            };
            return Ok(self.lock_up(at, NOWHERE));
        }
        self.hard |= FORCED;
        self.begin(env, HARD_FAULT, failed, running)
    }

    /// Whether an exception is switched on and could begin while priority `running` runs, as `UpdateFPCCR` asks it.
    pub(crate) fn could_begin(&self, number: u8, running: i16) -> bool {
        self.enabled.has(number) && running > self.priority_of(number)
    }

    /// Which exception begins at once because floating-point registers could not be saved, if one does; else it is pending. FPCCR says what
    /// could have begun when their place was made, and that decides whether it is a HardFault (`TakePreserveFPException`, §B1.6.3).
    pub(crate) fn after_lost_float(
        &mut self,
        fault: Fault,
        running: i16,
        ready: bool,
        hard_ready: bool,
    ) -> Option<Option<u8>> {
        let number = if ready {
            fault.exception()
        } else {
            self.hard |= FORCED;
            HARD_FAULT
        };
        if running < 0 && !hard_ready {
            return Some(None);
        }
        if self.enabled.has(number) && self.is_above(number, running) {
            return Some(Some(number));
        }
        self.pend(number);
        None
    }

    /// No other instruction runs until a reset, or an NMI if the priority is that of a HardFault (§B1.5.15). The processor stays at an
    /// address: that of the instruction which failed, or one where nothing is.
    fn lock_up(&mut self, priority: i16, address: u32) -> Step {
        self.lockup = Some(priority);
        self.pc = address;
        Step::LockedUp
    }

    /// Whether the processor is locked up.
    #[must_use]
    pub fn locked_up(&self) -> bool {
        self.lockup.is_some()
    }
}

#[cfg(test)]
mod tests;
