//! What the processor reaches (§4.2), and how long it takes.
//!
//! The memory answers at once. The flash makes the processor wait for two cycles, and with the cache for none if the cache has the
//! instruction and for three if it has not (§4.1.3.1, §4.3.5). A device behind the slower bridge delays a read by two cycles: "a one to
//! three-cycle delay" (§6.1.8). What a program stores goes on by itself.

use super::number::{NVMC_ACL, SPIM2, TWIM0, TWIM1, UARTE0};
use super::Rest;
use crate::bus::Region;
use crate::nrf52833_acl::{Access, Answer, Asker};
use crate::nrf52833_mwu as mwu;
use crate::nrf52833_nvmc::{self as nvmc, Area, Stored};
use crate::nrf52_bus::Block;
use crate::nrf52_dma;
use crate::ram::Ram;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};

macro_rules! regions {
    ($($name:ident $base:literal $size:literal $doc:literal;)*) => {$(
        #[doc = $doc]
        pub const $name: Region = Region { base: $base, size: $size };
    )*};
}
regions! {
    FLASH 0 0x8_0000 "The flash for programs.";
    CODE_RAM 0x80_0000 0x2_0000 "The memory, where instructions come on a way of their own.";
    FICR 0x1000_0000 0x1000 "The factory registers.";
    UICR 0x1000_1000 0x1000 "The user's settings.";
    DATA_RAM 0x2000_0000 0x2_0000 "The same memory for data.";
    DEVICES 0x4000_0000 0x3_0000 "The devices behind the slower bridge, a page for each number.";
    PORTS 0x5000_0000 0x1000 "The two ports of pins.";
}

/// Offsets in the user's settings (§4.5.1).
pub(super) const PSELRESET: usize = 0x200;
pub(super) const APPROTECT: usize = 0x208;
pub(super) const NFCPINS: usize = 0x20C;

/// The parts of the memory whose supply a program controls. Each has two sections (§4.2.1).
pub(super) const PARTS: usize = 9;
const SMALL: usize = 0x1000;
const LARGE: usize = 0x8000;

/// Where the second port begins behind the first one.
const SECOND_PORT: u64 = 0x300;

const FLASH_WAITS: u64 = 2;
const MISS_WAITS: u64 = 3;
const DEVICE_WAITS: u64 = 2;
/// The registers of a device for its tasks, events, shortcuts and interrupts are before this offset, and its own ones behind it (§6.1).
const SIGNALS: u64 = 0x400;

/// Offset of the register that turns a device on.
const ENABLE: u64 = 0x500;

/// What a program writes there to turn on a device at this place that has no model: the older master and the slave for SPI (§6.22, §6.24),
/// and the older master and the slave for two wires (§6.27, §6.30).
const fn missing(number: u32) -> &'static [u64] {
    match number {
        TWIM0 | TWIM1 => &[1, 2, 5, 9],
        SPIM2 => &[1, 2],
        _ => &[],
    }
}

/// Where a section of the memory begins, and its size.
pub(super) fn section(part: usize, section: u32) -> (usize, usize) {
    let section = section as usize;
    if part == PARTS - 1 {
        (2 * SMALL * part + LARGE * section, LARGE)
    } else {
        (SMALL * (2 * part + section), SMALL)
    }
}

/// The section with this place, as its bit in [`Rest`].
fn section_of(at: usize) -> usize {
    let (small, first) = (at / SMALL, 2 * (PARTS - 1));
    if small < first {
        small
    } else {
        first + (at - first * SMALL) / LARGE
    }
}

/// The memory as the devices reach it. They do not see the way for instructions.
pub(super) struct Memory<'a> {
    pub(super) ram: &'a mut Ram,
    pub(super) lost: u32,
}

impl Memory<'_> {
    fn place(&self, address: u32) -> Option<usize> {
        let at = DATA_RAM.offset(address.into(), 1)? as usize;
        (self.lost >> section_of(at) & 1 == 0).then_some(at)
    }
}

impl nrf52_dma::Ram for Memory<'_> {
    fn get(&mut self, address: u32) -> Option<u8> {
        let at = self.place(address)?;
        Some(self.ram.value(at, 1) as u8)
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let at = self.place(address)?;
        self.ram.set(at, 1, byte.into());
        Some(())
    }
}

