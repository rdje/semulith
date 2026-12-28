//! What every device of VIRTIO 1.2 has when a driver reaches it through registers in memory: the
//! registers (section 4.2), the agreement on features, split queues (section 2.7) and the interrupt.
//!
//! `Transport` is that part, for a device with `N` queues. What a request means is the device's:
//! `Transport::serve` hands it one chain of descriptors at a time, and gives the chain back to the
//! driver afterwards. [`crate::virtio_blk`] is a disk on it, and [`crate::virtio_net`] a network card.
//!
//! Where the specification leaves a point open, every device on it does the same:
//!
//! - `VENDOR`: [`VENDOR`]. `QUEUE-SIZE`: up to [`QUEUE_MAX`].
//! - `FEATURES-VERSION`: a driver that does not accept `VIRTIO_F_VERSION_1` does not get `FEATURES_OK`.
//! - `NOTIFY-LESS`: the device never tells the driver that it needs no notification.
//! - `QUEUE-RESTART`: at the first entry of both rings.
//! - `RESET-REST`: everything that a driver has written is 0.
//! - `QUEUE-BROKEN`: the device sets `DEVICE_NEEDS_RESET` and stops.
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of a width that the place does not have
//!   with an access fault.
//! - `DIRECTION`, `CONFIG-ABSENT`: a load reads 0 and a store does nothing. `FEATURES-LATE`,
//!   `QUEUE-LOCKED`, `EARLY-NOTIFY`: the store does nothing. `STATUS-CLEAR`: the flag that the store leaves
//!   out stays, and those that it sets are set. `Transport::forbidden` counts them all.
use crate::bus::OutsideRam;
use semulith_core::env::{AccessWidth, Failure};
use std::collections::BTreeSet;

mod chain;
pub(crate) use chain::Chain;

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
/// The greatest number of descriptors in a queue.
pub const QUEUE_MAX: u32 = 128;
/// `VIRTIO_F_VERSION_1`, in word 1 of the features.
pub const F_VERSION_1: u32 = 1;

/// The driver is ready.
pub const DRIVER_OK: u32 = 4;
/// Both sides have agreed on the features.
pub const FEATURES_OK: u32 = 8;
/// The device can do nothing more before a reset.
pub const DEVICE_NEEDS_RESET: u32 = 64;
/// The flags that a driver sets: `ACKNOWLEDGE`, `DRIVER`, `DRIVER_OK`, `FEATURES_OK` and `FAILED`.
const DRIVERS: u32 = 1 | 2 | DRIVER_OK | FEATURES_OK | 128;

/// The device has used a buffer.
pub(crate) const USED_BUFFER: u32 = 1;
/// The configuration has changed, or the device needs a reset.
pub(crate) const CONFIGURATION: u32 = 2;

/// The machine's memory, as the device reaches it: by physical address, like the driver.
/// Whoever answers a [`Memory::write`] also owes the processor the news of it, before its next step:
/// a store-conditional must not succeed over it.
pub trait Memory {
    /// Whether there is memory at each of the `len` addresses from `addr` on.
    fn holds(&self, addr: u64, len: u64) -> bool;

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

/// The queue breaks its rules, or a request does not have the parts that its device needs.
pub(crate) struct Broken;

impl From<OutsideRam> for Broken {
    fn from(_: OutsideRam) -> Self {
        Self
    }
}

/// A queue as the driver has described it, and how far the device is in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Queue {
    pub(crate) ready: bool,
    size: u32,
    descriptors: u64,
    available: u64,
    pub(crate) used: u64,
    /// The requests carried out since the queue was made ready: the device's place in both rings.
    pub(crate) done: u16,
}

carried!(Queue {
    ready,
    size,
    descriptors,
    available,
    used,
    done
});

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

/// Everything that a reset clears. The crate sees the fields for the sake of the contract checks, whose
/// wrong devices change them. No device does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Setup<const N: usize> {
    pub(crate) status: u32,
    pub(crate) interrupts: u32,
    pub(crate) device_features_sel: u32,
    pub(crate) driver_features_sel: u32,
    /// The features that the driver accepts.
    pub(crate) accepted: [u32; 2],
    /// The words beyond those two in which the driver accepts something. No device has a feature there.
    accepted_beyond: BTreeSet<u32>,
    queue_sel: u32,
    pub(crate) queues: [Queue; N],
    /// For each queue: the driver has notified the device, and it has not been found empty since.
    pub(crate) notified: [bool; N],
}

carried!(Setup<N> { status, interrupts, device_features_sel, driver_features_sel, accepted, accepted_beyond, queue_sel, queues, notified });

