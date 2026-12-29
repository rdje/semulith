//! A serial interface of the FE310-G002 (manual v1p7, §19), unit `sifive-spi-lab-v0`: it exchanges frames of up
//! to 8 bits with the devices on its lines, and can show a flash memory as if it were memory.
//!
//! The chip has three. The first has the flash behind it ([`Shape::flash`]), and [`Spi::read`] is a read of its
//! window. [`Spi::advance`] lets cycles of the clock of the bus pass. What hangs on the lines implements [`Wires`].
//! The model exchanges whole frames, not bits.
//!
//! The manual leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `RESERVED`, `RESERVED-BITS`: they read 0 and ignore writes. [`Spi::off_map`] counts the accesses to an
//!   offset without a register.
//! - `QUEUES-RESET`: a reset empties both queues.
//! - `DEPTH`: how many frames a queue holds is a parameter ([`Shape::depth`]).
//! - `HOLD-RELEASE`: what ends the hold of a pin takes effect with the next cycle.
//! - `FRAME-TIME`: a frame leaves its queue when it begins, and its answer arrives with the last edge of the clock.
//! - `VALUES`: a protocol of 3 is that of 0, a chip-select mode of 1 that of 0, and more than 8 bits are 8; more
//!   than 4 bytes of address are 4.
//! - `LANES`: two or four lines take the bits in the order in which one line would, and a last cycle may be short.
//! - `RXDATA-EMPTY`: the data of an empty queue are 0.
//! - `RX-FULL`: an answer that finds its queue full is lost.
//! - `WATERMARK-EQUAL`: a pending bit is its comparison, so it falls when the count is equal to the mark.
//! - `INTERLOCK-READS`: a register reads what was written last, also while the transfer goes on without it, and
//!   the marks and the interrupt enables do not wait for a transfer.
//! - `FLASH-ADDRESS`: the address is the offset in the window, its highest byte first.
//! - `FLASH-PAD-REST`: after the first 8 bits nothing is driven.
//! - `FLASH-SEQUENTIAL-END`: a command goes on until a read elsewhere, or until a register gets another value.
//! - `FLASH-QUEUE`: frames in the queue wait while the block shows the flash.
//! - `FLASH-SELECT`: a read of the window moves the pin whatever `csmode` says.
//! - `FLASH-WIDTH`: reads of 8, 16 and 32 bits are answered, and wider ones refused with an access fault.
//! - `FLASH-TIME`: a read of the window takes no time.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;

/// Offset of the divisor of the serial clock.
pub const SCKDIV: u64 = 0x00;
/// Offset of the phase and the polarity of the serial clock.
pub const SCKMODE: u64 = 0x04;
/// Offset of the number of the chip-select pin that the block moves.
pub const CSID: u64 = 0x10;
/// Offset of the levels of the chip-select pins at rest.
pub const CSDEF: u64 = 0x14;
/// Offset of the way the block moves the pin.
pub const CSMODE: u64 = 0x18;
/// Offset of the delays between the pin and the clock.
pub const DELAY0: u64 = 0x28;
/// Offset of the delays between frames.
pub const DELAY1: u64 = 0x2C;
/// Offset of the delay with which a bit is sampled, in cycles.
pub const EXTRADEL: u64 = 0x38;
/// Offset of the delay with which a bit is sampled, in stages.
pub const SAMPLEDEL: u64 = 0x3C;
/// Offset of the form of a frame.
pub const FMT: u64 = 0x40;
/// Offset of the queue of frames to be sent.
pub const TXDATA: u64 = 0x48;
/// Offset of the queue of answers.
pub const RXDATA: u64 = 0x4C;
/// Offset of the mark of the first queue.
pub const TXMARK: u64 = 0x50;
/// Offset of the mark of the second queue.
pub const RXMARK: u64 = 0x54;
/// Offset of the bit that shows the flash.
pub const FCTRL: u64 = 0x60;
/// Offset of the form of a command to the flash.
pub const FFMT: u64 = 0x64;
/// Offset of the interrupt enables.
pub const IE: u64 = 0x70;
/// Offset of the interrupts that are pending.
pub const IP: u64 = 0x74;

/// Bit 31 of `txdata` and of `rxdata`: the first queue is full, the second one empty.
const FULL_OR_EMPTY: u32 = 1 << 31;
/// The values of `csmode`.
const HOLD: u32 = 2;
const OFF: u32 = 3;
/// `fmt`: the lowest bit first, and nothing to be received.
const LSB: u32 = 1 << 2;
const TX: u32 = 1 << 3;
/// `ffmt`: a command is sent.
const CMD_EN: u32 = 1;

