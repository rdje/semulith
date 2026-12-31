//! What the processors reach (§2.2), and how long it takes them.
//!
//! The memories, the ROM and the block of the processors answer at once. A peripheral behind the slower bridge takes three cycles for a
//! read and four for a write (§2.1.4), so a processor waits for one less. How long the flash memory takes depends on its interface and on
//! the cache.
//!
//! The block that controls accesses has no model. What it lets through is what it does after a reset (§10.6): a program in user mode
//! reaches the memories, the flash memory, its own part of the processors' block, and what says which chip this is. Everything else is a
//! fault for it.

use super::{Around, Rest};
use crate::bus::{self, Region};
use crate::rp2040_bus::Block;
use crate::rp2350_psm as psm;
use crate::rp2350_qmi as qmi;
use crate::rp2350_resets::Part;
use crate::rp2350_sio::Side;
use crate::rp2350_xip as xip;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};

macro_rules! regions {
    ($($name:ident $base:literal $size:literal $doc:literal;)*) => {$(
        #[doc = $doc]
        pub const $name: Region = Region { base: $base, size: $size };
    )*};
}
regions! {
    ROM 0 0x8000 "The boot ROM.";
    FLASH 0x1000_0000 0x1000_0000 "The four windows of the flash memory, and that of the cache's maintenance.";
    SRAM 0x2000_0000 0x8_2000 "The ten memories: twice four whose words take turns, and two small ones behind them.";
    APB 0x4000_0000 0x18_0000 "The peripherals behind the slower bridge, 32 KiB for each.";
    FAST 0x5000_0000 0x70_0000 "The DMA controller, USB, the programmable blocks, and three queues.";
    XIP_AUX 0x5050_0000 0x10_0000 "The queues of the cache and of the interface behind it, at their place on the faster bus.";
    SIO 0xD000_0000 0x4_0000 "The block of the processors: for the side that asks, and the other side behind it.";
}

/// The room of a peripheral behind the slower bridge.
const ROOM: u64 = 0x8000;
/// Where the other side of the processors' block begins (§3.1.1).
const OTHER_SIDE: u64 = 0x2_0000;
/// Four memories of 64 KiB whose words take turns.
const LARGE: u64 = 0x4_0000;

const READ_WAITS: u64 = 2;
const WRITE_WAITS: u64 = 3;

/// The places behind the slower bridge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Peripheral {
    Sysinfo,
    Syscfg,
    Clocks,
    Psm,
    Resets,
    Bank(usize),
    Pads(usize),
    Xosc,
    Pll(usize),
    Uart(usize),
    Timer(usize),
    Xip,
    Qmi,
    Watchdog,
    BootRam,
    Rosc,
    Ticks,
    Tbman,
    /// It has no model yet.
    Missing,
    /// Nothing is there.
    Nothing,
}

impl Peripheral {
    /// What is at the place `number`, each of which has 32 KiB (Table 6).
    const fn at(number: u64) -> Self {
        match number {
            0x00 => Self::Sysinfo,
            0x01 => Self::Syscfg,
            0x02 => Self::Clocks,
            0x03 => Self::Psm,
            0x04 => Self::Resets,
            0x05 => Self::Bank(0),
            0x06 => Self::Bank(1),
            0x07 => Self::Pads(0),
            0x08 => Self::Pads(1),
            0x09 => Self::Xosc,
            0x0A => Self::Pll(0),
            0x0B => Self::Pll(1),
            0x0E => Self::Uart(0),
            0x0F => Self::Uart(1),
            0x16 => Self::Timer(0),
            0x17 => Self::Timer(1),
            0x19 => Self::Xip,
            0x1A => Self::Qmi,
            0x1B => Self::Watchdog,
            0x1C => Self::BootRam,
            0x1D => Self::Rosc,
            0x21 => Self::Ticks,
            0x2C => Self::Tbman,
            // ACCESSCTRL, BUSCTRL; SPI, I2C, ADC, PWM; HSTX; TRNG, SHA256, POWMAN; OTP and its data, the debugger's blocks, and the detector of glitches
            0x0C | 0x0D | 0x10..=0x15 | 0x18 | 0x1E..=0x20 | 0x24..=0x2B => Self::Missing,
            _ => Self::Nothing,
        }
    }

    /// The part of the reset controller that holds it. The others are held by the power-on state machine alone.
    const fn part(self) -> Option<Part> {
        Some(match self {
            Self::Sysinfo => Part::Sysinfo,
            Self::Syscfg => Part::Syscfg,
            Self::Bank(0) => Part::IoBank0,
            Self::Bank(_) => Part::IoQspi,
            Self::Pads(0) => Part::PadsBank0,
            Self::Pads(_) => Part::PadsQspi,
            Self::Pll(0) => Part::PllSys,
            Self::Pll(_) => Part::PllUsb,
            Self::Uart(0) => Part::Uart0,
            Self::Uart(_) => Part::Uart1,
            Self::Timer(0) => Part::Timer0,
            Self::Timer(_) => Part::Timer1,
            Self::Tbman => Part::Tbman,
            _ => return None,
        })
    }
}

