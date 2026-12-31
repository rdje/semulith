//! The reset controller of the RP2350 (data sheet, §7.5), unit `rp2350-resets-lab-v0`: 29 parts of the chip
//! that wait after a power-up until a program lets them go.
//!
//! The block holds bits and no time. Whoever composes the chip asks with [`Resets::is_held`] which parts stand
//! still, puts a part back when it begins to be held, and calls [`Resets::watchdog_fires`].
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Resets::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `DONE-DELAY`: none. A part that is let go is out of reset at once.
//! - `WATCHDOG-HELD`: a part that the watchdog resets is held afterwards, as after a power-up, until a program
//!   lets it go. The RP2040 has the same open point, and its model the same answer.
//! - `WATCHDOG-SELECT`: the watchdog leaves `WDSEL` as it is.
use crate::rp2040_bus::{Block, Change};

/// Offset of the register that holds parts in reset.
pub const RESET: u64 = 0x0;
/// Offset of the register that says which parts the watchdog resets.
pub const WDSEL: u64 = 0x4;
/// Offset of the register that says which parts are out of reset.
pub const RESET_DONE: u64 = 0x8;

/// A part of the chip that this block can hold in reset. Its number is that of its bit (Table 535).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Part {
    /// The converter for analogue inputs.
    Adc,
    /// The registers of the bus fabric.
    Busctrl,
    /// The DMA controller.
    Dma,
    /// The fast serial output for a screen.
    Hstx,
    /// The first I²C controller.
    I2c0,
    /// The second I²C controller.
    I2c1,
    /// The functions of the pins.
    IoBank0,
    /// The functions of the flash memory's pins.
    IoQspi,
    /// JTAG.
    Jtag,
    /// The pads of the pins.
    PadsBank0,
    /// The pads of the flash memory's pins.
    PadsQspi,
    /// The first programmable block.
    Pio0,
    /// The second programmable block.
    Pio1,
    /// The third programmable block.
    Pio2,
    /// The PLL for the system's clock.
    PllSys,
    /// The PLL for the USB controller's clock.
    PllUsb,
    /// The pulse-width modulator.
    Pwm,
    /// The calculator of SHA-256.
    Sha256,
    /// The first SPI controller.
    Spi0,
    /// The second SPI controller.
    Spi1,
    /// The system's configuration.
    Syscfg,
    /// The system's description.
    Sysinfo,
    /// The testbench manager.
    Tbman,
    /// The first timer.
    Timer0,
    /// The second timer.
    Timer1,
    /// The source of random numbers.
    Trng,
    /// The first serial port.
    Uart0,
    /// The second serial port.
    Uart1,
    /// The USB controller.
    Usbctrl,
}

/// The bits that stand for a part.
const PARTS: u32 = (1 << 29) - 1;

/// One block: which parts it holds, and which ones the watchdog resets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resets {
    reset: u32,
    wdsel: u32,
    off_map: u64,
}

carried!(Resets {
    reset,
    wdsel,
    off_map
});

impl Default for Resets {
    fn default() -> Self {
        Self::new()
    }
}

impl Resets {
    /// The block after a power-up: every part is held.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            reset: PARTS,
            wdsel: 0,
            off_map: 0,
        }
    }

    /// The reset that the power-on state machine gives to this block (§7.5.2).
    pub const fn reset(&mut self) {
        *self = Self {
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Whether `part` is held in reset.
    #[must_use]
    pub const fn is_held(&self, part: Part) -> bool {
        self.reset >> part as u8 & 1 != 0
    }

    /// The watchdog fires: it resets the parts that `WDSEL` names.
    pub const fn watchdog_fires(&mut self) {
        self.reset |= self.wdsel;
    }

    /// Accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }
}

impl Block for Resets {
    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            RESET => Some(self.reset),
            WDSEL => Some(self.wdsel),
            RESET_DONE => Some(!self.reset & PARTS),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            RESET => self.reset = change.of(self.reset, data) & PARTS,
            WDSEL => self.wdsel = change.of(self.wdsel, data) & PARTS,
            _ => return None,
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
