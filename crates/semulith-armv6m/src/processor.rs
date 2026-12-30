//! The registers, the memory accesses, and one step.

use crate::decode::{self, Table};
use crate::definition;
use crate::protection::Protection;
use crate::system::SysTick;
use semulith_core::env::{
    request_checked, AccessWidth, BoundaryError, ContractViolation, Environment, Request, Response,
};

/// What the architecture leaves to the processor or to the chip around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// The CPUID register (§B3.2.3).
    pub cpuid: u32,
    /// How many external interrupts there are: up to 32.
    pub interrupts: u32,
    /// How many regions the memory protection unit has; 0 if there is none.
    pub regions: u32,
    /// The bits of the vector table's address that can be set; 0 if the table stays at address 0.
    pub vector_mask: u32,
    /// Whether programs can run without privilege (§B1.4.4).
    pub unprivileged: bool,
    /// Whether the registers of the Debug Extension that a program can see are there (ICSR's fields 23, 22 and 8 to 0).
    pub debug: bool,
    /// The cycles of a multiplication: 1 or 32 (Cortex-M0+ manual, table 3-1).
    pub multiplier: u32,
    /// Whether there is a SysTick timer.
    pub timer: bool,
    /// The SysTick calibration register; its bit 31 says that there is no reference clock (§B3.3.6).
    pub calibration: u32,
    /// Whether a debugger is there that stops the processor at a BKPT. Without one, BKPT is a HardFault.
    pub debugger: bool,
}

/// Why an instruction did not end as an ordinary one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// An encoding without a meaning, or UDF.
    Undefined,
    /// An encoding or an operand for which the manual gives no meaning. It is treated as undefined.
    Unpredictable,
    /// SVC.
    SupervisorCall,
    /// BKPT with its number.
    Breakpoint(u32),
    /// A memory access that failed or is not allowed.
    Fault,
    /// The return from an exception failed before anything was restored: the frame could not be read from the process stack, or the value
    /// that asked for the return does not fit.
    Return(u32),
    /// The frame was restored, but the exception number in it does not fit the value that asked for the return.
    Frame(u32),
    /// An exception ended and another begins at once: its number, and the value that asked for the return (tail-chaining, §B1.5.12).
    Chain(u8, u32),
    /// The frame of the return from an exception could not be read from the main stack: nothing runs any more (§B1.5.8).
    LostFrame,
    /// The environment broke its contract.
    Violation(ContractViolation),
}

impl From<BoundaryError> for Stop {
    fn from(e: BoundaryError) -> Self {
        match e {
            BoundaryError::Target(_) => Self::Fault,
            BoundaryError::Violation(v) => Self::Violation(v),
        }
    }
}

/// What a processor that does not run waits for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sleep {
    /// It runs.
    #[default]
    Awake,
    /// WFE: the next event.
    Event,
    /// WFI, or sleep on exit: the next interrupt.
    Interrupt,
}

/// What a step was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// An instruction ran to its end.
    Instruction,
    /// An exception began: its number. An instruction that caused it did not end.
    Exception(u8),
    /// The processor sleeps.
    Asleep,
    /// The processor is locked up (§B1.5.15).
    LockedUp,
    /// A debugger has stopped the processor at a BKPT: its number. The next step runs what follows it.
    Halted(u8),
}

