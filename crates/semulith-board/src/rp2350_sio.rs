//! The block of the RP2350 that both processors reach in one cycle (data sheet, §3.1), unit
//! `rp2350-sio-lab-v0`: the pins, and for the processors 32 locks, mailboxes, bells, a timer, and two interpolators
//! for each.
//!
//! Which processor asks makes a difference here, and from which side, secure or not. So every access says both. If
//! both processors ask in the same cycle, whoever composes the chip gives the access of processor 0 first
//! (`SAME-CYCLE`).
//!
//! An access takes place in the current cycle, and [`Sio::advance`] goes on to a later one.
//!
//! The encoder for a video signal is not modelled. The data sheet leaves what it gives to another standard, so its
//! ten registers are not there (`ENCODER`), and [`Sio::off_map`] counts who asks for them.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Sio::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `NONSECURE-ABSENT`: a register that only the secure side has is not there for the other one.
//! - `FIFO-DELAY`: a word can be read at once.
//! - `FIFO-EMPTY-DATA`: an empty mailbox reads 0.
//! - `FIFO-CLEAR-ZERO`: a flag stays when 0 is written to it.
//! - `BELL-RACE`: what processor 0 does comes first.
//! - `ROTATE`: the bits that leave a lane below come back above.
//! - `OVERFLOW-ROTATE`: the flags for bits that a mask left out do not look at these.
//! - `LANE-ORDER`: a mask whose end lies before its beginning lets nothing pass.
//! - `FORCE-FULL`: the two bits show in the results of the lanes alone.
//! - `ADD-SIGN`: 24 bits are added, without a sign.
//! - `CLAMP-ORDER`: with limits in the wrong order the upper one counts first.
//! - `OVERFLOW-CROSS`: the flag looks at the accumulator that the lane works on.
use crate::rp2040_bus::{part, up_to_a_word, whole, Change};
use crate::rp2040_sio::interpolator::Interpolator;
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;

/// Offset of the register that says which processor asks.
pub const CPUID: u64 = 0x0;
/// Offset of the levels at the pins 0 to 31. Those of the others follow it, as in every pair here.
pub const GPIO_IN: u64 = 0x4;
/// Offset of the first of four pairs for the levels that are driven: the value, and what sets, clears and toggles
/// bits of it.
pub const GPIO_OUT: u64 = 0x10;
/// The same for whether a pin is driven.
pub const GPIO_OE: u64 = 0x30;
/// Offset of the state of the asking processor's mailboxes.
pub const FIFO_ST: u64 = 0x50;
/// Offset of the register that takes a word for the other processor.
pub const FIFO_WR: u64 = 0x54;
/// Offset of the register that gives a word of the other processor.
pub const FIFO_RD: u64 = 0x58;
/// Offset of the state of all locks.
pub const SPINLOCK_ST: u64 = 0x5C;
/// Offset of the asking processor's first interpolator.
pub const INTERP0: u64 = 0x80;
/// Offset of its second one.
pub const INTERP1: u64 = 0xC0;
/// Offset of the first lock.
pub const SPINLOCK0: u64 = 0x100;
/// Offset of the first of two registers for the bells of the other processor: one rings them, and one stops them.
pub const DOORBELL_OUT: u64 = 0x180;
/// The same for those of the asking one.
pub const DOORBELL_IN: u64 = 0x188;
/// Offset of the choice of what the other side has.
pub const PERI_NONSEC: u64 = 0x190;
/// Offset of the software interrupts of both processors.
pub const RISCV_SOFTIRQ: u64 = 0x1A0;
/// Offset of the control of the timer.
pub const MTIME_CTRL: u64 = 0x1A4;
/// Offset of the lower half of the time. The upper one follows it.
pub const MTIME: u64 = 0x1B0;
/// The same for the time at which the asking processor is interrupted.
pub const MTIMECMP: u64 = 0x1B8;
/// Offset of the encoder's registers, which are not modelled.
pub const TMDS: u64 = 0x1C0;
const TMDS_END: u64 = 0x1E8;
const END: u64 = 0x200;

/// The pins that are there, in both registers of a pair: those of the board from 0 to 47, two of USB, and six of
/// the flash memory.
const PINS: [u32; 2] = [u32::MAX, 0xFF00_FFFF];

