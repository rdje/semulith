//! The block of the RP2040 that both processors reach in one cycle (data sheet, §2.3.1), unit
//! `rp2040-sio-lab-v0`: the pins, 32 locks, a mailbox in each direction, and for each processor a divider and two
//! interpolators.
//!
//! Which processor asks makes a difference here, so every access says so, with 0 or 1. If both ask in the same
//! cycle, whoever composes the chip gives the access of processor 0 first (`SAME-CYCLE`).
//!
//! An access takes place in the current cycle, and [`Sio::advance`] goes on to a later one. Only the dividers
//! need it.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Sio::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FIFO-DELAY`: a word can be read at once.
//! - `FIFO-EMPTY-DATA`: an empty mailbox reads 0.
//! - `FIFO-CLEAR-ZERO`: a flag stays when 0 is written to it.
//! - `DIVIDE-EARLY`, `DIVIDE-CANCEL`: a result register reads what it did before the calculation, until that is
//!   complete.
//! - `DIVIDE-ZERO`: a division by 0 gives the largest quotient, with the sign that it should have, and leaves the
//!   dividend.
//! - `DIVIDE-OVERFLOW`: -2^31 by -1 gives -2^31, and leaves 0.
//! - `LANE-ORDER`: a mask whose end lies before its beginning lets nothing pass.
//! - `FORCE-FULL`: the two bits show in the results of the lanes alone.
//! - `ADD-SIGN`: 24 bits are added, without a sign.
//! - `CLAMP-ORDER`: with limits in the wrong order the upper one counts first.
//! - `OVERFLOW-CROSS`: the flag looks at the accumulator that the lane works on.
use crate::rp2040_bus::{part, up_to_a_word, whole, Change};
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;

mod divider;
pub(crate) mod interpolator;
use divider::Divider;
use interpolator::Interpolator;

/// Offset of the register that says which processor asks.
pub const CPUID: u64 = 0x0;
/// Offset of the levels at the pins.
pub const GPIO_IN: u64 = 0x4;
/// Offset of the levels at the pins of the flash memory.
pub const GPIO_HI_IN: u64 = 0x8;
/// Offset of the first of four registers for the levels that are driven: the value, and what sets, clears and
/// toggles bits of it.
pub const GPIO_OUT: u64 = 0x10;
/// The same for whether a pin is driven.
pub const GPIO_OE: u64 = 0x20;
/// The same for the levels at the pins of the flash memory.
pub const GPIO_HI_OUT: u64 = 0x30;
/// The same for whether these are driven.
pub const GPIO_HI_OE: u64 = 0x40;
/// Offset of the state of the asking processor's mailboxes.
pub const FIFO_ST: u64 = 0x50;
/// Offset of the register that takes a word for the other processor.
pub const FIFO_WR: u64 = 0x54;
/// Offset of the register that gives a word of the other processor.
pub const FIFO_RD: u64 = 0x58;
/// Offset of the state of all locks.
pub const SPINLOCK_ST: u64 = 0x5C;
/// Offset of the asking processor's divider.
pub const DIV: u64 = 0x60;
/// Offset of its first interpolator.
pub const INTERP0: u64 = 0x80;
/// Offset of its second one.
pub const INTERP1: u64 = 0xC0;
/// Offset of the first lock.
pub const SPINLOCK0: u64 = 0x100;
const END: u64 = 0x180;

/// The pins of the chip, and those of its flash memory.
const PINS: [u32; 2] = [0x3FFF_FFFF, 0x3F];

/// The mailbox was read while it was empty.
const ROE: u32 = 1 << 3;
/// The other one was written while it was full.
const WOF: u32 = 1 << 2;
/// The other one has room.
const RDY: u32 = 1 << 1;
/// The mailbox has a word.
const VLD: u32 = 1 << 0;
const DEPTH: usize = 8;

/// What one processor has for itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Own {
    /// The words for this processor, the oldest one first.
    inbox: VecDeque<u32>,
    /// `ROE` and `WOF`.
    flags: u32,
    divider: Divider,
    interpolators: [Interpolator; 2],
}

carried!(Own {
    inbox,
    flags,
    divider,
    interpolators,
});

/// The whole block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sio {
    /// The levels at the pins, and at those of the flash memory.
    inputs: [u32; 2],
    /// The levels that a program asks for, and which pins it drives, for each of the two.
    outputs: [[u32; 2]; 2],
    /// A bit for each lock that is taken.
    locks: u32,
    of: [Own; 2],
    off_map: u64,
}

carried!(Sio {
    inputs,
    outputs,
    locks,
    of,
    off_map,
});

impl Sio {
    /// The block after a power-up, with every pin low.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A reset of the block. The pins stay as they are.
    pub fn reset(&mut self) {
        *self = Self {
            inputs: self.inputs,
            off_map: self.off_map,
            ..Self::default()
        };
    }

