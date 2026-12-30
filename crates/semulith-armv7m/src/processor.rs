//! The registers, the memory accesses, and one step.

use crate::decode::{self, First, Table};
use crate::definition;
use crate::fpu::Unit;
use crate::numbers::Numbers;
use crate::protection::Protection;
use semulith_armv6m::system::SysTick;
use semulith_core::env::{
    request_checked, AccessWidth, BoundaryError, ContractViolation, Environment, Request, Response,
};

/// What the architecture leaves to the processor or to the chip around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// The CPUID register (§B3.2.3).
    pub cpuid: u32,
    /// The registers from ID_PFR0 at `0xE000_ED40` to ID_ISAR4 at `0xE000_ED70`, which say what the processor has (§B4.1).
    pub features: [u32; 13],
    /// How many external interrupts there are: 1 to 240.
    pub interrupts: u32,
    /// How many bits a priority has: 3 to 8.
    pub priority_bits: u32,
    /// How many regions the memory protection unit has; 0 if there is none.
    pub regions: u32,
    /// Whether the DSP extension is there: the GE flags and the instructions that use halfwords and bytes (§A1.3).
    pub dsp: bool,
    /// Whether the floating-point unit FPv4-SP is there, for numbers of single precision (§A2.5).
    pub float: bool,
    /// Whether every bit of the first megabyte of the SRAM and of the devices has an address of its own (Cortex-M4 manual, §3.7).
    pub bit_band: bool,
    /// The bits of the vector table's address that can be set.
    pub vector_mask: u32,
    /// The cycles of a pipeline refill after a branch: 1 to 3 (Cortex-M4 manual, table 3-1).
    pub refill: u32,
    /// The SysTick calibration register; its bit 31 says that there is no reference clock (§B3.3.6).
    pub calibration: u32,
    /// Whether a debugger is there that stops the processor at a BKPT.
    pub debugger: bool,
}

impl Options {
    /// Arm's Cortex-M4 without a floating-point unit, revision r0p1, with everything that a chip can order: 240 interrupts of 256
    /// priorities, 8 regions, and an address for every bit. The refill is the shortest.
    pub const CORTEX_M4: Self = Self {
        cpuid: 0x410F_C241,
        features: [
            0x0000_0030,
            0x0000_0200,
            0x0010_0000,
            0,
            0x0010_0030,
            0,
            0x0100_0000,
            0,
            0x0114_1110,
            0x0211_2000,
            0x2123_2231,
            0x0111_1131,
            0x0131_0132,
        ],
        interrupts: 240,
        priority_bits: 8,
        regions: 8,
        dsp: true,
        float: false,
        bit_band: true,
        vector_mask: 0xFFFF_FF80,
        refill: 1,
        calibration: 0,
        debugger: false,
    };

    /// The same processor with its floating-point unit, which Arm once called the Cortex-M4F.
    pub const CORTEX_M4F: Self = Self {
        float: true,
        ..Self::CORTEX_M4
    };
}

/// A fault that an instruction, or the beginning or end of an exception, runs into (§B1.5.14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// An instruction may not be fetched there.
    FetchProtected,
    /// Data may not be read or written there: the address.
    DataProtected(u32),
    /// The frame of an exception that begins may not be written.
    EntryProtected,
    /// The frame of an exception that ends may not be read.
    ReturnProtected,
    /// Nothing answered the fetch of an instruction.
    FetchBus,
    /// Nothing answered a read or a write: the address.
    DataBus(u32),
    /// Nothing answered when the frame was written.
    EntryBus,
    /// Nothing answered when the frame was read.
    ReturnBus,
    /// The floating-point registers of an interrupted program may not be written to their place.
    SaveProtected,
    /// Nothing answered when they were written.
    SaveBus,
    /// An instruction without a meaning.
    Undefined,
    /// An instruction without the Thumb bit, or with the state of an interrupted LDM that it is not.
    InvalidState,
    /// An exception ends with a value or a frame that does not fit.
    InvalidReturn,
    /// An instruction for a coprocessor that is not there.
    NoCoprocessor,
    /// An address that is not a multiple of the size, where it must be one.
    Unaligned,
    /// A division by zero, if CCR.DIV_0_TRP asks for a fault.
    DivideByZero,
}

