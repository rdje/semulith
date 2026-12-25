//! A disk: the block device of VIRTIO 1.2 behind registers in memory, unit `virtio-blk-lab-v0`.
//!
//! A driver leaves its requests in the machine's memory and writes to one register to say so. The device
//! reads each request there, moves the data between memory and disk itself, leaves an answer beside it and
//! raises its interrupt line. Whoever composes the device lets it work, one request at a time
//! ([`VirtioBlk::serve`]), gives it the machine's memory for that ([`Memory`]) and shows the line to an
//! interrupt controller ([`VirtioBlk::interrupts`]).
//!
//! What is on the disk outlasts the machine: [`VirtioBlk::power_off`] returns it, for the next start.
//!
//! The specification leaves 21 points open. A board that composes the device answers each in its
//! `board.sexp`. The model alone does this:
//!
//! - `VENDOR`: [`VENDOR`]. `ID-STRING`: [`ID`].
//! - `FEATURES-CHOICE`: beside the two that a disk should offer, `VIRTIO_BLK_F_SEG_MAX`, so that a driver
//!   puts more than one piece of data in a request.
//! - `FEATURES-VERSION`: a driver that does not accept `VIRTIO_F_VERSION_1` does not get `FEATURES_OK`.
//! - `QUEUE-SIZE`: up to [`QUEUE_MAX`].
//! - `TIME`: a request is carried out when the board calls [`VirtioBlk::serve`], and not before.
//! - `ORDER`: one after another, in the order in which the driver made them available.
//! - `NOTIFY-LESS`: the device never tells the driver that it needs no notification.
//! - `QUEUE-RESTART`: at the first entry of both rings.
//! - `RESET-REST`: everything that a driver has written is 0.
//! - `POWER-LOSS`: the sector holds what it held when it was last stable. A program that relies on more
//!   than the specification promises loses its data here.
//! - `BEYOND`: the request fails, and no part of it is carried out.
//! - `QUEUE-BROKEN`, `REQUEST-SHORT`: the device sets `DEVICE_NEEDS_RESET` and stops. If a part of the data
//!   is not in memory, the parts before it may have been written.
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of a width that the place does not have
//!   with an access fault.
//! - `DIRECTION`, `CONFIG-ABSENT`: a load reads 0 and a store does nothing. `FEATURES-LATE`, `STATUS-CLEAR`,
//!   `QUEUE-LOCKED`, `EARLY-NOTIFY`: the store does nothing. [`VirtioBlk::forbidden`] counts them all.
use crate::bus::OutsideRam;
use semulith_core::env::{AccessWidth, Failure};

mod chain;
mod disk;
use chain::Chain;
use disk::Disk;
pub use disk::SECTOR;

/// Offset of `MagicValue`.
pub const MAGIC_VALUE: u64 = 0x000;
/// Offset of `Version`.
pub const VERSION: u64 = 0x004;
/// Offset of `DeviceID`.
pub const DEVICE_ID: u64 = 0x008;
/// Offset of `VendorID`.
pub const VENDOR_ID: u64 = 0x00c;
/// Offset of `DeviceFeatures`.
pub const DEVICE_FEATURES: u64 = 0x010;
/// Offset of `DeviceFeaturesSel`.
pub const DEVICE_FEATURES_SEL: u64 = 0x014;
/// Offset of `DriverFeatures`.
pub const DRIVER_FEATURES: u64 = 0x020;
/// Offset of `DriverFeaturesSel`.
pub const DRIVER_FEATURES_SEL: u64 = 0x024;
/// Offset of `QueueSel`.
pub const QUEUE_SEL: u64 = 0x030;
/// Offset of `QueueNumMax`.
pub const QUEUE_NUM_MAX: u64 = 0x034;
/// Offset of `QueueNum`.
pub const QUEUE_NUM: u64 = 0x038;
/// Offset of `QueueReady`.
pub const QUEUE_READY: u64 = 0x044;
/// Offset of `QueueNotify`.
pub const QUEUE_NOTIFY: u64 = 0x050;
/// Offset of `InterruptStatus`.
pub const INTERRUPT_STATUS: u64 = 0x060;
/// Offset of `InterruptACK`.
pub const INTERRUPT_ACK: u64 = 0x064;
/// Offset of `Status`.
pub const STATUS: u64 = 0x070;
/// Offset of `QueueDescLow`, the address of the descriptor table. Its upper half follows.
pub const QUEUE_DESC: u64 = 0x080;
/// Offset of `QueueDriverLow`, the address of the available ring. Its upper half follows.
pub const QUEUE_DRIVER: u64 = 0x090;
/// Offset of `QueueDeviceLow`, the address of the used ring. Its upper half follows.
pub const QUEUE_DEVICE: u64 = 0x0a0;
/// Offset of `SHMSel`.
pub const SHM_SEL: u64 = 0x0ac;
/// Offset of `SHMLenLow`. The other three registers of a shared memory region follow.
pub const SHM_LEN: u64 = 0x0b0;
/// Offset of `QueueReset`, which has a meaning only with a feature that this device does not offer.
pub const QUEUE_RESET: u64 = 0x0c0;
/// Offset of `ConfigGeneration`.
pub const CONFIG_GENERATION: u64 = 0x0fc;
/// Offset of the configuration space.
pub const CONFIG: u64 = 0x100;

