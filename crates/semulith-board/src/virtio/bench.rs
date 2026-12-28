//! Some memory, for the tests of the devices that work on it.
use super::{Memory, OutsideRam};
use std::ops::Range;

/// Where the memory begins: above 4 GiB, so that both halves of an address count.
pub const BASE: u64 = 0x1_8000_0000;
const SIZE: usize = 0x1_0000;

/// The descriptor flags.
pub const NEXT: u16 = 1;
pub const OUT: u16 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ram {
    pub bytes: Vec<u8>,
    /// Where the device wrote, in order.
    pub written: Vec<u64>,
}

impl Ram {
    /// All of it zero.
    pub fn new() -> Self {
        Self {
            bytes: vec![0; SIZE],
            written: Vec::new(),
        }
    }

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
    fn holds(&self, addr: u64, len: u64) -> bool {
        usize::try_from(len).is_ok_and(|len| Self::range(addr, len).is_some())
    }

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