/// The state of an Armv6-M processor.
#[derive(Clone, Debug)]
pub struct Processor {
    /// What this processor is.
    pub options: Options,
    /// R0 to R12.
    pub(crate) low: [u32; 13],
    /// The main and the process stack pointer.
    pub(crate) sp: [u32; 2],
    pub(crate) lr: u32,
    /// The address of the instruction that runs, or of the next one between two steps.
    pub(crate) pc: u32,
    /// Where the program goes on.
    pub(crate) next: u32,
    pub(crate) n: bool,
    pub(crate) z: bool,
    pub(crate) c: bool,
    pub(crate) v: bool,
    /// The Thumb bit; an instruction that runs without it is a HardFault.
    pub(crate) thumb: bool,
    /// The number of the exception that runs; 0 in Thread mode.
    pub(crate) ipsr: u8,
    pub(crate) primask: bool,
    pub(crate) npriv: bool,
    pub(crate) spsel: bool,
    /// Bit n: exception n is active.
    pub(crate) active: u64,
    /// Bit n: exception n is pending.
    pub(crate) pending: u64,
    /// The levels of the external interrupts.
    pub(crate) lines: u32,
    /// The level of the non-maskable interrupt.
    pub(crate) nmi: bool,
    /// The external interrupts that are switched on.
    pub(crate) enabled: u32,
    /// The priorities, 0 to 3, of exceptions 11, 14, 15 and the external ones, by exception number.
    pub(crate) priority: [u8; 48],
    /// The address of the vector table.
    pub(crate) vectors: u32,
    /// The System Control Register's bits 4, 2 and 1.
    pub(crate) scr: u32,
    pub(crate) timer: SysTick,
    pub(crate) protection: Protection,
    /// The event register (§B1.5.18).
    pub(crate) event: bool,
    pub(crate) sleep: Sleep,
    /// The priority at which the processor is locked up.
    pub(crate) lockup: Option<i8>,
    /// A program asked for a reset with AIRCR.
    pub(crate) reset_requested: bool,
    /// SEV was executed; the chip tells the other processors.
    pub(crate) event_sent: bool,
    /// The cycles of the step.
    pub(crate) cost: u32,
    /// The cycles since reset.
    pub(crate) cycles: u64,
    table: &'static Table,
}

impl Processor {
    /// A processor that has not been reset: call [`Processor::reset`] before the first step.
    #[must_use]
    pub fn new(options: Options) -> Self {
        assert!(
            options.interrupts <= 32 && options.regions <= 16,
            "the architecture has up to 32 interrupts and 16 regions"
        );
        Self {
            options,
            low: [0; 13],
            sp: [0; 2],
            lr: 0,
            pc: 0,
            next: 0,
            n: false,
            z: false,
            c: false,
            v: false,
            thumb: true,
            ipsr: 0,
            primask: false,
            npriv: false,
            spsel: false,
            active: 0,
            pending: 0,
            lines: 0,
            nmi: false,
            enabled: 0,
            priority: [0; 48],
            vectors: 0,
            scr: 0,
            timer: SysTick::default(),
            protection: Protection::default(),
            event: false,
            sleep: Sleep::Awake,
            lockup: None,
            reset_requested: false,
            event_sent: false,
            cost: 0,
            cycles: 0,
            table: decode::table(),
        }
    }

    // ---- what the generated instructions use ------------------------------------------------------------------------------

    /// Register `n`; 13 is the stack pointer in use, 15 the address of this instruction plus 4.
    #[inline]
    #[must_use]
    pub fn r(&self, n: u32) -> u32 {
        match n {
            0..=12 => self.low[n as usize],
            13 => self.sp[usize::from(self.spsel)],
            14 => self.lr,
            _ => self.pc.wrapping_add(4),
        }
    }

    /// Register `n` becomes `value`; the stack pointer's lowest two bits are always 0 (§A5.1.3). A write to 15 is a branch and has its
    /// own functions.
    #[inline]
    pub fn set_r(&mut self, n: u32, value: u32) {
        match n {
            0..=12 => self.low[n as usize] = value,
            13 => self.sp[usize::from(self.spsel)] = value & !3,
            14 => self.lr = value,
            _ => unreachable!("the definition writes R15 with a branch only"),
        }
    }

    /// Whether a condition holds (table A6-1).
    #[inline]
    pub(crate) fn condition(&self, cond: u32) -> bool {
        let base = match cond >> 1 {
            0 => self.z,
            1 => self.c,
            2 => self.n,
            3 => self.v,
            4 => self.c && !self.z,
            5 => self.n == self.v,
            6 => self.n == self.v && !self.z,
            _ => return true,
        };
        base != (cond & 1 != 0)
    }

    /// `BranchWritePC` (§A2.3.1).
    #[inline]
    pub(crate) fn branch(&mut self, target: u32) {
        self.next = target & !1;
    }

