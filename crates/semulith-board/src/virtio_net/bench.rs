//! A machine around a network card, for its tests: some memory, a driver's side of both queues, and the
//! wire's end.
use super::*;
use crate::contract::held;
pub use crate::virtio::bench::{Ram, BASE, NEXT, OUT};
use AccessWidth::W;

/// The parts of the two queues, each by the queue's number.
pub const TABLE: [u64; 2] = [BASE + 0x1000, BASE + 0x4000];
pub const AVAILABLE: [u64; 2] = [BASE + 0x2000, BASE + 0x5000];
pub const USED: [u64; 2] = [BASE + 0x3000, BASE + 0x6000];
/// The header and the packet that the driver sends.
pub const HEADER_AT: u64 = BASE + 0x7000;
pub const OUTGOING: u64 = BASE + 0x8000;
/// The buffers for what arrives, [`ROOM`] bytes each.
pub const INCOMING: u64 = BASE + 0xA000;
pub const ROOM: u32 = 0x800;

/// The card's address: one that nobody else has, by its second bit.
pub const ADDRESS: [u8; 6] = [0x02, 0x53, 0x45, 0x4D, 0x4C, 0x01];
/// The features that the driver of most tests accepts.
pub const BOTH: [u32; 2] = [F_MAC, F_VERSION_1];

/// A packet of `len` bytes for the card's own address. No two bytes that follow each other are alike, and
/// `seed` tells it from others.
pub fn packet(len: usize, seed: u8) -> Vec<u8> {
    let rest = (6..len).map(|at| (at as u8).wrapping_mul(7) ^ (at >> 8) as u8 ^ seed);
    ADDRESS.into_iter().chain(rest).take(len).collect()
}

/// What a machine sees of a card: the model, or a wrong one.
pub trait Device {
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure>;
    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure>;
    fn send(&mut self, ram: &mut Ram) -> Option<Vec<u8>>;
    fn receive(&mut self, ram: &mut Ram, packet: &[u8]) -> bool;
    fn interrupts(&self) -> bool;
}

impl Device for VirtioNet {
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        self.load(offset, width)
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        self.store(offset, width, data)
    }

    fn send(&mut self, ram: &mut Ram) -> Option<Vec<u8>> {
        self.send(ram)
    }

    fn receive(&mut self, ram: &mut Ram, packet: &[u8]) -> bool {
        self.receive(ram, packet)
    }

    fn interrupts(&self) -> bool {
        self.interrupts()
    }
}

pub struct Bench<D> {
    pub device: D,
    pub ram: Ram,
    /// The size of both queues.
    pub size: u16,
    /// The available rings' indexes.
    pub offered: [u16; 2],
    /// What the card has sent.
    pub wire: Vec<Vec<u8>>,
}