/// What `VendorID` reads: the letters `SEML`.
pub const VENDOR: u32 = u32::from_le_bytes(*b"SEML");
/// The disk's identification.
pub const ID: [u8; 20] = *b"semulith-lab-disk\0\0\0";
/// The greatest number of descriptors in the queue.
pub const QUEUE_MAX: u32 = 128;
/// The greatest number of data parts that a driver may put in a request: the queue without the header
/// and the status.
pub const SEG_MAX: u32 = QUEUE_MAX - 2;

/// `VIRTIO_BLK_F_SEG_MAX`, in word 0 of the features.
pub const F_SEG_MAX: u32 = 1 << 2;
/// `VIRTIO_BLK_F_RO`, in word 0 of the features.
pub const F_RO: u32 = 1 << 5;
/// `VIRTIO_BLK_F_FLUSH`, in word 0 of the features.
pub const F_FLUSH: u32 = 1 << 9;
/// `VIRTIO_F_VERSION_1`, in word 1 of the features.
pub const F_VERSION_1: u32 = 1;
/// The features that every disk offers.
const OFFERED: [u32; 2] = [F_SEG_MAX | F_FLUSH, F_VERSION_1];

/// The driver is ready.
pub const DRIVER_OK: u32 = 4;
/// Both sides have agreed on the features.
pub const FEATURES_OK: u32 = 8;
/// The device can do nothing more before a reset.
pub const DEVICE_NEEDS_RESET: u32 = 64;
/// The flags that a driver sets: `ACKNOWLEDGE`, `DRIVER`, `DRIVER_OK`, `FEATURES_OK` and `FAILED`.
const DRIVERS: u32 = 1 | 2 | DRIVER_OK | FEATURES_OK | 128;

/// The device has used a buffer.
const USED_BUFFER: u32 = 1;
/// The configuration has changed, or the device needs a reset.
const CONFIGURATION: u32 = 2;

/// The types of request that this device carries out.
const READ: u32 = 0;
const WRITE: u32 = 1;
const FLUSH: u32 = 4;
const GET_ID: u32 = 8;

/// The bytes of a request's header.
const HEADER: usize = 16;

/// The machine's memory, as the device reaches it: by physical address, like the driver.
/// Whoever answers a [`Memory::write`] also owes the processor the news of it, before its next step:
/// a store-conditional must not succeed over it.
pub trait Memory {
    /// Copy the bytes from `addr` into `out`.
    ///
    /// # Errors
    /// [`OutsideRam`], if there is no memory at one of them.
    fn read(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam>;

    /// Copy `bytes` to `addr`.
    ///
    /// # Errors
    /// [`OutsideRam`], if there is no memory for one of them. None is written then.
    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam>;
}

/// The queue breaks its rules, or a request has no room for its header or its status.
struct Broken;

impl From<OutsideRam> for Broken {
    fn from(_: OutsideRam) -> Self {
        Self
    }
}

/// The queue as the driver has described it, and how far the device is in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Queue {
    ready: bool,
    size: u32,
    descriptors: u64,
    available: u64,
    used: u64,
    /// The requests carried out since the queue was made ready: the device's place in both rings.
    done: u16,
}

