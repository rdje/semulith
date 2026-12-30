//! Exceptions: which one is next, how it begins, how it ends, and what happens when that fails (Armv6-M, §B1.5).

use crate::processor::{Processor, Sleep, Step, Stop};
use semulith_core::env::{ContractViolation, Environment};

/// Exception numbers (table B1-3).
pub const NMI: u8 = 2;
/// Every fault.
pub const HARD_FAULT: u8 = 3;
/// SVC.
pub const SV_CALL: u8 = 11;
/// The switch of tasks that a program asks for.
pub const PEND_SV: u8 = 14;
/// The timer.
pub const SYS_TICK: u8 = 15;
/// External interrupt 0; interrupt n has the number 16 + n.
pub const EXTERNAL: u8 = 16;

/// The exceptions that no register switches off.
const ALWAYS: u64 = 1 << NMI | 1 << HARD_FAULT | 1 << SV_CALL | 1 << PEND_SV | 1 << SYS_TICK;
/// The priority of a program outside of every exception; a lower number goes first.
const THREAD: i8 = 4;
/// The address at which a processor that is locked up seems to stand (§B1.5.15).
const LOCKUP_ADDRESS: u32 = 0xFFFF_FFFE;
/// SCR.SEVONPEND.
const SEV_ON_PEND: u32 = 1 << 4;
/// SCR.SLEEPONEXIT.
const SLEEP_ON_EXIT: u32 = 1 << 1;
/// SCR.SLEEPDEEP.
const SLEEP_DEEP: u32 = 1 << 2;
/// The cycles from an interrupt to its program's first instruction, with memory that never waits (Cortex-M0+ manual, §3.6.1).
const ENTRY_CYCLES: u32 = 15;
/// The words of a frame. The manuals do not say how long a return takes, nor a beginning that writes no frame: here, reading and writing
/// a frame take a cycle for each word. An instruction that ends with an exception takes its own cycles before.
const FRAME_WORDS: u32 = 8;

impl Processor {
    /// Begin at the vector table's first two words, with every register that has a reset value at that value (§B1.5.5).
    ///
    /// The registers for which the manual says UNKNOWN are zero, and LR is all ones.
    ///
    /// # Errors
    /// The environment broke its contract.
    pub fn reset<E: Environment>(&mut self, env: &mut E) -> Result<(), ContractViolation> {
        let (lines, nmi) = (self.lines, self.nmi);
        *self = Self::new(self.options);
        self.lr = 0xFFFF_FFFF;
        (self.lines, self.nmi) = (lines, nmi);
        self.pending = u64::from(self.lines) << EXTERNAL | u64::from(self.nmi) << NMI;
        let first = Self::read(env, 4, self.vectors);
        let start = Self::read(env, 4, self.vectors.wrapping_add(4));
        match (first, start) {
            (Ok(stack), Ok(start)) => {
                self.sp[0] = stack & !3;
                self.branch_link_exchange(start);
                self.pc = self.next;
            }
            (Err(Stop::Violation(v)), _) | (_, Err(Stop::Violation(v))) => return Err(v),
            _ => self.lock_up(-1),
        }
        Ok(())
    }

    /// The levels of the external interrupts and of the NMI from now on. An interrupt becomes pending when its line rises (§B3.4.1).
    pub fn drive(&mut self, lines: u32, nmi: bool) {
        let there = if self.options.interrupts == 32 {
            u32::MAX
        } else {
            (1 << self.options.interrupts) - 1
        };
        let rising = lines & there & !self.lines;
        self.lines = lines & there;
        if rising != 0 {
            self.pend(u64::from(rising) << EXTERNAL);
        }
        if nmi && !self.nmi {
            self.pend(1 << NMI);
        }
        self.nmi = nmi;
    }

    /// The event of another processor, or of the chip (§B1.5.18).
    pub fn send_in_event(&mut self) {
        self.event = true;
    }

    /// Whether SEV was executed since the last call; the chip passes it on to its other processors.
    pub fn take_event_sent(&mut self) -> bool {
        std::mem::take(&mut self.event_sent)
    }