/// Why an instruction did not end as an ordinary one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// An encoding without a meaning, or UDF.
    Undefined,
    /// An encoding or an operand for which the manual gives no meaning. It is treated as undefined.
    Unpredictable,
    /// Any other fault.
    Fault(Fault),
    /// SVC.
    SupervisorCall,
    /// BKPT with its number.
    Breakpoint(u32),
    /// The return from an exception failed before anything was restored: why, and the value that asked for the return.
    Return(Fault, u32),
    /// The frame was restored, but the exception number in it does not fit the value that asked for the return.
    Frame(u32),
    /// An exception ended and another begins at once: its number, and the value that asked for the return (tail-chaining, §B1.5.12).
    Chain(u8, u32),
    /// The floating-point registers that wait could not be saved, and this exception begins instead of the instruction. Without a number, none
    /// may begin, and the processor locks up.
    Instead(Option<u8>),
    /// The environment broke its contract.
    Violation(ContractViolation),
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
    /// An instruction ran to its end, or was left out because the condition of its IT block does not hold.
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

/// The state of an Armv7-M processor.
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
    /// Something was saturated. Only a program clears it.
    pub(crate) q: bool,
    /// The four GE flags of the DSP extension.
    pub(crate) ge: u8,
    /// The Thumb bit; an instruction that runs without it is a fault.
    pub(crate) thumb: bool,
    /// ITSTATE (§A7.3.3): the condition of the next instruction in its upper four bits, and in the lower ones how many follow.
    pub(crate) it: u8,
    /// ITSTATE after this instruction.
    pub(crate) next_it: u8,
    /// The number of the exception that runs; 0 in Thread mode.
    pub(crate) ipsr: u16,
    pub(crate) primask: bool,
    pub(crate) faultmask: bool,
    pub(crate) basepri: u8,
    pub(crate) npriv: bool,
    pub(crate) spsel: bool,
    /// The exceptions that have begun and not ended.
    pub(crate) active: Numbers,
    pub(crate) pending: Numbers,
    /// The exceptions that may begin when they are pending.
    pub(crate) enabled: Numbers,
    /// The levels of the external interrupts, by exception number.
    pub(crate) lines: Numbers,
    /// The level of the non-maskable interrupt.
    pub(crate) nmi: bool,
    /// The priorities by exception number; those of 1 to 3 are fixed and not here.
    pub(crate) priority: [u8; 256],
    /// AIRCR.PRIGROUP.
    pub(crate) grouping: u32,
    /// The address of the vector table.
    pub(crate) vectors: u32,
    /// The System Control Register's bits 4, 2 and 1.
    pub(crate) scr: u32,
    /// The Configuration and Control Register.
    pub(crate) ccr: u32,
    /// The Configurable Fault Status Register.
    pub(crate) faults: u32,
    /// The HardFault Status Register.
    pub(crate) hard: u32,
    /// The Debug Fault Status Register.
    pub(crate) debug: u32,
    /// The Debug Exception and Monitor Control Register's bits 24 and 16.
    pub(crate) monitor: u32,
    /// The address of the last data fault: one register that is seen as MMFAR and as BFAR.
    pub(crate) fault_address: u32,
    /// The Auxiliary Control Register, which changes nothing here.
    pub(crate) auxiliary: u32,
    pub(crate) timer: SysTick,
    pub(crate) float: Unit,
    pub(crate) protection: Protection,
    /// A load-exclusive was made, and since then no store-exclusive and no exception.
    pub(crate) exclusive: bool,
    /// The event register (§B1.5.18).
    pub(crate) event: bool,
    pub(crate) sleep: Sleep,
    /// The priority at which the processor is locked up.
    pub(crate) lockup: Option<i16>,
    /// A program asked for a reset with AIRCR.
    pub(crate) reset_requested: bool,
    /// SEV was executed; the chip tells the other processors.
    pub(crate) event_sent: bool,
    /// How many instructions were UNPREDICTABLE.
    pub(crate) unpredictable: u64,
    /// The cycles of the step.
    pub(crate) cost: u32,
    /// The cycles since reset.
    pub(crate) cycles: u64,
    table: &'static Table,
}