impl Queue {
    /// Whether its size and its addresses are allowed.
    fn is_sound(&self) -> bool {
        let fits = |addr: u64, align: u64, len: u32| {
            addr.is_multiple_of(align) && addr.checked_add(len.into()).is_some()
        };
        self.size.is_power_of_two()
            && self.size <= QUEUE_MAX
            && fits(self.descriptors, 16, 16 * self.size)
            && fits(self.available, 2, 6 + 2 * self.size)
            && fits(self.used, 4, 6 + 8 * self.size)
    }
}

/// Everything that a reset clears.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Setup {
    status: u32,
    interrupts: u32,
    device_features_sel: u32,
    driver_features_sel: u32,
    /// The features that the driver accepts.
    accepted: [u32; 2],
    /// The driver has accepted a feature beyond those two words.
    accepted_more: bool,
    queue_sel: u32,
    queue: Queue,
    /// The driver has notified the device, and the queue has not been found empty since.
    notified: bool,
}

/// One disk with its device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtioBlk {
    disk: Disk,
    read_only: bool,
    setup: Setup,
    forbidden: u64,
}

impl VirtioBlk {
    /// The device after its power came, with `image` on the disk.
    ///
    /// # Panics
    /// If the image is not a whole number of [`SECTOR`]s.
    #[must_use]
    pub fn new(image: Vec<u8>) -> Self {
        Self {
            disk: Disk::new(image),
            read_only: false,
            setup: Setup::default(),
            forbidden: 0,
        }
    }

    /// [`VirtioBlk::new`], for a disk that can only be read. It says so, and refuses every write.
    #[must_use]
    pub fn read_only(image: Vec<u8>) -> Self {
        Self {
            read_only: true,
            ..Self::new(image)
        }
    }

    /// The features on offer, word by word.
    fn offered(&self) -> [u32; 2] {
        let [first, second] = OFFERED;
        [if self.read_only { first | F_RO } else { first }, second]
    }

    /// The power goes. What is left is the disk, as far as it was stable.
    #[must_use]
    pub fn power_off(self) -> Vec<u8> {
        self.disk.into_stable()
    }

    /// The power stays. What is on the disk, whether or not it was stable.
    #[must_use]
    pub fn contents(mut self) -> Vec<u8> {
        self.disk.flush();
        self.disk.into_stable()
    }

    /// How many sectors were written since the last flush. A loss of power takes what was written.
    #[must_use]
    pub fn unflushed(&self) -> usize {
        self.disk.unstable()
    }

    /// The interrupt line.
    #[must_use]
    pub fn interrupts(&self) -> bool {
        self.setup.interrupts != 0
    }

    /// Whether [`VirtioBlk::serve`] has something to look at.
    #[must_use]
    pub fn is_notified(&self) -> bool {
        self.setup.notified
    }

    /// How many accesses there were whose effect the specification leaves open because a driver must not
    /// make them.
    #[must_use]
    pub fn forbidden(&self) -> u64 {
        self.forbidden
    }

