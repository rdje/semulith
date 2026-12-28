//! A network card: the network device of VIRTIO 1.2 behind registers in memory, unit `virtio-net-lab-v0`.
//!
//! A driver keeps two queues in the machine's memory. In one it leaves packets, which the device sends. In
//! the other it leaves empty buffers, into which the device writes the packets that arrive. A packet is an
//! Ethernet frame without its preamble and its check sequence. Whoever composes the device is its wire: it
//! takes what the card sends ([`VirtioNet::send`]), brings what arrives ([`VirtioNet::receive`]), gives the
//! card the machine's memory for both ([`Memory`]) and shows its interrupt line to an interrupt controller
//! ([`VirtioNet::interrupts`]).
//!
//! The specification leaves 25 points open. A board that composes the device answers each in its
//! `board.sexp`. [`crate::virtio`] answers those that every device of VIRTIO has. The rest is here:
//!
//! - `ADDRESS-VALUE`: what [`VirtioNet::new`] is given.
//! - `FEATURES-CHOICE`: the address, and nothing else. So a driver completes every packet itself.
//! - `TIME`: a packet is sent when the board calls [`VirtioNet::send`], and given to the driver when the
//!   board calls [`VirtioNet::receive`]. The card keeps none.
//! - `SEND-OFFLOAD`: the packet is sent as it is. [`VirtioNet::forbidden`] counts it.
//! - `SEND-SIZE`: a packet of 14 to 1514 bytes is sent as it is, however short. Any other is not sent, and
//!   counted there too.
//! - `SEND-BROKEN`, `RECEIVE-BROKEN`: the device sets `DEVICE_NEEDS_RESET` and stops, as with a broken queue.
//! - `RECEIVE-REST`: 0. What arrives and is no packet, being shorter or longer, is lost too.
//! - `RECEIVE-EMPTY`, `RECEIVE-ROOM`: the packet is lost, as on a wire, and its buffer waits for the next.
//!   [`VirtioNet::lost`] counts them.
//! - `RECEIVE-FILTER`: every packet that arrives is given to the driver.
pub use crate::virtio::*;
use crate::virtio::{Broken, Transport};
use semulith_core::env::{AccessWidth, Failure};
use std::ops::RangeInclusive;

/// `VIRTIO_NET_F_MAC`, in word 0 of the features.
pub const F_MAC: u32 = 1 << 5;
/// The queue that brings packets to the driver.
pub const RECEIVE: u32 = 0;
/// The queue that takes packets from the driver.
pub const SEND: u32 = 1;
/// The bytes of a packet: the header of an Ethernet frame, and at most 1500 more.
pub const PACKET: RangeInclusive<u64> = 14..=1514;
/// The bytes before each packet in its chain.
pub const HEADER: usize = 12;

/// The number of a network card.
const DEVICE: u32 = 1;
/// The header of a packet that has arrived: `num_buffers`, its last two bytes, is 1.
const ARRIVED: [u8; HEADER] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0];

/// One network card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtioNet {
    transport: Transport<2>,
    address: [u8; 6],
    forbidden: u64,
    lost: u64,
}

carried!(VirtioNet {
    transport,
    address,
    forbidden,
    lost
});

impl VirtioNet {
    /// The card after its power came, with its Ethernet address.
    #[must_use]
    pub fn new(address: [u8; 6]) -> Self {
        Self {
            transport: Transport::new(DEVICE, F_MAC),
            address,
            forbidden: 0,
            lost: 0,
        }
    }

    /// The interrupt line.
    #[must_use]
    pub fn interrupts(&self) -> bool {
        self.transport.interrupts()
    }

    /// Whether [`VirtioNet::send`] has something to look at.
    #[must_use]
    pub fn is_notified(&self) -> bool {
        self.transport.is_notified(SEND as usize)
    }

    /// How many accesses and packets there were whose effect the specification leaves open because a
    /// driver must not make them.
    #[must_use]
    pub fn forbidden(&self) -> u64 {
        self.transport.forbidden() + self.forbidden
    }

    /// How much arrived that was not given to the driver: packets for which it had no room, and what is no
    /// packet.
    #[must_use]
    pub fn lost(&self) -> u64 {
        self.lost
    }

    /// Answer a load of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        self.transport.load(&[(0, &self.address)], offset, width)
    }

    /// Take a store of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        self.transport.store(offset, width, data)
    }

    /// Take the driver's next packet, if the driver has notified the device and one is waiting. Returns the
    /// packet, if it can go on the wire.
    pub fn send(&mut self, memory: &mut impl Memory) -> Option<Vec<u8>> {
        let mut sent = None;
        let forbidden = &mut self.forbidden;
        self.transport
            .serve(SEND as usize, memory, |memory, chain| {
                let packet = chain.readable.len().checked_sub(HEADER as u64);
                let (Some(len), 0) = (packet, chain.writable.len()) else {
                    return Err(Broken);
                };
                let mut header = [0; HEADER];
                chain.readable.read(memory, 0, &mut header)?;
                let [flags, segments, ..] = header;
                *forbidden += u64::from(flags & 1 != 0 || segments != 0);
                if PACKET.contains(&len) {
                    let mut packet = vec![0; len as usize];
                    chain.readable.read(memory, HEADER as u64, &mut packet)?;
                    sent = Some(packet);
                } else {
                    *forbidden += 1;
                }
                Ok(Some(0))
            });
        sent
    }

    /// A packet arrives. Returns whether it was given to the driver.
    pub fn receive(&mut self, memory: &mut impl Memory, packet: &[u8]) -> bool {
        let is_packet = PACKET.contains(&(packet.len() as u64));
        let taken = is_packet
            && self
                .transport
                .use_next(RECEIVE as usize, memory, |memory, chain| {
                    let room = chain.writable.len().checked_sub(HEADER as u64);
                    let (Some(room), 0) = (room, chain.readable.len()) else {
                        return Err(Broken);
                    };
                    if room < packet.len() as u64 {
                        return Ok(None);
                    }
                    chain.writable.write(memory, 0, &ARRIVED)?;
                    chain.writable.write(memory, HEADER as u64, packet)?;
                    Ok(Some((HEADER + packet.len()) as u32))
                });
        self.lost += u64::from(!taken);
        taken
    }
}

#[cfg(test)]
mod bench;
#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