    /// These exceptions are pending from now on.
    pub(crate) fn pend(&mut self, exceptions: u64) {
        if self.scr & SEV_ON_PEND != 0 && exceptions & !self.pending != 0 {
            self.event = true;
        }
        self.pending |= exceptions;
    }

    // ---- priorities ---------------------------------------------------------------------------------------------------------

    /// The priority of an exception; the lower number goes first (§B1.5.4).
    #[must_use]
    pub fn priority_of(&self, number: u8) -> i8 {
        match number {
            0 => THREAD,
            1 => -3,
            NMI => -2,
            HARD_FAULT => -1,
            _ => self.priority[usize::from(number)] as i8,
        }
    }

    fn active_priority(&self) -> i8 {
        numbers(self.active)
            .map(|n| self.priority_of(n))
            .min()
            .unwrap_or(THREAD)
    }

    /// The priority of what runs: of the most urgent active exception, and at least 0 while PRIMASK is set.
    #[must_use]
    pub fn execution_priority(&self) -> i8 {
        let active = self.active_priority();
        if self.primask {
            active.min(0)
        } else {
            active
        }
    }

    /// The pending exceptions that are switched on.
    fn takeable(&self) -> u64 {
        self.pending & (ALWAYS | u64::from(self.enabled) << EXTERNAL)
    }

    /// The most urgent of them: the lowest priority number, then the lowest exception number.
    #[must_use]
    pub fn most_urgent(&self) -> Option<u8> {
        numbers(self.takeable()).min_by_key(|&n| (self.priority_of(n), n))
    }

    /// Whether anything is pending that is switched on: the question of every step.
    #[inline]
    pub(crate) fn waits(&self) -> bool {
        self.takeable() != 0
    }

    /// The exception that the next step begins instead of an instruction, if one is more urgent than what runs.
    #[must_use]
    pub fn next_exception(&self) -> Option<u8> {
        let running = self.lockup.unwrap_or_else(|| self.execution_priority());
        self.most_urgent()
            .filter(|&n| self.priority_of(n) < running)
    }

    /// Whether the processor would go on from where it stays or sleeps if this exception became pending: by beginning it, or by waking.
    #[must_use]
    pub fn would_go_on(&self, number: u8) -> bool {
        if (ALWAYS | u64::from(self.enabled) << EXTERNAL) >> number & 1 == 0 {
            return self.sleep == Sleep::Event && self.scr & SEV_ON_PEND != 0;
        }
        let running = match self.sleep {
            Sleep::Awake => self.lockup.unwrap_or_else(|| self.execution_priority()),
            Sleep::Event if self.scr & SEV_ON_PEND != 0 => return true,
            Sleep::Event => self.execution_priority(),
            Sleep::Interrupt => self.active_priority(),
        };
        self.priority_of(number) < running
    }

    /// Whether something that has come already makes the processor go on from where it stays or sleeps.
    #[must_use]
    pub fn is_called(&self) -> bool {
        match self.sleep {
            Sleep::Awake => self.next_exception().is_some(),
            Sleep::Event => self.event || self.next_exception().is_some(),
            Sleep::Interrupt => self
                .most_urgent()
                .is_some_and(|n| self.priority_of(n) < self.active_priority()),
        }
    }