impl<const N: usize> Default for Setup<N> {
    fn default() -> Self {
        Self {
            status: 0,
            interrupts: 0,
            device_features_sel: 0,
            driver_features_sel: 0,
            accepted: [0; 2],
            accepted_beyond: BTreeSet::new(),
            queue_sel: 0,
            queues: [Queue::default(); N],
            notified: [false; N],
        }
    }
}

/// A field of the configuration space: its offset there, and its bytes.
pub(crate) type Field<'a> = (u64, &'a [u8]);

/// A device's registers and its `N` queues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Transport<const N: usize> {
    /// What `DeviceID` reads.
    device: u32,
    /// The features on offer, word by word.
    offered: [u32; 2],
    pub(crate) setup: Setup<N>,
    forbidden: u64,
}

carried!(Transport<N> { device, offered, setup, forbidden });

impl<const N: usize> Transport<N> {
    /// The registers after the power came. `VIRTIO_F_VERSION_1` is on offer beside `features`, which are
    /// word 0.
    pub(crate) fn new(device: u32, features: u32) -> Self {
        Self {
            device,
            offered: [features, F_VERSION_1],
            setup: Setup::default(),
            forbidden: 0,
        }
    }

    /// Whether the device offers all of `features`, in word 0.
    pub(crate) fn offers(&self, features: u32) -> bool {
        self.offered[0] & features == features
    }

    /// Whether the driver has accepted all of `features`, in word 0.
    pub(crate) fn has_accepted(&self, features: u32) -> bool {
        self.setup.accepted[0] & features == features
    }

    /// The interrupt line.
    pub(crate) fn interrupts(&self) -> bool {
        self.setup.interrupts != 0
    }

    /// Whether [`Transport::serve`] has something to look at in queue `number`.
    pub(crate) fn is_notified(&self, number: usize) -> bool {
        self.setup.notified[number] && self.is_live()
    }

    /// How many accesses there were whose effect the specification leaves open because a driver must not
    /// make them.
    pub(crate) fn forbidden(&self) -> u64 {
        self.forbidden
    }

