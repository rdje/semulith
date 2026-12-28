//! What is on the disk: the sectors that outlast a loss of power, and those written since the last flush.
use crate::carry::{Carrier, Carry, Damaged};
use std::collections::BTreeMap;

/// The bytes of a sector. Every size and place on the disk counts in sectors.
pub const SECTOR: usize = 512;

/// The contents of a disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Disk {
    stable: Vec<u8>,
    volatile: BTreeMap<u64, [u8; SECTOR]>,
}

impl Carry for Disk {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let Self { stable, volatile } = self;
        stable.carry(by)?;
        let written = by.count(volatile.len())?;
        let mut sectors = std::mem::take(volatile).into_iter();
        for _ in 0..written {
            let (mut place, mut bytes) = sectors.next().unwrap_or((0, [0; SECTOR]));
            place.carry(by)?;
            bytes.carry(by)?;
            volatile.insert(place, bytes);
        }
        Ok(())
    }
}

impl Disk {
    /// A disk that holds `image`, all of it stable.
    pub(super) fn new(image: Vec<u8>) -> Self {
        assert!(
            image.len().is_multiple_of(SECTOR),
            "{} bytes are not a whole number of sectors",
            image.len()
        );
        Self {
            stable: image,
            volatile: BTreeMap::new(),
        }
    }

    pub(super) fn sectors(&self) -> u64 {
        (self.stable.len() / SECTOR) as u64
    }

    /// Whether `len` bytes from the start of `sector` are whole sectors of this disk.
    pub(super) fn holds(&self, sector: u64, len: u64) -> bool {
        len.is_multiple_of(SECTOR as u64)
            && sector
                .checked_add(len / SECTOR as u64)
                .is_some_and(|end| end <= self.sectors())
    }

    /// The `len` bytes from the start of `sector`. The caller has checked that the disk holds them.
    pub(super) fn read(&self, sector: u64, len: u64) -> Vec<u8> {
        let start = sector as usize * SECTOR;
        let mut data = self.stable[start..start + len as usize].to_vec();
        for (place, bytes) in self.volatile.range(sector..sector + len / SECTOR as u64) {
            let at = (place - sector) as usize * SECTOR;
            data[at..at + SECTOR].copy_from_slice(bytes);
        }
        data
    }

    /// Put `data` on the disk from the start of `sector`. The caller has checked that it fits.
    pub(super) fn write(&mut self, sector: u64, data: &[u8]) {
        let (sectors, []) = data.as_chunks::<SECTOR>() else {
            unreachable!("whole sectors");
        };
        self.volatile
            .extend((sector..).zip(sectors.iter().copied()));
    }

    /// Make every write so far stable.
    pub(super) fn flush(&mut self) {
        for (sector, bytes) in std::mem::take(&mut self.volatile) {
            let at = sector as usize * SECTOR;
            self.stable[at..at + SECTOR].copy_from_slice(&bytes);
        }
    }

    /// How many sectors hold something that a loss of power would take.
    pub(super) fn unstable(&self) -> usize {
        self.volatile.len()
    }

    /// What is left when the power goes.
    pub(super) fn into_stable(self) -> Vec<u8> {
        self.stable
    }
}