/// The chip as the requests of the processor reach it, during one instruction.
pub(super) struct OnBus<'a> {
    rest: &'a mut Rest,
    held: &'a mut Option<u32>,
    waited: u64,
}

impl<'a> OnBus<'a> {
    pub(super) fn new(rest: &'a mut Rest, held: &'a mut Option<u32>) -> Self {
        Self {
            rest,
            held,
            waited: 0,
        }
    }

    /// The cycles that the instruction has waited.
    pub(super) fn waited(&self) -> u64 {
        self.waited
    }

    /// The watcher of the memory sees what the processor asks for, whatever becomes of it, and with the settings from before.
    fn is_seen(&mut self, access: mwu::Access, addr: u64, len: u64) {
        let asker = mwu::Asker::Processor;
        self.rest.watch.sees(asker, access, addr as u32, len as u32);
    }

    fn nowhere<T>(&mut self) -> Result<T, Failure> {
        self.rest.notes.unmapped += 1;
        Err(Failure::AccessFault)
    }

    /// Where the memory has what is at `addr`. `None` in the answer is a section that is off.
    fn memory(&mut self, addr: u64, len: u64) -> Option<Option<usize>> {
        let at = DATA_RAM.offset(addr, len).or(CODE_RAM.offset(addr, len))? as usize;
        let is_off = self.rest.lost >> section_of(at) & 1 != 0;
        self.rest.notes.powered_down += u64::from(is_off);
        Some((!is_off).then_some(at))
    }

    /// A halfword of the program. The flash gives a whole word, and a program that goes straight on waits once for it.
    fn fetch(&mut self, addr: u64) -> Result<u16, Failure> {
        let word = addr as u32 & !3;
        let is_new = self.held.replace(word) != Some(word);
        if let Some(at) = FLASH.offset(addr, 2) {
            self.may(Access::Fetch, addr as u32)?;
            if is_new {
                self.waited += self.instruction_waits(word);
            }
            let bytes = &self.rest.flash.code()[at as usize..][..2];
            return Ok(u16::from_le_bytes([bytes[0], bytes[1]]));
        }
        self.load(addr, AccessWidth::H).map(|half| half as u16)
    }

    fn instruction_waits(&mut self, address: u32) -> u64 {
        if self.rest.flash.fetch(address) {
            0
        } else if self.rest.flash.caches() {
            MISS_WAITS
        } else {
            FLASH_WAITS
        }
    }

    /// The access lists may forbid what is done with the flash.
    fn may(&mut self, access: Access, address: u32) -> Result<(), Failure> {
        match self.rest.lists.ask(Asker::Processor, access, address) {
            Answer::Allowed => Ok(()),
            _ => Err(Failure::AccessFault),
        }
    }

    fn load(&mut self, addr: u64, width: AccessWidth) -> Result<u64, Failure> {
        let len = width.bytes();
        if let Some(at) = self.memory(addr, len) {
            return Ok(at.map_or(0, |at| self.rest.ram.value(at, len as usize)));
        }
        if let Some(at) = FLASH.offset(addr, len) {
            self.may(Access::Read, addr as u32)?;
            self.waited += FLASH_WAITS;
            return Ok(number(&self.rest.flash.code()[at as usize..], len));
        }
        if let Some(at) = UICR.offset(addr, len) {
            self.waited += FLASH_WAITS;
            return Ok(match self.rest.flash.user().get(at as usize..) {
                Some(bytes) if bytes.len() as u64 >= len => number(bytes, len),
                _ => {
                    self.rest.notes.strays += 1;
                    0
                }
            });
        }
        if let Some(at) = FICR.offset(addr, len) {
            self.waited += FLASH_WAITS;
            return self.rest.facts.load(at, width);
        }
        self.device(addr, width, None)
    }

    fn store(&mut self, addr: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let len = width.bytes();
        if let Some(at) = self.memory(addr, len) {
            if let Some(at) = at {
                self.rest.ram.set(at, len as usize, data);
            }
            return Ok(());
        }
        if let Some(at) = FLASH.offset(addr, len) {
            self.may(Access::Write, addr as u32)?;
            return self.program(Area::Code, at as usize, width, data as u32);
        }
        if let Some(at) = UICR.offset(addr, len) {
            return self.program(Area::User, at as usize, width, data as u32);
        }
        if FICR.offset(addr, len).is_some() {
            self.rest.notes.ignored += 1;
            return Ok(());
        }
        self.device(addr, width, Some(data)).map(|_| ())
    }

