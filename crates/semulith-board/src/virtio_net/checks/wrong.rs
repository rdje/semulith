//! Network cards that each break one of the contract's 59 obligations, for its negative checks.
use super::super::bench::{
    Bench, Device, Ram, ADDRESS, AVAILABLE, HEADER_AT, OUTGOING, TABLE, USED,
};
use super::super::*;
use crate::bus::OutsideRam;
use std::mem;
use AccessWidth::{B, W};

/// The sending queue, on which the examinations of the queues are made.
const Q: usize = SEND as usize;

/// A card that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// `Status` lies four bytes further on.
    StatusElsewhere,
    /// `Version` reads 1.
    LegacyVersion,
    /// `DeviceID` reads 2.
    BlockDevice,
    /// `VendorID` is QEMU's.
    AnotherVendor,
    /// The address can only be read by words.
    RefusesBytes,
    /// A byte of a register is answered.
    AnswersBytes,
    /// A load of a write-only register reads ones.
    OnesForWriteOnly,
    /// A shared memory region that does not exist has the length 0.
    EmptyRegion,
    /// Every word of the features is word 0.
    OneFeatureWord,
    /// `VIRTIO_F_VERSION_1` is not offered.
    NoVersion1,
    /// The state of the link is offered, and not there.
    OffersStatus,
    /// `FEATURES_OK` stays whatever the driver accepts.
    AcceptsAnything,
    /// `FEATURES_OK` stays for a driver without `VIRTIO_F_VERSION_1`.
    AcceptsOldDrivers,
    /// Features can change after `FEATURES_OK`.
    TakesLateFeatures,
    /// `Status` never shows `DRIVER_OK`.
    HidesDriverOk,
    /// A store can clear flags of `Status`.
    ClearsFlags,
    /// A reset leaves the interrupts.
    ResetKeepsInterrupts,
    /// A reset leaves the accepted features.
    ResetKeepsFeatures,
    /// The card sends before `DRIVER_OK`.
    EagerDevice,
    /// A notification that came too early is kept.
    RemembersEarly,
    /// The card stops without a notification.
    SilentFailure,
    /// There is a queue 2.
    ThreeQueues,
    /// The queues hold 64 descriptors.
    SmallerQueue,
    /// The card goes on with a queue that is not ready.
    WorksWhenTakenBack,
    /// The used ring moves while the queue is ready.
    MovesLiveQueue,
    /// A queue that is made ready again goes on where it was.
    GoesOnWhereItWas,
    /// The interrupt line is never on.
    SilentLine,
    /// An acknowledgement of one event clears both.
    AckClearsAll,
    /// `ConfigGeneration` changes with every load.
    GenerationCounts,
    /// The upper halves of the queue's addresses are not taken.
    LowHalvesOnly,
    /// A chain goes on with the next descriptor of the table.
    IgnoresNext,
    /// Every request is the one in the first entry of the available ring.
    AlwaysFirstEntry,
    /// The used index changes before the entry is there.
    AnnouncesFirst,
    /// The used length of a packet that was sent is the packet's.
    CountsTheRoom,
    /// The flags of a descriptor are cleared after use.
    ScribblesOnDescriptors,
    /// The header must be in one part.
    HeaderInOnePart,
    /// One notification is for one packet.
    OneForEach,
    /// The card says that it needs no notification.
    SuppressesNotifications,
    /// The driver is told of every used buffer, whether it wants to be or not.
    AlwaysInterrupts,
    /// The card skips a broken chain.
    CarriesOnBroken,
    /// A packet needs two turns.
    NeedsTwoCalls,
    /// The last of two packets goes first.
    LastFirst,
    /// The state of the link reads 1, and is not offered.
    ShowsLink,
    /// The address is there from its last byte on.
    LastByteFirst,
    /// The address is another.
    AnotherAddress,
    /// What is sent has a check sequence.
    AddsCheckSequence,
    /// The header has 10 bytes, as in the legacy interface.
    ShortHeader,
    /// What is sent has its header before it.
    KeepsHeader,
    /// A packet with an unknown flag is not sent.
    RefusesUnknownFlags,
    /// A checksum is completed without the feature.
    CompletesChecksum,
    /// A short packet is filled up to 60 bytes.
    FillsUp,
    /// A chain that is too short for a header is given back.
    AnswersAnyway,
    /// The used length of a packet that has arrived is without its header.
    CountsPacketOnly,
    /// `num_buffers` is 0.
    NoBuffers,
    /// `hdr_len` is the length of the header of a frame.
    FillsRest,
    /// A packet that finds no buffer arrives with the next one.
    KeepsForLater,
    /// A packet that is too long is cut.
    CutsToFit,
    /// A buffer without room for a header is skipped.
    SkipsBuffer,
    /// Only packets for the card's own address arrive.
    OnlyOwnAddress,
}

