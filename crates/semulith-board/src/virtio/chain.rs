//! A request in the machine's memory: a chain of descriptors, and the bytes that it strings together.
//!
//! How a driver cuts a request into descriptors has no meaning (`FRAMING`), so nothing outside this file
//! sees the cuts: a chain is a run of bytes to read, then a run of bytes to write.
use super::{Broken, Memory, Queue};
use std::ops::Range;

/// The bytes of a descriptor.
const DESCRIPTOR: u64 = 16;
/// The chain goes on at `next`.
const NEXT: u16 = 1;
/// The device writes this part and does not read it.
const WRITE: u16 = 2;
/// The part holds more descriptors. Only with a feature that this device does not offer.
const INDIRECT: u16 = 4;
/// The most bytes that a chain may string together (section 2.7.5.2).
const LONGEST: u64 = 1 << 32;

/// Parts of memory, one after another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Run(Vec<(u64, u32)>);

impl Run {
    pub(crate) fn len(&self) -> u64 {
        self.0.iter().map(|(_, len)| u64::from(*len)).sum()
    }

    /// Where the `len` bytes from byte `from` on are: an address, and which of the bytes begin there.
    fn pieces(&self, from: u64, len: usize) -> impl Iterator<Item = (u64, Range<usize>)> + '_ {
        let to = from + len as u64;
        let mut end = 0;
        self.0.iter().filter_map(move |(addr, len)| {
            let start = end;
            end += u64::from(*len);
            let (first, last) = (start.max(from), end.min(to));
            (first < last).then(|| {
                let place = addr.wrapping_add(first - start);
                (place, (first - from) as usize..(last - from) as usize)
            })
        })
    }

    /// Copy the bytes from byte `from` on into `out`. The caller has checked that there are enough.
    pub(crate) fn read(
        &self,
        memory: &impl Memory,
        from: u64,
        out: &mut [u8],
    ) -> Result<(), Broken> {
        for (addr, range) in self.pieces(from, out.len()) {
            memory.read(addr, &mut out[range])?;
        }
        Ok(())
    }

    /// Copy `bytes` to byte `from` and what follows. The caller has checked that there is room.
    pub(crate) fn write(
        &self,
        memory: &mut impl Memory,
        from: u64,
        bytes: &[u8],
    ) -> Result<(), Broken> {
        for (addr, range) in self.pieces(from, bytes.len()) {
            memory.write(addr, &bytes[range])?;
        }
        Ok(())
    }
}

/// A chain of descriptors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Chain {
    pub(crate) readable: Run,
    pub(crate) writable: Run,
}

impl Chain {
    /// The chain that begins with descriptor `head` of `queue`. Every part of it is in memory, whether or not
    /// the request will touch it: a driver hears of a wrong address at the first request that has it.
    pub(crate) fn follow(memory: &impl Memory, queue: &Queue, head: u16) -> Result<Self, Broken> {
        let mut chain = Self::default();
        let mut number = head;
        for _ in 0..queue.size {
            if u32::from(number) >= queue.size {
                return Err(Broken);
            }
            let mut bytes = [0; DESCRIPTOR as usize];
            let place = queue.descriptors + DESCRIPTOR * u64::from(number);
            memory.read(place, &mut bytes)?;
            let descriptor = u128::from_le_bytes(bytes);
            let part = (descriptor as u64, (descriptor >> 64) as u32);
            let flags = (descriptor >> 96) as u16;
            if flags & INDIRECT != 0 || part.1 > 0 && !memory.holds(part.0, part.1.into()) {
                return Err(Broken);
            }
            if flags & WRITE != 0 {
                chain.writable.0.push(part);
            } else if chain.writable.0.is_empty() {
                chain.readable.0.push(part);
            } else {
                return Err(Broken);
            }
            if chain.readable.len() + chain.writable.len() > LONGEST {
                return Err(Broken);
            }
            if flags & NEXT == 0 {
                return Ok(chain);
            }
            number = (descriptor >> 112) as u16;
        }
        // Longer than the queue, or without an end.
        Err(Broken)
    }
}