    /// `BLXWritePC`: bit 0 of the target says whether Thumb instructions stand there, and here nothing else can run.
    #[inline]
    pub(crate) fn branch_link_exchange(&mut self, target: u32) {
        self.thumb = target & 1 != 0;
        self.next = target & !1;
    }

    /// `BXWritePC`: in an exception's program a value from 0xF000_0000 up is no address but the wish to return.
    #[inline]
    pub(crate) fn branch_exchange<E: Environment>(
        &mut self,
        env: &mut E,
        target: u32,
    ) -> Result<(), Stop> {
        if self.handler() && target >> 28 == 0xF {
            return self.exception_return(env, target);
        }
        self.branch_link_exchange(target);
        Ok(())
    }

    /// Read 1, 2 or 4 bytes.
    #[inline]
    pub(crate) fn load<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
    ) -> Result<u32, Stop> {
        if addr & (bytes - 1) != 0 {
            return Err(Stop::Fault);
        }
        if addr >> 20 == 0xE00 {
            return self.private_load(bytes, addr);
        }
        if !self.allowed(addr, false, false) {
            return Err(Stop::Fault);
        }
        Self::read(env, bytes, addr)
    }

    /// Write the lowest 1, 2 or 4 bytes of `value`.
    #[inline]
    pub(crate) fn store<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
    ) -> Result<(), Stop> {
        if addr & (bytes - 1) != 0 {
            return Err(Stop::Fault);
        }
        if addr >> 20 == 0xE00 {
            return self.private_store(bytes, addr, value);
        }
        if !self.allowed(addr, true, false) {
            return Err(Stop::Fault);
        }
        let request = Request::Store {
            width: width(bytes),
            addr: u64::from(addr),
            data: u64::from(value),
        };
        request_checked(env, request)?;
        Ok(())
    }

    /// Read a word for each register of the list, the lowest register from the lowest address.
    pub(crate) fn load_list<E: Environment>(
        &mut self,
        env: &mut E,
        list: u32,
        addr: u32,
    ) -> Result<[u32; 8], Stop> {
        let (mut values, mut at) = ([0; 8], addr);
        for (i, value) in values.iter_mut().enumerate() {
            if list >> i & 1 != 0 {
                *value = self.load(env, 4, at)?;
                at = at.wrapping_add(4);
            }
        }
        Ok(values)
    }

    /// Write the registers of the list, the lowest register to the lowest address.
    pub(crate) fn store_list<E: Environment>(
        &mut self,
        env: &mut E,
        list: u32,
        addr: u32,
    ) -> Result<(), Stop> {
        let mut at = addr;
        for i in 0..8 {
            if list >> i & 1 != 0 {
                self.store(env, 4, at, self.low[i])?;
                at = at.wrapping_add(4);
            }
        }
        Ok(())
    }

    /// The registers of the list get their values.
    pub(crate) fn set_list(&mut self, list: u32, values: &[u32; 8]) {
        for (i, &value) in values.iter().enumerate() {
            if list >> i & 1 != 0 {
                self.low[i] = value;
            }
        }
    }

    // ---- memory ------------------------------------------------------------------------------------------------------------

    /// A read that has been allowed.
    #[inline]
    pub(crate) fn read<E: Environment>(env: &mut E, bytes: u32, addr: u32) -> Result<u32, Stop> {
        match request_checked(
            env,
            Request::Load {
                width: width(bytes),
                addr: u64::from(addr),
            },
        )? {
            Response::Load(value) => Ok(value as u32),
            _ => unreachable!("request_checked compares the kinds"),
        }
    }

    #[inline]
    fn fetch<E: Environment>(&mut self, env: &mut E, addr: u32) -> Result<u32, Stop> {
        if !self.allowed(addr, false, true) {
            return Err(Stop::Fault);
        }
        match request_checked(
            env,
            Request::FetchParcel {
                addr: u64::from(addr),
            },
        )? {
            Response::FetchParcel(value) => Ok(u32::from(value)),
            _ => unreachable!("request_checked compares the kinds"),
        }
    }

    // ---- one step ----------------------------------------------------------------------------------------------------------

    fn instruction<E: Environment>(&mut self, env: &mut E) -> Result<(), Stop> {
        if !self.thumb {
            return Err(Stop::Undefined);
        }
        let first = self.fetch(env, self.pc)?;
        let row = self.table[first as usize];
        if row != decode::WIDE {
            self.next = self.pc.wrapping_add(2);
            return definition::execute(self, env, row, first);
        }
        let op = first << 16 | self.fetch(env, self.pc.wrapping_add(2))?;
        self.next = self.pc.wrapping_add(4);
        definition::execute(self, env, decode::wide(op), op)
    }

    /// One step: an instruction, or the beginning of an exception that waits. Time goes on by [`Processor::cost`] cycles.
    ///
    /// # Errors
    /// The environment broke its contract. The processor's state then has no meaning.
    pub fn step<E: Environment>(&mut self, env: &mut E) -> Result<Step, ContractViolation> {
        let step = self.act(env)?;
        self.pass(self.cost.into());
        Ok(step)
    }

    /// The same step, but no time goes on. A chip on which some accesses take longer than others, or shorter, says with
    /// [`Processor::pass`] how long it took.
    ///
    /// # Errors
    /// As [`Processor::step`].
    pub fn act<E: Environment>(&mut self, env: &mut E) -> Result<Step, ContractViolation> {
        self.cost = 1;
        self.one(env)
    }

    fn one<E: Environment>(&mut self, env: &mut E) -> Result<Step, ContractViolation> {
        if self.waits() {
            if let Some(number) = self.next_exception() {
                self.cost = 0; // no instruction runs
                return self.enter(env, number, self.pc);
            }
        }
        if self.lockup.is_some() {
            return Ok(Step::LockedUp);
        }
        if !self.wakes() {
            return Ok(Step::Asleep);
        }
        match self.instruction(env) {
            Ok(()) => {
                self.pc = self.next;
                Ok(Step::Instruction)
            }
            Err(stop) => self.stopped(env, stop),
        }
    }

    // ---- what one can see from outside -------------------------------------------------------------------------------------

    /// The address of the next instruction.
    #[must_use]
    pub fn pc(&self) -> u32 {
        self.pc
    }

    /// The flags as the Application Program Status Register holds them.
    #[must_use]
    pub fn apsr(&self) -> u32 {
        u32::from(self.n) << 31
            | u32::from(self.z) << 30
            | u32::from(self.c) << 29
            | u32::from(self.v) << 28
    }

    pub(crate) fn set_apsr(&mut self, value: u32) {
        self.n = value >> 31 & 1 != 0;
        self.z = value >> 30 & 1 != 0;
        self.c = value >> 29 & 1 != 0;
        self.v = value >> 28 & 1 != 0;
    }

    /// The whole Program Status Register: flags, Thumb bit, number of the exception.
    #[must_use]
    pub fn xpsr(&self) -> u32 {
        self.apsr() | u32::from(self.thumb) << 24 | u32::from(self.ipsr)
    }

    /// The main and the process stack pointer.
    #[must_use]
    pub fn stacks(&self) -> [u32; 2] {
        self.sp
    }

    /// Whether an exception's program runs (Handler mode).
    #[inline]
    #[must_use]
    pub fn handler(&self) -> bool {
        self.ipsr != 0
    }

    /// Whether the program that runs has privilege.
    #[inline]
    #[must_use]
    pub fn privileged(&self) -> bool {
        self.handler() || !self.npriv
    }

    /// What the processor waits for.
    #[must_use]
    pub fn sleep(&self) -> Sleep {
        self.sleep
    }

    /// The cycles of the last step, if no memory makes it wait.
    #[must_use]
    pub fn cost(&self) -> u32 {
        self.cost
    }

    /// The cycles since reset.
    #[must_use]
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Whether the program has asked for a reset of the system (AIRCR.SYSRESETREQ).
    #[must_use]
    pub fn reset_requested(&self) -> bool {
        self.reset_requested
    }
}

#[inline]
fn width(bytes: u32) -> AccessWidth {
    match bytes {
        1 => AccessWidth::B,
        2 => AccessWidth::H,
        _ => AccessWidth::W,
    }
}

#[cfg(test)]
mod tests;