    /// A store in the flash. The processor waits while the controller has no room for one more word.
    fn program(
        &mut self,
        area: Area,
        at: usize,
        width: AccessWidth,
        data: u32,
    ) -> Result<(), Failure> {
        loop {
            match self.rest.flash.program(area, at, width, data) {
                Stored::Taken => return Ok(()),
                Stored::Ignored => {
                    self.rest.notes.ignored += 1;
                    return Ok(());
                }
                Stored::Faults => return Err(Failure::AccessFault),
                Stored::Waits => {
                    self.rest.flash.advance(1);
                    self.rest.ahead += 1;
                    self.waited += super::CYCLES;
                }
            }
        }
    }

    /// A load of a register, or a store of `data`.
    fn device(&mut self, addr: u64, width: AccessWidth, data: Option<u64>) -> Result<u64, Failure> {
        let len = width.bytes();
        if let Some(offset) = PORTS.offset(addr, len) {
            let second = offset >= SECOND_PORT + crate::nrf52833_gpio::OUT;
            let port = &mut self.rest.ports[usize::from(second)];
            let offset = offset - if second { SECOND_PORT } else { 0 };
            let before = port.signals().strays();
            let answer = access(port, offset, width, data)?;
            self.rest.notes.strays += port.signals().strays() - before;
            if data.is_some() {
                self.rest.wiring.rewire();
            }
            return Ok(answer);
        }
        let Some(offset) = DEVICES.offset(addr, len) else {
            return self.nowhere();
        };
        let (number, offset) = ((offset / 0x1000) as u32, offset % 0x1000);
        if data.is_none() {
            self.waited += DEVICE_WAITS;
        }
        if number == NVMC_ACL {
            self.may_erase(offset, data)?;
        }
        let is_missing =
            data.is_some_and(|data| offset == ENABLE && missing(number).contains(&(data & 0xF)));
        let Some(blocks) = self.rest.at(number).filter(|_| !is_missing) else {
            self.rest.notes.unmodelled += 1;
            return Err(Failure::AccessFault);
        };
        // Where two devices share the place, a register belongs to one of them or to both. The signals of both count then, and what else
        // they have is read from the first one.
        let (mut word, mut is_stray) = (0, true);
        for block in blocks.into_iter().flatten() {
            let before = block.signals().strays();
            let answer = access(block, offset, width, data)?;
            if is_stray || offset < SIGNALS {
                word |= answer;
            }
            is_stray &= block.signals().strays() != before;
        }
        self.rest.notes.strays += u64::from(is_stray);
        if data.is_some() {
            self.rest.has_written(number);
        } else if number == UARTE0 {
            // A read of the older port brings the next byte, with its event.
            self.rest.hear(number);
        }
        Ok(word)
    }

    /// The access lists also say which pages can be erased.
    fn may_erase(&mut self, offset: u64, data: Option<u64>) -> Result<(), Failure> {
        let Some(data) = data else { return Ok(()) };
        match offset {
            nvmc::ERASEPAGE | nvmc::ERASEPAGEPARTIAL => self.may(Access::Erase, data as u32),
            nvmc::ERASEALL if data & 1 != 0 => {
                match self.rest.lists.ask_for_all(Asker::Processor) {
                    Answer::Allowed => Ok(()),
                    _ => Err(Failure::AccessFault),
                }
            }
            _ => Ok(()),
        }
    }
}

/// The first `len` bytes as a number.
fn number(bytes: &[u8], len: u64) -> u64 {
    let bytes = bytes.iter().take(len as usize).rev();
    bytes.fold(0, |value, byte| value << 8 | u64::from(*byte))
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

impl Environment for OnBus<'_> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        Ok(match request {
            Request::FetchParcel { addr } => {
                self.is_seen(mwu::Access::Fetch, addr, 2);
                Response::FetchParcel(self.fetch(addr)?)
            }
            Request::Load { width, addr } => {
                self.is_seen(mwu::Access::Read, addr, width.bytes());
                Response::Load(self.load(addr, width)?)
            }
            Request::Store { width, addr, data } => {
                self.is_seen(mwu::Access::Write, addr, width.bytes());
                self.store(addr, width, data)?;
                Response::StoreDone
            }
            _ => unreachable!("an Armv7-M processor does not ask {request:?}"),
        })
    }
}
