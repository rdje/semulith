//! Wake-up: the four frame filters (§3.5) and the Magic Packet (§3.5.1).
//!
//! The datasheet does not say which CRC-16 its filters compute. The board takes the one that
//! another chip of the same maker, the LAN95xx, is known to use (`D-BOARD-NIC-SILENCES`).

/// A command field's bit 0: the filter is on.
const ENABLED: u32 = 1;
/// A command field's bit 3: the filter is for group addresses, and otherwise for single ones.
const FOR_GROUPS: u32 = 1 << 3;
/// The first byte after the two addresses, which no pattern may reach back over.
const AFTER_ADDRESSES: usize = 12;

/// What the host has loaded through `WUFF`, and the word it loads next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Filters {
    words: [u32; 8],
    next: usize,
}

impl Filters {
    /// Load the next of the eight words of Table 3-2. Returns the bits of it that have to be zero.
    pub fn load(&mut self, word: u32) -> u32 {
        let reserved = match self.next {
            0..=3 => 1 << 31,
            4 => !0x0909_0909,
            _ => 0,
        };
        self.words[self.next] = word;
        self.next = (self.next + 1) % self.words.len();
        word & reserved
    }

    /// Whether `frame` passes one of the filters that are on.
    pub fn pass(&self, frame: &[u8]) -> bool {
        (0..4).any(|filter| self.passes(filter, frame).unwrap_or(false))
    }

    /// Whether `frame` passes `filter`; `None` when it ends before the last byte to compare.
    fn passes(&self, filter: usize, frame: &[u8]) -> Option<bool> {
        let command = self.words[4] >> (8 * filter);
        let offset = (self.words[5] >> (8 * filter)) as usize & 0xFF;
        let wanted = self.words[6 + filter / 2] >> (16 * (filter % 2));
        let for_groups = command & FOR_GROUPS != 0;
        if command & ENABLED == 0 || (frame.first()? & 1 != 0) != for_groups {
            return Some(false);
        }
        let compared: Option<Vec<u8>> = (0..31)
            .filter(|byte| (self.words[filter] >> byte) & 1 != 0)
            .map(|byte| frame.get(offset + byte).copied())
            .collect();
        Some(crc_16(&compared?) == wanted as u16)
    }
}

/// The CRC with the polynomial x^16 + x^15 + x^2 + 1 from all ones. The low bit of each byte goes
/// first, and the first bit out of the division is the top bit of the result.
fn crc_16(bytes: &[u8]) -> u16 {
    let register = bytes.iter().fold(u16::MAX, |register, &byte| {
        (0..8).fold(register ^ u16::from(byte), |r, _| {
            (r >> 1) ^ (0xA001 & (r & 1).wrapping_neg())
        })
    });
    register.reverse_bits()
}

/// Whether `frame` holds a Magic Packet for `station`: six bytes of ones, then its address
/// sixteen times without a break, anywhere after the two addresses.
pub(super) fn is_magic(frame: &[u8], station: [u8; 6]) -> bool {
    let pattern = [&[0xFF; 6][..], &station.repeat(16)].concat();
    let data = frame.get(AFTER_ADDRESSES..).unwrap_or_default();
    data.windows(pattern.len()).any(|window| window == pattern)
}
