//! The factory registers of the nRF52833, FICR (product specification, §4.4), unit `nrf52833-ficr-lab-v0`: what the maker
//! has written into the chip. A program can only read them.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `VALUES`: what belongs to one chip alone comes from [`Made`].
//! - `ADDRESS-TYPE-REST`, `ADDRESS-REST`: bits without a meaning are 1, as in flash that is not written.
//! - `CORRECTION-USE`: a program has to bring the correction to the temperature sensor.
use crate::nrf52833_nvmc::{PAGE, PAGES};
use crate::nrf52_bus::{Block, Kind, Signals};

/// The part, by the digits of its name.
pub const PART: u32 = 0x52833;
/// The kilobytes of RAM.
pub const RAM_KILOBYTES: u32 = 128;
/// What the maker writes after the tests of the production.
const TESTED: u32 = 0xBB42_319F;
/// The maker's number in the name of a tag.
const MAKER: u8 = 0x5F;

/// The package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Package {
    /// 73 pins, 7 mm by 7 mm.
    Qi,
    /// 40 pins, 5 mm by 5 mm.
    Qd,
    /// The naked chip.
    Cj,
}

/// What the maker has written into one chip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// No other chip has this number.
    pub identifier: u64,
    /// The root of the keys for encryption, 128 bits.
    pub encryption_root: [u32; 4],
    /// The root of the keys that a device is known by, 128 bits.
    pub identity_root: [u32; 4],
    /// The address for the radio, 48 bits.
    pub address: u64,
    /// Whether that address is a random one.
    pub is_random: bool,
    /// The version, four letters.
    pub variant: [u8; 4],
    /// The package.
    pub package: Package,
    /// The correction of the temperature sensor is a line in each of six segments. Their slopes.
    pub slopes: [u32; 6],
    /// Where each line meets the axis.
    pub intercepts: [u32; 6],
    /// The temperatures at which one segment ends and the next begins.
    pub ends: [u32; 5],
    /// The name of a tag, behind the maker's number.
    pub tag: [u8; 15],
}

/// The registers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    signals: Signals,
    made: Made,
}

impl Facts {
    /// The registers of a chip that was made so.
    #[must_use]
    pub const fn new(made: Made) -> Self {
        Self {
            signals: Signals::new(),
            made,
        }
    }
}

static KIND: Kind = Kind {
    tasks: 0,
    events: 0,
    shortcuts: &[],
    has_inten: false,
};

impl Block for Facts {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let made = &self.made;
        let word = |from: u64| (offset - from) as usize / 4;
        Some(match offset {
            0x010 => PAGE as u32,
            0x014 => PAGES as u32,
            0x060 => made.identifier as u32,
            0x064 => (made.identifier >> 32) as u32,
            0x080..0x090 => made.encryption_root[word(0x080)],
            0x090..0x0A0 => made.identity_root[word(0x090)],
            0x0A0 => !1 | u32::from(made.is_random),
            0x0A4 => made.address as u32,
            0x0A8 => 0xFFFF_0000 | (made.address >> 32) as u32,
            0x100 => PART,
            0x104 => u32::from_be_bytes(made.variant),
            0x108 => match made.package {
                Package::Qi => 0x2004,
                Package::Qd => 0x2007,
                Package::Cj => 0x2008,
            },
            0x10C => RAM_KILOBYTES,
            0x110 => (PAGE * PAGES) as u32 >> 10,
            0x350..0x35C => TESTED,
            0x404..0x41C => made.slopes[word(0x404)],
            0x41C..0x434 => made.intercepts[word(0x41C)],
            0x434..0x448 => made.ends[word(0x434)],
            0x450..0x460 => {
                let at = 4 * word(0x450);
                let byte = |n: usize| match (at + n).checked_sub(1) {
                    Some(behind) => made.tag[behind],
                    None => MAKER,
                };
                u32::from_le_bytes([byte(0), byte(1), byte(2), byte(3)])
            }
            _ => return None,
        })
    }

    fn write(&mut self, _offset: u64, _data: u32) -> Option<()> {
        None
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