/// What the block does. Nothing is under way.
const IDLE: u8 = 0;
/// The pin has moved, and the first edge is to come.
const LEADS: u8 = 1;
/// The bits go over the lines.
const SHIFTS: u8 = 2;
/// The last edge has passed, and the pin is to move back.
const TRAILS: u8 = 3;

/// How a block is made (Table 64).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// How many chip-select pins it has.
    pub selects: u32,
    /// It can show a flash memory.
    pub flash: bool,
    /// How many frames each queue holds.
    pub depth: usize,
}

/// What goes over the data lines while the clock runs without a pause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// `sckmode`: the phase in bit 0 and the polarity in bit 1.
    pub mode: u32,
    /// How many data lines are used: 1, 2 or 4.
    pub lanes: u32,
    /// How many bits, up to 8.
    pub bits: u32,
    /// What the block drives, the first bit in bit 7. `None` if it lets the lines go.
    pub sent: Option<u8>,
}

/// What hangs on the lines.
pub trait Wires {
    /// The chip-select pins have moved: the level of each, the first in bit 0.
    fn select(&mut self, levels: u32);
    /// A frame passes. The answer is what comes back in the same time, the first bit in bit 7.
    fn transfer(&mut self, frame: Frame) -> u8;
}

/// One block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spi {
    selects: u32,
    flash: bool,
    depth: usize,
    /// The registers, each at its word.
    written: [u32; 30],
    /// What of them is in force: a transfer goes on with what it began with.
    used: [u32; 30],
    tx: VecDeque<u8>,
    rx: VecDeque<u8>,
    phase: u8,
    /// Cycles to the end of this phase.
    left: u64,
    /// Cycles in which no frame may begin.
    rest: u64,
    frame: u8,
    /// The pin that `csid` names is away from its level at rest.
    is_selected: bool,
    levels: u32,
    /// Where a command to the flash would go on.
    goes_on: Option<u32>,
    off_map: u64,
}

carried!(Spi {
    selects,
    flash,
    depth,
    written,
    used,
    tx,
    rx,
    phase,
    left,
    rest,
    frame,
    is_selected,
    levels,
    goes_on,
    off_map
});

impl Spi {
    /// A block after a reset.
    ///
    /// # Panics
    /// If the number of chip-select pins is not a power of two up to 32, or a queue holds nothing.
    #[must_use]
    pub fn new(shape: Shape) -> Self {
        let Shape {
            selects,
            flash,
            depth,
        } = shape;
        assert!(
            selects.is_power_of_two() && selects <= 32,
            "1, 2, 4, 8, 16 or 32 pins"
        );
        assert!(depth > 0, "a queue holds at least one frame");
        let mut written = [0; 30];
        let mut has = |offset: u64, value| written[offset as usize / 4] = value;
        has(SCKDIV, 3);
        has(CSDEF, u32::MAX >> (32 - selects));
        has(DELAY0, 0x0001_0001);
        has(DELAY1, 0x0000_0001);
        has(FMT, if flash { 0x0008_0008 } else { 0x0008_0000 });
        has(TXMARK, flash.into());
        has(FCTRL, flash.into());
        has(FFMT, if flash { 0x0003_0007 } else { 0 });
        Self {
            selects,
            flash,
            depth,
            written,
            used: written,
            tx: VecDeque::new(),
            rx: VecDeque::new(),
            phase: IDLE,
            left: 0,
            rest: 0,
            frame: 0,
            is_selected: false,
            levels: u32::MAX >> (32 - selects),
            goes_on: None,
            off_map: 0,
        }
    }

    /// The reset that the chip gives its devices. The pins move with the next cycle.
    pub fn reset(&mut self) {
        let (selects, flash, depth) = (self.selects, self.flash, self.depth);
        let shape = Shape {
            selects,
            flash,
            depth,
        };
        *self = Self {
            levels: self.levels,
            off_map: self.off_map,
            ..Self::new(shape)
        };
    }

    /// Let `cycles` of the clock of the bus pass.
    pub fn advance(&mut self, mut cycles: u64, wires: &mut impl Wires) {
        loop {
            if self.phase == IDLE {
                self.take_over(wires);
                let pause = self.rest.min(cycles);
                self.rest -= pause;
                if self.tx.is_empty() || self.shows_flash() || self.rest > 0 {
                    return;
                }
                cycles -= pause;
                self.begin(wires);
            }
            let passed = self.left.min(cycles);
            self.left -= passed;
            cycles -= passed;
            if self.left > 0 {
                return;
            }
            self.end_phase(wires);
        }
    }

