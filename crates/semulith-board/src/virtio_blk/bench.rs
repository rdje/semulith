//! A machine around a disk, for its tests: some memory, and a driver's side of the queue.
use super::*;
use crate::bus::OutsideRam;
use crate::contract::held;
use std::ops::Range;
use AccessWidth::W;

/// Where the memory begins: above 4 GiB, so that both halves of an address count.
pub const BASE: u64 = 0x1_8000_0000;
pub const TABLE: u64 = BASE + 0x1000;
pub const AVAILABLE: u64 = BASE + 0x2000;
pub const USED: u64 = BASE + 0x3000;
pub const HEADER_AT: u64 = BASE + 0x4000;
pub const DATA: u64 = BASE + 0x5000;
pub const ANSWER: u64 = BASE + 0x9000;
const SIZE: usize = 0x1_0000;

/// The descriptor flags.
pub const NEXT: u16 = 1;
pub const OUT: u16 = 2;
/// The features that the driver of most tests accepts.
pub const BOTH: [u32; 2] = [F_FLUSH, F_VERSION_1];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ram {
    pub bytes: Vec<u8>,
    /// Where the device wrote, in order.
    pub written: Vec<u64>,
}

impl Ram {
    fn range(addr: u64, len: usize) -> Option<Range<usize>> {
        let start = usize::try_from(addr.checked_sub(BASE)?).ok()?;
        let end = start.checked_add(len)?;
        (end <= SIZE).then_some(start..end)
    }

    /// The driver writes.
    pub fn put(&mut self, addr: u64, bytes: &[u8]) {
        let range = Self::range(addr, bytes.len()).unwrap();
        self.bytes[range].copy_from_slice(bytes);
    }

    /// The driver reads.
    pub fn get(&self, addr: u64, len: usize) -> &[u8] {
        &self.bytes[Self::range(addr, len).unwrap()]
    }

    pub fn get_16(&self, addr: u64) -> u16 {
        u16::from_le_bytes(self.get(addr, 2).try_into().unwrap())
    }

    pub fn get_32(&self, addr: u64) -> u32 {
        u32::from_le_bytes(self.get(addr, 4).try_into().unwrap())
    }
}

impl Memory for Ram {
    fn read(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        let range = Self::range(addr, out.len()).ok_or(OutsideRam)?;
        out.copy_from_slice(&self.bytes[range]);
        Ok(())
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam> {
        let range = Self::range(addr, bytes.len()).ok_or(OutsideRam)?;
        self.bytes[range].copy_from_slice(bytes);
        self.written.push(addr);
        Ok(())
    }
}

/// What a machine sees of a disk: the model, or a wrong one.
pub trait Device {
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure>;
    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure>;
    fn serve(&mut self, ram: &mut Ram) -> bool;
    fn interrupts(&self) -> bool;
    /// The power goes and comes back.
    fn restart(&mut self);
}

impl Device for VirtioBlk {
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        self.load(offset, width)
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        self.store(offset, width, data)
    }

    fn serve(&mut self, ram: &mut Ram) -> bool {
        self.serve(ram)
    }

    fn interrupts(&self) -> bool {
        self.interrupts()
    }

    fn restart(&mut self) {
        let left = self.clone().power_off();
        *self = if self.transport.offers(F_RO) {
            Self::read_only(left)
        } else {
            Self::new(left)
        };
    }
}

/// Eight sectors; each byte of sector s is 0xa0 + s.
pub fn image() -> Vec<u8> {
    (0..8 * SECTOR)
        .map(|at| 0xA0 + (at / SECTOR) as u8)
        .collect()
}

/// The data of a request.
pub enum Data<'a> {
    /// None at all.
    Nothing,
    /// Room for the device to fill.
    Room(u32),
    /// Bytes for the device to read.
    Bytes(&'a [u8]),
}

pub struct Bench<D> {
    pub device: D,
    pub ram: Ram,
    /// The size of the queue.
    pub size: u16,
    /// The available ring's index.
    pub offered: u16,
}

impl<D: Device> Bench<D> {
    pub fn new(device: D) -> Self {
        Self {
            device,
            ram: Ram {
                bytes: vec![0; SIZE],
                written: Vec::new(),
            },
            size: 4,
            offered: 0,
        }
    }

    pub fn reads(&mut self, offset: u64) -> u32 {
        self.device.load(offset, W).unwrap() as u32
    }

    pub fn writes(&mut self, offset: u64, data: u32) {
        self.device.store(offset, W, data.into()).unwrap();
    }

    /// The start of a driver, as far as `FEATURES_OK`. Returns what `Status` reads then.
    pub fn negotiate(&mut self, accepted: [u32; 2]) -> u32 {
        for status in [0, 1, 3] {
            self.writes(STATUS, status);
        }
        for (number, word) in (0..).zip(accepted) {
            self.writes(DRIVER_FEATURES_SEL, number);
            self.writes(DRIVER_FEATURES, word);
        }
        self.writes(STATUS, 11);
        self.reads(STATUS)
    }