    /// Answer a load of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if in_configuration(offset, width)? {
            return Ok(self.configuration(offset - CONFIG, width));
        }
        let setup = &self.setup;
        let value = match offset {
            MAGIC_VALUE => u32::from_le_bytes(*b"virt"),
            VERSION | DEVICE_ID => 2,
            VENDOR_ID => VENDOR,
            DEVICE_FEATURES => word(&self.offered(), setup.device_features_sel),
            QUEUE_NUM_MAX if setup.queue_sel == 0 => QUEUE_MAX,
            QUEUE_READY if setup.queue_sel == 0 => setup.queue.ready.into(),
            // There is no other queue.
            QUEUE_NUM_MAX | QUEUE_READY => 0,
            INTERRUPT_STATUS => setup.interrupts,
            STATUS => setup.status,
            // There is no shared memory.
            SHM_LEN..QUEUE_RESET => u32::MAX,
            CONFIG_GENERATION => 0,
            _ => {
                self.forbidden += 1;
                0
            }
        };
        Ok(value.into())
    }

    /// Take a store of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        if in_configuration(offset, width)? {
            // A driver could write the cache's mode there, but only with a feature that is not offered.
            self.forbidden += 1;
            return Ok(());
        }
        let data = data as u32;
        let setup = &mut self.setup;
        let queue = &mut setup.queue;
        match offset {
            DEVICE_FEATURES_SEL => setup.device_features_sel = data,
            DRIVER_FEATURES_SEL => setup.driver_features_sel = data,
            DRIVER_FEATURES if setup.status & FEATURES_OK == 0 => {
                match setup.accepted.get_mut(setup.driver_features_sel as usize) {
                    Some(word) => *word = data,
                    None => setup.accepted_more |= data != 0,
                }
            }
            QUEUE_SEL => setup.queue_sel = data,
            QUEUE_NUM if setup.queue_sel == 0 && !queue.ready => queue.size = data,
            QUEUE_DESC..SHM_SEL if setup.queue_sel == 0 && !queue.ready => {
                let address = match offset & !4 {
                    QUEUE_DESC => &mut queue.descriptors,
                    QUEUE_DRIVER => &mut queue.available,
                    QUEUE_DEVICE => &mut queue.used,
                    _ => {
                        self.forbidden += 1;
                        return Ok(());
                    }
                };
                // The other half stays.
                let shift = 8 * (offset & 4);
                *address &= 0xFFFF_FFFF_0000_0000 >> shift;
                *address |= u64::from(data) << shift;
            }
            QUEUE_READY if setup.queue_sel == 0 && data <= 1 => self.make_ready(data == 1),
            QUEUE_NOTIFY if data == 0 && queue.ready && setup.status & DRIVER_OK != 0 => {
                setup.notified = true;
            }
            INTERRUPT_ACK => setup.interrupts &= !data,
            STATUS => self.set_status(data),
            SHM_SEL => {}
            _ => self.forbidden += 1,
        }
        Ok(())
    }

    /// Carry out the driver's next request, if it has notified the device and one is waiting. Returns
    /// whether it was carried out.
    pub fn serve(&mut self, memory: &mut impl Memory) -> bool {
        let live = FEATURES_OK | DRIVER_OK;
        if !self.setup.notified || self.setup.status & (live | DEVICE_NEEDS_RESET) != live {
            return false;
        }
        match self.next(memory) {
            Ok(served) => {
                self.setup.notified = served;
                served
            }
            Err(Broken) => {
                self.fail();
                false
            }
        }
    }

    /// Take the next chain from the available ring and give it back in the used ring. Returns whether
    /// there was one.
    fn next(&mut self, memory: &mut impl Memory) -> Result<bool, Broken> {
        let queue = self.setup.queue;
        let index = read_16(memory, queue.available + 2)?;
        let waiting = u32::from(index.wrapping_sub(queue.done));
        if waiting == 0 {
            return Ok(false);
        }
        if waiting > queue.size {
            return Err(Broken);
        }
        let entry = u64::from(u32::from(queue.done) % queue.size);
        let head = read_16(memory, queue.available + 4 + 2 * entry)?;
        let chain = Chain::follow(memory, &queue, head)?;
        let written = self.carry_out(memory, &chain)?;

        let used = u64::from(head) | u64::from(written) << 32;
        memory.write(queue.used + 4 + 8 * entry, &used.to_le_bytes())?;
        self.setup.queue.done = queue.done.wrapping_add(1);
        memory.write(queue.used + 2, &self.setup.queue.done.to_le_bytes())?;
        if read_16(memory, queue.available)? & 1 == 0 {
            self.setup.interrupts |= USED_BUFFER;
        }
        Ok(true)
    }

    /// Carry out one request and leave its status. Returns the length for the used ring.
    fn carry_out(&mut self, memory: &mut impl Memory, chain: &Chain) -> Result<u32, Broken> {
        let (input, output) = (&chain.readable, &chain.writable);
        let sent = input.len().checked_sub(HEADER as u64).ok_or(Broken)?;
        let room = output.len().checked_sub(1).ok_or(Broken)?;
        let mut header = [0; HEADER];
        input.read(memory, 0, &mut header)?;
        let header = u128::from_le_bytes(header);
        let (kind, sector) = (header as u32, (header >> 64) as u64);

        // `filled` is how much of the room for data has been written.
        let (status, filled) = match kind {
            READ if self.disk.holds(sector, room) => {
                output.write(memory, 0, &self.disk.read(sector, room))?;
                (Status::Ok, room)
            }
            WRITE if !self.read_only && self.disk.holds(sector, sent) => {
                let mut data = vec![0; sent as usize];
                input.read(memory, HEADER as u64, &mut data)?;
                self.disk.write(sector, &data);
                // A driver that has not accepted the flush relies on every write (`STABLE`).
                if self.setup.accepted[0] & F_FLUSH == 0 {
                    self.disk.flush();
                }
                (Status::Ok, 0)
            }
            FLUSH => {
                self.disk.flush();
                (Status::Ok, 0)
            }
            GET_ID if room == ID.len() as u64 => {
                output.write(memory, 0, &ID)?;
                (Status::Ok, room)
            }
            READ | WRITE | GET_ID => (Status::Error, 0),
            _ => (Status::Unsupported, 0),
        };
        output.write(memory, room, &[status as u8])?;
        // The length counts from the beginning: a gap before the status ends it (`USED-LENGTH`).
        Ok(if filled == room {
            u32::try_from(room + 1).unwrap_or(u32::MAX)
        } else {
            0
        })
    }

    /// Answer a load from the configuration space.
    fn configuration(&mut self, offset: u64, width: AccessWidth) -> u64 {
        let (fields, start) = match offset {
            0..8 => (self.disk.sectors(), 0),
            12..16 => (SEG_MAX.into(), 12),
            _ => {
                self.forbidden += 1;
                return 0;
            }
        };
        fields >> (8 * (offset - start)) & (u64::MAX >> (64 - 8 * width.bytes()))
    }

    /// The driver lets the device use the queue, or takes it back.
    fn make_ready(&mut self, ready: bool) {
        let queue = &mut self.setup.queue;
        if ready == queue.ready {
            return;
        }
        if ready && !queue.is_sound() {
            self.fail();
            return;
        }
        queue.ready = ready;
        queue.done = 0;
        self.setup.notified = false;
    }

    /// The driver sets flags, or resets the device with 0.
    fn set_status(&mut self, data: u32) {
        if data == 0 {
            self.setup = Setup::default();
            return;
        }
        let [offered, _] = self.offered();
        let setup = &mut self.setup;
        self.forbidden += u64::from(setup.status & DRIVERS & !data != 0);
        let [first, second] = setup.accepted;
        let agreed = first & !offered == 0 && second == F_VERSION_1 && !setup.accepted_more;
        let refused = if agreed { 0 } else { FEATURES_OK };
        setup.status |= data & DRIVERS & !refused;
    }

    /// An error that only a reset ends.
    fn fail(&mut self) {
        self.setup.status |= DEVICE_NEEDS_RESET;
        if self.setup.status & DRIVER_OK != 0 {
            self.setup.interrupts |= CONFIGURATION;
        }
    }
}

/// How a request ended.
#[derive(Clone, Copy)]
enum Status {
    Ok = 0,
    Error = 1,
    Unsupported = 2,
}

/// Whether an access is one to the configuration space, and not to a register.
fn in_configuration(offset: u64, width: AccessWidth) -> Result<bool, Failure> {
    if !offset.is_multiple_of(width.bytes()) {
        return Err(Failure::Misaligned);
    }
    match width {
        AccessWidth::W => Ok(offset >= CONFIG),
        AccessWidth::B | AccessWidth::H if offset >= CONFIG => Ok(true),
        _ => Err(Failure::AccessFault),
    }
}

/// Word `number` of `words`, or 0 behind them.
fn word(words: &[u32], number: u32) -> u32 {
    words.get(number as usize).copied().unwrap_or(0)
}

fn read_16(memory: &impl Memory, addr: u64) -> Result<u16, Broken> {
    let mut bytes = [0; 2];
    memory.read(addr, &mut bytes)?;
    Ok(u16::from_le_bytes(bytes))
}

#[cfg(test)]
mod bench;
#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