    /// The levels at the 30 pins, and at the six of the flash memory.
    pub fn set_inputs(&mut self, pins: u32, flash: u32) {
        self.inputs = [pins & PINS[0], flash & PINS[1]];
    }

    /// For the pins, and for those of the flash memory: the levels, and which of them are driven.
    #[must_use]
    pub const fn outputs(&self) -> [[u32; 2]; 2] {
        self.outputs
    }

    /// The interrupt line for one processor.
    #[must_use]
    pub fn interrupt(&self, processor: usize) -> bool {
        self.mail(processor) & (ROE | WOF | VLD) != 0
    }

    /// The number of accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// Go on by a number of cycles.
    pub fn advance(&mut self, cycles: u64) {
        for own in &mut self.of {
            own.divider.advance(cycles);
        }
    }

    /// A load of `width` at `offset` by one processor, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and [`Failure::AccessFault`]
    /// for more than 32 bits.
    pub fn load(
        &mut self,
        processor: usize,
        offset: u64,
        width: AccessWidth,
    ) -> Result<u64, Failure> {
        up_to_a_word(offset, width)?;
        let word = self.read(processor, offset & !3).unwrap_or_else(|| {
            self.off_map += 1;
            0
        });
        Ok(part(word, offset, width))
    }

    /// A store of the low `width` bits of `data` at `offset` by one processor.
    ///
    /// # Errors
    /// As [`Sio::load`]; a refused store changes nothing.
    pub fn store(
        &mut self,
        processor: usize,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        up_to_a_word(offset, width)?;
        if self
            .write(processor, offset & !3, whole(data, width))
            .is_none()
        {
            self.off_map += 1;
        }
        Ok(())
    }

    /// `FIFO_ST` of one processor.
    fn mail(&self, processor: usize) -> u32 {
        let has_room = self.of[1 - processor].inbox.len() < DEPTH;
        let has_a_word = !self.of[processor].inbox.is_empty();
        self.of[processor].flags | if has_room { RDY } else { 0 } | if has_a_word { VLD } else { 0 }
    }

    fn read(&mut self, processor: usize, offset: u64) -> Option<u32> {
        let own = &mut self.of[processor];
        Some(match offset {
            CPUID => processor as u32,
            GPIO_IN => self.inputs[0],
            GPIO_HI_IN => self.inputs[1],
            GPIO_OUT => self.outputs[0][0],
            GPIO_OE => self.outputs[0][1],
            GPIO_HI_OUT => self.outputs[1][0],
            GPIO_HI_OE => self.outputs[1][1],
            FIFO_ST => self.mail(processor),
            FIFO_RD => own.inbox.pop_front().unwrap_or_else(|| {
                own.flags |= ROE;
                0
            }),
            SPINLOCK_ST => self.locks,
            DIV..INTERP0 => return own.divider.read(offset - DIV),
            INTERP0..INTERP1 => return own.interpolators[0].read(offset - INTERP0),
            INTERP1..SPINLOCK0 => return own.interpolators[1].read(offset - INTERP1),
            SPINLOCK0..END => {
                let lock = 1 << ((offset - SPINLOCK0) / 4);
                let is_free = self.locks & lock == 0;
                self.locks |= lock;
                if is_free {
                    lock
                } else {
                    0
                }
            }
            _ => return None,
        })
    }

    fn write(&mut self, processor: usize, offset: u64, data: u32) -> Option<()> {
        match offset {
            GPIO_OUT..FIFO_ST => {
                let (bank, kind) = ((offset - GPIO_OUT) / 0x20, (offset - GPIO_OUT) / 0x10 % 2);
                let change = match offset % 0x10 {
                    0x0 => Change::Write,
                    0x4 => Change::Set,
                    0x8 => Change::Clear,
                    _ => Change::Toggle,
                };
                let pins = &mut self.outputs[bank as usize][kind as usize];
                *pins = change.of(*pins, data) & PINS[bank as usize];
            }
            FIFO_ST => self.of[processor].flags &= !data,
            FIFO_WR => {
                let inbox = &mut self.of[1 - processor].inbox;
                if inbox.len() < DEPTH {
                    inbox.push_back(data);
                } else {
                    self.of[processor].flags |= WOF;
                }
            }
            DIV..INTERP0 => return self.of[processor].divider.write(offset - DIV, data),
            INTERP0..INTERP1 => {
                return self.of[processor].interpolators[0].write(offset - INTERP0, data, true)
            }
            INTERP1..SPINLOCK0 => {
                return self.of[processor].interpolators[1].write(offset - INTERP1, data, false)
            }
            SPINLOCK0..END => self.locks &= !(1 << ((offset - SPINLOCK0) / 4)),
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
