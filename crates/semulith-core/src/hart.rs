//! What the engine needs of a hart, so that one evaluator runs each RISC-V processor of the project (`MCU-FE310.1`).
//!
//! [`crate::exec_rv64gc`] was written for `rv64gc-lab-v0`. Three things in it were that processor's: the width of a register,
//! the instruction table, and the type of the state. They are this trait's now. What an instruction does stays in the
//! table's trees, what a control register does in the state's tables ([`crate::privilege`]), and a processor adds only its data.
//!
//! **A value in the evaluator** is 64 bits wide whatever the hart. A value as wide as a register is held sign-extended from the
//! register's width, so that both comparisons, the signed and the unsigned one, are right as they are. The hart's own state,
//! the environment and the events hold plain numbers: an address or a register of a 32-bit hart has zeros above bit 31.

use crate::definition_rv64gc::{FieldDef, InsnDef};
use crate::exec_rv64gc::Decoding;
use crate::privilege::PrivilegedHart;
use crate::translation::AccessKind;

/// The registers of a hart, and the data that make it the processor it is.
pub trait Hart: PrivilegedHart + Sized + 'static {
    /// Whether [`Hart::permits`] has to be asked.
    const PROTECTS: bool = false;

    /// The instruction table, generated from the profile's composition.
    fn insns() -> &'static [InsnDef];
    /// The encoding's fields that the table's operands name.
    fn fields() -> &'static [FieldDef];
    /// Where the engine keeps what it found out about this table and about the words it has run.
    fn decoding() -> Decoding;

    /// The program counter.
    fn pc(&self) -> u64;
    /// The next instruction is at `value`.
    fn set_pc(&mut self, value: u64);
    /// `x(index)`; x0 reads zero.
    fn read_x(&self, index: u8) -> u64;
    /// `x(index)` becomes `value`; a write to x0 is discarded.
    fn write_x(&mut self, index: u8, value: u64);

    /// `f(index)`.
    ///
    /// # Panics
    /// On a hart without floating-point registers: its table has no instruction that names one.
    fn read_f(&self, index: u8) -> u64 {
        panic!("f{index} is read, and the hart has no such register")
    }
    /// `f(index)` becomes `value`.
    ///
    /// # Panics
    /// As [`Hart::read_f`].
    fn write_f(&mut self, index: u8, _value: u64) {
        panic!("f{index} is written, and the hart has no such register")
    }

    /// Whether the hart's protection of physical memory lets an access of `bytes` bytes at `address` through.
    fn permits(&self, _address: u64, _bytes: u64, _kind: AccessKind) -> bool {
        true
    }

    /// `value` as the evaluator holds a value of a register's width.
    #[inline(always)]
    #[must_use]
    fn held(value: u64) -> u64 {
        if Self::XLEN == 64 {
            value
        } else {
            i64::from(value as u32 as i32) as u64
        }
    }

    /// `value` as the state, an address or an event has it.
    #[inline(always)]
    #[must_use]
    fn plain(value: u64) -> u64 {
        if Self::XLEN == 64 {
            value
        } else {
            u64::from(value as u32)
        }
    }
}

impl Hart for crate::state_rv64gc::ArchitecturalState {
    fn insns() -> &'static [InsnDef] {
        crate::definition_rv64gc::INSNS
    }
    fn fields() -> &'static [FieldDef] {
        crate::definition_rv64gc::FIELDS
    }
    #[inline]
    fn decoding() -> Decoding {
        crate::exec_rv64gc::decoding!()
    }

    #[inline]
    fn pc(&self) -> u64 {
        Self::pc(self)
    }
    #[inline]
    fn set_pc(&mut self, value: u64) {
        Self::set_pc(self, value);
    }
    #[inline]
    fn read_x(&self, index: u8) -> u64 {
        Self::read_x(self, index)
    }
    #[inline]
    fn write_x(&mut self, index: u8, value: u64) {
        Self::write_x(self, index, value);
    }
    #[inline]
    fn read_f(&self, index: u8) -> u64 {
        Self::read_f(self, index)
    }
    #[inline]
    fn write_f(&mut self, index: u8, value: u64) {
        Self::write_f(self, index, value);
    }
}
