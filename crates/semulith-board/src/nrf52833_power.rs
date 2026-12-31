//! The power control of the nRF52833 (product specification, §5.3), unit `nrf52833-power-lab-v0`: the supply and its
//! early warning, the supply of the USB socket, the sections of the memory, the deepest sleep, and why the chip was reset.
//!
//! The board says how high the supply is and whether a USB cable is there. The chip says when its processor sleeps, whether
//! its fast clock runs, and by what it is reset. The answer to a change can be that the chip has to be reset.
//!
//! This device shares its 4 KiB of addresses, its interrupt, and the two registers that enable interrupts with the clock
//! control (§5.4). Each of the two has its own bits there.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `WARNS-AGAIN`: while the supply stays low there is one warning.
//! - `WATCHES-AGAIN`: a comparator that starts to work again warns like one that has just been enabled.
//! - `THRESHOLD-LOW`: the values 0 to 3 stand for 1.3 V to 1.6 V.
//! - `LEVELS`: every level is the nominal or the typical one.
//! - `USB-RESET`: a supply that is there already makes no event after a reset.
//! - `USB-TIME`: the regulator needs 1 ms.
//! - `USB-OFF`: a regulator without its supply, or without a USB device that is enabled, is not ready.
//! - `OFF-OTHER`, `OFF-READ`: only a 1 turns the chip off, and the register reads 0.
//! - `RAM-MISSING`: the bits of sections that the chip does not have are kept and do nothing.
//! - `RAM-TIME`: a section comes on at once.
//! - `RAMSTATUS-RESET`: the register shows the sections as they are, after a reset too.
use crate::nrf52_bus::{Block, Kind, Signals};

/// The task for a constant latency.
pub const CONSTLAT: u32 = 30;
/// The task for low power.
pub const LOWPWR: u32 = 31;
/// The event when the supply falls below the threshold.
pub const POFWARN: u32 = 2;
/// When the processor goes to sleep.
pub const SLEEPENTER: u32 = 5;
/// When it wakes up.
pub const SLEEPEXIT: u32 = 6;
/// When the supply of the USB socket comes.
pub const USBDETECTED: u32 = 7;
/// When it goes.
pub const USBREMOVED: u32 = 8;
/// When the regulator for it has settled.
pub const USBPWRRDY: u32 = 9;

/// Offset of the register that says why the chip was reset.
pub const RESETREAS: u64 = 0x400;
/// Of the old register for the state of the memory.
pub const RAMSTATUS: u64 = 0x428;
/// Of the state of the USB supply.
pub const USBREGSTATUS: u64 = 0x438;
/// Of the register that turns the chip off.
pub const SYSTEMOFF: u64 = 0x500;
/// Of the settings for the warning.
pub const POFCON: u64 = 0x510;
/// Of the first byte that outlives a reset.
pub const GPREGRET: u64 = 0x51C;
/// Of the second one.
pub const GPREGRET2: u64 = 0x520;
/// Of the switch for the converter.
pub const DCDCEN: u64 = 0x578;
/// Of the register that says where the supply is connected.
pub const MAINREGSTATUS: u64 = 0x640;
/// Of the first part of the memory. The others follow, 16 bytes apart.
pub const RAM: u64 = 0x900;

/// How many parts the memory has.
pub const PARTS: usize = 9;
/// The register of a part has the switches of its sections in the lower half, and their retention in the upper one.
const SECTIONS_ON: u32 = 0xFFFF;
/// The bits of [`RESETREAS`].
const REASONS: u32 = 0x001F_000F;
/// `POFCON`: the comparator is enabled.
const WATCH: u32 = 1;
/// And both thresholds.
const THRESHOLDS: u32 = 0xF << 8 | 0xF << 1;
/// How far the supply has to rise above the threshold, in millivolts (§5.3.8.4, typical).
const HYSTERESIS: u32 = 50;
/// Below this the chip is reset, in millivolts (§5.3.8.4, typical).
const BROWNOUT: u32 = 1600;
/// Microseconds until the USB regulator has settled (§5.3.8.6, typical).
const SETTLING: u32 = 1000;

/// What wakes the chip from its deepest sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waker {
    /// A pin.
    Pin,
    /// The low-power comparator.
    Comparator,
    /// A debugger.
    Debugger,
    /// The field of an NFC reader.
    Field,
    /// The supply of the USB socket.
    Usb,
}

/// Why the chip is reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reset {
    /// The supply has come.
    PowerOn,
    /// The supply was too low.
    Brownout,
    /// The reset pin.
    Pin,
    /// The watchdog.
    Watchdog,
    /// A program asked the processor for it.
    Soft,
    /// The processor could not go on.
    Lockup,
    /// The chip wakes up from its deepest sleep.
    WakeUp(Waker),
}

/// What a reset may spare (§5.3.6.8). It always reaches the processor and the other devices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The settings of the pins.
    Pins,
    /// The components for a debugger, and the clock of the trace port.
    Debug,
    /// The watchdog.
    Watchdog,
    /// The registers that are called retained.
    Retained,
    /// The register for the reasons.
    Reasons,
}