/// The card under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: VirtioNet,
    wrong: Option<Wrong>,
    /// What a wrong card remembers and the model does not.
    memory: u16,
    kept: Vec<u8>,
}

impl Port {
    pub fn bench(wrong: Option<Wrong>) -> Bench<Self> {
        let mut address = ADDRESS;
        match wrong {
            Some(Wrong::LastByteFirst) => address.reverse(),
            Some(Wrong::AnotherAddress) => address[5] ^= 1,
            _ => {}
        }
        Bench::new(Self {
            part: VirtioNet::new(address),
            wrong,
            memory: 0,
            kept: Vec::new(),
        })
    }

    /// Where an offset is on this card.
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
            (Some(Wrong::LegacyVersion), VERSION) => 1,
            (Some(Wrong::BlockDevice), DEVICE_ID) => 2,
            (Some(Wrong::AnotherVendor), VENDOR_ID) => 0x554D_4551,
            (Some(Wrong::RefusesBytes), CONFIG..) if width == B => {
                return Err(Failure::AccessFault)
            }
            (Some(Wrong::OnesForWriteOnly), QUEUE_NOTIFY) => u32::MAX.into(),
            (Some(Wrong::EmptyRegion), 0xb0..0xc0) => 0,
            (Some(Wrong::OneFeatureWord), DEVICE_FEATURES) => F_MAC.into(),
            (Some(Wrong::NoVersion1), DEVICE_FEATURES) if selected == 1 => 0,
            (Some(Wrong::OffersStatus), DEVICE_FEATURES) if selected == 0 => answer | 1 << 16,
            (Some(Wrong::HidesDriverOk), STATUS) => answer & !u64::from(DRIVER_OK),
            (Some(Wrong::ThreeQueues), QUEUE_NUM_MAX) => QUEUE_MAX.into(),
            (Some(Wrong::SmallerQueue), QUEUE_NUM_MAX) => answer / 2,
            (Some(Wrong::GenerationCounts), CONFIG_GENERATION) => {
                self.memory += 1;
                self.memory.into()
            }
            (Some(Wrong::ShowsLink), 0x106) => 1,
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
            (Some(Wrong::AcceptsOldDrivers), STATUS) if old.accepted == [F_MAC, 0] => {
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
                new.notified[Q] = old.queues[Q].ready;
            }
            (Some(Wrong::SilentFailure), _) => new.interrupts &= !CONFIGURATION,
            (Some(Wrong::WorksWhenTakenBack), QUEUE_READY) if data == 0 => new.queues = old.queues,
            (Some(Wrong::MovesLiveQueue), QUEUE_DEVICE) if old.queues[Q].ready => {
                new.queues[Q].used = old.queues[Q].used & !0xFFFF_FFFF | u64::from(data);
            }
            (Some(Wrong::GoesOnWhereItWas), QUEUE_READY) if data == 0 => {
                self.memory = old.queues[Q].done;
            }
            (Some(Wrong::GoesOnWhereItWas), QUEUE_READY) => new.queues[Q].done = self.memory,
            (Some(Wrong::AckClearsAll), INTERRUPT_ACK) => new.interrupts = 0,
            (Some(Wrong::LowHalvesOnly), QUEUE_DESC..SHM_SEL) if offset & 4 != 0 => {
                new.queues = old.queues;
            }
            _ => {}
        }
        Ok(())
    }

    fn send(&mut self, ram: &mut Ram) -> Option<Vec<u8>> {
        let before = self.part.transport.setup.clone();
        let waits = before.notified[Q];
        match self.wrong {
            Some(Wrong::NeedsTwoCalls) if waits => {
                self.memory ^= 1;
                if self.memory == 1 {
                    return None;
                }
            }
            Some(Wrong::HeaderInOnePart) if waits && ram.get_32(TABLE[Q] + 8) < HEADER as u32 => {
                self.part.transport.fail();
                return None;
            }
            Some(Wrong::EagerDevice) => self.part.transport.setup.status |= DRIVER_OK,
            _ => {}
        }
        let flags = ram.get(HEADER_AT, 1)[0];
        let mut seen = Seen {
            ram,
            wrong: self.wrong,
            entry: Vec::new(),
        };
        let mut sent = self.part.send(&mut seen);
        let setup = &mut self.part.transport.setup;
        let failed = (setup.status & !before.status) & DEVICE_NEEDS_RESET != 0;
        match (self.wrong, &mut sent) {
            (Some(Wrong::EagerDevice), _) => setup.status = before.status,
            (Some(Wrong::OneForEach), _) => setup.notified[Q] = false,
            (Some(Wrong::SuppressesNotifications), _) => ram.put(USED[Q], &[1, 0]),
            (Some(Wrong::AlwaysInterrupts), Some(_)) => setup.interrupts |= USED_BUFFER,
            (Some(Wrong::SilentFailure), _) => setup.interrupts &= !CONFIGURATION,
            (Some(Wrong::ScribblesOnDescriptors), Some(_)) => ram.put(TABLE[Q] + 12, &[0, 0]),
            (Some(Wrong::CarriesOnBroken), _) if failed => {
                *setup = before;
                setup.queues[Q].done += 1;
            }
            (Some(Wrong::AnswersAnyway), _) if failed => {
                *setup = before;
                setup.queues[Q].done += 1;
                ram.put(USED[Q] + 2, &setup.queues[Q].done.to_le_bytes());
            }
            (Some(Wrong::AddsCheckSequence), Some(packet)) => packet.extend([0xDE; 4]),
            (Some(Wrong::ShortHeader), Some(packet)) => {
                packet.splice(0..0, [0; 2]);
            }
            (Some(Wrong::KeepsHeader), Some(packet)) => {
                packet.splice(0..0, [0; HEADER]);
            }
            (Some(Wrong::RefusesUnknownFlags), sent) if flags & !1 != 0 => *sent = None,
            (Some(Wrong::CompletesChecksum), Some(packet)) if flags & 1 != 0 => packet[20] ^= 0xFF,
            (Some(Wrong::FillsUp), Some(packet)) if packet.len() < 60 => packet.resize(60, 0),
            _ => {}
        }
        sent
    }

    fn receive(&mut self, ram: &mut Ram, packet: &[u8]) -> bool {
        const R: usize = RECEIVE as usize;
        let before = self.part.transport.setup.clone();
        let mut packet = packet;
        match self.wrong {
            Some(Wrong::OnlyOwnAddress) if packet[..6] != ADDRESS => return false,
            Some(Wrong::KeepsForLater) if !self.kept.is_empty() => {
                let kept = mem::take(&mut self.kept);
                self.part.receive(ram, &kept);
            }
            Some(Wrong::CutsToFit) => {
                let room = ram.get_32(TABLE[R] + 8).saturating_sub(HEADER as u32);
                packet = &packet[..packet.len().min(room as usize)];
            }
            _ => {}
        }
        let mut seen = Seen {
            ram,
            wrong: self.wrong,
            entry: Vec::new(),
        };
        let taken = self.part.receive(&mut seen, packet);
        let setup = &mut self.part.transport.setup;
        let failed = (setup.status & !before.status) & DEVICE_NEEDS_RESET != 0;
        match self.wrong {
            Some(Wrong::KeepsForLater) if !taken => self.kept = packet.to_vec(),
            Some(Wrong::SkipsBuffer) if failed => {
                *setup = before;
                setup.queues[R].done += 1;
            }
            _ => {}
        }
        taken
    }

    fn interrupts(&self) -> bool {
        self.part.interrupts() && self.wrong != Some(Wrong::SilentLine)
    }
}

