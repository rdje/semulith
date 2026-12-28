//! The core-local interruptor (CLINT) of the FU540-C000 (manual v1p5, §9), unit
//! `sifive-clint-lab-v0`: the timer and the software interrupt of each hart.
//!
//! One counter, and one bit and one compare register for each hart, which is all the state there is
//! (the dossier's hidden-state census). Whoever composes the block says when its clock ticks
//! ([`Clint::tick`]) and shows each hart its two levels ([`Clint::software_pending`],
//! [`Clint::timer_pending`]).
//!
//! The manual and the machine-level ISA leave six points open. A board that composes the block
//! answers each in its `board.sexp`; until one does, the model does this:
//!
//! - `HARTS`: as many as [`Clint::new`] is given, one to [`MOST_HARTS`].
//! - `MTIME-TICK`: a tick is what the board says it is.
//! - `MTIMECMP-RESET`: `mtimecmp` holds 0 when power is applied, so a program that enables the timer
//!   interrupt before it sets a time is interrupted at once, and its mistake shows.
//! - `MTIP-DELAY`: none. The level is the comparison itself.
//! - `ACCESS-OTHER`: 32 bits at `mtime` reach one half of it, as at `mtimecmp`. A misaligned access is
//!   refused as such, and every other one with an access fault.
//! - `RESERVED`: the offset reads 0 and ignores writes, and [`Clint::off_map`] counts the access.
use semulith_core::env::{AccessWidth, Failure};

/// Offset of hart 0's `msip`. The others follow, four bytes apart.
pub const MSIP: u64 = 0x0000;
/// Offset of hart 0's `mtimecmp`. The others follow, eight bytes apart.
pub const MTIMECMP: u64 = 0x4000;
/// Offset of `mtime`.
pub const MTIME: u64 = 0xBFF8;
/// The most harts whose `mtimecmp` fits below `mtime`.
pub const MOST_HARTS: usize = 4095;

/// What the block holds for one hart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Hart {
    /// Bit 0 of `msip`.
    software: bool,
    mtimecmp: u64,
}

carried!(Hart { software, mtimecmp });

/// One block: the counter, and two registers for each hart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clint {
    mtime: u64,
    harts: Vec<Hart>,
    off_map: u64,
}

carried!(Clint {
    mtime,
    harts,
    off_map
});

/// What an offset reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Register {
    Msip(usize),
    Mtimecmp(usize),
    Mtime,
    Reserved,
}

impl Clint {
    /// The block of a machine with `harts` harts, after power is applied and a reset.
    ///
    /// # Panics
    /// If `harts` is 0 or more than [`MOST_HARTS`].
    #[must_use]
    pub fn new(harts: usize) -> Self {
        assert!((1..=MOST_HARTS).contains(&harts), "{harts} harts");
        Self {
            mtime: 0,
            harts: vec![Hart::default(); harts],
            off_map: 0,
        }
    }

    /// A reset: `mtime` and every `msip` are cleared, and `mtimecmp` stays (§9.2, §9.3).
    pub fn reset(&mut self) {
        self.mtime = 0;
        for hart in &mut self.harts {
            hart.software = false;
        }
    }

    /// The clock ticks `count` times.
    pub fn tick(&mut self, count: u64) {
        self.mtime = self.mtime.wrapping_add(count);
    }

    /// The counter, which a hart's `time` shows as well.
    #[must_use]
    pub fn mtime(&self) -> u64 {
        self.mtime
    }

    /// The level of a hart's MSIP.
    ///
    /// # Panics
    /// If the block has no such hart.
    #[must_use]
    pub fn software_pending(&self, hart: usize) -> bool {
        self.harts[hart].software
    }

    /// The level of a hart's MTIP.
    ///
    /// # Panics
    /// If the block has no such hart.
    #[must_use]
    pub fn timer_pending(&self, hart: usize) -> bool {
        self.mtime >= self.harts[hart].mtimecmp
    }

    /// When the timer of `hart` expires, on the clock that [`Clint::mtime`] reads.
    ///
    /// # Panics
    /// If the block has no such hart.
    #[must_use]
    pub fn mtimecmp(&self, hart: usize) -> u64 {
        self.harts[hart].mtimecmp
    }

    /// Accesses to a reserved offset (`REQ-D-CLINT-RESERVED`), which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for a width the register does not take.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let register = self.register(offset, width)?;
        let value = match register {
            Register::Msip(hart) => u64::from(self.harts[hart].software),
            Register::Mtimecmp(hart) => self.harts[hart].mtimecmp,
            Register::Mtime => self.mtime,
            Register::Reserved => {
                self.off_map += 1;
                0
            }
        };
        Ok((value >> shift(offset, register)) & mask(width))
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Clint::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let register = self.register(offset, width)?;
        let (shift, mask) = (shift(offset, register), mask(width));
        let merge = |old: u64| (old & !(mask << shift)) | ((data & mask) << shift);
        match register {
            Register::Msip(hart) => self.harts[hart].software = data & 1 != 0,
            Register::Mtimecmp(hart) => {
                self.harts[hart].mtimecmp = merge(self.harts[hart].mtimecmp);
            }
            Register::Mtime => self.mtime = merge(self.mtime),
            Register::Reserved => self.off_map += 1,
        }
        Ok(())
    }

    /// The register an access reaches, if the access is one the block answers.
    fn register(&self, offset: u64, width: AccessWidth) -> Result<Register, Failure> {
        if !offset.is_multiple_of(width.bytes()) {
            return Err(Failure::Misaligned);
        }
        let hart = |distance: u64| {
            usize::try_from(distance)
                .ok()
                .filter(|hart| *hart < self.harts.len())
        };
        let register = match offset {
            MTIME..=0xBFFF => Register::Mtime,
            MTIMECMP..MTIME => {
                hart((offset - MTIMECMP) / 8).map_or(Register::Reserved, Register::Mtimecmp)
            }
            MSIP..MTIMECMP => hart(offset / 4).map_or(Register::Reserved, Register::Msip),
            _ => Register::Reserved,
        };
        let answered = match (register, width) {
            (Register::Msip(_), AccessWidth::W) | (Register::Reserved, _) => true,
            (Register::Msip(_), _) => false,
            (_, width) => matches!(width, AccessWidth::W | AccessWidth::D),
        };
        if answered {
            Ok(register)
        } else {
            Err(Failure::AccessFault)
        }
    }
}

/// Where the bits at `offset` begin in a register of 64 bits.
fn shift(offset: u64, register: Register) -> u64 {
    match register {
        Register::Mtimecmp(_) | Register::Mtime => 8 * (offset % 8),
        Register::Msip(_) | Register::Reserved => 0,
    }
}

/// The bits an access of `width` carries.
fn mask(width: AccessWidth) -> u64 {
    u64::MAX >> (64 - 8 * width.bytes())
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