    /// Answer a load of `width` at `offset`, of a register or of one of the device's `fields`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub(crate) fn load(
        &mut self,
        fields: &[Field<'_>],
        offset: u64,
        width: AccessWidth,
    ) -> Result<u64, Failure> {
        if in_configuration(offset, width)? {
            return Ok(self.configuration(fields, offset - CONFIG, width));
        }
        let setup = &self.setup;
        let queue = setup.queues.get(setup.queue_sel as usize);
        let value = match offset {
            MAGIC_VALUE => u32::from_le_bytes(*b"virt"),
            VERSION => 2,
            DEVICE_ID => self.device,
            VENDOR_ID => VENDOR,
            DEVICE_FEATURES => word(&self.offered, setup.device_features_sel),
            // Of a queue that is not there, both are 0.
            QUEUE_NUM_MAX => queue.map_or(0, |_| QUEUE_MAX),
            QUEUE_READY => queue.map_or(0, |queue| queue.ready.into()),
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
    pub(crate) fn store(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        if in_configuration(offset, width)? {
            // No device here has a field that a driver writes with the features on offer.
            self.forbidden += 1;
            return Ok(());
        }
        let data = data as u32;
        let setup = &mut self.setup;
        let notifies = setup.status & DRIVER_OK != 0 && is_ready(&setup.queues, data);
        let queue = setup.queues.get_mut(setup.queue_sel as usize);
        match (offset, queue) {
            (DEVICE_FEATURES_SEL, _) => setup.device_features_sel = data,
            (DRIVER_FEATURES_SEL, _) => setup.driver_features_sel = data,
            (DRIVER_FEATURES, _) if setup.status & FEATURES_OK == 0 => {
                let number = setup.driver_features_sel;
                match setup.accepted.get_mut(number as usize) {
                    Some(word) => *word = data,
                    None if data == 0 => {
                        setup.accepted_beyond.remove(&number);
                    }
                    None => {
                        setup.accepted_beyond.insert(number);
                    }
                }
            }
            (QUEUE_SEL, _) => setup.queue_sel = data,
            (QUEUE_NUM, Some(queue)) if !queue.ready => queue.size = data,
            (QUEUE_DESC..SHM_SEL, Some(queue)) if !queue.ready => {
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
            (QUEUE_READY, Some(_)) if data <= 1 => self.make_ready(data == 1),
            (QUEUE_NOTIFY, _) if notifies => setup.notified[data as usize] = true,
            (INTERRUPT_ACK, _) => setup.interrupts &= !data,
            (STATUS, _) => self.set_status(data),
            (SHM_SEL, _) => {}
            _ => self.forbidden += 1,
        }
        Ok(())
    }

    /// Give the driver's next chain in queue `number` to `work`, if the driver has notified the device and
    /// one is waiting. Returns whether it was given back. `work` returns how many bytes it wrote from the
    /// beginning of the chain's writable part, or nothing if the chain has to wait for other work.
    pub(crate) fn serve<M: Memory>(
        &mut self,
        number: usize,
        memory: &mut M,
        work: impl FnOnce(&mut M, &Chain) -> Result<Option<u32>, Broken>,
    ) -> bool {
        if !self.is_notified(number) {
            return false;
        }
        match self.next(number, memory, work) {
            Ok(served) => {
                self.setup.notified[number] = served;
                served
            }
            Err(Broken) => {
                self.fail();
                false
            }
        }
    }

    /// [`Transport::serve`], whether or not the driver has notified the device.
    pub(crate) fn use_next<M: Memory>(
        &mut self,
        number: usize,
        memory: &mut M,
        work: impl FnOnce(&mut M, &Chain) -> Result<Option<u32>, Broken>,
    ) -> bool {
        if !self.setup.queues[number].ready || !self.is_live() {
            return false;
        }
        self.next(number, memory, work).unwrap_or_else(|Broken| {
            self.fail();
            false
        })
    }

    /// Whether driver and device have agreed, and no error has stopped the device.
    fn is_live(&self) -> bool {
        let live = FEATURES_OK | DRIVER_OK;
        self.setup.status & (live | DEVICE_NEEDS_RESET) == live
    }

    /// Take the next chain from the available ring and give it back in the used ring, unless `work` leaves
    /// it there. Returns whether it was given back.
    fn next<M: Memory>(
        &mut self,
        number: usize,
        memory: &mut M,
        work: impl FnOnce(&mut M, &Chain) -> Result<Option<u32>, Broken>,
    ) -> Result<bool, Broken> {
        let queue = &mut self.setup.queues[number];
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
        let chain = Chain::follow(memory, queue, head)?;
        let Some(written) = work(memory, &chain)? else {
            return Ok(false);
        };

        let used = u64::from(head) | u64::from(written) << 32;
        memory.write(queue.used + 4 + 8 * entry, &used.to_le_bytes())?;
        queue.done = queue.done.wrapping_add(1);
        memory.write(queue.used + 2, &queue.done.to_le_bytes())?;
        if read_16(memory, queue.available)? & 1 == 0 {
            self.setup.interrupts |= USED_BUFFER;
        }
        Ok(true)
    }

    /// Answer a load from the configuration space. Bytes behind a field read 0.
    fn configuration(&mut self, fields: &[Field<'_>], offset: u64, width: AccessWidth) -> u64 {
        for (start, bytes) in fields {
            let from = offset.checked_sub(*start).map(|from| from as usize);
            if let Some(bytes) = from
                .and_then(|from| bytes.get(from..))
                .filter(|b| !b.is_empty())
            {
                let low = bytes.iter().take(width.bytes() as usize).rev();
                return low.fold(0, |value, byte| value << 8 | u64::from(*byte));
            }
        }
        self.forbidden += 1;
        0
    }

    /// The driver lets the device use the selected queue, or takes it back.
    fn make_ready(&mut self, ready: bool) {
        let number = self.setup.queue_sel as usize;
        let queue = &mut self.setup.queues[number];
        if ready == queue.ready {
            return;
        }
        if ready && !queue.is_sound() {
            self.fail();
            return;
        }
        queue.ready = ready;
        queue.done = 0;
        self.setup.notified[number] = false;
    }

    /// The driver sets flags, or resets the device with 0. A flag that is set stays, whatever else the store
    /// says (`STATUS-CLEAR`).
    fn set_status(&mut self, data: u32) {
        if data == 0 {
            self.setup = Setup::default();
            return;
        }
        let setup = &mut self.setup;
        self.forbidden += u64::from(setup.status & DRIVERS & !data != 0);
        let [first, second] = setup.accepted;
        let agreed = first & !self.offered[0] == 0
            && second == F_VERSION_1
            && setup.accepted_beyond.is_empty();
        let refused = if agreed { 0 } else { FEATURES_OK };
        setup.status |= data & DRIVERS & !refused;
    }

    /// An error that only a reset ends.
    pub(crate) fn fail(&mut self) {
        self.setup.status |= DEVICE_NEEDS_RESET;
        if self.setup.status & DRIVER_OK != 0 {
            self.setup.interrupts |= CONFIGURATION;
        }
    }
}

/// Whether there is a queue `number` that the driver lets the device use.
fn is_ready(queues: &[Queue], number: u32) -> bool {
    queues.get(number as usize).is_some_and(|queue| queue.ready)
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
pub(crate) mod bench;
