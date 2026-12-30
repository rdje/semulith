//! The registers, the stack, interrupts, and one step.

use crate::decode::{self, Table};
use crate::definition;

/// The stack pointer and the status register have these addresses among the data.
const SPL: u16 = 0x5D;
const SPH: u16 = 0x5E;
const SREG: u16 = 0x5F;
/// The registers of the devices begin here among the data. IN, OUT and the instructions for single bits count from here.
pub const DEVICES: u16 = 0x20;

/// What the chip decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// How many words the program memory has: a power of two. The program counter has just as many bits as that needs.
    pub program_words: u32,
    /// Where the stack pointer stands after a reset.
    pub stack: u16,
    /// Whether a debugger is there. Without one, BREAK does nothing.
    pub debugger: bool,
}

/// What the processor asks of the chip around it.
pub trait Bus {
    /// The word of the program at this address, counted in words.
    fn fetch(&mut self, word: u16) -> u16;

    /// So many cycles of the instruction pass before its access to the data, which comes in the last one. It is told before each access,
    /// and the count is 0 if all of them have passed. What is left of the instruction passes after its step.
    fn pass(&mut self, _cycles: u32) {}

    /// The byte of the data at this address. The addresses of the registers, of the stack pointer and of the status register never come here.
    fn load(&mut self, address: u16) -> u8;

    /// Write a byte of the data.
    fn store(&mut self, address: u16, value: u8);

    /// SBI and CBI: change one bit of one of the first 32 registers of the devices. A chip in which they touch no other bit says so here.
    fn set_bit(&mut self, address: u16, bit: u8, value: bool) {
        let old = self.load(address);
        self.store(address, old & !(1 << bit) | u8::from(value) << bit);
    }

    /// LPM: a byte of the program memory. A chip with fuses that can be read this way says so here.
    fn program(&mut self, address: u16) -> u8 {
        self.fetch(address >> 1).to_le_bytes()[usize::from(address & 1)]
    }

    /// SPM: what it does and how many cycles longer than one it takes.
    fn store_program(&mut self, _address: u16, _value: u16) -> u32 {
        0
    }

    /// The word address for the most urgent interrupt that is enabled and waits. It is taken: a flag that ends with that is cleared.
    fn interrupt(&mut self) -> Option<u16> {
        None
    }

    /// SLEEP: whether the chip lets the processor sleep.
    fn sleep(&mut self) -> bool {
        true
    }

    /// WDR.
    fn watchdog_reset(&mut self) {}
}

/// What a step was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// An instruction.
    Instruction,
    /// An interrupt began, and the program goes on at this word.
    Interrupt(u16),
    /// The processor sleeps.
    Asleep,
    /// A debugger has the processor after a BREAK.
    Stopped,
    /// This word is no instruction. The manual does not say what it does, so the processor stands before it.
    Reserved(u16),
}

/// The processor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Processor {
    options: Options,
    registers: [u8; 32],
    sp: u16,
    /// The address of the next instruction, in words.
    pc: u32,
    /// While an instruction runs: the address of the word after it, or where it jumps.
    pub(crate) next: u32,
    pub(crate) c: bool,
    pub(crate) z: bool,
    pub(crate) n: bool,
    pub(crate) v: bool,
    pub(crate) s: bool,
    pub(crate) h: bool,
    pub(crate) t: bool,
    i: bool,
    /// One instruction more before an interrupt.
    hold: bool,
    asleep: bool,
    stopped: bool,
    /// The cycles of this step, and those that have passed before its accesses to the data.
    pub(crate) cost: u32,
    passed: u32,
    cycles: u64,
    /// How often an instruction had operands with which the manual calls its result undefined, as LD R26, X+ has.
    pub(crate) undefined_results: u64,
}

impl Processor {
    /// A processor after a reset. The manual says nothing of its 32 registers; they are 0 here.
    ///
    /// # Panics
    /// If the number of the program's words is no power of two, or more than 65,536.
    #[must_use]
    pub fn new(options: Options) -> Self {
        assert!(options.program_words.is_power_of_two() && options.program_words <= 1 << 16);
        Self {
            options,
            registers: [0; 32],
            sp: options.stack,
            pc: 0,
            next: 0,
            c: false,
            z: false,
            n: false,
            v: false,
            s: false,
            h: false,
            t: false,
            i: false,
            hold: false,
            asleep: false,
            stopped: false,
            cost: 0,
            passed: 0,
            cycles: 0,
            undefined_results: 0,
        }
    }

