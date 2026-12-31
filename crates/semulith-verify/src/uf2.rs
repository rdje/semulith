//! Programs in a UF2 file: the form in which a person drops a program onto a board that shows itself as a disk.
//!
//! Such a file is a row of blocks of 512 bytes, and each block says where its bytes go. Every block stands for itself, because an operating
//! system may write them to a disk in any order. A file can hold programs for several chips; each block names the family of its chip,
//! and a chip ignores those of others. What the RP2040 asks of a file is in its data sheet, §2.8.4.2.

/// The family of the RP2040.
pub const RP2040: u32 = 0xE48B_FF56;

const BLOCK: usize = 512;
/// The words at the beginning of a block, and the one at its end.
const BEGINS: [u32; 2] = [0x0A32_4655, 0x9E5D_5157];
const ENDS: u32 = 0x0AB1_6F30;
const DATA: usize = 32;
/// A block is a remark for the reader of the file, and not for the chip.
const IS_REMARK: u32 = 1;
const HAS_FAMILY: u32 = 0x2000;
/// How many bytes a block of the RP2040 brings, and by what their address can be divided.
const PAYLOAD: u32 = 256;

/// Some bytes of a program, and where they go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part<'a> {
    /// The address of the first one.
    pub addr: u32,
    /// The bytes.
    pub bytes: &'a [u8],
}

/// Why a file has no program for the RP2040.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It is no row of whole blocks, or this one has no mark at its beginning or its end.
    NoBlock(usize),
    /// No block is for this chip.
    OtherChips,
    /// This block does not bring 256 bytes, or not to an address that can be divided by 256.
    OddBlock(usize),
    /// This block says of how many the program consists, and one before it said another number.
    OtherCount(usize),
    /// The program should have so many blocks, and has only so many.
    Missing {
        /// How many it says there are.
        wanted: u32,
        /// How many there are.
        found: u32,
    },
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBlock(at) => write!(f, "block {at} of the UF2 file is not whole"),
            Self::OtherChips => write!(f, "the UF2 file has no block for the RP2040"),
            Self::OddBlock(at) => write!(
                f,
                "block {at} of the UF2 file does not bring 256 bytes to an address that 256 divides"
            ),
            Self::OtherCount(at) => write!(
                f,
                "block {at} of the UF2 file belongs to a program with another number of blocks"
            ),
            Self::Missing { wanted, found } => write!(
                f,
                "the program in the UF2 file should have {wanted} blocks, and {found} are there"
            ),
        }
    }
}

/// Whether `bytes` begin as a UF2 file does.
#[must_use]
pub fn is_one(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && [word(bytes, 0), word(bytes, 1)] == BEGINS
}

fn word(block: &[u8], number: usize) -> u32 {
    u32::from_le_bytes(std::array::from_fn(|n| block[4 * number + n]))
}