    /// A read of the flash's window, `offset` from its start. The composing board refuses writes.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for more than 32 bits, or if the block has no such window.
    pub fn read(
        &mut self,
        offset: u64,
        width: AccessWidth,
        wires: &mut impl Wires,
    ) -> Result<u64, Failure> {
        if !offset.is_multiple_of(width.bytes()) {
            return Err(Failure::Misaligned);
        }
        if width == AccessWidth::D || !self.flash {
            return Err(Failure::AccessFault);
        }
        if self.written(FCTRL) == 0 {
            return Ok(0);
        }
        // The transfer that is under way ends before the block shows the flash.
        while self.phase != IDLE {
            self.left = 0;
            self.end_phase(wires);
        }
        self.take_over(wires);
        let from = offset as u32;
        if self.goes_on != Some(from) {
            self.command(from, wires);
        }
        let lanes = lanes(self.used(FFMT) >> 12);
        let mut value = 0;
        for byte in 0..width.bytes() {
            value |= u64::from(self.pass(lanes, 8, None, wires)) << (8 * byte);
        }
        self.goes_on = Some(from.wrapping_add(width.bytes() as u32));
        Ok(value)
    }

    /// The levels of the chip-select pins, the first in bit 0.
    #[must_use]
    pub fn levels(&self) -> u32 {
        self.levels
    }

    /// The clock's line is high between two frames.
    #[must_use]
    pub fn rests_high(&self) -> bool {
        self.used(SCKMODE) & 0b10 != 0
    }

    /// The block's interrupt.
    #[must_use]
    pub fn interrupt(&self) -> bool {
        self.pending() & self.written(IE) != 0
    }