    /// A reset: the program begins at this word. The 32 registers and the time keep what they have.
    pub fn reset(&mut self, start: u16) {
        let kept = Self {
            registers: self.registers,
            cycles: self.cycles,
            undefined_results: self.undefined_results,
            ..Self::new(self.options)
        };
        *self = kept;
        self.pc = self.within(start.into());
    }

    /// One step: an instruction, the beginning of an interrupt, or a cycle in which nothing runs.
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> Step {
        (self.cost, self.passed) = (1, 0);
        let step = self.act(bus);
        self.cycles += u64::from(self.cost);
        step
    }

    fn act<B: Bus>(&mut self, bus: &mut B) -> Step {
        let held = std::mem::take(&mut self.hold);
        if self.stopped {
            return Step::Stopped;
        }
        if self.i && !held {
            if let Some(vector) = bus.interrupt() {
                // Four cycles, and four more to wake up (data sheet of the ATmega328P, §7.7.1).
                self.cost = if self.asleep { 8 } else { 4 };
                self.asleep = false;
                self.push_address(bus, self.pc);
                self.i = false;
                self.pc = self.within(vector.into());
                return Step::Interrupt(vector);
            }
        }
        if self.asleep {
            return Step::Asleep;
        }
        let table = decode::table();
        let word = bus.fetch(self.pc as u16);
        let row = table[usize::from(word)];
        if row == decode::NONE {
            return Step::Reserved(word);
        }
        self.next = self.within(self.pc + 1);
        let op = if decode::is_wide(table, word) {
            let second = bus.fetch(self.next as u16);
            self.next = self.within(self.next + 1);
            u32::from(word) << 16 | u32::from(second)
        } else {
            word.into()
        };
        definition::execute(self, bus, row, op);
        self.pc = self.next;
        Step::Instruction
    }

    /// The program counter has no more bits than the program memory needs.
    fn within(&self, address: u32) -> u32 {
        address & (self.options.program_words - 1)
    }

    // ---- for the owner ---------------------------------------------------------------------------------------------------

    /// The address of the next instruction, in words.
    #[must_use]
    pub fn pc(&self) -> u16 {
        self.pc as u16
    }

    /// Let the program go on at this word.
    pub fn set_pc(&mut self, word: u16) {
        self.pc = self.within(word.into());
    }

    /// The stack pointer.
    #[must_use]
    pub fn sp(&self) -> u16 {
        self.sp
    }

    /// The 32 registers.
    #[must_use]
    pub fn registers(&self) -> &[u8; 32] {
        &self.registers
    }

    /// The 32 registers, to be changed.
    pub fn registers_mut(&mut self) -> &mut [u8; 32] {
        &mut self.registers
    }

    /// The status register: C, Z, N, V, S, H, T and I from bit 0 up.
    #[must_use]
    pub fn sreg(&self) -> u8 {
        let bits = [
            self.c, self.z, self.n, self.v, self.s, self.h, self.t, self.i,
        ];
        bits.iter()
            .rev()
            .fold(0, |all, &bit| all << 1 | u8::from(bit))
    }

    /// Write the status register.
    pub fn set_sreg(&mut self, value: u8) {
        [
            self.c, self.z, self.n, self.v, self.s, self.h, self.t, self.i,
        ] = std::array::from_fn(|bit| value >> bit & 1 != 0);
    }

    /// Whether the processor sleeps.
    #[must_use]
    pub fn is_asleep(&self) -> bool {
        self.asleep
    }

    /// Let a processor go on that sleeps, without an interrupt.
    pub fn wake(&mut self) {
        self.asleep = false;
    }

    /// Let a processor go on that a debugger has.
    pub fn go_on(&mut self) {
        self.stopped = false;
    }

    /// The cycles of the last step.
    #[must_use]
    pub fn cost(&self) -> u32 {
        self.cost
    }

    /// Those of them that had passed before the accesses to the data, as [`Bus::pass`] was told.
    #[must_use]
    pub fn passed(&self) -> u32 {
        self.passed
    }

    /// All cycles so far.
    #[must_use]
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// How often an instruction had operands with which the manual calls its result undefined. The processor does what the
    /// manual has there, in its order, and a store takes the value of its register first.
    #[must_use]
    pub fn undefined_results(&self) -> u64 {
        self.undefined_results
    }

    // ---- for the instructions --------------------------------------------------------------------------------------------

    #[inline]
    pub(crate) fn r(&self, number: u32) -> u32 {
        self.registers[number as usize & 31].into()
    }

    #[inline]
    pub(crate) fn set_r(&mut self, number: u32, value: u32) {
        self.registers[number as usize & 31] = value as u8;
    }

    #[inline]
    pub(crate) fn pair(&self, number: u32) -> u32 {
        self.r(number + 1) << 8 | self.r(number)
    }