/// A load from a device, or a store of `data`.
fn access(
    device: &mut dyn Block,
    offset: u64,
    width: AccessWidth,
    data: Option<u64>,
) -> Result<u64, Failure> {
    match data {
        None => device.load(offset, width),
        Some(data) => device.store(offset, width, data).map(|()| 0),
    }
}

/// The chip as the requests of one processor reach it, during one instruction.
pub(super) struct OnBus<'a, A> {
    rest: &'a mut Rest,
    around: &'a mut A,
    which: usize,
    /// It is in machine mode.
    is_secure: bool,
    /// The cycles that the instruction has waited so far.
    waited: u64,
    /// The halves of its word that have been fetched, the first one lowest, and how many bits they are.
    word: (u32, u32),
    /// What it has written to the memories: where, and how many bytes.
    written: Vec<(u64, u64)>,
}

impl<'a, A: Around> OnBus<'a, A> {
    pub(super) fn new(
        rest: &'a mut Rest,
        around: &'a mut A,
        which: usize,
        is_secure: bool,
    ) -> Self {
        Self {
            rest,
            around,
            which,
            is_secure,
            waited: 0,
            word: (0, 0),
            written: Vec::new(),
        }
    }

    /// The cycles that the bus has made the instruction wait.
    pub(super) const fn waited(&self) -> u64 {
        self.waited
    }

    /// The word of the instruction, if one was fetched. A processor that sleeps fetches none.
    pub(super) fn word(&self) -> Option<u32> {
        (self.word.1 != 0).then_some(self.word.0)
    }

    /// What the instruction has written to the memories: where, and how many bytes.
    pub(super) fn written(self) -> Vec<(u64, u64)> {
        self.written
    }

    /// A fault, and a note of it.
    fn refuse<T>(note: &mut u64) -> Result<T, Failure> {
        *note += 1;
        Err(Failure::AccessFault)
    }

    fn load(&mut self, addr: u64, width: AccessWidth) -> Result<u64, Failure> {
        let len = width.bytes();
        if let Some(offset) = ROM.offset(addr, len) {
            let rom = &self.rest.made.rom;
            let byte = |at: u64| rom.get(at as usize).copied().unwrap_or(0);
            return Ok((0..len).fold(0, |value, n| value | u64::from(byte(offset + n)) << (8 * n)));
        }
        if FLASH.offset(addr, len).is_some() {
            return self.window(addr as u32, len as u32, None);
        }
        self.device(addr, width, None)
    }

    fn store(&mut self, addr: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let len = width.bytes();
        if ROM.offset(addr, len).is_some() {
            self.rest.notes.rom_writes += 1;
            return Ok(());
        }
        if FLASH.offset(addr, len).is_some() {
            let bytes = data.to_le_bytes();
            return self
                .window(addr as u32, len as u32, Some(&bytes[..len as usize]))
                .map(|_| ());
        }
        self.device(addr, width, Some(data)).map(|_| ())
    }

    /// Where the ten memories have what is at `addr`, one behind the other as the map shows them.
    fn memory(&mut self, addr: u64, len: u64) -> Option<usize> {
        let offset = SRAM.offset(addr, len)?;
        let bank = if offset < 2 * LARGE {
            offset / LARGE * 4 + offset / 4 % 4
        } else {
            (offset - 2 * LARGE) / 0x1000 + 8
        };
        let is_down = self.rest.settings.powered_down() >> bank & 1 != 0;
        self.rest.notes.powered_down += u64::from(is_down);
        Some(offset as usize)
    }

    /// The flash memory, through the cache or past it.
    fn window(&mut self, addr: u32, len: u32, data: Option<&[u8]>) -> Result<u64, Failure> {
        if self.rest.out & psm::XIP == 0 {
            self.rest.notes.held += 1;
            return Ok(0);
        }
        let is_secure = self.is_secure;
        let (xip, mut behind) = self.rest.flash_lines(self.around.flash());
        let answer = match data {
            Some(data) => xip
                .put(addr, data, is_secure, &mut behind)
                .map(|waits| (0, waits)),
            None => xip.fetch(addr, len, is_secure, &mut behind),
        };
        let (value, waits) = answer.map_err(|_| Failure::AccessFault)?;
        // The block counts from the beginning of the instruction, which may have waited there before.
        self.waited = self.waited.max(waits);
        Ok(value)
    }