    /// Accesses to an offset without a register, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    fn written(&self, offset: u64) -> u32 {
        self.written[offset as usize / 4]
    }

    fn used(&self, offset: u64) -> u32 {
        self.used[offset as usize / 4]
    }

    fn shows_flash(&self) -> bool {
        self.used(FCTRL) != 0
    }

    /// The two watermarks (§19.17).
    fn pending(&self) -> u32 {
        let is_low = self.tx.len() < self.written(TXMARK) as usize;
        let is_high = self.rx.len() > self.written(RXMARK) as usize;
        u32::from(is_low) | u32::from(is_high) << 1
    }

    /// Cycles in so many halves of a period of the serial clock.
    fn halves(&self, count: u32) -> u64 {
        u64::from(count) * u64::from(self.used(SCKDIV) + 1)
    }

    /// Nothing is under way, so what was written comes into force.
    fn take_over(&mut self, wires: &mut impl Wires) {
        let before = std::mem::replace(&mut self.used, self.written);
        if self.is_selected {
            let differs = |offset: u64| before[offset as usize / 4] ^ self.used(offset);
            let ends = if self.goes_on.is_some() {
                before != self.used
            } else {
                let pin = before[CSID as usize / 4];
                differs(CSMODE) | differs(CSID) | differs(CSDEF) >> pin & 1 | self.used(FCTRL) != 0
            };
            if ends {
                self.deselect(wires);
            }
        }
        self.move_pins(wires);
    }

    fn deselect(&mut self, wires: &mut impl Wires) {
        self.is_selected = false;
        self.goes_on = None;
        self.rest = self.halves(2 * (self.used(DELAY1) & 0xFF));
        self.move_pins(wires);
    }

    fn move_pins(&mut self, wires: &mut impl Wires) {
        let levels = self.used(CSDEF) ^ u32::from(self.is_selected) << self.used(CSID);
        if levels != self.levels {
            self.levels = levels;
            wires.select(levels);
        }
    }

    /// Begin the next frame of the queue.
    fn begin(&mut self, wires: &mut impl Wires) {
        self.frame = self.tx.pop_front().unwrap_or(0);
        if self.used(CSMODE) == OFF || self.is_selected {
            self.shift();
        } else {
            self.is_selected = true;
            self.move_pins(wires);
            self.phase = LEADS;
            let is_early = self.used(SCKMODE) & 1 == 0;
            self.left = self.halves(2 * (self.used(DELAY0) & 0xFF) + u32::from(is_early));
        }
    }

    /// The first edge is there: as many periods as the bits need, without the half after the last edge.
    fn shift(&mut self) {
        let periods = self.bits().div_ceil(lanes(self.used(FMT)));
        self.phase = SHIFTS;
        self.left = self.halves((2 * periods).saturating_sub(1));
    }

    fn bits(&self) -> u32 {
        (self.used(FMT) >> 16).min(8)
    }

    fn end_phase(&mut self, wires: &mut impl Wires) {
        match self.phase {
            LEADS => self.shift(),
            SHIFTS => {
                self.exchange(wires);
                if matches!(self.used(CSMODE), HOLD | OFF) {
                    self.phase = IDLE;
                    self.rest = self.halves(2 * (self.used(DELAY1) >> 16) + 1);
                } else {
                    self.phase = TRAILS;
                    let is_late = self.used(SCKMODE) & 1;
                    self.left = self.halves(2 * (self.used(DELAY0) >> 16) + is_late);
                }
            }
            _ => {
                self.phase = IDLE;
                self.deselect(wires);
            }
        }
    }

    /// The frame has gone over the lines.
    fn exchange(&mut self, wires: &mut impl Wires) {
        let fmt = self.used(FMT);
        let turned = |byte: u8| {
            if fmt & LSB != 0 {
                byte.reverse_bits()
            } else {
                byte
            }
        };
        let lanes = lanes(fmt);
        let drives = lanes == 1 || fmt & TX != 0;
        let answer = self.pass(
            lanes,
            self.bits(),
            drives.then(|| turned(self.frame)),
            wires,
        );
        if fmt & TX == 0 && self.rx.len() < self.depth {
            self.rx.push_back(turned(answer));
        }
    }

    /// Give the lines a frame. The bits that it does not have are 0, both ways.
    fn pass(&self, lanes: u32, bits: u32, sent: Option<u8>, wires: &mut impl Wires) -> u8 {
        let there = (0xFF00_u32 >> bits) as u8;
        let mode = self.used(SCKMODE);
        let sent = sent.map(|byte| byte & there);
        wires.transfer(Frame {
            mode,
            lanes,
            bits,
            sent,
        }) & there
    }

    /// Send the flash a read command for the bytes from `from` on (§19.19).
    fn command(&mut self, from: u32, wires: &mut impl Wires) {
        if self.is_selected {
            self.deselect(wires);
        }
        self.is_selected = true;
        self.move_pins(wires);
        let ffmt = self.used(FFMT);
        if ffmt & CMD_EN != 0 {
            self.pass(lanes(ffmt >> 8), 8, Some((ffmt >> 16) as u8), wires);
        }
        let lanes = lanes(ffmt >> 10);
        for byte in (0..(ffmt >> 1 & 7).min(4)).rev() {
            self.pass(lanes, 8, Some((from >> (8 * byte)) as u8), wires);
        }
        let mut sent = Some((ffmt >> 24) as u8);
        let mut bits = (ffmt >> 4 & 0xF) * lanes;
        while bits > 0 {
            self.pass(lanes, bits.min(8), sent.take(), wires);
            bits = bits.saturating_sub(8);
        }
    }

    /// The bits that a register has. `None` where there is no register that keeps what is written.
    fn fields(&self, offset: u64) -> Option<u32> {
        Some(match offset {
            SCKDIV | EXTRADEL => 0xFFF,
            SCKMODE | CSMODE | IE => 0b11,
            CSID => self.selects - 1,
            CSDEF => u32::MAX >> (32 - self.selects),
            DELAY0 | DELAY1 => 0x00FF_00FF,
            SAMPLEDEL => 0x1F,
            FMT => 0x000F_000F,
            TXMARK | RXMARK => 0b111,
            FCTRL if self.flash => 1,
            FFMT if self.flash => 0xFFFF_3FFF,
            _ => return None,
        })
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        one_word(offset, width)?;
        let value = match offset {
            TXDATA if self.tx.len() == self.depth => FULL_OR_EMPTY,
            TXDATA => 0,
            RXDATA => self.rx.pop_front().map_or(FULL_OR_EMPTY, u32::from),
            IP => self.pending(),
            _ if self.fields(offset).is_some() => self.written(offset),
            _ => {
                self.off_map += 1;
                0
            }
        };
        Ok(value.into())
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Spi::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        one_word(offset, width)?;
        match (offset, self.fields(offset)) {
            (_, Some(fields)) => self.written[offset as usize / 4] = data as u32 & fields,
            (TXDATA, _) if self.tx.len() < self.depth => self.tx.push_back(data as u8),
            (TXDATA | RXDATA, _) => {}
            _ => self.off_map += 1,
        }
        Ok(())
    }
}

/// How many data lines a protocol has (Table 79).
fn lanes(proto: u32) -> u32 {
    match proto & 0b11 {
        1 => 2,
        2 => 4,
        _ => 1,
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