/// The program for the RP2040 in a UF2 file, part by part, by their numbers. If a block is there twice the first one counts.
///
/// # Errors
/// [`Refused`], if the boot program of the chip would not take the file, or never come to its end.
pub fn parse(bytes: &[u8]) -> Result<Vec<Part<'_>>, Refused> {
    let mut parts: Vec<Option<Part<'_>>> = Vec::new();
    let mut count = None;
    for (at, block) in bytes.chunks(BLOCK).enumerate() {
        let is_whole = block.len() == BLOCK && is_one(block) && word(block, 127) == ENDS;
        if !is_whole {
            return Err(Refused::NoBlock(at));
        }
        let [flags, addr, length, number, all, family] = [2, 3, 4, 5, 6, 7].map(|n| word(block, n));
        if flags & IS_REMARK != 0 || flags & HAS_FAMILY == 0 || family != RP2040 {
            continue;
        }
        // No memory of the chip has room for more than 16 MiB.
        let is_even = length == PAYLOAD && addr % PAYLOAD == 0;
        if !is_even || number >= all || all > 1 << 16 {
            return Err(Refused::OddBlock(at));
        }
        if *count.get_or_insert(all) != all {
            return Err(Refused::OtherCount(at));
        }
        parts.resize(all as usize, None);
        let bytes = &block[DATA..DATA + PAYLOAD as usize];
        parts[number as usize].get_or_insert(Part { addr, bytes });
    }
    let wanted = count.ok_or(Refused::OtherChips)?;
    let parts: Vec<_> = parts.into_iter().flatten().collect();
    let found = parts.len() as u32;
    if found < wanted {
        return Err(Refused::Missing { wanted, found });
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block for `family` that brings 256 times the byte `with` to `addr`.
    fn block(family: u32, [number, all]: [u32; 2], addr: u32, with: u8) -> Vec<u8> {
        let words = [
            0x0A32_4655,
            0x9E5D_5157,
            0x2000,
            addr,
            256,
            number,
            all,
            family,
        ];
        let mut block: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        block.resize(32 + 256, with);
        block.resize(508, 0);
        block.extend(0x0AB1_6F30_u32.to_le_bytes());
        block
    }

    fn change(block: &[u8], number: usize, word: u32) -> Vec<u8> {
        let mut block = block.to_vec();
        block[4 * number..4 * number + 4].copy_from_slice(&word.to_le_bytes());
        block
    }

    const FLASH: u32 = 0x1000_0000;
    const RP2350: u32 = 0xE48B_FF59;

    #[test]
    fn a_program_in_any_order() {
        let first = block(RP2040, [0, 2], FLASH, 1);
        let second = block(RP2040, [1, 2], FLASH + 0x100, 2);
        let file = [second.clone(), first.clone()].concat();
        assert!(is_one(&file));
        let parts = parse(&file).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(
            parts[0],
            Part {
                addr: FLASH,
                bytes: &[1; 256]
            }
        );
        assert_eq!(
            parts[1],
            Part {
                addr: FLASH + 0x100,
                bytes: &[2; 256]
            }
        );
        // A block that comes once more does not count.
        let again = block(RP2040, [0, 2], FLASH, 9);
        let file = [first, again, second].concat();
        assert_eq!(parse(&file).unwrap()[0].bytes, [1; 256]);
    }

    /// Other chips, blocks without a family, and remarks have their own numbers.
    #[test]
    fn blocks_that_are_not_for_the_chip() {
        let mine = block(RP2040, [0, 1], FLASH, 1);
        let other = block(RP2350, [6, 7], FLASH + 1, 2);
        let without = change(&block(RP2040, [3, 9], FLASH, 3), 2, 0);
        let remark = change(&block(RP2040, [3, 9], FLASH, 4), 2, 0x2001);
        let file = [other.clone(), without, mine, remark].concat();
        assert_eq!(
            parse(&file).unwrap(),
            [Part {
                addr: FLASH,
                bytes: &[1; 256]
            }]
        );
        assert_eq!(parse(&other), Err(Refused::OtherChips));
        assert_eq!(parse(&[]), Err(Refused::OtherChips));
    }

    #[test]
    fn files_that_are_refused() {
        let first = block(RP2040, [0, 2], FLASH, 1);
        let second = block(RP2040, [1, 2], FLASH + 0x100, 2);
        let after_first = |block: Vec<u8>| parse(&[first.clone(), block].concat()).map(|_| ());
        assert_eq!(after_first(second.clone()), Ok(()));
        assert_eq!(
            after_first(second[..511].to_vec()),
            Err(Refused::NoBlock(1))
        );
        for mark in [0, 1, 127] {
            assert_eq!(
                after_first(change(&second, mark, 0)),
                Err(Refused::NoBlock(1))
            );
        }
        let odd = Err(Refused::OddBlock(1));
        assert_eq!(after_first(change(&second, 3, FLASH + 0x180)), odd);
        assert_eq!(after_first(change(&second, 4, 255)), odd);
        assert_eq!(after_first(change(&second, 5, 2)), odd);
        assert_eq!(
            parse(&block(RP2040, [0, 0x1_0001], FLASH, 1)),
            Err(Refused::OddBlock(0))
        );
        assert_eq!(
            after_first(change(&second, 6, 3)),
            Err(Refused::OtherCount(1))
        );
        let missing = Refused::Missing {
            wanted: 2,
            found: 1,
        };
        assert_eq!(parse(&first), Err(missing));
        assert_eq!(
            missing.to_string(),
            "the program in the UF2 file should have 2 blocks, and 1 are there"
        );
        assert!(
            !is_one(&first[1..]) && !is_one(&first[..7]) && !is_one(b"\x7fELF\x01\x01\x01\x00")
        );
    }
}
