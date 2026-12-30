//! The factory registers against the dossier's expected values, against its table of registers, and against a table of
//! all words that was written by hand.
//!
//! The values come from the expectation file, which was derived from the product specification by hand.
use super::*;
use crate::nrf52_bus::tests::{every_place, replay};
use semulith_core::env::AccessWidth::W;

const CHIP: &str =
    include_str!("../../../../profiles/nrf52833-ficr-lab-v0/expectations/chip.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-ficr-lab-v0/registers.sexp");

/// The chip that the expectation file describes.
pub fn sample() -> Made {
    Made {
        identifier: 0x0123_4567_89AB_CDEF,
        encryption_root: [0x10, 0x11, 0x12, 0x13],
        identity_root: [0x20, 0x21, 0x22, 0x23],
        address: 0xC010_2233_4455,
        is_random: true,
        variant: *b"AAB0",
        package: Package::Qi,
        slopes: [0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3],
        intercepts: [0x3FEF, 0x3FBE, 0x3FBE, 0x12, 0x124, 0x27C],
        ends: [0xE2, 0, 0x19, 0x3C, 0x50],
        tag: std::array::from_fn(|n| n as u8 + 1),
    }
}

#[test]
fn a_chip_as_it_is_made() {
    let mut facts = Facts::new(sample());
    replay(
        REGISTERS,
        CHIP,
        &mut facts,
        &[&[()], &[()], &[()]],
        |_, ()| None,
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Facts::new(sample()));
}

/// Every word of the 4 KiB, by hand. Where nothing stands here, no register is.
#[test]
fn every_word_is_in_its_place() {
    let table: [(u64, &[u32]); 9] = [
        (0x010, &[0x1000, 0x80]),
        (0x060, &[0x89AB_CDEF, 0x0123_4567]),
        (0x080, &[0x10, 0x11, 0x12, 0x13, 0x20, 0x21, 0x22, 0x23]),
        (0x0A0, &[0xFFFF_FFFF, 0x2233_4455, 0xFFFF_C010]),
        (0x100, &[0x52833, 0x4141_4230, 0x2004, 0x80, 0x200]),
        (0x350, &[0xBB42_319F, 0xBB42_319F, 0xBB42_319F]),
        (0x404, &[0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3]),
        (
            0x41C,
            &[
                0x3FEF, 0x3FBE, 0x3FBE, 0x12, 0x124, 0x27C, 0xE2, 0, 0x19, 0x3C, 0x50,
            ],
        ),
        (0x450, &[0x0302_015F, 0x0706_0504, 0x0B0A_0908, 0x0F0E_0D0C]),
    ];
    let mut facts = Facts::new(sample());
    let mut count = 0;
    for offset in (0..0x1000).step_by(4) {
        let found = facts.load(offset, W).unwrap();
        let wanted = table.iter().find_map(|(from, words)| {
            let at = offset.checked_sub(*from)? as usize / 4;
            words.get(at)
        });
        assert_eq!(found, wanted.copied().unwrap_or(0).into(), "{offset:#x}");
        count += u64::from(wanted.is_none());
        assert_eq!(facts.signals().strays(), count, "{offset:#x}");
    }
    assert_eq!(count, 1024 - 44);
}
