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
//! `board.sexp`. [`crate::virtio`] answers those that every device of VIRTIO has. The rest is here:
//!
//! - `ID-STRING`: [`ID`].
//! - `FEATURES-CHOICE`: beside the two that a disk should offer, `VIRTIO_BLK_F_SEG_MAX`, so that a driver
//!   puts more than one piece of data in a request.
//! - `TIME`: a request is carried out when the board calls [`VirtioBlk::serve`], and not before.
//! - `ORDER`: one after another, in the order in which the driver made them available.
//! - `POWER-LOSS`: the sector holds what it held when it was last stable. A program that relies on more
//!   than the specification promises loses its data here.
//! - `BEYOND`: the request fails, and no part of it is carried out.
//! - `REQUEST-SHORT`: the device sets `DEVICE_NEEDS_RESET` and stops, as with a broken queue. If a part of the data
//!   is not in memory, the parts before it may have been written.
pub use crate::virtio::*;
use crate::virtio::{Broken, Chain, Transport};
use semulith_core::env::{AccessWidth, Failure};

mod disk;
use disk::Disk;
pub use disk::SECTOR;

/// The disk's identification.
pub const ID: [u8; 20] = *b"semulith-lab-disk\0\0\0";
/// The greatest number of data parts that a driver may put in a request: the queue without the header
/// and the status.
pub const SEG_MAX: u32 = crate::virtio::QUEUE_MAX - 2;

/// `VIRTIO_BLK_F_SEG_MAX`, in word 0 of the features.
pub const F_SEG_MAX: u32 = 1 << 2;
/// `VIRTIO_BLK_F_RO`, in word 0 of the features.
pub const F_RO: u32 = 1 << 5;
/// `VIRTIO_BLK_F_FLUSH`, in word 0 of the features.
pub const F_FLUSH: u32 = 1 << 9;
/// The features that every disk offers, in word 0.
const FEATURES: u32 = F_SEG_MAX | F_FLUSH;

/// The number of a block device.
const DEVICE: u32 = 2;
/// Its queue.
const REQUESTS: usize = 0;

/// The types of request that this device carries out.
const READ: u32 = 0;
const WRITE: u32 = 1;
const FLUSH: u32 = 4;
const GET_ID: u32 = 8;

/// The bytes of a request's header.
const HEADER: usize = 16;

/// One disk with its device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtioBlk {
    transport: Transport<1>,
    disk: Disk,
}

carried!(VirtioBlk { transport, disk });

impl VirtioBlk {
    /// The device after its power came, with `image` on the disk.
    ///
    /// # Panics
    /// If the image is not a whole number of [`SECTOR`]s.
    #[must_use]
    pub fn new(image: Vec<u8>) -> Self {
        Self {
            transport: Transport::new(DEVICE, FEATURES),
            disk: Disk::new(image),
        }
    }

    /// [`VirtioBlk::new`], for a disk that can only be read. It says so, and refuses every write.
    #[must_use]
    pub fn read_only(image: Vec<u8>) -> Self {
        Self {
            transport: Transport::new(DEVICE, FEATURES | F_RO),
            ..Self::new(image)
        }
    }

    /// The machine around it starts again, and the power stays: the registers are as [`VirtioBlk::new`] has
    /// them, no access is counted any more, and what is on the disk stays, stable or not.
    #[must_use]
    pub fn restarted(self) -> Self {
        let read_only = self.transport.offers(F_RO);
        let features = FEATURES | if read_only { F_RO } else { 0 };
        Self {
            transport: Transport::new(DEVICE, features),
            ..self
        }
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
        self.transport.interrupts()
    }

    /// Whether [`VirtioBlk::serve`] has something to look at.
    #[must_use]
    pub fn is_notified(&self) -> bool {
        self.transport.is_notified(REQUESTS)
    }

    /// How many accesses there were whose effect the specification leaves open because a driver must not
    /// make them.
    #[must_use]
    pub fn forbidden(&self) -> u64 {
        self.transport.forbidden()
    }

    /// Answer a load of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let capacity = self.disk.sectors().to_le_bytes();
        let fields: [(u64, &[u8]); 2] = [(0, &capacity), (12, &SEG_MAX.to_le_bytes())];
        self.transport.load(&fields, offset, width)
    }

    /// Take a store of `width` at `offset`.
    ///
    /// # Errors
    /// [`Failure::Misaligned`], or [`Failure::AccessFault`] for a width that the place does not have.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        self.transport.store(offset, width, data)
    }

    /// Carry out the driver's next request, if it has notified the device and one is waiting. Returns
    /// whether it was carried out.
    pub fn serve(&mut self, memory: &mut impl Memory) -> bool {
        let Self { transport, disk } = self;
        let read_only = transport.offers(F_RO);
        // A driver that has not accepted the flush relies on every write (`STABLE`).
        let write_through = !transport.has_accepted(F_FLUSH);
        transport.serve(REQUESTS, memory, |memory, chain| {
            carry_out(disk, read_only, write_through, memory, chain).map(Some)
        })
    }
}

/// Carry out one request and leave its status. Returns the length for the used ring.
fn carry_out(
    disk: &mut Disk,
    read_only: bool,
    write_through: bool,
    memory: &mut impl Memory,
    chain: &Chain,
) -> Result<u32, Broken> {
    let (input, output) = (&chain.readable, &chain.writable);
    let sent = input.len().checked_sub(HEADER as u64).ok_or(Broken)?;
    let room = output.len().checked_sub(1).ok_or(Broken)?;
    let mut header = [0; HEADER];
    input.read(memory, 0, &mut header)?;
    let header = u128::from_le_bytes(header);
    let (kind, sector) = (header as u32, (header >> 64) as u64);

    // `filled` is how much of the room for data has been written.
    let (status, filled) = match kind {
        READ if disk.holds(sector, room) => {
            output.write(memory, 0, &disk.read(sector, room))?;
            (Status::Ok, room)
        }
        WRITE if !read_only && disk.holds(sector, sent) => {
            let mut data = vec![0; sent as usize];
            input.read(memory, HEADER as u64, &mut data)?;
            disk.write(sector, &data);
            if write_through {
                disk.flush();
            }
            (Status::Ok, 0)
        }
        FLUSH => {
            disk.flush();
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

/// How a request ended.
#[derive(Clone, Copy)]
enum Status {
    Ok = 0,
    Error = 1,
    Unsupported = 2,
}

#[cfg(test)]
mod bench;
#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