    /// A load of a register, or a store of `data`.
    fn device(&mut self, addr: u64, width: AccessWidth, data: Option<u64>) -> Result<u64, Failure> {
        let len = width.bytes();
        if let Some(offset) = SIO.offset(addr, len) {
            return self.processors(offset, width, data);
        }
        if let Some(offset) = APB.offset(addr, len) {
            return self.peripheral(Peripheral::at(offset / ROOM), offset % ROOM, width, data);
        }
        let notes = &mut self.rest.notes;
        if FAST.offset(addr, len).is_none() {
            return Self::refuse(&mut notes.unmapped);
        }
        if !self.is_secure {
            return Self::refuse(&mut notes.forbidden);
        }
        if XIP_AUX.offset(addr, len).is_none() {
            return Self::refuse(&mut notes.unmodelled);
        }
        self.queue(addr - XIP_AUX.base, width, data)
    }

    /// The three queues at their second place (§4.4.6): the one of the cache, and the two of the interface, which stand there as in its own block.
    fn queue(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        let rest = &mut *self.rest;
        if rest.out & psm::XIP == 0 {
            rest.notes.held += 1;
            return Ok(0);
        }
        let (device, offset): (&mut dyn Block, u64) = match offset & !3 {
            0 => (&mut rest.xip, xip::STREAM_FIFO + offset),
            qmi::DIRECT_TX | qmi::DIRECT_RX => (&mut rest.qmi, offset),
            _ => return Self::refuse(&mut rest.notes.unmapped),
        };
        access(device, offset, width, data)
    }

    /// The block of the processors, for the side that asks. The secure side reaches the other one too.
    fn processors(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        let is_other = offset >= OTHER_SIDE;
        if is_other && !self.is_secure {
            return Self::refuse(&mut self.rest.notes.forbidden);
        }
        if self.rest.out & psm::SIO == 0 {
            self.rest.notes.held += 1;
            return Ok(0);
        }
        let side = if self.is_secure && !is_other {
            Side::Secure
        } else {
            Side::NonSecure
        };
        let (sio, which, offset) = (&mut self.rest.sio, self.which, offset % OTHER_SIDE);
        match data {
            None => sio.load(which, side, offset, width),
            Some(data) => sio.store(which, side, offset, width, data).map(|()| 0),
        }
    }

    fn peripheral(
        &mut self,
        place: Peripheral,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        let rest = &mut *self.rest;
        self.waited += if data.is_some() {
            WRITE_WAITS
        } else {
            READ_WAITS
        };
        if place == Peripheral::Nothing {
            return Self::refuse(&mut rest.notes.unmapped);
        }
        if !self.is_secure && place != Peripheral::Sysinfo {
            return Self::refuse(&mut rest.notes.forbidden);
        }
        let is_held = match place {
            Peripheral::Xip | Peripheral::Qmi => rest.out & psm::XIP == 0,
            _ => place.part().is_some_and(|part| rest.resets.is_held(part)),
        };
        if is_held {
            rest.notes.held += 1;
            return Ok(0);
        }
        let Some(device) = rest.block(place) else {
            return Self::refuse(&mut rest.notes.unmodelled);
        };
        let answer = access(device, offset, width, data)?;
        if data.is_some() {
            use Peripheral::{Bank, Clocks, Pads, Pll, Rosc, Xosc};
            let is_wired = matches!(place, Bank(_) | Pads(_));
            if is_wired {
                rest.wiring.rewire();
            }
            rest.is_retimed |= is_wired || matches!(place, Clocks | Xosc | Rosc | Pll(_));
        }
        Ok(answer)
    }
}

impl<A: Around> Environment for OnBus<'_, A> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let answer = self.answer(request)?;
        if let Response::FetchParcel(half) = answer {
            self.word.0 |= u32::from(half) << self.word.1;
            self.word.1 += 16;
        }
        Ok(answer)
    }
}

impl<A: Around> OnBus<'_, A> {
    fn answer(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width) = bus::target(request)?;
        let len = width.bytes();
        if let Some(offset) = self.memory(addr, len) {
            if matches!(request, Request::Store { .. }) {
                self.written.push((addr, len));
            }
            return Ok(bus::memory(
                &mut self.rest.sram,
                request,
                offset,
                len as usize,
            ));
        }
        Ok(match request {
            Request::FetchParcel { .. } => Response::FetchParcel(self.load(addr, width)? as u16),
            Request::Load { .. } => Response::Load(self.load(addr, width)?),
            Request::Store { data, .. } => {
                self.store(addr, width, data)?;
                Response::StoreDone
            }
            // Only the memories take part in atomic accesses (§2.1.6).
            _ => return Err(Failure::AccessFault.into()),
        })
    }
}