/// CCR.UNALIGN_TRP: an address that is not a multiple of the size is always a fault.
const TRAP_UNALIGNED: u32 = 1 << 3;
/// CCR.DIV_0_TRP.
const TRAP_DIVISION: u32 = 1 << 4;
/// CCR.BFHFNMIGN: a program of priority −1 or −2 goes on after an access that nothing answered.
const IGNORE_BUS: u32 = 1 << 8;
/// CCR.STKALIGN: the stack is aligned to 8 bytes at an exception.
pub(crate) const ALIGN_STACK: u32 = 1 << 9;

impl Processor {
    /// A processor that has not been reset: call [`Processor::reset`] before the first step.
    ///
    /// # Panics
    /// If the architecture does not allow the options.
    #[must_use]
    pub fn new(options: Options) -> Self {
        assert!(
            (1..=240).contains(&options.interrupts)
                && (3..=8).contains(&options.priority_bits)
                && options.regions <= 16,
            "an Armv7-M processor has 1 to 240 interrupts here, 3 to 8 bits of priority and up to 16 regions"
        );
        Self {
            options,
            low: [0; 13],
            sp: [0; 2],
            lr: 0xFFFF_FFFF,
            pc: 0,
            next: 0,
            n: false,
            z: false,
            c: false,
            v: false,
            q: false,
            ge: 0,
            thumb: true,
            it: 0,
            next_it: 0,
            ipsr: 0,
            primask: false,
            faultmask: false,
            basepri: 0,
            npriv: false,
            spsel: false,
            active: Numbers::default(),
            pending: Numbers::default(),
            enabled: crate::exceptions::ALWAYS,
            lines: Numbers::default(),
            nmi: false,
            priority: [0; 256],
            grouping: 0,
            vectors: 0,
            scr: 0,
            ccr: ALIGN_STACK,
            faults: 0,
            hard: 0,
            debug: 0,
            monitor: 0,
            fault_address: 0,
            auxiliary: 0,
            timer: SysTick::default(),
            float: Unit::new(options.float),
            protection: Protection::default(),
            exclusive: false,
            event: false,
            sleep: Sleep::Awake,
            lockup: None,
            reset_requested: false,
            event_sent: false,
            unpredictable: 0,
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

    /// Register `n` becomes `value`; the stack pointer's lowest two bits are always 0 (§B1.4.7). A write to 15 is a branch and has its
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

    /// Whether a condition holds (table A7-1).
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

    /// Whether this instruction depends on an IT before it.
    #[inline]
    pub(crate) fn inside_it(&self) -> bool {
        self.it & 0xF != 0
    }

    /// Whether another one after it does so too.
    #[inline]
    pub(crate) fn mid_it(&self) -> bool {
        self.it & 7 != 0
    }

    /// IT: the condition and the mask from its lower eight bits (§A7.7.38).
    #[inline]
    pub(crate) fn start_it(&mut self, state: u32) {
        self.next_it = state as u8;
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

    /// `BXWritePC`, and `LoadWritePC`, which is the same: in an exception's program a value from 0xF000_0000 up is no address but the wish
    /// to return.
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

    /// What an instruction for coprocessor `number` causes that has no row of its own. The floating-point unit is the coprocessors 10 and 11;
    /// there are no others. Only a program that may use it learns that it does not know the instruction (§A5.3.18).
    #[inline]
    pub(crate) fn coprocessor(&self, number: u32) -> Stop {
        if !matches!(number, 10 | 11) {
            return Stop::Fault(Fault::NoCoprocessor);
        }
        self.may_use_float().err().unwrap_or(Stop::Undefined)
    }

    /// Whether a division by `b` is a fault.
    #[inline]
    fn may_divide(&self, b: u32) -> Result<(), Stop> {
        if b == 0 && self.ccr & TRAP_DIVISION != 0 {
            return Err(Stop::Fault(Fault::DivideByZero));
        }
        Ok(())
    }

    /// UDIV. Without a fault, a division by zero gives 0.
    #[inline]
    pub(crate) fn divide(&self, a: u32, b: u32) -> Result<u32, Stop> {
        self.may_divide(b)?;
        Ok(a.checked_div(b).unwrap_or(0))
    }

    /// SDIV: towards zero. The lowest number divided by −1 stays what it is.
    #[inline]
    pub(crate) fn divide_signed(&self, a: u32, b: u32) -> Result<u32, Stop> {
        self.may_divide(b)?;
        if b == 0 {
            return Ok(0);
        }
        Ok((a as i32).wrapping_div(b as i32) as u32)
    }

    /// Read 1, 2 or 4 bytes at any address (`MemU`).
    #[inline]
    pub(crate) fn load<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
    ) -> Result<u32, Stop> {
        self.load_as(env, bytes, addr, self.privileged())
    }

    /// The same with the rights of a program that has no privilege.
    pub(crate) fn load_user<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
    ) -> Result<u32, Stop> {
        self.load_as(env, bytes, addr, false)
    }

    #[inline]
    fn load_as<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        privileged: bool,
    ) -> Result<u32, Stop> {
        if addr & (bytes - 1) == 0 {
            return self.load_whole(env, bytes, addr, privileged);
        }
        let (mut value, mut done) = (0, 0);
        for part in self.parts(bytes, addr)? {
            let read = self.load_whole(env, part, addr.wrapping_add(done), privileged)?;
            value |= read << (8 * done);
            done += part;
        }
        Ok(value)
    }