    /// Tell the device of an empty queue, without making it ready.
    pub fn place_queue(&mut self) {
        self.ram.bytes[0x1000..0x4000].fill(0);
        self.offered = 0;
        self.writes(QUEUE_SEL, 0);
        self.writes(QUEUE_NUM, self.size.into());
        for (offset, addr) in [
            (QUEUE_DESC, TABLE),
            (QUEUE_DRIVER, AVAILABLE),
            (QUEUE_DEVICE, USED),
        ] {
            self.writes(offset, addr as u32);
            self.writes(offset + 4, (addr >> 32) as u32);
        }
    }

    /// The whole start of a driver.
    pub fn start(&mut self, accepted: [u32; 2]) {
        self.negotiate(accepted);
        self.place_queue();
        self.writes(QUEUE_READY, 1);
        self.writes(STATUS, 15);
    }

    /// Write descriptor `number`.
    pub fn describe(&mut self, number: u16, addr: u64, len: u32, flags: u16, next: u16) {
        let place = TABLE + 16 * u64::from(number);
        self.ram.put(place, &addr.to_le_bytes());
        self.ram.put(place + 8, &len.to_le_bytes());
        self.ram.put(place + 12, &flags.to_le_bytes());
        self.ram.put(place + 14, &next.to_le_bytes());
    }

    /// Make the chain that begins with `head` available.
    pub fn offer(&mut self, head: u16) {
        let entry = u64::from(self.offered % self.size);
        self.ram.put(AVAILABLE + 4 + 2 * entry, &head.to_le_bytes());
        self.offered = self.offered.wrapping_add(1);
        self.ram.put(AVAILABLE + 2, &self.offered.to_le_bytes());
    }

    /// The device works until it has nothing to do.
    pub fn work(&mut self) {
        while self.device.serve(&mut self.ram) {}
    }

    pub fn notify(&mut self) {
        self.writes(QUEUE_NOTIFY, 0);
        self.work();
    }

    pub fn header(&mut self, kind: u32, sector: u64) {
        self.ram.put(HEADER_AT, &kind.to_le_bytes());
        self.ram.put(HEADER_AT + 4, &[0xEE; 4]);
        self.ram.put(HEADER_AT + 8, &sector.to_le_bytes());
        self.ram.put(ANSWER, &[0xFF]);
    }

    /// Lay a request out in the descriptors 0, 1 and 2: the header, the data and the status.
    pub fn lay_out(&mut self, kind: u32, sector: u64, data: &Data<'_>) {
        self.header(kind, sector);
        let first = if let Data::Nothing = data { 2 } else { 1 };
        self.describe(0, HEADER_AT, 16, NEXT, first);
        match data {
            Data::Nothing => {}
            Data::Room(len) => {
                self.ram.put(DATA, &vec![0x55; *len as usize]);
                self.describe(1, DATA, *len, NEXT | OUT, 2);
            }
            Data::Bytes(bytes) => {
                self.ram.put(DATA, bytes);
                self.describe(1, DATA, bytes.len() as u32, NEXT, 2);
            }
        }
        self.describe(2, ANSWER, 1, OUT, 0);
    }

    /// Send one request, and let the device work.
    pub fn ask(&mut self, kind: u32, sector: u64, data: &Data<'_>) {
        self.lay_out(kind, sector, data);
        self.offer(0);
        self.notify();
    }

    /// The used ring's index.
    pub fn used(&self) -> u16 {
        self.ram.get_16(USED + 2)
    }

    /// Entry `number` of the used ring: a head and a length.
    pub fn entry(&self, number: u64) -> (u32, u32) {
        let place = USED + 4 + 8 * number;
        (self.ram.get_32(place), self.ram.get_32(place + 4))
    }

    pub fn answer(&self) -> u8 {
        self.ram.get(ANSWER, 1)[0]
    }

    /// Hold a register to one value.
    pub fn is(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.device.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    /// Hold the used ring's index and its entry before it to these values.
    pub fn gave_back(&self, used: u16, last: (u32, u32), why: &str) -> Result<(), String> {
        let entry = self.entry(u64::from(used.wrapping_sub(1) % self.size));
        let found = (self.used(), entry);
        held(found == (used, last), || {
            format!(
                "{why}: the used ring is {found:x?}, not {:x?}",
                (used, last)
            )
        })
    }

    /// Hold the status of the last request to `wanted`.
    pub fn answered(&self, wanted: u8, why: &str) -> Result<(), String> {
        held(self.answer() == wanted, || {
            format!("{why}: the status is {}, not {wanted}", self.answer())
        })
    }

    /// Hold each byte of the data's sector number `sector` to `wanted`.
    pub fn filled(&self, sector: usize, wanted: u8, why: &str) -> Result<(), String> {
        let bytes = self.ram.get(DATA + (sector * SECTOR) as u64, SECTOR);
        held(bytes.iter().all(|byte| *byte == wanted), || {
            format!("{why}: the data are {:x?}…, not {wanted:#x}", &bytes[..4])
        })
    }

    /// Hold the interrupt line to `wanted`.
    pub fn line(&self, wanted: bool, why: &str) -> Result<(), String> {
        held(self.device.interrupts() == wanted, || {
            format!("{why}: the interrupt line is {}", !wanted)
        })
    }
}