impl Reset {
    /// Its bit in [`RESETREAS`]. A supply that comes has none.
    #[must_use]
    pub const fn reason(self) -> u32 {
        match self {
            Self::PowerOn | Self::Brownout => 0,
            Self::Pin => 1,
            Self::Watchdog => 1 << 1,
            Self::Soft => 1 << 2,
            Self::Lockup => 1 << 3,
            Self::WakeUp(Waker::Pin) => 1 << 16,
            Self::WakeUp(Waker::Comparator) => 1 << 17,
            Self::WakeUp(Waker::Debugger) => 1 << 18,
            Self::WakeUp(Waker::Field) => 1 << 19,
            Self::WakeUp(Waker::Usb) => 1 << 20,
        }
    }

    /// Whether it reaches a part of the chip.
    #[must_use]
    pub const fn reaches(self, part: Part) -> bool {
        match part {
            Part::Pins => !matches!(self, Self::WakeUp(_)),
            Part::Debug | Part::Watchdog => !matches!(self, Self::Soft | Self::Lockup),
            Part::Retained => !matches!(self, Self::Soft | Self::Lockup | Self::WakeUp(_)),
            Part::Reasons => matches!(self, Self::PowerOn | Self::Brownout),
        }
    }
}

/// The supply of the chip, in millivolts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Supply {
    /// At the pin VDD. In the mode for a high voltage the chip makes it itself.
    pub vdd: u32,
    /// At the pin VDDH, if the chip is supplied there.
    pub vddh: Option<u32>,
}

/// What a section of the memory does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// It can be used.
    IsOn,
    /// It cannot be used, and keeps what it has.
    IsKept,
    /// It loses what it has.
    IsOff,
}

/// The power control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Power {
    signals: Signals,
    reasons: u32,
    has_constant_latency: bool,
    /// `POFCON`, `GPREGRET` and `GPREGRET2`, `DCDCEN`, and the parts of the memory.
    warning: u32,
    bytes: [u32; 2],
    converter: u32,
    parts: [u32; PARTS],
    supply: Supply,
    /// Whether the two voltages count as low, as the comparators see them.
    is_low: [bool; 2],
    has_fast_clock: bool,
    sleeps: bool,
    is_off: bool,
    /// The USB socket has its supply.
    has_usb: bool,
    /// The USB device is enabled.
    needs_usb: bool,
    /// Microseconds until the regulator is ready, while it is on.
    settles: Option<u32>,
}

impl Power {
    /// The power control when the supply has come.
    #[must_use]
    pub const fn new(supply: Supply) -> Self {
        Self {
            signals: Signals::new(),
            reasons: 0,
            has_constant_latency: false,
            warning: 0,
            bytes: [0; 2],
            converter: 0,
            parts: [SECTIONS_ON; PARTS],
            supply,
            is_low: [false; 2],
            has_fast_clock: true,
            sleeps: false,
            is_off: false,
            has_usb: false,
            needs_usb: false,
            settles: None,
        }
    }

    /// The chip is reset.
    pub fn reset(&mut self, why: Reset) {
        let mut fresh = Self::new(self.supply);
        fresh.has_usb = self.has_usb;
        if !why.reaches(Part::Retained) {
            (fresh.bytes, fresh.parts) = (self.bytes, self.parts);
        }
        if !why.reaches(Part::Reasons) {
            fresh.reasons = self.reasons | why.reason();
        }
        *self = fresh;
    }

    /// The supply.
    #[must_use]
    pub const fn supplied(&self) -> Supply {
        self.supply
    }

    /// The supply is another one now. The answer is whether the chip has to be reset.
    pub fn supply(&mut self, supply: Supply) -> Option<Reset> {
        let was_enough = self.supply.vdd >= BROWNOUT;
        self.supply = supply;
        self.compare();
        (was_enough && supply.vdd < BROWNOUT).then_some(Reset::Brownout)
    }

    /// The supply of the USB socket comes or goes. The answer is whether the chip has to be reset.
    pub fn usb_supply(&mut self, is_there: bool) -> Option<Reset> {
        let has_changed = self.has_usb != is_there;
        self.has_usb = is_there;
        if self.is_off {
            return (has_changed && is_there).then_some(Reset::WakeUp(Waker::Usb));
        }
        if has_changed {
            self.happen(if is_there { USBDETECTED } else { USBREMOVED });
        }
        self.regulate();
        None
    }

    /// The USB device is enabled, or not any more.
    pub fn usb_device(&mut self, is_enabled: bool) {
        self.needs_usb = is_enabled;
        self.regulate();
    }

    /// The processor goes to sleep, or wakes up.
    pub fn sleep(&mut self, sleeps: bool) {
        if self.sleeps != sleeps {
            self.sleeps = sleeps;
            self.happen(if sleeps { SLEEPENTER } else { SLEEPEXIT });
        }
    }

