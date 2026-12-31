//! What the devices of the RP2040 have in common (data sheet, §2.1): registers of 32 bits, in a block of 4 KiB
//! that is there four times.
//!
//! At its first place a register is read and written. At the three others a write changes single bits of it: it
//! toggles the bits that it has set, sets them, or clears them (§2.1.2). So a program needs no load before it, and
//! nothing can come between the two.
//!
//! A register takes no notice of how wide an access is (§2.1.4). A program that stores a byte writes the whole
//! register with four copies of it, and one that loads a byte gets that byte of the register.
//!
//! A device says with [`Block`] what its registers do, and the rest is here. What the data sheet does not say
//! is a rule of each device, and the model does this: a load at one of the three other places is an ordinary one
//! (`ALIAS-READ`), an access that is misaligned or wider than 32 bits is refused (`ACCESS-OTHER`), and an offset
//! without a register reads 0, ignores writes and is counted (`RESERVED`).
use semulith_core::env::{AccessWidth, Failure};

/// From one place of a block to the next one.
pub const PLACE: u64 = 0x1000;

/// What a store does to a register, by the place at which it comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The register is written.
    Write,
    /// The bits that are set in the data are toggled.
    Toggle,
    /// They are set.
    Set,
    /// They are cleared.
    Clear,
}

impl Change {
    /// What a register holds afterwards that held `old`.
    #[must_use]
    pub fn of(self, old: u32, data: u32) -> u32 {
        match self {
            Self::Write => data,
            Self::Toggle => old ^ data,
            Self::Set => old | data,
            Self::Clear => old & !data,
        }
    }
}

/// The registers of a device. An offset is a multiple of 4 below [`PLACE`].
pub trait Block {
    /// What the register at `offset` reads. `None` if there is none that can be read.
    fn read(&mut self, offset: u64) -> Option<u32>;

    /// A store of `data` in the register at `offset`. `None` if there is none that can be written.
    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()>;

    /// The count of accesses that reached no register, which a guest cannot see.
    fn strays(&mut self) -> &mut u64;

    /// Whether a narrow store at `offset` changes only the bytes that it names. A register does not do that; a
    /// memory that stands among them may.
    fn keeps_the_rest(&self, _offset: u64) -> bool {
        false
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and [`Failure::AccessFault`]
    /// for more than 32 bits.
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        up_to_a_word(offset, width)?;
        let register = (offset % PLACE) & !3;
        let word = self.read(register).unwrap_or_else(|| {
            *self.strays() += 1;
            0
        });
        Ok(part(word, offset, width))
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Block::load`]; a refused store changes nothing.
    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        up_to_a_word(offset, width)?;
        let register = (offset % PLACE) & !3;
        let mut word = whole(data, width);
        let change = match offset / PLACE % 4 {
            0 => Change::Write,
            1 => Change::Toggle,
            2 => Change::Set,
            _ => Change::Clear,
        };
        if self.keeps_the_rest(register) {
            let named = (part(u32::MAX, 0, width) as u32) << (8 * (offset % 4));
            word &= named;
            if change == Change::Write {
                word |= self.read(register).unwrap_or(0) & !named;
            }
        }
        if self.write(register, change, word).is_none() {
            *self.strays() += 1;
        }
        Ok(())
    }
}

/// What a load of `width` at `offset` gets of a register that reads `word`.
pub(crate) fn part(word: u32, offset: u64, width: AccessWidth) -> u64 {
    let lanes = u64::from(word) >> (8 * (offset % 4));
    lanes & ((1 << (8 * width.bytes())) - 1)
}

/// What a store of the low `width` bits of `data` writes to a register.
pub(crate) fn whole(data: u64, width: AccessWidth) -> u32 {
    let data = data as u32;
    match width {
        AccessWidth::B => (data & 0xFF) * 0x0101_0101,
        AccessWidth::H => (data & 0xFFFF) * 0x0001_0001,
        _ => data,
    }
}

/// Whether an access can be made at all.
///
/// # Errors
/// As [`Block::load`].
pub(crate) fn up_to_a_word(offset: u64, width: AccessWidth) -> Result<(), Failure> {
    if !offset.is_multiple_of(width.bytes()) {
        Err(Failure::Misaligned)
    } else if width == AccessWidth::D {
        Err(Failure::AccessFault)
    } else {
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