/// The mailbox was read while it was empty.
const ROE: u32 = 1 << 3;
/// The other one was written while it was full.
const WOF: u32 = 1 << 2;
/// The other one has room.
const RDY: u32 = 1 << 1;
/// The mailbox has a word.
const VLD: u32 = 1 << 0;
const DEPTH: usize = 4;

/// The bells of a processor.
const BELLS: u32 = 0xFF;
/// What `PERI_NONSEC` can give away: both interpolators, and the encoder.
const LENT: u32 = 1 << 5 | 3;

const EN: u32 = 1 << 0;
const FULLSPEED: u32 = 1 << 1;
/// The first of two bits: the timer waits while this processor stands under a debugger.
const DBGPAUSE: u32 = 1 << 2;
const CONTROL: u32 = 0xF;
const CONTROL_AT_FIRST: u32 = 0xD;

/// The number of the interrupt line of the secure mailboxes. Those of the other side have one two further.
pub const IRQ_FIFO: u32 = 25;
/// The number of that of the bells.
pub const IRQ_BELL: u32 = 26;
/// The number of that of the timer.
pub const IRQ_MTIMECMP: u32 = 29;

/// The side from which an access comes. A processor in machine mode is on the secure one, and one in user mode on
/// the other. The secure side reaches the other one's view too, at another address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Side {
    Secure,
    NonSecure,
}
use Side::{NonSecure, Secure};

/// What one processor has on one side.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Own {
    /// The words for this processor, the oldest one first.
    inbox: VecDeque<u32>,
    /// `ROE` and `WOF`.
    flags: u32,
    /// A bit for each bell that rings for this processor.
    bells: u32,
}

carried!(Own {
    inbox,
    flags,
    bells
});

/// What each side has for itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Bank {
    /// A bit for each lock that is taken.
    locks: u32,
    of: [Own; 2],
}

carried!(Bank { locks, of });

/// The whole block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sio {
    /// The levels at the pins, in both registers of the pair.
    inputs: [u32; 2],
    /// The pins that the other side reaches.
    open: [u32; 2],
    /// Which processor stands under a debugger.
    is_halted: [bool; 2],
    /// The levels that a program asks for, and which pins it drives, each in a pair.
    outputs: [[u32; 2]; 2],
    banks: [Bank; 2],
    interpolators: [[Interpolator; 2]; 2],
    /// `PERI_NONSEC` of each processor.
    lent: [u32; 2],
    /// A bit for each processor that software interrupts, and those that were set in this cycle.
    soft: u32,
    soft_now: u32,
    control: u32,
    time: u64,
    compare: [u64; 2],
    off_map: u64,
}

carried!(Sio {
    inputs,
    open,
    is_halted,
    outputs,
    banks,
    interpolators,
    lent,
    soft,
    soft_now,
    control,
    time,
    compare,
    off_map,
});

impl Default for Sio {
    fn default() -> Self {
        Self::new()
    }
}

/// One half of a number, 0 for the lower one.
const fn half(number: u64, which: usize) -> u32 {
    (number >> (32 * which)) as u32
}

/// `number` with another half.
const fn with_half(number: u64, which: usize, data: u32) -> u64 {
    number & !(0xFFFF_FFFF << (32 * which)) | (data as u64) << (32 * which)
}

