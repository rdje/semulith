//! The pads of the RP2040 (data sheet, §2.19.4), unit `rp2040-pads-lab-v0`: what stands between a pin's function
//! and the wire outside.
//!
//! Each bank of pins has its own block with a register for each pad, and one model of [`Pads`]: 32 for the board,
//! of which two are those of the debug port, and six for the flash memory. These six come in the order SCLK, SD0,
//! SD1, SD2, SD3 and SS, while the block with their functions has SS second.
//!
//! Whoever composes the chip says what the function of a pin does, with [`Pads::drive`], and whoever composes a
//! board says what is connected to it, with [`Pads::connect`]. A pad has then a level, and the chip sees it.
//! Levels are low or high. How strong a pad drives, and how fast, is told but changes none.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Pads::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `INPUT-OFF`: the chip sees a low level where the input is switched off.
//! - `FLOATING`: a pad that nothing drives or pulls is low. [`Pads::is_floating`] tells it.
//! - `CONFLICT`: if the chip and an outside part drive a pad to different levels, it has that of the outside
//!   part. [`Pads::is_fought_over`] tells it.
use crate::rp2040_bus::{Block, Change};
use crate::rp2040_io::Drive;

/// Offset of the register that chooses the voltage. The pad `n` has its register 4 times `n + 1` further.
pub const VOLTAGE_SELECT: u64 = 0x0;

const OD: u32 = 1 << 7;
const IE: u32 = 1 << 6;
const DRIVE: u32 = 4;
const PUE: u32 = 1 << 3;
const PDE: u32 = 1 << 2;
const SCHMITT: u32 = 1 << 1;
const SLEWFAST: u32 = 1;
const FIELDS: u32 = 0xFF;

/// What a reset leaves in a pad of a pin for the board.
const USUAL: u32 = IE | 1 << DRIVE | PDE | SCHMITT;
/// Without a pull.
const FREE: u32 = IE | 1 << DRIVE | SCHMITT;
/// Pulled up.
const UP: u32 = FREE | PUE;

/// What is connected to a pad outside the chip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outside {
    /// Nothing.
    #[default]
    Open,
    /// A resistor to a supply, or to ground.
    Pulled(bool),
    /// A part that drives it.
    Driven(bool),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pad {
    control: u32,
    wants: Drive,
    outside: Outside,
    level: bool,
}

impl Pad {
    fn has(&self, bit: u32) -> bool {
        self.control & bit != 0
    }

    /// The level that the chip drives, if it does.
    fn driven(&self) -> Option<bool> {
        (self.wants.is_enabled && !self.has(OD)).then_some(self.wants.level)
    }

    fn settle(&mut self) {
        self.level = match (self.outside, self.driven()) {
            (Outside::Driven(level), _) | (_, Some(level)) | (Outside::Pulled(level), None) => {
                level
            }
            (Outside::Open, None) => match (self.has(PUE), self.has(PDE)) {
                (true, true) => self.level,
                (is_up, _) => is_up,
            },
        };
    }
}

/// The pads of one bank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pads {
    pads: Vec<Pad>,
    starts: &'static [u32],
    is_for_1v8: bool,
    off_map: u64,
}

impl Pads {
    fn new(starts: &'static [u32]) -> Self {
        let pad = |control: &u32| Pad {
            control: *control,
            wants: Drive::default(),
            outside: Outside::Open,
            level: false,
        };
        let mut pads = Self {
            pads: starts.iter().map(pad).collect(),
            starts,
            is_for_1v8: false,
            off_map: 0,
        };
        pads.reset();
        pads
    }

    /// The pads of the 30 pins for the board, and behind them SWCLK and SWD, after a power-up.
    #[must_use]
    pub fn user() -> Self {
        const STARTS: [u32; 32] = {
            let mut starts = [USUAL; 32];
            (starts[30], starts[31]) = (UP | OD, UP);
            starts
        };
        Self::new(&STARTS)
    }

    /// The pads for the flash memory: SCLK, SD0, SD1, SD2, SD3 and SS.
    #[must_use]
    pub fn flash() -> Self {
        Self::new(&[USUAL, FREE, FREE, FREE, FREE, UP])
    }

    /// A reset of the block. What drives the pads stays as it is, inside and outside.
    pub fn reset(&mut self) {
        self.is_for_1v8 = false;
        for (pad, start) in self.pads.iter_mut().zip(self.starts) {
            pad.control = *start;
            pad.settle();
        }
    }

    /// The function of the pin of the pad `pad` does this now.
    pub fn drive(&mut self, pad: usize, wants: Drive) {
        self.pads[pad].wants = wants;
        self.pads[pad].settle();
    }

    /// This is connected to the pad `pad` outside.
    pub fn connect(&mut self, pad: usize, outside: Outside) {
        self.pads[pad].outside = outside;
        self.pads[pad].settle();
    }

    /// The level on the wire.
    #[must_use]
    pub fn level(&self, pad: usize) -> bool {
        self.pads[pad].level
    }

    /// The level that the chip sees.
    #[must_use]
    pub fn input(&self, pad: usize) -> bool {
        self.pads[pad].has(IE) && self.pads[pad].level
    }

    /// Whether nothing drives the pad or pulls it, so that its level is a matter of chance.
    #[must_use]
    pub fn is_floating(&self, pad: usize) -> bool {
        let pad = &self.pads[pad];
        pad.outside == Outside::Open && pad.driven().is_none() && !pad.has(PUE | PDE)
    }

    /// Whether the chip and an outside part drive the pad to different levels.
    #[must_use]
    pub fn is_fought_over(&self, pad: usize) -> bool {
        let pad = &self.pads[pad];
        matches!((pad.outside, pad.driven()), (Outside::Driven(one), Some(other)) if one != other)
    }

    /// The level to which the chip drives the pad. `None` if it does not.
    #[must_use]
    pub fn driven(&self, pad: usize) -> Option<bool> {
        self.pads[pad].driven()
    }

    /// How strong the pad drives, in mA.
    #[must_use]
    pub fn strength(&self, pad: usize) -> u32 {
        [2, 4, 8, 12][(self.pads[pad].control >> DRIVE & 3) as usize]
    }

    /// Whether its output changes fast.
    #[must_use]
    pub fn is_fast(&self, pad: usize) -> bool {
        self.pads[pad].has(SLEWFAST)
    }

    /// Whether its input needs a larger change of the voltage to change again (a Schmitt trigger).
    #[must_use]
    pub fn has_hysteresis(&self, pad: usize) -> bool {
        self.pads[pad].has(SCHMITT)
    }

    /// Whether the inputs of the bank are set for a supply of 1.8 V.
    #[must_use]
    pub const fn is_for_1v8(&self) -> bool {
        self.is_for_1v8
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for Pads {
    fn read(&mut self, offset: u64) -> Option<u32> {
        match (offset / 4).checked_sub(1) {
            None => Some(self.is_for_1v8.into()),
            Some(pad) => self.pads.get(pad as usize).map(|pad| pad.control),
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let new = change.of(self.read(offset)?, data);
        match (offset / 4).checked_sub(1) {
            None => self.is_for_1v8 = new & 1 != 0,
            Some(pad) => {
                let pad = &mut self.pads[pad as usize];
                pad.control = new & FIELDS;
                pad.settle();
            }
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