/// The memory as a wrong card sees and leaves it.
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
        const FIRST: u64 = AVAILABLE[Q] + 4;
        const SECOND: u64 = AVAILABLE[Q] + 6;
        const TABLE_AT: u64 = TABLE[Q];
        const RING_AT: u64 = AVAILABLE[Q];
        const USED_AT: u64 = USED[Q];
        let place = match (self.wrong, addr) {
            (Some(Wrong::AlwaysFirstEntry), FIRST..USED_AT) | (Some(Wrong::LastFirst), SECOND) => {
                FIRST
            }
            (Some(Wrong::LastFirst), FIRST) => SECOND,
            _ => addr,
        };
        self.ram.read(place, out)?;
        if let (Some(Wrong::IgnoresNext), TABLE_AT..RING_AT) = (self.wrong, addr) {
            out[14..].copy_from_slice(&((addr - TABLE_AT) as u16 / 16 + 1).to_le_bytes());
        }
        Ok(())
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam> {
        const INDEX: u64 = USED[Q] + 2;
        const ENTRIES: u64 = USED[Q] + 4;
        const ARRIVALS: u64 = USED[0] + 4;
        const NEXT_TABLE: u64 = TABLE[Q];
        let mut bytes = bytes.to_vec();
        match (self.wrong, addr) {
            (Some(Wrong::AnnouncesFirst), ENTRIES..OUTGOING) => {
                self.entry = mem::take(&mut bytes);
                return Ok(());
            }
            (Some(Wrong::AnnouncesFirst), INDEX) => {
                self.ram.write(addr, &bytes)?;
                return self.ram.write(ENTRIES, &self.entry);
            }
            (Some(Wrong::CountsTheRoom), ENTRIES..OUTGOING) => bytes[4] = 60,
            (Some(Wrong::CountsPacketOnly), ARRIVALS..NEXT_TABLE) => bytes[4] -= HEADER as u8,
            (Some(Wrong::NoBuffers), _) if bytes == ARRIVED => bytes[10] = 0,
            (Some(Wrong::FillsRest), _) if bytes == ARRIVED => bytes[2] = 14,
            _ => {}
        }
        self.ram.write(addr, &bytes)
    }
}