impl Sio {
    /// The block after a power-up, with every pin low, and none open for the other side.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inputs: [0; 2],
            open: [0; 2],
            is_halted: [false; 2],
            outputs: [[0; 2]; 2],
            banks: Default::default(),
            interpolators: std::array::from_fn(|_| {
                [Interpolator::rotating(), Interpolator::rotating()]
            }),
            lent: [0; 2],
            soft: 0,
            soft_now: 0,
            control: CONTROL_AT_FIRST,
            time: 0,
            compare: [u64::MAX; 2],
            off_map: 0,
        }
    }

    /// A reset of the block. What comes from outside stays as it is.
    pub fn reset(&mut self) {
        *self = Self {
            inputs: self.inputs,
            open: self.open,
            is_halted: self.is_halted,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// The levels at the pins 0 to 31, and those at the others: 32 to 47 from bit 0 on, DP and DM of USB at the bits
    /// 24 and 25, and SCLK, SSn, SD0, SD1, SD2 and SD3 of the flash memory from bit 26 on.
    pub fn set_inputs(&mut self, pins: [u32; 2]) {
        self.inputs = pins;
    }

    /// The pins that the side that is not secure reaches, as the block that controls accesses has them.
    pub fn set_open(&mut self, pins: [u32; 2]) {
        self.open = pins;
    }

    /// Whether each processor stands under a debugger.
    pub fn set_halted(&mut self, is_halted: [bool; 2]) {
        self.is_halted = is_halted;
    }

    /// The levels, and which pins are driven, each in the order of [`Sio::set_inputs`].
    #[must_use]
    pub const fn outputs(&self) -> [[u32; 2]; 2] {
        self.outputs
    }

    /// The interrupt lines for one processor, each at the bit of its number: 25 to 29.
    #[must_use]
    pub fn interrupts(&self, processor: usize) -> u64 {
        let mut lines = 0;
        for (side, further) in [(Secure, 0), (NonSecure, 2)] {
            let mail = self.mail(processor, side) & (ROE | WOF | VLD);
            let bells = self.banks[side as usize].of[processor].bells;
            lines |= u64::from(mail != 0) << (IRQ_FIFO + further);
            lines |= u64::from(bells != 0) << (IRQ_BELL + further);
        }
        lines | u64::from(self.time >= self.compare[processor]) << IRQ_MTIMECMP
    }

    /// Whether the time is still to come with which this processor compares it.
    #[must_use]
    pub const fn awaits(&self, processor: usize) -> bool {
        let due = self.compare[processor];
        self.control & EN != 0 && self.time < due && due != u64::MAX
    }

    /// Whether software interrupts this processor (`mip.MSIP`).
    #[must_use]
    pub const fn software_interrupt(&self, processor: usize) -> bool {
        self.soft >> processor & 1 != 0
    }

    /// The number of accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// Go on by a number of cycles, in which so many ticks for the timer come.
    pub fn advance(&mut self, cycles: u64, ticks: u64) {
        if cycles > 0 {
            self.soft_now = 0;
        }
        let waits = (0..2).any(|who| self.is_halted[who] && self.control & DBGPAUSE << who != 0);
        if self.control & EN != 0 && !waits {
            let counted = if self.control & FULLSPEED != 0 {
                cycles
            } else {
                ticks
            };
            self.time = self.time.wrapping_add(counted);
        }
    }

    /// A load of `width` at `offset` by one processor from one side, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and [`Failure::AccessFault`]
    /// for more than 32 bits, or for something that the other side has.
    pub fn load(
        &mut self,
        processor: usize,
        side: Side,
        offset: u64,
        width: AccessWidth,
    ) -> Result<u64, Failure> {
        up_to_a_word(offset, width)?;
        self.belongs(processor, side, offset)?;
        let word = self.read(processor, side, offset & !3).unwrap_or_else(|| {
            self.off_map += 1;
            0
        });
        Ok(part(word, offset, width))
    }

    /// A store of the low `width` bits of `data` at `offset` by one processor from one side.
    ///
    /// # Errors
    /// As [`Sio::load`]; a refused store changes nothing.
    pub fn store(
        &mut self,
        processor: usize,
        side: Side,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        up_to_a_word(offset, width)?;
        self.belongs(processor, side, offset)?;
        if self
            .write(processor, side, offset & !3, whole(data, width))
            .is_none()
        {
            self.off_map += 1;
        }
        Ok(())
    }

    /// An interpolator or the encoder answers one side only.
    fn belongs(&self, processor: usize, side: Side, offset: u64) -> Result<(), Failure> {
        let bit = match offset {
            INTERP0..INTERP1 => 0,
            INTERP1..SPINLOCK0 => 1,
            TMDS..TMDS_END => 5,
            _ => return Ok(()),
        };
        if (self.lent[processor] >> bit & 1 != 0) == (side == NonSecure) {
            Ok(())
        } else {
            Err(Failure::AccessFault)
        }
    }

    /// `FIFO_ST` of one processor.
    fn mail(&self, processor: usize, side: Side) -> u32 {
        let of = &self.banks[side as usize].of;
        let has_room = of[1 - processor].inbox.len() < DEPTH;
        let has_a_word = !of[processor].inbox.is_empty();
        of[processor].flags | if has_room { RDY } else { 0 } | if has_a_word { VLD } else { 0 }
    }

    /// The pins of a pair that one side reaches.
    fn reaches(&self, side: Side, high: usize) -> u32 {
        PINS[high]
            & if side == Secure {
                u32::MAX
            } else {
                self.open[high]
            }
    }

    fn read(&mut self, processor: usize, side: Side, offset: u64) -> Option<u32> {
        let high = (offset / 4 % 2) as usize;
        let own = &mut self.banks[side as usize].of[processor];
        Some(match offset {
            CPUID => processor as u32,
            GPIO_IN | 0x8 => {
                let high = 1 - high;
                self.inputs[high] & self.reaches(side, high)
            }
            GPIO_OUT | 0x14 => self.outputs[0][high] & self.reaches(side, high),
            GPIO_OE | 0x34 => self.outputs[1][high] & self.reaches(side, high),
            FIFO_ST => self.mail(processor, side),
            FIFO_RD => own.inbox.pop_front().unwrap_or_else(|| {
                own.flags |= ROE;
                0
            }),
            SPINLOCK_ST => self.banks[side as usize].locks,
            INTERP0..INTERP1 => return self.interpolators[processor][0].read(offset - INTERP0),
            INTERP1..SPINLOCK0 => return self.interpolators[processor][1].read(offset - INTERP1),
            SPINLOCK0..DOORBELL_OUT => {
                let locks = &mut self.banks[side as usize].locks;
                let lock = 1 << ((offset - SPINLOCK0) / 4);
                let is_free = *locks & lock == 0;
                *locks |= lock;
                if is_free {
                    lock
                } else {
                    0
                }
            }
            DOORBELL_OUT..DOORBELL_IN => self.banks[side as usize].of[1 - processor].bells,
            DOORBELL_IN..PERI_NONSEC => own.bells,
            _ if side == NonSecure => return None,
            PERI_NONSEC => self.lent[processor],
            RISCV_SOFTIRQ => self.soft << 8 | self.soft,
            MTIME_CTRL => self.control,
            MTIME..MTIMECMP => half(self.time, high),
            MTIMECMP..TMDS => half(self.compare[processor], high),
            _ => return None,
        })
    }

    fn write(&mut self, processor: usize, side: Side, offset: u64, data: u32) -> Option<()> {
        let high = (offset / 4 % 2) as usize;
        let reached = self.reaches(side, high);
        let bank = &mut self.banks[side as usize];
        if (DOORBELL_OUT..END).contains(&offset) {
            // Erratum RP2350-E2: for a write the block looks at bit 8 of the address, and not at bit 7.
            bank.locks &= !(1 << ((offset - DOORBELL_OUT) / 4));
        }
        match offset {
            GPIO_OUT..FIFO_ST => {
                let change = match (offset - GPIO_OUT) / 8 % 4 {
                    0 => Change::Write,
                    1 => Change::Set,
                    2 => Change::Clear,
                    _ => Change::Toggle,
                };
                let pins = &mut self.outputs[((offset - GPIO_OUT) / 0x20) as usize][high];
                *pins = *pins & !reached | change.of(*pins, data) & reached;
            }
            FIFO_ST => bank.of[processor].flags &= !data,
            FIFO_WR => {
                let inbox = &mut bank.of[1 - processor].inbox;
                if inbox.len() < DEPTH {
                    inbox.push_back(data);
                } else {
                    bank.of[processor].flags |= WOF;
                }
            }
            INTERP0..INTERP1 => {
                return self.interpolators[processor][0].write(offset - INTERP0, data, true)
            }
            INTERP1..SPINLOCK0 => {
                return self.interpolators[processor][1].write(offset - INTERP1, data, false)
            }
            SPINLOCK0..DOORBELL_OUT => bank.locks &= !(1 << ((offset - SPINLOCK0) / 4)),
            DOORBELL_OUT..PERI_NONSEC => {
                let whose = if offset < DOORBELL_IN {
                    1 - processor
                } else {
                    processor
                };
                let bells = &mut bank.of[whose].bells;
                if high == 0 {
                    *bells |= data & BELLS;
                } else {
                    *bells &= !data;
                }
            }
            _ if side == NonSecure => return None,
            PERI_NONSEC => self.lent[processor] = data & LENT,
            RISCV_SOFTIRQ => {
                self.soft_now |= data & 3;
                self.soft = self.soft & !(data >> 8) | self.soft_now;
            }
            MTIME_CTRL => self.control = data & CONTROL,
            MTIME..MTIMECMP => self.time = with_half(self.time, high, data),
            MTIMECMP..TMDS => {
                self.compare[processor] = with_half(self.compare[processor], high, data)
            }
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
