//! What the processors reach (§2.2), and how long it takes them.
//!
//! The memories and the ROM answer at once. A peripheral behind the slower bridge makes a processor wait for two cycles when it reads, and
//! for three when it writes (§2.1.3), and those whose registers have a translator in front for two more at a write that changes single bits
//! (§2.1.2). The block of the processors saves a cycle. How long the flash memory takes depends on its interface and on the cache.

use super::{Around, Rest};
use crate::bus::Region;
use crate::rp2040_bus::Block;
use crate::rp2040_busctrl::Target;
use crate::rp2040_psm as psm;
use crate::rp2040_resets::Part;
use crate::rp2040_xip::Refusal;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};

macro_rules! regions {
    ($($name:ident $base:literal $size:literal $doc:literal;)*) => {$(
        #[doc = $doc]
        pub const $name: Region = Region { base: $base, size: $size };
    )*};
}
regions! {
    ROM 0 0x4000 "The boot ROM.";
    XIP_CTRL 0x1400_0000 0x4000 "The registers of the cache.";
    SSI 0x1800_0000 0x4000 "The interface for the flash memory.";
    SRAM 0x2000_0000 0x4_2000 "The six memories: four whose words take turns, and two small ones behind them.";
    APART 0x2100_0000 0x4_0000 "The four large memories once more, one after the other.";
    APB 0x4000_0000 0x7_0000 "The peripherals behind the slower bridge, 16 KiB for each.";
    FAST 0x5000_0000 0x40_4000 "The DMA controller, USB, the programmable blocks, and the queue of the cache.";
    USB_MEMORY 0x5010_0000 0x1000 "The memory that the USB controller shares with a program.";
    USB 0x5011_0000 0x4000 "The registers of the USB controller.";
    XIP_AUX 0x5040_0000 0x4000 "The queue of the cache, at its place on the faster bus.";
    SIO 0xD000_0000 0x1000 "The block of the processors.";
}

/// The size of one of the four large memories.
const LARGE: u64 = 0x1_0000;
/// The words of the six memories that are powered down: their bits in the register of the settings.
const LAST: u64 = 5;

/// The cycles that the bridge adds to an access (§2.1.3), and a translator to a write that is not a plain one (§2.1.2).
const READ_WAITS: u64 = 2;
const WRITE_WAITS: u64 = 3;
const TRANSLATED: u64 = 2;

/// The places behind the slower bridge, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Peripheral {
    Sysinfo,
    Syscfg,
    Clocks,
    Resets,
    Psm,
    Bank(usize),
    Pads(usize),
    Xosc,
    Pll(usize),
    Busctrl,
    Uart(usize),
    /// It has no model yet.
    Missing,
    Timer,
    Watchdog,
    Rosc,
    Vreg,
    /// Nothing is there.
    Nothing,
    Tbman,
}

const PERIPHERALS: [Peripheral; 28] = [
    Peripheral::Sysinfo,
    Peripheral::Syscfg,
    Peripheral::Clocks,
    Peripheral::Resets,
    Peripheral::Psm,
    Peripheral::Bank(0),
    Peripheral::Bank(1),
    Peripheral::Pads(0),
    Peripheral::Pads(1),
    Peripheral::Xosc,
    Peripheral::Pll(0),
    Peripheral::Pll(1),
    Peripheral::Busctrl,
    Peripheral::Uart(0),
    Peripheral::Uart(1),
    Peripheral::Missing,
    Peripheral::Missing,
    Peripheral::Missing,
    Peripheral::Missing,
    Peripheral::Missing,
    Peripheral::Missing,
    Peripheral::Timer,
    Peripheral::Watchdog,
    Peripheral::Missing,
    Peripheral::Rosc,
    Peripheral::Vreg,
    Peripheral::Nothing,
    Peripheral::Tbman,
];

