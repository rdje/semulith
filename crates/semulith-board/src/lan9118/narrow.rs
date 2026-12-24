//! The LAN9118 strapped to a 16-bit bus (§3.6): each 32-bit transfer is two accesses, one for
//! each half of the word, in either order.
//!
//! No board here straps the chip this way. The datasheet says what a pair does and what a
//! repeated half does. It does not say what becomes of a transfer whose second half never comes.
//! Here nothing happens to the chip before the pair is complete, so such a transfer is dropped,
//! and [`Notes::broken_rules`](super::Notes) counts it.
use super::{check, Lan9118, BUS_32, HW_CFG};
use semulith_core::env::{AccessWidth, Failure};

/// The first half of a transfer, whose second half has not come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Half {
    /// Where the word is.
    at: u64,
    /// The half that has been transferred is the high order one.
    high: bool,
    transfer: Transfer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Transfer {
    /// The whole word as the first read found it.
    Read(u32),
    /// The half that has been written.
    Write(u16),
}

/// One LAN9118 on a 16-bit bus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Narrow {
    pub(super) chip: Lan9118,
    half: Option<Half>,
}

impl Narrow {
    /// The chip after a cold reset, as [`Lan9118::new`].
    #[must_use]
    pub fn new(frames: &[Vec<u8>]) -> Self {
        Self {
            chip: Lan9118::new(frames),
            half: None,
        }
    }

    /// The chip itself, for what it noted and what it has sent so far.
    #[must_use]
    pub fn chip(&self) -> &Lan9118 {
        &self.chip
    }

    /// The run is over, as [`Lan9118::finish`].
    pub fn finish(&mut self) -> &[Vec<u8>] {
        self.chip.finish()
    }

    /// A guest load of `width` at `offset`, in raw bits. Reading the same half twice in a row
    /// gives zero, which stands for the datasheet's invalid data, and starts the transfer over.
    ///
    /// # Errors
    /// [`Failure::AccessFault`] for a width other than 16 bits, and [`Failure::Misaligned`] for
    /// an odd offset. A refused load changes nothing.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        check(offset, width, AccessWidth::H)?;
        let (at, high) = self.place(offset);
        let word = match self.half.take() {
            Some(Half {
                at: first_at,
                high: first_high,
                transfer: Transfer::Read(word),
            }) if first_at == at => {
                if first_high == high {
                    self.chip.notes.broken_rules += 1;
                    return Ok(0);
                }
                self.chip.read(at);
                word
            }
            broken => {
                self.chip.notes.broken_rules += u64::from(broken.is_some());
                let strap = if at == HW_CFG { BUS_32 } else { 0 };
                let word = self.chip.shown(at).unwrap_or(0) & !strap;
                self.half = Some(Half {
                    at,
                    high,
                    transfer: Transfer::Read(word),
                });
                word
            }
        };
        Ok(u64::from(if high { word >> 16 } else { word & 0xFFFF }))
    }

    /// A guest store of the low `width` bits of `data` at `offset`. Writing the same half twice
    /// in a row leaves the first one in place.
    ///
    /// # Errors
    /// As [`Narrow::load`].
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        check(offset, width, AccessWidth::H)?;
        let (at, high) = self.place(offset);
        let bits = data as u16;
        match self.half {
            Some(Half {
                at: first_at,
                high: first_high,
                transfer: Transfer::Write(first),
            }) if first_at == at => {
                if first_high == high {
                    self.chip.notes.broken_rules += 1;
                    return Ok(());
                }
                self.half = None;
                let (upper, lower) = if high { (bits, first) } else { (first, bits) };
                let word = (u32::from(upper) << 16) | u32::from(lower);
                self.chip.store(at, AccessWidth::W, u64::from(word))
            }
            broken => {
                self.chip.notes.broken_rules += u64::from(broken.is_some());
                self.half = Some(Half {
                    at,
                    high,
                    transfer: Transfer::Write(bits),
                });
                Ok(())
            }
        }
    }

    /// The word `offset` lies in, and whether it names the high order half of it: address bit 1
    /// does, or its opposite when `WORD_SWAP` is all ones (Table 3-7).
    fn place(&self, offset: u64) -> (u64, bool) {
        let swapped = self.chip.registers.word_swap == u32::MAX;
        (offset & !3, (offset & 2 != 0) != swapped)
    }
}
