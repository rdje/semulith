//! Disks that each break one of the contract's 58 obligations, for its negative checks.
use super::super::bench::{Bench, Device, Ram, ANSWER, AVAILABLE, DATA, HEADER_AT, TABLE, USED};
use super::super::*;
use crate::bus::OutsideRam;
use std::mem;
use AccessWidth::{B, W};

/// A disk that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// `Status` lies four bytes further on.
    StatusElsewhere,
    /// `Version` reads 1.
    LegacyVersion,
    /// `DeviceID` reads 1.
    NetworkCard,
    /// `VendorID` is QEMU's.
    AnotherVendor,
    /// The capacity can only be read whole.
    RefusesHalves,
    /// A byte of a register is answered.
    AnswersBytes,
    /// A write-only register reads all ones.
    OnesForWriteOnly,
    /// The shared memory region that does not exist has the length 0.
    EmptyRegion,
    /// `DeviceFeaturesSel` selects nothing.
    OneFeatureWord,
    /// `VIRTIO_F_VERSION_1` is not offered.
    NoVersion1,
    /// Several queues are offered.
    OffersQueues,
    /// `FEATURES_OK` stays, whatever the driver accepts.
    AcceptsAnything,
    /// `FEATURES_OK` stays without `VIRTIO_F_VERSION_1`.
    AcceptsOldDrivers,
    /// Features can change after `FEATURES_OK`.
    TakesLateFeatures,
    /// `Status` does not show `DRIVER_OK`.
    HidesDriverOk,
    /// A store to `Status` clears the flags that it leaves out.
    ClearsFlags,
    /// A reset leaves `InterruptStatus`.
    ResetKeepsInterrupts,
    /// A reset leaves the accepted features.
    ResetKeepsFeatures,
    /// The device works before `DRIVER_OK`.
    EagerDevice,
    /// A notification from before `DRIVER_OK` counts afterwards.
    RemembersEarly,
    /// The device stops without an interrupt.
    SilentFailure,
    /// There is a queue number 1.
    TwoQueues,
    /// The queue has at most 64 descriptors.
    SmallerQueue,
    /// The device goes on with a queue that was taken back.
    WorksWhenTakenBack,
    /// A queue in use can be moved.
    MovesLiveQueue,
    /// A queue that is made ready again goes on where it was.
    GoesOnWhereItWas,
    /// The interrupt line stays off.
    SilentLine,
    /// An acknowledgement clears every event.
    AckClearsAll,
    /// `ConfigGeneration` counts its loads.
    GenerationCounts,
    /// The upper half of an address is ignored.
    LowHalvesOnly,
    /// A chain goes on with the next descriptor of the table.
    IgnoresNext,
    /// The device takes the ring's first entry each time.
    AlwaysFirstEntry,
    /// The used index changes before the entry is there.
    AnnouncesFirst,
    /// The length counts the room, whether it was filled or not.
    CountsTheRoom,
    /// The device clears the flags of a descriptor that it has used.
    ScribblesOnDescriptors,
    /// The header has to lie in one descriptor.
    HeaderInOnePart,
    /// A notification is good for one request.
    OneForEach,
    /// The device asks for no notifications.
    SuppressesNotifications,
    /// The device notifies a driver that does not want it.
    AlwaysInterrupts,
    /// The device skips a broken chain.
    CarriesOnBroken,
    /// The device needs to be asked twice.
    NeedsTwoCalls,
    /// Of two requests the later one comes first.
    LastFirst,
    /// The capacity counts bytes.
    CountsBytes,
    /// The block size is there, although its feature is not offered.
    ShowsBlockSize,
    /// The sector has 32 bits.
    SectorIs32Bits,
    /// A read fills one sector.
    ReadsOneSector,
    /// A write puts one sector on the disk, and zeros behind it.
    WritesOneSector,
    /// A flush makes nothing stable.
    FlushesNothing,
    /// A write is not stable without a flush, even if the driver knows none.
    ForgetsWithoutFlush,
    /// A disk that can only be read is written.
    WritesAnyway,
    /// The power leaves writes that were not stable.
    KeepsVolatile,
    /// The identification is not filled up.
    ShortId,
    /// The identification says nothing.
    AnotherId,
    /// The status of a success is 1.
    OkIsOne,
    /// The status of a request that is not supported is 1.
    UnsupportedIsError,
    /// The status of a failure is 0.
    ErrorIsOk,
    /// A read beyond the end returns the part that is there.
    ReadsWhatIsThere,
    /// A chain that is too short is given back.
    AnswersAnyway,
}