impl Peripheral {
    /// The part of the reset controller that holds it. The others are held by the power-on state machine alone.
    fn part(self) -> Option<Part> {
        Some(match self {
            Self::Sysinfo => Part::Sysinfo,
            Self::Syscfg => Part::Syscfg,
            Self::Bank(0) => Part::IoBank0,
            Self::Bank(_) => Part::IoQspi,
            Self::Pads(0) => Part::PadsBank0,
            Self::Pads(_) => Part::PadsQspi,
            Self::Pll(0) => Part::PllSys,
            Self::Pll(_) => Part::PllUsb,
            Self::Busctrl => Part::Busctrl,
            Self::Uart(0) => Part::Uart0,
            Self::Uart(_) => Part::Uart1,
            Self::Timer => Part::Timer,
            Self::Tbman => Part::Tbman,
            _ => return None,
        })
    }
}

/// The chip as the requests of one processor reach it, during one instruction.
pub(super) struct OnBus<'a, A> {
    rest: &'a mut Rest,
    around: &'a mut A,
    which: usize,
    held: &'a mut Option<(u32, u32)>,
    /// The cycles that the instruction has waited so far.
    waited: u64,
    /// It has reached the block of the processors.
    is_quick: bool,
}

impl<'a, A: Around> OnBus<'a, A> {
    pub(super) fn new(
        rest: &'a mut Rest,
        around: &'a mut A,
        which: usize,
        held: &'a mut Option<(u32, u32)>,
    ) -> Self {
        Self {
            rest,
            around,
            which,
            held,
            waited: 0,
            is_quick: false,
        }
    }

    /// How long the instruction took, if it takes `cost` cycles with memories that answer at once.
    pub(super) fn cycles(&self, cost: u64) -> u64 {
        (cost - u64::from(self.is_quick && cost > 1)) + self.waited
    }

    fn count(&mut self, target: Target) {
        self.rest.fabric.grant(target, 1 << self.which);
    }

    fn nowhere<T>(&mut self) -> Result<T, Failure> {
        self.rest.notes.unmapped += 1;
        Err(Failure::AccessFault)
    }

    fn missing<T>(&mut self) -> Result<T, Failure> {
        self.rest.notes.unmodelled += 1;
        Err(Failure::AccessFault)
    }

    /// A halfword of the program. The bus always brings a word, and a program that goes straight on takes the second half out of it.
    fn fetch(&mut self, addr: u64) -> Result<u16, Failure> {
        let at = addr as u32;
        let word = match *self.held {
            Some((last, word)) if at & 2 != 0 && last == at - 2 => word,
            _ => self.load(addr & !3, AccessWidth::W)? as u32,
        };
        *self.held = Some((at, word));
        // What the memories hold can have changed since.
        if let Some(offset) = SRAM.offset(addr, 2) {
            return Ok(self.rest.sram.value(offset as usize, 2) as u16);
        }
        Ok((word >> (8 * (at & 2))) as u16)
    }

    fn load(&mut self, addr: u64, width: AccessWidth) -> Result<u64, Failure> {
        let len = width.bytes();
        if let Some(offset) = ROM.offset(addr, len) {
            self.count(Target::Rom);
            let byte = |at: u64| {
                let byte = self.rest.made.rom.get(at as usize);
                u64::from(byte.copied().unwrap_or(0))
            };
            return Ok((0..len).fold(0, |value, n| value | byte(offset + n) << (8 * n)));
        }
        if let Some(offset) = self.memory(addr, len) {
            return Ok(self.rest.sram.value(offset, len as usize));
        }
        if matches!(addr >> 24, 0x10..=0x13 | 0x15) {
            let word = self.window(addr as u32, None)?;
            return Ok(u64::from(word) >> (8 * (addr % 4)) & (u64::MAX >> (64 - 8 * len)));
        }
        self.device(addr, width, None)
    }

    fn store(&mut self, addr: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let len = width.bytes();
        if ROM.offset(addr, len).is_some() {
            // "Attempting to write to the ROM has no effect (no bus fault is generated)" (§2.6.1).
            self.count(Target::Rom);
            self.rest.notes.rom_writes += 1;
            return Ok(());
        }
        if let Some(offset) = self.memory(addr, len) {
            self.rest.sram.set(offset, len as usize, data);
            return Ok(());
        }
        if matches!(addr >> 24, 0x10..=0x13 | 0x15) {
            let bytes = data.to_le_bytes();
            return self
                .window(addr as u32, Some(&bytes[..len as usize]))
                .map(|_| ());
        }
        self.device(addr, width, Some(data)).map(|_| ())
    }