    /// Whether the processor sleeps.
    #[must_use]
    pub const fn is_asleep(&self) -> bool {
        self.sleeps
    }

    /// The fast clock runs, or it stands.
    pub fn fast_clock(&mut self, runs: bool) {
        self.has_fast_clock = runs;
        self.compare();
    }

    /// A microsecond.
    pub fn step(&mut self) {
        if let Some(left @ 1..) = self.settles {
            self.settles = Some(left - 1);
            if left == 1 {
                self.happen(USBPWRRDY);
            }
        }
    }

    /// Whether the chip is in its deepest sleep. Only a reset ends it.
    #[must_use]
    pub const fn is_off(&self) -> bool {
        self.is_off
    }

    /// Whether a program wants the processor and the interconnect to answer always as fast.
    #[must_use]
    pub const fn has_constant_latency(&self) -> bool {
        self.has_constant_latency
    }

    /// Whether the flash cannot be written now, because the supply is low.
    #[must_use]
    pub fn locks_the_flash(&self) -> bool {
        self.is_low.contains(&true)
    }

    /// What a section of the memory does.
    #[must_use]
    pub fn section(&self, part: usize, section: u32) -> Section {
        let bits = self.parts[part] >> section;
        if bits & 1 != 0 && !self.is_off {
            Section::IsOn
        } else if bits >> 16 & 1 != 0 {
            Section::IsKept
        } else {
            Section::IsOff
        }
    }

    /// The comparators look at the supply.
    fn compare(&mut self) {
        let was_low = self.is_low;
        let watches = self.warning & WATCH != 0 && self.has_fast_clock && !self.is_off;
        let is_low = |voltage: u32, threshold: u32, was_low: bool| {
            watches && voltage < threshold + if was_low { HYSTERESIS } else { 0 }
        };
        let (vdd, vddh) = (self.warning >> 1 & 0xF, self.warning >> 8 & 0xF);
        self.is_low = [
            is_low(self.supply.vdd, 1300 + 100 * vdd, was_low[0]),
            (self.supply.vddh).is_some_and(|high| is_low(high, 2700 + 100 * vddh, was_low[1])),
        ];
        if self.locks_the_flash() && !was_low.contains(&true) {
            self.happen(POFWARN);
        }
    }

    /// The regulator for USB is on while its supply is there and the USB device is enabled.
    fn regulate(&mut self) {
        let is_on = self.has_usb && self.needs_usb;
        self.settles = is_on.then(|| self.settles.unwrap_or(SETTLING));
    }

    /// Two parts of the memory have a bit in the old register together: their first sections.
    fn ram_status(&self) -> u32 {
        let is_on = |part: usize| self.parts[part] & 1;
        (0..4).fold(0, |bits, pair| {
            bits | (is_on(2 * pair) | is_on(2 * pair + 1)) << pair
        })
    }
}

static KIND: Kind = Kind {
    tasks: 1 << CONSTLAT | 1 << LOWPWR,
    events: 1 << POFWARN
        | 1 << SLEEPENTER
        | 1 << SLEEPEXIT
        | 1 << USBDETECTED
        | 1 << USBREMOVED
        | 1 << USBPWRRDY,
    shortcuts: &[],
    has_inten: false,
};

/// Which part of the memory an offset belongs to, and which of its registers it is.
fn ram_place(offset: u64) -> Option<(usize, u64)> {
    let (part, register) = (offset.checked_sub(RAM)? as usize / 0x10, offset % 0x10);
    (part < PARTS && register < 0xC).then_some((part, register))
}

impl Block for Power {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        self.has_constant_latency = task == CONSTLAT;
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let is_ready = self.settles == Some(0);
        match offset {
            RESETREAS => Some(self.reasons),
            RAMSTATUS => Some(self.ram_status()),
            USBREGSTATUS => Some(u32::from(is_ready) << 1 | u32::from(self.has_usb)),
            POFCON => Some(self.warning),
            GPREGRET => Some(self.bytes[0]),
            GPREGRET2 => Some(self.bytes[1]),
            DCDCEN => Some(self.converter),
            MAINREGSTATUS => Some(self.supply.vddh.is_some().into()),
            // The one that turns the chip off can only be written.
            _ => ram_place(offset).map(|(part, _)| self.parts[part]),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            RESETREAS => self.reasons &= !data & REASONS,
            SYSTEMOFF => {
                if data == 1 {
                    self.is_off = true;
                    self.settles = None;
                    self.compare();
                }
            }
            POFCON => {
                self.warning = data & (WATCH | THRESHOLDS);
                self.compare();
            }
            GPREGRET => self.bytes[0] = data & 0xFF,
            GPREGRET2 => self.bytes[1] = data & 0xFF,
            DCDCEN => self.converter = data & 1,
            _ => match ram_place(offset)? {
                (part, 0) => self.parts[part] = data,
                (part, 4) => self.parts[part] |= data,
                (part, _) => self.parts[part] &= !data,
            },
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
