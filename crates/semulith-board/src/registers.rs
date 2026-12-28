//! Where the registers of a board's devices are (`BOARD-COMPOSE.2`).
//!
//! Each device's dossier says it (`profiles/<unit>/registers.sexp`), and the board how many of each there
//! are. `scripts/gen_board.py` puts both together into the `DEVICES` of the board's map. The models do not
//! decode an address with this table. They have their own code for it, and a test compares the two at and
//! around every register, and at samples of the space where there is none.
use crate::bus::Region;

/// A device of a board.
#[derive(Debug)]
pub struct Device {
    /// Its name on the board.
    pub name: &'static str,
    /// Its addresses.
    pub region: Region,
    /// Its registers.
    pub registers: &'static [Register],
}

/// A register, or an array of them. Two may have one place, if another register decides which is there.
#[derive(Debug)]
pub struct Register {
    /// Its name in the device's dossier.
    pub name: &'static str,
    /// The first one's distance from the beginning of the device's region.
    pub at: u64,
    /// The bytes that it takes.
    pub bytes: u64,
    /// The bits of each access that it takes on this board.
    pub widths: &'static [u32],
    /// Whether a program can read it, write it, or both.
    pub access: Access,
    /// It is an array of so many, or an array of arrays.
    pub each: &'static [Each],
}

/// What a program can do with a register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Read it.
    Read,
    /// Write it.
    Write,
    /// Read and write it.
    ReadWrite,
}

/// How often a register is there.
#[derive(Debug)]
pub struct Each {
    /// The bytes from one to the next.
    pub apart: u64,
    /// So many.
    pub count: u64,
}

impl Register {
    /// Whether the byte at `offset` is one of its own.
    #[must_use]
    pub fn has(&self, offset: u64) -> bool {
        let within = |rest: u64| within(rest, self.each, self.bytes);
        offset.checked_sub(self.at).is_some_and(within)
    }
}

/// Whether the byte `rest` behind the first one's beginning is in one of an array's elements.
fn within(rest: u64, each: &[Each], bytes: u64) -> bool {
    match each {
        [] => rest < bytes,
        [outer, inner @ ..] => {
            rest / outer.apart < outer.count && within(rest % outer.apart, inner, bytes)
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