    /// Whether a processor that sleeps goes on. For WFI, PRIMASK does not count: the program goes on after the WFI, and the interrupt
    /// waits until the mask is gone (§B1.5.19).
    pub(crate) fn wakes(&mut self) -> bool {
        let awake = match self.sleep {
            Sleep::Awake => true,
            Sleep::Event => std::mem::take(&mut self.event),
            Sleep::Interrupt => self
                .most_urgent()
                .is_some_and(|n| self.priority_of(n) < self.active_priority()),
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
        self.cost += FRAME_WORDS;
        let running = self
            .lockup
            .take()
            .unwrap_or_else(|| self.execution_priority());
        let word = self.push(back);
        let mut result = Ok(());
        for (i, value) in (0u32..).zip(word) {
            if result.is_ok() {
                result = self.store(env, 4, self.r(13).wrapping_add(4 * i), value);
            }
        }
        self.lr = match (self.handler(), self.spsel) {
            (true, _) => 0xFFFF_FFF1,
            (false, false) => 0xFFFF_FFF9,
            (false, true) => 0xFFFF_FFFD,
        };
        match result {
            Ok(()) => self.take(env, number),
            Err(Stop::Violation(v)) => Err(v),
            // The frame could not be written: a HardFault on top of the exception (§B1.5.11). It takes the exception's place, which
            // stays pending, unless that is the NMI, or the program that was interrupted was a HardFault's itself.
            Err(_) if running < 0 => {
                self.lock_up(self.priority_of(number));
                Ok(Step::LockedUp)
            }
            Err(_) => {
                self.pend(1 << HARD_FAULT | 1 << number);
                self.take(env, number.min(HARD_FAULT))
            }
        }
    }

    /// Make room for the frame, aligned to 8 bytes, and return its words. Bit 9 of the last word says whether 4 more bytes were left.
    fn push(&mut self, back: u32) -> [u32; 8] {
        let before = self.r(13);
        let word = self.xpsr() | (before >> 2 & 1) << 9;
        self.set_r(13, before.wrapping_sub(0x20) & !4);
        [
            self.low[0],
            self.low[1],
            self.low[2],
            self.low[3],
            self.low[12],
            self.lr,
            back,
            word,
        ]
    }

    /// `ExceptionTaken`: the exception is active, and its program begins at the address in the vector table. R0 to R3, R12 and the
    /// flags are UNKNOWN there by the manual; they keep their values.
    fn take<E: Environment>(&mut self, env: &mut E, number: u8) -> Result<Step, ContractViolation> {
        self.cost += ENTRY_CYCLES - FRAME_WORDS;
        self.ipsr = number;
        self.spsel = false;
        self.active |= 1 << number;
        self.pending &= !(1 << number);
        self.event = true;
        self.sleep = Sleep::Awake;
        match Self::read(env, 4, self.vectors.wrapping_add(4 * u32::from(number))) {
            Ok(start) => {
                self.branch_link_exchange(start);
                self.pc = self.next;
                Ok(Step::Exception(number))
            }
            Err(Stop::Violation(v)) => Err(v),
            Err(_) if number <= HARD_FAULT => {
                self.lock_up(self.priority_of(number));
                Ok(Step::LockedUp)
            }
            Err(_) => {
                self.active &= !(1 << number);
                self.pend(1 << number);
                self.take(env, HARD_FAULT)
            }
        }
    }

    // ---- the end ----------------------------------------------------------------------------------------------------------------

    /// `ExceptionReturn`: `value` says which mode and which stack the interrupted program had (§B1.5.8).
    ///
    /// The frame is read whole before anything changes. If that fails on the process stack, or if `value` asks for something that does not
    /// fit the state, the exception that returns has ended, and a HardFault begins in its place with `value` in LR. If it fails on the main
    /// stack, the processor locks up. A frame that does not fit `value` is found out only when it has been restored.
    pub(crate) fn exception_return<E: Environment>(
        &mut self,
        env: &mut E,
        value: u32,
    ) -> Result<(), Stop> {
        let returning = self.ipsr;
        let nested = self.active.count_ones() > 1;
        self.active &= !(1 << returning);
        if returning >= EXTERNAL && self.lines >> (returning - EXTERNAL) & 1 != 0 {
            self.pend(1 << returning);
        }
        let (thread, process) = match value {
            0xFFFF_FFF1 if nested => (false, false),
            0xFFFF_FFF9 if !nested => (true, false),
            0xFFFF_FFFD if !nested => (true, true),
            _ => return Err(Stop::Return(value)),
        };
        // An exception that would begin right after the return begins instead of it, and the frame stays where it is.
        if let Some(number) = self.next_exception() {
            return Err(Stop::Chain(number, value));
        }
        self.cost += FRAME_WORDS;
        // From here on the accesses are those of the program that goes on: without privilege, if it has none.
        self.ipsr = u8::from(!thread);
        let frame = self.sp[usize::from(process)];
        let mut word = [0; 8];
        for (i, w) in (0u32..).zip(word.iter_mut()) {
            match self.load(env, 4, frame.wrapping_add(4 * i)) {
                Ok(read) => *w = read,
                Err(Stop::Violation(v)) => return Err(Stop::Violation(v)),
                Err(_) if process => return Err(Stop::Return(value)),
                Err(_) => return Err(Stop::LostFrame),
            }
        }
        let [r0, r1, r2, r3, r12, lr, pc, psr] = word;
        // Without privilege, the number in the frame does not count (§B1.5.8).
        let number = if thread && self.npriv {
            0
        } else {
            (psr & 0x3F) as u8
        };
        self.low[..4].copy_from_slice(&[r0, r1, r2, r3]);
        self.low[12] = r12;
        self.lr = lr;
        self.spsel = process;
        self.sp[usize::from(process)] = frame.wrapping_add(0x20) | (psr >> 9 & 1) << 2;
        self.set_apsr(psr);
        self.thumb = psr >> 24 & 1 != 0;
        self.ipsr = number;
        // Bit 0 of the address has no meaning by the manual; processors ignore it, and programs leave it set.
        self.next = pc & !1;
        if (number == 0) != thread || !thread && self.active >> number & 1 == 0 {
            return Err(Stop::Frame(value));
        }
        self.event = true;
        if thread && self.scr & SLEEP_ON_EXIT != 0 {
            self.sleep = Sleep::Interrupt;
        }
        Ok(())
    }

    // ---- what an instruction causes ------------------------------------------------------------------------------------------------

    /// An instruction did not end as an ordinary one.
    pub(crate) fn stopped<E: Environment>(
        &mut self,
        env: &mut E,
        stop: Stop,
    ) -> Result<Step, ContractViolation> {
        let running = self.execution_priority();
        let (number, back) = match stop {
            Stop::Violation(v) => return Err(v),
            Stop::Breakpoint(number) if self.options.debugger => {
                self.pc = self.next;
                return Ok(Step::Halted(number as u8));
            }
            // SVC needs a priority of its own that is more urgent than what runs; otherwise it is a HardFault that goes on after it.
            Stop::SupervisorCall if self.priority_of(SV_CALL) < running => (SV_CALL, self.next),
            Stop::SupervisorCall => (HARD_FAULT, self.next),
            Stop::Chain(number, value) => {
                self.lr = value;
                return self.take(env, number);
            }
            // As Armv7-M defines it: the frame goes back to the stack, and the HardFault begins with the value in LR.
            Stop::Frame(value) if running >= 0 => {
                let word = self.push(self.next);
                for (i, value) in (0u32..).zip(word) {
                    let _ = self.store(env, 4, self.r(13).wrapping_add(4 * i), value);
                }
                self.lr = value;
                return self.take(env, HARD_FAULT);
            }
            Stop::LostFrame => {
                self.ipsr = HARD_FAULT;
                self.active |= 1 << HARD_FAULT;
                self.lock_up(-1);
                return Ok(Step::LockedUp);
            }
            Stop::Return(value) if running >= 0 => {
                self.lr = value;
                return self.take(env, HARD_FAULT);
            }
            _ => (HARD_FAULT, self.pc),
        };
        if number == HARD_FAULT && running < 0 {
            self.lock_up(running);
            return Ok(Step::LockedUp);
        }
        self.enter(env, number, back)
    }

    /// Nothing runs any more until a reset, or an NMI if the priority is that of a HardFault (§B1.5.15).
    fn lock_up(&mut self, priority: i8) {
        self.lockup = Some(priority);
        self.pc = LOCKUP_ADDRESS;
    }

    /// Whether the processor is locked up.
    #[must_use]
    pub fn locked_up(&self) -> bool {
        self.lockup.is_some()
    }
}

/// The numbers of the bits that are set.
fn numbers(mut set: u64) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let number = set.trailing_zeros() as u8;
        set &= set - 1;
        Some(number)
    })
}

#[cfg(test)]
mod tests;