/// The disk under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: VirtioBlk,
    wrong: Option<Wrong>,
    /// What a wrong device remembers and the model does not.
    memory: u16,
}

impl Port {
    /// A machine with a disk of eight sectors.
    pub fn bench(wrong: Option<Wrong>) -> Bench<Self> {
        Bench::new(Self {
            part: VirtioBlk::new(super::super::bench::image()),
            wrong,
            memory: 0,
        })
    }

    /// A machine with such a disk that can only be read.
    pub fn read_only_bench(wrong: Option<Wrong>) -> Bench<Self> {
        let mut bench = Self::bench(wrong);
        if wrong != Some(Wrong::WritesAnyway) {
            bench.device.part = VirtioBlk::read_only(super::super::bench::image());
        }
        bench
    }

    /// Where an offset is on this device.
    fn place(&self, offset: u64) -> u64 {
        match (self.wrong, offset) {
            (Some(Wrong::StatusElsewhere), 0x70 | 0x74) => offset ^ 4,
            _ => offset,
        }
    }
}

impl Device for Port {
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let place = self.place(offset);
        if self.wrong == Some(Wrong::AnswersBytes) && width == B && offset < CONFIG {
            return Ok(self.part.load(offset & !3, W)? >> (8 * (offset & 3)) & 0xFF);
        }
        let answer = self.part.load(place, width)?;
        let selected = self.part.transport.setup.device_features_sel;
        Ok(match (self.wrong, offset) {
            (Some(Wrong::LegacyVersion), VERSION) | (Some(Wrong::NetworkCard), DEVICE_ID) => 1,
            (Some(Wrong::AnotherVendor), VENDOR_ID) => 0x554D_4551,
            (Some(Wrong::WritesAnyway), DEVICE_FEATURES) if selected == 0 => {
                answer | u64::from(F_RO)
            }
            (Some(Wrong::RefusesHalves), CONFIG) if width == W => return Err(Failure::AccessFault),
            (Some(Wrong::OnesForWriteOnly), QUEUE_NOTIFY) => u32::MAX.into(),
            (Some(Wrong::EmptyRegion), 0xb0..0xc0) => 0,
            (Some(Wrong::OneFeatureWord), DEVICE_FEATURES) => FEATURES.into(),
            (Some(Wrong::NoVersion1), DEVICE_FEATURES) if selected == 1 => 0,
            (Some(Wrong::OffersQueues), DEVICE_FEATURES) if selected == 0 => answer | 1 << 12,
            (Some(Wrong::HidesDriverOk), STATUS) => answer & !u64::from(DRIVER_OK),
            (Some(Wrong::TwoQueues), QUEUE_NUM_MAX) => QUEUE_MAX.into(),
            (Some(Wrong::SmallerQueue), QUEUE_NUM_MAX) => answer / 2,
            (Some(Wrong::GenerationCounts), CONFIG_GENERATION) => {
                self.memory += 1;
                self.memory.into()
            }
            (Some(Wrong::CountsBytes), CONFIG) => answer * SECTOR as u64,
            (Some(Wrong::ShowsBlockSize), 0x114) => SECTOR as u64,
            _ => answer,
        })
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let old = self.part.transport.setup.clone();
        self.part.store(self.place(offset), width, data)?;
        let new = &mut self.part.transport.setup;
        let data = data as u32;
        match (self.wrong, offset) {
            (Some(Wrong::AcceptsAnything), STATUS) => new.status |= data & FEATURES_OK,
            (Some(Wrong::AcceptsOldDrivers), STATUS) if old.accepted == [F_FLUSH, 0] => {
                new.status |= data & FEATURES_OK;
            }
            (Some(Wrong::TakesLateFeatures), DRIVER_FEATURES) => {
                new.accepted[new.driver_features_sel as usize] = data;
            }
            (Some(Wrong::ClearsFlags), STATUS) => new.status &= data,
            (Some(Wrong::ResetKeepsInterrupts), STATUS) if data == 0 => {
                new.interrupts = old.interrupts;
            }
            (Some(Wrong::ResetKeepsFeatures), STATUS) if data == 0 => new.accepted = old.accepted,
            (Some(Wrong::EagerDevice | Wrong::RemembersEarly), QUEUE_NOTIFY) => {
                new.notified[0] = old.queues[0].ready;
            }
            (Some(Wrong::SilentFailure), _) => new.interrupts &= !CONFIGURATION,
            (Some(Wrong::WorksWhenTakenBack), QUEUE_READY) if data == 0 => {
                new.queues[0] = old.queues[0]
            }
            (Some(Wrong::MovesLiveQueue), QUEUE_DEVICE) if old.queues[0].ready => {
                new.queues[0].used = old.queues[0].used & !0xFFFF_FFFF | u64::from(data);
            }
            (Some(Wrong::GoesOnWhereItWas), QUEUE_READY) if data == 0 => {
                self.memory = old.queues[0].done;
            }
            (Some(Wrong::GoesOnWhereItWas), QUEUE_READY) => new.queues[0].done = self.memory,
            (Some(Wrong::AckClearsAll), INTERRUPT_ACK) => new.interrupts = 0,
            (Some(Wrong::LowHalvesOnly), QUEUE_DESC..SHM_SEL) if offset & 4 != 0 => {
                new.queues[0] = old.queues[0];
            }
            _ => {}
        }
        Ok(())
    }

    fn serve(&mut self, ram: &mut Ram) -> bool {
        let before = self.part.clone();
        match self.wrong {
            Some(Wrong::NeedsTwoCalls) if before.transport.setup.notified[0] => {
                self.memory ^= 1;
                if self.memory == 1 {
                    return false;
                }
            }
            Some(Wrong::HeaderInOnePart)
                if before.transport.setup.notified[0] && ram.get_32(TABLE + 8) < HEADER as u32 =>
            {
                self.part.transport.fail();
                return false;
            }
            Some(Wrong::EagerDevice) => self.part.transport.setup.status |= DRIVER_OK,
            Some(Wrong::ForgetsWithoutFlush) => self.part.transport.setup.accepted[0] |= F_FLUSH,
            _ => {}
        }
        let mut seen = Seen {
            ram,
            wrong: self.wrong,
            entry: Vec::new(),
        };
        let mut served = self.part.serve(&mut seen);
        let part = &mut self.part;
        let failed = (part.transport.setup.status & !before.transport.setup.status)
            & DEVICE_NEEDS_RESET
            != 0;
        match self.wrong {
            Some(Wrong::EagerDevice) => part.transport.setup.status = before.transport.setup.status,
            Some(Wrong::ForgetsWithoutFlush) => {
                part.transport.setup.accepted = before.transport.setup.accepted
            }
            Some(Wrong::FlushesNothing) if ram.get_32(HEADER_AT) == FLUSH => {
                part.disk = before.disk;
            }
            Some(Wrong::OneForEach) => part.transport.setup.notified[0] = false,
            Some(Wrong::SuppressesNotifications) => ram.put(USED, &[1, 0]),
            Some(Wrong::AlwaysInterrupts) if served => {
                part.transport.setup.interrupts |= USED_BUFFER
            }
            Some(Wrong::SilentFailure) => part.transport.setup.interrupts &= !CONFIGURATION,
            Some(Wrong::ScribblesOnDescriptors) if served => ram.put(TABLE + 12, &[0, 0]),
            Some(Wrong::CarriesOnBroken) if failed => {
                part.transport.setup = before.transport.setup;
                part.transport.setup.queues[0].done += 1;
                served = true;
            }
            Some(Wrong::AnswersAnyway) if failed => {
                part.transport.setup = before.transport.setup;
                part.transport.setup.queues[0].done += 1;
                ram.put(USED + 2, &part.transport.setup.queues[0].done.to_le_bytes());
                served = true;
            }
            Some(Wrong::ReadsWhatIsThere) if served && ram.get(ANSWER, 1) == [1] => {
                let sector = ram.get_32(HEADER_AT + 8).into();
                if part.disk.holds(sector, SECTOR as u64) {
                    ram.put(DATA, &part.disk.read(sector, SECTOR as u64));
                }
            }
            _ => {}
        }
        served
    }

    fn interrupts(&self) -> bool {
        self.part.interrupts() && self.wrong != Some(Wrong::SilentLine)
    }

    fn restart(&mut self) {
        if self.wrong == Some(Wrong::KeepsVolatile) {
            self.part.disk.flush();
        }
        self.part.restart();
    }
}