    #[inline]
    pub(crate) fn set_pair(&mut self, number: u32, value: u32) {
        self.set_r(number, value);
        self.set_r(number + 1, value >> 8);
    }

    #[inline]
    pub(crate) fn set_bit(&mut self, number: u32, bit: u32, value: u32) {
        let kept = self.r(number) & !(1 << bit);
        self.set_r(number, kept | value << bit);
    }

    #[inline]
    pub(crate) fn status(&self, bit: u32) -> bool {
        self.sreg() >> bit & 1 != 0
    }

    pub(crate) fn set_status(&mut self, bit: u32, value: u32) {
        let value = value != 0;
        *match bit {
            0 => &mut self.c,
            1 => &mut self.z,
            2 => &mut self.n,
            3 => &mut self.v,
            4 => &mut self.s,
            5 => &mut self.h,
            6 => &mut self.t,
            _ => {
                // The instruction after SEI comes before any interrupt, and so does one after RETI (data sheet of the ATmega328P, §7.7). It says
                // nothing of a write to the status register that sets I, so that one has no such delay here.
                self.hold = value;
                &mut self.i
            }
        } = value;
    }

    /// An access to the data comes in the last cycle of its instruction (data sheet of the ATmega328P, §8.3.1).
    fn reach<B: Bus>(&mut self, bus: &mut B) {
        bus.pass(self.cost - 1 - self.passed);
        self.passed = self.cost - 1;
    }

    pub(crate) fn load<B: Bus>(&mut self, bus: &mut B, address: u32) -> u32 {
        let address = address as u16;
        u32::from(match address {
            0..=31 => self.registers[usize::from(address)],
            SPL => self.sp.to_le_bytes()[0],
            SPH => self.sp.to_le_bytes()[1],
            SREG => self.sreg(),
            _ => {
                self.reach(bus);
                bus.load(address)
            }
        })
    }

    pub(crate) fn store<B: Bus>(&mut self, bus: &mut B, address: u32, value: u32) {
        let (address, value) = (address as u16, value as u8);
        match address {
            0..=31 => self.registers[usize::from(address)] = value,
            SPL => self.sp = self.sp & 0xFF00 | u16::from(value),
            SPH => self.sp = self.sp & 0x00FF | u16::from(value) << 8,
            SREG => self.set_sreg(value),
            _ => {
                self.reach(bus);
                bus.store(address, value);
            }
        }
    }

    pub(crate) fn set_io_bit<B: Bus>(&mut self, bus: &mut B, register: u32, bit: u32, value: u32) {
        self.reach(bus);
        bus.set_bit(DEVICES + register as u16, bit as u8, value != 0);
    }

    pub(crate) fn program<B: Bus>(&mut self, bus: &mut B, address: u32) -> u32 {
        bus.program(address as u16).into()
    }

    pub(crate) fn store_program<B: Bus>(&mut self, bus: &mut B, address: u32, value: u32) {
        self.cost += bus.store_program(address as u16, value as u16);
    }

    pub(crate) fn push<B: Bus>(&mut self, bus: &mut B, value: u32) {
        self.store(bus, self.sp.into(), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    pub(crate) fn pop<B: Bus>(&mut self, bus: &mut B) -> u32 {
        self.sp = self.sp.wrapping_add(1);
        self.load(bus, self.sp.into())
    }

    /// The lower byte goes first, to the higher address.
    pub(crate) fn push_address<B: Bus>(&mut self, bus: &mut B, address: u32) {
        self.push(bus, address);
        self.push(bus, address >> 8);
    }

    pub(crate) fn pop_address<B: Bus>(&mut self, bus: &mut B) -> u32 {
        let upper = self.pop(bus);
        upper << 8 | self.pop(bus)
    }

    #[inline]
    pub(crate) fn jump(&mut self, address: u32) {
        self.next = self.within(address);
    }

    #[inline]
    pub(crate) fn branch(&mut self, address: u32) {
        self.cost += 1;
        self.jump(address);
    }

    /// Over the next instruction: a cycle for each of its words.
    pub(crate) fn skip<B: Bus>(&mut self, bus: &mut B) {
        let table: &Table = decode::table();
        let word = bus.fetch(self.next as u16);
        let words = 1 + u32::from(decode::is_wide(table, word));
        self.cost += words;
        self.jump(self.next + words);
    }

    pub(crate) fn sleep<B: Bus>(&mut self, bus: &mut B) {
        self.asleep = bus.sleep();
    }

    pub(crate) fn break_(&mut self) {
        self.stopped = self.options.debugger;
    }
}

#[cfg(test)]
mod tests;