    /// Where the six memories have what is at `addr`, one behind the other as the first range shows them.
    fn memory(&mut self, addr: u64, len: u64) -> Option<usize> {
        let offset = if let Some(offset) = SRAM.offset(addr, len) {
            offset
        } else {
            let offset = APART.offset(addr, len)?;
            // The words of the four take turns in the first range.
            let (bank, within) = (offset / LARGE, offset % LARGE);
            within / 4 * 16 + 4 * bank + within % 4
        };
        let bank = if offset < 4 * LARGE {
            offset / 4 % 4
        } else {
            (offset - 4 * LARGE) / 0x1000 + 4
        };
        self.count(
            [
                Target::Sram0,
                Target::Sram1,
                Target::Sram2,
                Target::Sram3,
                Target::Sram4,
                Target::Sram5,
            ][bank.min(LAST) as usize],
        );
        let is_down = self.rest.settings.powered_down() >> bank & 1 != 0;
        self.rest.notes.powered_down += u64::from(is_down);
        Some(offset as usize)
    }

    /// The flash memory through the cache, or the memory of the cache itself.
    fn window(&mut self, addr: u32, data: Option<&[u8]>) -> Result<u32, Failure> {
        self.count(Target::XipMain);
        if self.rest.out & psm::XIP == 0 {
            self.rest.notes.held += 1;
            return Ok(0);
        }
        let (cache, ssi, mut lines) = self.rest.flash_lines(self.around.flash());
        // The block counts from the beginning of the instruction, which may have waited elsewhere meanwhile.
        let busy = cache.waits(crate::rp2040_xip::CTRL, false);
        let answer = match data {
            Some(data) => cache.put(addr, data).map(|waits| (0, waits)),
            None => cache.fetch(addr, &mut super::flash::Behind::new(ssi, &mut lines)),
        };
        match answer {
            Ok((word, waits)) => {
                self.waited = waits + self.waited.saturating_sub(busy);
                Ok(word)
            }
            Err(refusal) => {
                let is_silent = refusal == Refusal::Unanswered;
                self.rest.notes.unanswered += u64::from(is_silent);
                Err(Failure::AccessFault)
            }
        }
    }

    /// A load of a register, or a store of `data`.
    fn device(&mut self, addr: u64, width: AccessWidth, data: Option<u64>) -> Result<u64, Failure> {
        let len = width.bytes();
        if let Some(offset) = SIO.offset(addr, len) {
            self.is_quick = true;
            if self.rest.out & psm::SIO == 0 {
                self.rest.notes.held += 1;
                return Ok(0);
            }
            let (sio, which) = (&mut self.rest.sio, self.which);
            return match data {
                None => sio.load(which, offset, width),
                Some(data) => sio.store(which, offset, width, data).map(|()| 0),
            };
        }
        if let Some(offset) = APB.offset(addr, len) {
            self.count(Target::Apb);
            let place = PERIPHERALS[(offset / 0x4000) as usize];
            return self.peripheral(place, offset % 0x4000, width, data);
        }
        if XIP_AUX.offset(addr, len).is_some() {
            self.count(Target::Fastperi);
            return Ok(match data {
                None => {
                    let word = self.rest.cache.take();
                    u64::from(word) >> (8 * (addr % 4)) & (u64::MAX >> (64 - 8 * len))
                }
                Some(_) => 0,
            });
        }
        if let Some(offset) = USB_MEMORY.offset(addr, len) {
            return self.usb(offset, width, data, true);
        }
        if let Some(offset) = USB.offset(addr, len) {
            return self.usb(offset, width, data, false);
        }
        if FAST.offset(addr, len).is_some() {
            return self.missing();
        }
        let is_cache = XIP_CTRL.offset(addr, len);
        let Some(offset) = is_cache.or(SSI.offset(addr, len)) else {
            return self.nowhere();
        };
        self.count(Target::XipMain);
        if self.rest.out & psm::XIP == 0 {
            self.rest.notes.held += 1;
            return Ok(0);
        }
        if is_cache.is_some() {
            let waits = self.rest.cache.waits(offset % 0x1000, data.is_some());
            self.waited = self.waited.max(waits);
            return access(&mut self.rest.cache, offset, width, data);
        }
        self.waited += bridge(offset, data.is_some(), true);
        access(&mut self.rest.ssi, offset, width, data)
    }