impl<D: Device> Bench<D> {
    pub fn new(device: D) -> Self {
        Self {
            device,
            ram: Ram::new(),
            size: 4,
            offered: [0; 2],
            wire: Vec::new(),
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

    /// Tell the device of an empty queue, without making it ready. The queue stays selected.
    pub fn place_queue(&mut self, queue: u32) {
        let number = queue as usize;
        let start = (TABLE[number] - BASE) as usize;
        self.ram.bytes[start..start + 0x3000].fill(0);
        self.offered[number] = 0;
        self.writes(QUEUE_SEL, queue);
        self.writes(QUEUE_NUM, self.size.into());
        for (offset, addr) in [
            (QUEUE_DESC, TABLE[number]),
            (QUEUE_DRIVER, AVAILABLE[number]),
            (QUEUE_DEVICE, USED[number]),
        ] {
            self.writes(offset, addr as u32);
            self.writes(offset + 4, (addr >> 32) as u32);
        }
    }

    /// Both queues, ready.
    pub fn place_queues(&mut self) {
        for queue in [RECEIVE, SEND] {
            self.place_queue(queue);
            self.writes(QUEUE_READY, 1);
        }
    }

    /// The whole start of a driver.
    pub fn start(&mut self, accepted: [u32; 2]) {
        self.negotiate(accepted);
        self.place_queues();
        self.writes(STATUS, 15);
    }

    /// Write descriptor `number` of `queue`: `len` bytes at `addr`, the flags, and the next one.
    pub fn describe(&mut self, queue: u32, number: u16, part: (u64, u32), flags: u16, next: u16) {
        let place = TABLE[queue as usize] + 16 * u64::from(number);
        self.ram.put(place, &part.0.to_le_bytes());
        self.ram.put(place + 8, &part.1.to_le_bytes());
        self.ram.put(place + 12, &flags.to_le_bytes());
        self.ram.put(place + 14, &next.to_le_bytes());
    }

    /// Make the chain that begins with `head` available in `queue`.
    pub fn offer(&mut self, queue: u32, head: u16) {
        let offered = &mut self.offered[queue as usize];
        let ring = AVAILABLE[queue as usize];
        let entry = u64::from(*offered % self.size);
        self.ram.put(ring + 4 + 2 * entry, &head.to_le_bytes());
        *offered = offered.wrapping_add(1);
        self.ram.put(ring + 2, &offered.to_le_bytes());
    }

    /// The card gets as many turns as the queue can hold packets, and one more.
    pub fn work(&mut self) {
        for _ in 0..=self.size {
            self.wire.extend(self.device.send(&mut self.ram));
        }
    }

    pub fn notify(&mut self) {
        self.writes(QUEUE_NOTIFY, SEND);
        self.work();
    }

    /// Lay a packet out in the descriptors 0 and 1 of the sending queue, behind a header of zeros.
    pub fn lay_out(&mut self, packet: &[u8]) {
        self.ram.put(HEADER_AT, &[0; HEADER]);
        self.ram.put(OUTGOING, packet);
        self.describe(SEND, 0, (HEADER_AT, HEADER as u32), NEXT, 1);
        self.describe(SEND, 1, (OUTGOING, packet.len() as u32), 0, 0);
    }

    /// Send one packet, and let the card work.
    pub fn send(&mut self, packet: &[u8]) {
        self.lay_out(packet);
        self.offer(SEND, 0);
        self.notify();
    }

    /// Offer buffer `number` for a packet, `len` bytes long, each of them 0x55.
    pub fn make_room(&mut self, number: u16, len: u32) {
        let place = INCOMING + u64::from(number) * u64::from(ROOM);
        self.ram.put(place, &[0x55; ROOM as usize]);
        self.describe(RECEIVE, number, (place, len), OUT, 0);
        self.offer(RECEIVE, number);
    }

    /// A packet arrives.
    pub fn arrives(&mut self, packet: &[u8]) -> bool {
        self.device.receive(&mut self.ram, packet)
    }

    /// `len` bytes of buffer `number`.
    pub fn buffer(&self, number: u16, len: usize) -> &[u8] {
        let place = INCOMING + u64::from(number) * u64::from(ROOM);
        self.ram.get(place, len)
    }

    /// The index of `queue`'s used ring.
    pub fn used(&self, queue: u32) -> u16 {
        self.ram.get_16(USED[queue as usize] + 2)
    }

    /// Entry `number` of `queue`'s used ring: a head and a length.
    pub fn entry(&self, queue: u32, number: u64) -> (u32, u32) {
        let place = USED[queue as usize] + 4 + 8 * number;
        (self.ram.get_32(place), self.ram.get_32(place + 4))
    }

    /// Hold a register to one value.
    pub fn is(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.device.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    /// Hold the index of `queue`'s used ring and its entry before it to these values.
    pub fn gave_back(
        &self,
        queue: u32,
        used: u16,
        last: (u32, u32),
        why: &str,
    ) -> Result<(), String> {
        let entry = self.entry(queue, u64::from(used.wrapping_sub(1) % self.size));
        let found = (self.used(queue), entry);
        held(found == (used, last), || {
            let wanted = (used, last);
            format!("{why}: the used ring of queue {queue} is {found:x?}, not {wanted:x?}")
        })
    }

    /// Hold what the card has sent to `wanted`.
    pub fn sent(&self, wanted: &[&[u8]], why: &str) -> Result<(), String> {
        held(self.wire == wanted, || {
            let found: Vec<_> = self.wire.iter().map(|p| (p.len(), p.first())).collect();
            format!("{why}: on the wire are packets of {found:x?}")
        })
    }

    /// Hold the interrupt line to `wanted`.
    pub fn line(&self, wanted: bool, why: &str) -> Result<(), String> {
        held(self.device.interrupts() == wanted, || {
            format!("{why}: the interrupt line is {}", !wanted)
        })
    }
}