/// The memory as a wrong device sees and leaves it.
struct Seen<'a> {
    ram: &'a mut Ram,
    wrong: Option<Wrong>,
    /// The entry of the used ring that [`Wrong::AnnouncesFirst`] has not written yet.
    entry: Vec<u8>,
}

impl Memory for Seen<'_> {
    fn holds(&self, addr: u64, len: u64) -> bool {
        self.ram.holds(addr, len)
    }

    fn read(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        const FIRST: u64 = AVAILABLE + 4;
        const SECOND: u64 = AVAILABLE + 6;
        let place = match (self.wrong, addr) {
            (Some(Wrong::AlwaysFirstEntry), FIRST..USED) | (Some(Wrong::LastFirst), SECOND) => {
                FIRST
            }
            (Some(Wrong::LastFirst), FIRST) => SECOND,
            _ => addr,
        };
        self.ram.read(place, out)?;
        match (self.wrong, addr) {
            (Some(Wrong::IgnoresNext), TABLE..AVAILABLE) => {
                out[14..].copy_from_slice(&((addr - TABLE) as u16 / 16 + 1).to_le_bytes());
            }
            (Some(Wrong::SectorIs32Bits), HEADER_AT) => out[12..].fill(0),
            (Some(Wrong::WritesOneSector), DATA) if out.len() > SECTOR => out[SECTOR..].fill(0),
            _ => {}
        }
        Ok(())
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam> {
        const INDEX: u64 = USED + 2;
        const ENTRIES: u64 = USED + 4;
        let mut bytes = bytes.to_vec();
        match (self.wrong, addr) {
            (Some(Wrong::AnnouncesFirst), ENTRIES..HEADER_AT) => {
                self.entry = mem::take(&mut bytes);
                return Ok(());
            }
            (Some(Wrong::AnnouncesFirst), INDEX) => {
                self.ram.write(addr, &bytes)?;
                return self.ram.write(ENTRIES, &self.entry);
            }
            (Some(Wrong::CountsTheRoom), ENTRIES..HEADER_AT) if bytes[4..] == [0; 4] => {
                bytes[4..].copy_from_slice(&1025_u32.to_le_bytes());
            }
            (Some(Wrong::ReadsOneSector), DATA) => bytes.truncate(SECTOR),
            (Some(Wrong::ShortId), DATA) => bytes.retain(|byte| *byte != 0),
            (Some(Wrong::AnotherId), DATA) => bytes.fill(0),
            (Some(Wrong::OkIsOne), ANSWER) => bytes[0] = bytes[0].max(1),
            (Some(Wrong::UnsupportedIsError), ANSWER) => bytes[0] = bytes[0].min(1),
            (Some(Wrong::ErrorIsOk), ANSWER) => bytes[0] &= 2,
            _ => {}
        }
        self.ram.write(addr, &bytes)
    }
}