    /// The USB controller, at its memory or at its registers. It answers at once.
    fn usb(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
        is_memory: bool,
    ) -> Result<u64, Failure> {
        self.count(Target::Fastperi);
        let rest = &mut *self.rest;
        if rest.resets.is_held(Part::Usbctrl) {
            rest.notes.held += 1;
            return Ok(0);
        }
        if !is_memory {
            return access(&mut rest.usb, offset, width, data);
        }
        let is_down = rest.settings.powered_down() & crate::rp2040_sys::USB != 0;
        rest.notes.powered_down += u64::from(is_down);
        match data {
            None => rest.usb.load_memory(offset, width),
            Some(data) => rest.usb.store_memory(offset, width, data).map(|()| 0),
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
        let is_translated = matches!(place, Peripheral::Uart(_));
        self.waited += bridge(offset, data.is_some(), is_translated);
        if place.part().is_some_and(|part| rest.resets.is_held(part)) {
            rest.notes.held += 1;
            return Ok(0);
        }
        let device: &mut dyn Block = match place {
            Peripheral::Sysinfo => &mut rest.identity,
            Peripheral::Syscfg => &mut rest.settings,
            Peripheral::Clocks => &mut rest.clocks,
            Peripheral::Resets => &mut rest.resets,
            Peripheral::Psm => &mut rest.psm,
            Peripheral::Bank(n) => &mut rest.banks[n],
            Peripheral::Pads(n) => &mut rest.pads[n],
            Peripheral::Xosc => &mut rest.xosc,
            Peripheral::Pll(n) => &mut rest.plls[n],
            Peripheral::Busctrl => &mut rest.fabric,
            Peripheral::Uart(n) => &mut rest.uarts[n],
            Peripheral::Timer => &mut rest.timer,
            Peripheral::Watchdog => &mut rest.watchdog,
            Peripheral::Rosc => &mut rest.rosc,
            Peripheral::Vreg => &mut rest.supply,
            Peripheral::Tbman => &mut rest.platform,
            Peripheral::Missing => return self.missing(),
            Peripheral::Nothing => return self.nowhere(),
        };
        let answer = access(device, offset, width, data)?;
        if data.is_some() {
            match place {
                Peripheral::Bank(_) | Peripheral::Pads(_) => {
                    rest.wiring.rewire();
                    rest.is_retimed = true;
                }
                Peripheral::Clocks | Peripheral::Xosc | Peripheral::Rosc | Peripheral::Pll(_) => {
                    rest.is_retimed = true;
                }
                _ => {}
            }
        }
        Ok(answer)
    }
}

/// How long the slower bridge makes a processor wait.
fn bridge(offset: u64, is_write: bool, is_translated: bool) -> u64 {
    if !is_write {
        return READ_WAITS;
    }
    let is_plain = offset % 0x4000 < 0x1000;
    WRITE_WAITS + u64::from(is_translated && !is_plain) * TRANSLATED
}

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

impl<A: Around> Environment for OnBus<'_, A> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        Ok(match request {
            Request::FetchParcel { addr } => Response::FetchParcel(self.fetch(addr)?),
            Request::Load { width, addr } => Response::Load(self.load(addr, width)?),
            Request::Store { width, addr, data } => {
                self.store(addr, width, data)?;
                Response::StoreDone
            }
            _ => unreachable!("an Armv6-M processor does not ask {request:?}"),
        })
    }
}