    /// The sizes of the accesses that an access to an address between two units is made of: a byte, a halfword and a byte, or two of the
    /// same size (Cortex-M4 manual, §3.3.3). Each one after the first takes a cycle more.
    fn parts(&mut self, bytes: u32, addr: u32) -> Result<impl Iterator<Item = u32>, Stop> {
        if self.ccr & TRAP_UNALIGNED != 0 {
            return Err(Stop::Fault(Fault::Unaligned));
        }
        // The registers of the processor cannot be read or written so (§3.4.3 there).
        if is_private(addr) || is_private(addr.wrapping_add(bytes - 1)) {
            return Err(Stop::Unpredictable);
        }
        let parts = match (bytes, addr & 1) {
            (2, _) => [1, 1, 0],
            (_, 0) => [2, 2, 0],
            _ => [1, 2, 1],
        };
        self.cost += if parts[2] == 0 { 1 } else { 2 };
        Ok(parts.into_iter().filter(|&part| part != 0))
    }

    /// Read at an address that is a multiple of the size.
    #[inline]
    fn load_whole<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        privileged: bool,
    ) -> Result<u32, Stop> {
        let result = self.read_as(env, bytes, addr, privileged);
        self.tolerated(result)
    }

    /// If a program of priority −1 or −2 has asked for it, an access that nothing answers is only noted, and a read gives 0.
    #[inline]
    fn tolerated(&mut self, result: Result<u32, Stop>) -> Result<u32, Stop> {
        match result {
            Err(Stop::Fault(fault @ Fault::DataBus(_)))
                if self.ccr & IGNORE_BUS != 0 && self.execution_priority() < 0 =>
            {
                self.note(fault);
                Ok(0)
            }
            other => other,
        }
    }

    /// Write the lowest 1, 2 or 4 bytes of `value` at any address (`MemU`).
    #[inline]
    pub(crate) fn store<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
    ) -> Result<(), Stop> {
        self.store_as(env, bytes, addr, value, self.privileged())
    }

    /// The same with the rights of a program that has no privilege.
    pub(crate) fn store_user<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
    ) -> Result<(), Stop> {
        self.store_as(env, bytes, addr, value, false)
    }

    #[inline]
    fn store_as<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
        privileged: bool,
    ) -> Result<(), Stop> {
        if addr & (bytes - 1) == 0 {
            return self.store_whole(env, bytes, addr, value, privileged);
        }
        let mut done = 0;
        for part in self.parts(bytes, addr)? {
            let piece = value >> (8 * done) & (u32::MAX >> (32 - 8 * part));
            self.store_whole(env, part, addr.wrapping_add(done), piece, privileged)?;
            done += part;
        }
        Ok(())
    }

    #[inline]
    fn store_whole<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
        privileged: bool,
    ) -> Result<(), Stop> {
        let result = self.write_as(env, bytes, addr, value, privileged);
        self.tolerated(result.map(|()| 0)).map(|_| ())
    }

    /// Read a unit that must be aligned (`MemA`).
    #[inline]
    pub(crate) fn load_aligned<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
    ) -> Result<u32, Stop> {
        aligned(bytes, addr)?;
        self.load_whole(env, bytes, addr, self.privileged())
    }

    /// Write a unit that must be aligned (`MemA`).
    #[inline]
    pub(crate) fn store_aligned<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
    ) -> Result<(), Stop> {
        aligned(bytes, addr)?;
        self.store_whole(env, bytes, addr, value, self.privileged())
    }

    /// Read a word for each register of the list, the lowest register from the lowest address.
    pub(crate) fn load_list<E: Environment>(
        &mut self,
        env: &mut E,
        list: u32,
        addr: u32,
    ) -> Result<[u32; 15], Stop> {
        let (mut values, mut at) = ([0; 15], addr);
        for (i, value) in values.iter_mut().enumerate() {
            if list >> i & 1 != 0 {
                *value = self.load_aligned(env, 4, at)?;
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
        for n in 0..15 {
            if list >> n & 1 != 0 {
                self.store_aligned(env, 4, at, self.r(n))?;
                at = at.wrapping_add(4);
            }
        }
        Ok(())
    }

    /// The registers of the list get their values.
    pub(crate) fn set_list(&mut self, list: u32, values: &[u32; 15]) {
        for (n, &value) in (0..).zip(values) {
            if list >> n & 1 != 0 {
                self.set_r(n, value);
            }
        }
    }

    /// LDREX and its like. The processor remembers that it was made, not where. The manual allows this: a store-exclusive then fits every
    /// load-exclusive before it, as if the "Exclusives reservation granule" were the whole memory (§A3.4.1).
    pub(crate) fn load_exclusive<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
    ) -> Result<u32, Stop> {
        let value = self.load_aligned(env, bytes, addr)?;
        self.exclusive = true;
        Ok(value)
    }

    /// STREX and its like: 0 if it wrote, and 1 if nothing was written because no load-exclusive came before it.
    pub(crate) fn store_exclusive<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
    ) -> Result<u32, Stop> {
        aligned(bytes, addr)?;
        if !std::mem::take(&mut self.exclusive) {
            // The rights are asked for all the same (`ExclusiveMonitorsPass`, §B2.3.7).
            self.may(addr, true, self.privileged())?;
            return Ok(1);
        }
        self.store_aligned(env, bytes, addr, value)?;
        Ok(0)
    }

    /// CLREX.
    pub(crate) fn clear_exclusive(&mut self) {
        self.exclusive = false;
    }

    // ---- memory ------------------------------------------------------------------------------------------------------------

    /// Whether the rights allow an access that is no fetch.
    #[inline]
    fn may(&self, addr: u32, write: bool, privileged: bool) -> Result<(), Stop> {
        if is_private(addr) || self.allowed(addr, write, false, privileged) {
            return Ok(());
        }
        Err(Stop::Fault(Fault::DataProtected(addr)))
    }

    /// Read with these rights.
    #[inline]
    pub(crate) fn read_as<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        privileged: bool,
    ) -> Result<u32, Stop> {
        self.may(addr, false, privileged)?;
        if is_private(addr) {
            return self.private_load(bytes, addr, privileged);
        }
        if let Some((byte, bit)) = self.bit_at(addr) {
            return Ok(Self::read(env, 1, byte)? >> bit & 1);
        }
        Self::read(env, bytes, addr)
    }

    /// Write with these rights.
    #[inline]
    pub(crate) fn write_as<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
        privileged: bool,
    ) -> Result<(), Stop> {
        self.may(addr, true, privileged)?;
        self.put(env, bytes, addr, value, privileged)
    }

    /// Write to an address that has been allowed.
    #[inline]
    pub(crate) fn put<E: Environment>(
        &mut self,
        env: &mut E,
        bytes: u32,
        addr: u32,
        value: u32,
        privileged: bool,
    ) -> Result<(), Stop> {
        if is_private(addr) {
            return self.private_store(bytes, addr, value, privileged);
        }
        if let Some((byte, bit)) = self.bit_at(addr) {
            let old = Self::read(env, 1, byte)?;
            return Self::write(env, 1, byte, old & !(1 << bit) | (value & 1) << bit);
        }
        Self::write(env, bytes, addr, value)
    }

    /// The byte and the bit that an address stands for, if it lies in one of the two regions made for that (Cortex-M4 manual, §3.7).
    #[inline]
    fn bit_at(&self, addr: u32) -> Option<(u32, u32)> {
        let is_there = self.options.bit_band && matches!(addr >> 25, 0x11 | 0x21);
        is_there.then_some((addr & 0xF000_0000 | addr >> 5 & 0xF_FFFF, addr >> 2 & 7))
    }

    /// A read that has been allowed.
    #[inline]
    pub(crate) fn read<E: Environment>(env: &mut E, bytes: u32, addr: u32) -> Result<u32, Stop> {
        let request = Request::Load {
            width: width(bytes),
            addr: u64::from(addr),
        };
        match request_checked(env, request).map_err(|e| unanswered(e, Fault::DataBus(addr)))? {
            Response::Load(value) => Ok(value as u32),
            _ => unreachable!("request_checked compares the kinds"),
        }
    }

    /// A write that has been allowed.
    #[inline]
    fn write<E: Environment>(env: &mut E, bytes: u32, addr: u32, value: u32) -> Result<(), Stop> {
        let request = Request::Store {
            width: width(bytes),
            addr: u64::from(addr),
            data: u64::from(value),
        };
        request_checked(env, request).map_err(|e| unanswered(e, Fault::DataBus(addr)))?;
        Ok(())
    }

    #[inline]
    fn fetch<E: Environment>(&mut self, env: &mut E, addr: u32) -> Result<u32, Stop> {
        if !self.allowed(addr, false, true, self.privileged()) {
            return Err(Stop::Fault(Fault::FetchProtected));
        }
        let request = Request::FetchParcel {
            addr: u64::from(addr),
        };
        match request_checked(env, request).map_err(|e| unanswered(e, Fault::FetchBus))? {
            Response::FetchParcel(value) => Ok(u32::from(value)),
            _ => unreachable!("request_checked compares the kinds"),
        }
    }

    // ---- one step ----------------------------------------------------------------------------------------------------------

    fn instruction<E: Environment>(&mut self, env: &mut E) -> Result<(), Stop> {
        self.next_it = 0;
        if !self.thumb {
            return Err(Stop::Fault(Fault::InvalidState));
        }
        let first = self.fetch(env, self.pc)?;
        let (row, op) = match self.table.first(first) {
            First::Narrow(row) => {
                self.next = self.pc.wrapping_add(2);
                (row, first)
            }
            First::Wide(list) => {
                let op = first << 16 | self.fetch(env, self.pc.wrapping_add(2))?;
                self.next = self.pc.wrapping_add(4);
                (self.table.wide(list, op), op)
            }
        };
        if self.it != 0 && !self.runs_in_it(op)? {
            return Ok(());
        }
        definition::execute(self, env, row, op)
    }

    /// Whether an instruction runs that has an ITSTATE. One whose condition does not hold does nothing, also if it has no meaning
    /// (§A7.3.2); only BKPT asks for no condition.
    fn runs_in_it(&mut self, op: u32) -> Result<bool, Stop> {
        if !self.inside_it() {
            // This is no IT block, but a register number: the place at which an LDM or STM was interrupted (table B1-2). Here none ever
            // is, so only a program can have made such a frame. The instruction then begins from its first register.
            let is_multiple = matches!(op >> 25, 0b111_0100) && op >> 22 & 1 == 0
                || matches!(op >> 12, 0xC)
                || matches!(op >> 9, 0b101_1010 | 0b101_1110)
                // VLDM and VSTM: the lower and the higher addresses.
                || matches!(op >> 23, 0b1_1101_1001) && op >> 9 & 7 == 0b101
                || matches!(op >> 21, 0b111_0110_1001 | 0b111_0110_1011) && op >> 9 & 7 == 0b101;
            if !is_multiple {
                return Err(Stop::Fault(Fault::InvalidState));
            }
            self.it = 0;
            return Ok(true);
        }
        if self.mid_it() {
            self.next_it = self.it & 0xE0 | self.it << 1 & 0x1F;
        }
        Ok(self.condition(u32::from(self.it >> 4)) || op >> 8 == 0xBE)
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

    /// The same step, but no time goes on. A chip on which some accesses take longer than others says with [`Processor::pass`] how long it
    /// took.
    ///
    /// # Errors
    /// As [`Processor::step`].
    pub fn act<E: Environment>(&mut self, env: &mut E) -> Result<Step, ContractViolation> {
        self.cost = 1;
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
                (self.pc, self.it) = (self.next, self.next_it);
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
            | u32::from(self.q) << 27
            | u32::from(self.ge) << 16
    }

    /// N, Z, C, V and Q from the word's highest bits.
    pub(crate) fn set_flags(&mut self, value: u32) {
        self.n = value >> 31 & 1 != 0;
        self.z = value >> 30 & 1 != 0;
        self.c = value >> 29 & 1 != 0;
        self.v = value >> 28 & 1 != 0;
        self.q = value >> 27 & 1 != 0;
    }

    /// The whole Program Status Register: flags, state of the IT block, Thumb bit, number of the exception.
    #[must_use]
    pub fn xpsr(&self) -> u32 {
        let it = u32::from(self.it);
        self.apsr()
            | (it & 3) << 25
            | (it >> 2) << 10
            | u32::from(self.thumb) << 24
            | u32::from(self.ipsr)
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

    /// The exceptions that wait.
    #[must_use]
    pub fn pending(&self) -> Numbers {
        self.pending
    }

    /// What the faults were, until a program clears it: the Configurable Fault Status Register, whose three parts are for the protection unit,
    /// the bus and the instructions.
    #[must_use]
    pub fn faults(&self) -> u32 {
        self.faults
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

    /// How many instructions since reset had no meaning by the manual, which calls them UNPREDICTABLE. Here they are undefined
    /// instructions; another processor may do something else.
    #[must_use]
    pub fn unpredictable(&self) -> u64 {
        self.unpredictable
    }

    /// Whether the program has asked for a reset of the system (AIRCR.SYSRESETREQ).
    #[must_use]
    pub fn reset_requested(&self) -> bool {
        self.reset_requested
    }
}

/// Whether an address belongs to the processor's own registers, the Private Peripheral Bus (§B3.1.1).
#[inline]
pub(crate) fn is_private(addr: u32) -> bool {
    addr >> 20 == 0xE00
}

#[inline]
fn aligned(bytes: u32, addr: u32) -> Result<(), Stop> {
    if addr & (bytes - 1) != 0 {
        return Err(Stop::Fault(Fault::Unaligned));
    }
    Ok(())
}

fn unanswered(error: BoundaryError, fault: Fault) -> Stop {
    match error {
        BoundaryError::Target(_) => Stop::Fault(fault),
        BoundaryError::Violation(v) => Stop::Violation(v),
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
