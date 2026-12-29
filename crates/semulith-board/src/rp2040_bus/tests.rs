//! The rules of the bus, once for all devices of the chip: the examinations, the ways to break them, and the
//! comparison of a device with its table of registers. A small device of its own shows that they hold.
use super::*;
use crate::contract::held;
use crate::registers::tests::of_part;
use crate::registers::Access;
use AccessWidth::{B, D, H, W};

/// A way to break one rule of the bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fault {
    /// The places that set bits and that clear them are exchanged.
    PlacesExchanged,
    /// A load at a place that changes single bits reads 0.
    OtherPlacesReadZero,
    /// A store that is narrower than a register writes only its own bytes.
    NarrowWritesItsBytes,
    /// A narrow load gives the lowest bytes, wherever it is.
    NarrowReadsTheLowest,
    /// A load of 64 bits, and any misaligned access, is answered.
    AnswersEverything,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits keep what is written.
    KeepsReservedBits,
    /// What can only be read is written.
    WritesWhatIsReadOnly,
}

/// What the examinations need to know of a device's registers.
#[derive(Clone, Copy)]
pub struct Shape {
    /// A register that only holds what is written, with its writable bits.
    pub plain: (u64, u32),
    /// Every register that can be written, with the bits that can be set in it.
    pub written: &'static [(u64, u32)],
    /// Offsets without a register.
    pub gaps: &'static [u64],
    /// Every register with bits that can only be read, and which these are.
    pub read_only: &'static [(u64, u32)],
}

/// A device behind the bus, with at most one rule of the bus broken.
pub struct Bent<T> {
    pub block: T,
    shape: Shape,
    fault: Option<Fault>,
    kept: Vec<(u64, u32)>,
    /// What stores have changed of the bits that can only be read.
    changed: Vec<(u64, u32)>,
}

impl<T: Block> Bent<T> {
    pub fn new(block: T, shape: Shape, fault: Option<Fault>) -> Self {
        let kept = shape.written.iter().map(|(at, _)| (*at, 0)).collect();
        let changed = shape.read_only.iter().map(|(at, _)| (*at, 0)).collect();
        Self {
            block,
            shape,
            fault,
            kept,
            changed,
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let before = *self.block.strays();
        let from = match self.fault {
            Some(Fault::NarrowReadsTheLowest) if offset.is_multiple_of(width.bytes()) => {
                offset & !3
            }
            _ => offset,
        };
        let answer = self.block.load(from, width);
        let ones = u64::MAX >> (64 - 8 * width.bytes());
        match self.fault {
            Some(Fault::AnswersEverything) if answer.is_err() => Ok(0),
            Some(Fault::OtherPlacesReadZero) if offset >= PLACE => answer.and(Ok(0)),
            Some(Fault::OnesInTheGaps) if *self.block.strays() != before => Ok(ones),
            Some(Fault::KeepsReservedBits) => {
                let at = (offset % PLACE) & !3;
                let kept = self.kept.iter().find(|(register, _)| *register == at);
                let kept = kept.map_or(0, |(_, bits)| u64::from(*bits));
                answer.map(|value| value | kept >> (8 * (offset % 4)) & ones)
            }
            Some(Fault::WritesWhatIsReadOnly) => {
                let at = (offset % PLACE) & !3;
                let changed = self.changed.iter().find(|(register, _)| *register == at);
                let changed = changed.map_or(0, |(_, bits)| *bits);
                answer.map(|value| value ^ part(changed, offset, width))
            }
            _ => answer,
        }
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let (mut to, mut wide, mut value) = (offset, width, data);
        match self.fault {
            Some(Fault::PlacesExchanged) if offset >= 2 * PLACE => to ^= PLACE,
            Some(Fault::NarrowWritesItsBytes)
                if matches!(width, B | H)
                    && offset < PLACE
                    && offset.is_multiple_of(width.bytes()) =>
            {
                let (ones, low) = (u64::MAX >> (64 - 8 * width.bytes()), 8 * (offset % 4));
                (to, wide) = (offset & !3, W);
                let old = self.block.load(to, W)?;
                value = old & !(ones << low) | (data & ones) << low;
            }
            _ => {}
        }
        if self.fault == Some(Fault::WritesWhatIsReadOnly) && width == W && offset < PLACE {
            if let Some(at) = self
                .shape
                .read_only
                .iter()
                .position(|(at, _)| *at == offset)
            {
                let old = self.load(offset, W)? as u32;
                self.changed[at].1 ^= (old ^ data as u32) & self.shape.read_only[at].1;
            }
        }
        let answer = self.block.store(to, wide, value);
        if answer.is_ok() && width == W && offset < PLACE {
            for (at, mask) in self.shape.written {
                if let Some(kept) = self
                    .kept
                    .iter_mut()
                    .find(|(kept, _)| offset == *at && kept == at)
                {
                    kept.1 = data as u32 & !mask;
                }
            }
        }
        match self.fault {
            Some(Fault::AnswersEverything) => Ok(()),
            _ => answer,
        }
    }

    pub fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold a load of 32 bits to one answer.
    pub fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    /// `ALIAS`: what a store does at each of the four places.
    pub fn changes_single_bits(&mut self) -> Result<(), String> {
        let (at, mask) = self.shape.plain;
        self.writes(at, 0x3333_3333)?;
        self.reads(at, 0x3333_3333 & mask, "written")?;
        self.writes(at + PLACE, 0x5555_5555)?;
        self.reads(at, 0x6666_6666 & mask, "toggled")?;
        self.writes(at + 2 * PLACE, 0x0F0F_0F0F)?;
        self.reads(at, 0x6F6F_6F6F & mask, "set")?;
        self.writes(at + 3 * PLACE, 0x3C3C_3C3C)?;
        self.reads(at, 0x4343_4343 & mask, "cleared")?;
        let answer = self.store(at + 2 * PLACE + 1, B, 0x04);
        held(answer == Ok(()), || format!("a byte that sets: {answer:?}"))?;
        self.reads(at, 0x4747_4747 & mask, "a narrow store sets bits too")
    }

    /// `ALIAS-READ`: the choice is an ordinary load.
    pub fn reads_at_every_place(&mut self) -> Result<(), String> {
        let (at, mask) = self.shape.plain;
        self.writes(at, 0xA5C3_960F)?;
        for place in 0..4 {
            self.reads(at + place * PLACE, 0xA5C3_960F & mask, "any place")?;
        }
        Ok(())
    }

    /// `NARROW-WRITE`: the data is there on every lane, and the whole register is written.
    pub fn takes_a_narrow_store_whole(&mut self) -> Result<(), String> {
        let (at, mask) = self.shape.plain;
        for (offset, width, data, word) in [
            (at, B, 0xFFFF_FFA5, 0xA5A5_A5A5),
            (at + 1, B, 0x3C, 0x3C3C_3C3C),
            (at + 3, B, 0x99, 0x9999_9999),
            (at, H, 0xFFFF_F00D, 0xF00D_F00D),
            (at + 2, H, 0x1234, 0x1234_1234),
        ] {
            let answer = self.store(offset, width, data);
            held(answer == Ok(()), || {
                format!("{width:?} at {offset:#x}: {answer:?}")
            })?;
            self.reads(at, word & mask, "the whole register")?;
        }
        Ok(())
    }

    /// `NARROW-READ`: a narrow load gives its part of the register.
    pub fn gives_a_narrow_load_its_part(&mut self) -> Result<(), String> {
        let (at, mask) = self.shape.plain;
        self.writes(at, 0x8765_4321)?;
        let word = u64::from(0x8765_4321 & mask);
        for (byte, width) in [(0, B), (1, B), (2, B), (3, B), (0, H), (2, H)] {
            let wanted = word >> (8 * byte) & ((1 << (8 * width.bytes())) - 1);
            let answer = self.load(at + byte, width);
            held(answer == Ok(wanted), || {
                format!("{width:?} at byte {byte}: {answer:x?}, not {wanted:#x}")
            })?;
        }
        Ok(())
    }

    /// `ACCESS-OTHER`: the choice is to refuse it, by the reason.
    pub fn refuses_the_rest(&mut self) -> Result<(), String> {
        let (at, mask) = self.shape.plain;
        self.writes(at, 0x0F0F_0F0F)?;
        for (offset, width, failure) in [
            (
                at,
                D,
                if at.is_multiple_of(8) {
                    Failure::AccessFault
                } else {
                    Failure::Misaligned
                },
            ),
            (at + 1, H, Failure::Misaligned),
            (at + 2, W, Failure::Misaligned),
        ] {
            let (loaded, stored) = (self.load(offset, width), self.store(offset, width, 0));
            held(loaded == Err(failure) && stored == Err(failure), || {
                format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
            })?;
        }
        self.reads(at, 0x0F0F_0F0F & mask, "nothing was written")
    }

    /// `RESERVED`: the choice is 0, nothing kept, and counted.
    pub fn has_nothing_in_the_gaps(&mut self) -> Result<(), String> {
        for offset in self.shape.gaps {
            let before = *self.block.strays();
            self.writes(*offset, u32::MAX)?;
            self.reads(*offset, 0, "there is no register")?;
            let count = *self.block.strays() - before;
            held(count == 2, || format!("{count} noted at {offset:#x}"))?;
        }
        Ok(())
    }

    /// `RESERVED-BITS`: the choice is that they read 0 and keep nothing.
    pub fn has_no_reserved_bits(&mut self) -> Result<(), String> {
        for (at, mask) in self.shape.written {
            self.writes(*at, u32::MAX)?;
            self.reads(*at, *mask, "the fields alone")?;
        }
        Ok(())
    }

    /// `READ-ONLY`: a store that asks for the opposite changes nothing, at any place.
    pub fn ignores_a_store_to_what_is_read_only(&mut self) -> Result<(), String> {
        for (at, mask) in self.shape.read_only {
            let before =
                self.load(*at, W)
                    .map_err(|failure| format!("{at:#x}: {failure:?}"))? as u32;
            for (place, data) in [(0, before ^ mask), (1, *mask), (2, *mask), (3, *mask)] {
                self.writes(at + place * PLACE, data)?;
                self.reads(*at, before, "it can only be read")?;
            }
        }
        Ok(())
    }
}

/// Every place of a block, both ways and in every width, against the table in its dossier: an access that is
/// allowed reaches a register exactly where the table has one that goes that way.
pub fn every_place<T: Block>(table: &str, new: impl Fn() -> T) {
    let words = table.replace(
        "(access_bits 8) (access_bits 16) (access_bits 32)",
        "(access_bits 32)",
    );
    assert_ne!(
        words, table,
        "a register of this chip is reached by every width"
    );
    let registers = of_part(&words);
    for (way, against) in [(Access::Read, Access::Write), (Access::Write, Access::Read)] {
        for width in [B, H, W, D] {
            for offset in 0..4 * PLACE {
                let word = (offset % PLACE) & !3;
                let is_there = registers.iter().any(|r| r.has(word) && r.access != against);
                let wanted = match width {
                    _ if !offset.is_multiple_of(width.bytes()) => Err(Failure::Misaligned),
                    D => Err(Failure::AccessFault),
                    _ => Ok(is_there),
                };
                let mut block = new();
                let answer = match way {
                    Access::Write => block.store(offset, width, 0),
                    _ => block.load(offset, width).map(|_| ()),
                };
                let answer = answer.map(|()| *block.strays() == 0);
                assert_eq!(answer, wanted, "{way:?} {width:?} at {offset:#x}");
            }
        }
    }
}

/// Registers that hold what is written, each with its writable bits, at all four places.
pub fn single_bits_of_each<T: Block>(new: impl Fn() -> T, registers: &[(u64, u32)]) {
    for (at, mask) in registers {
        let mut block = new();
        for (place, data, wanted) in [
            (0, u32::MAX, u32::MAX),
            (0, 0x3355_330F, 0x3355_330F),
            (2, 0x0F0F_0FF0, 0x3F5F_3FFF),
            (1, 0x5A3C_5A3C, 0x6563_65C3),
            (3, 0x4141_4181, 0x2422_2442),
            (3, u32::MAX, 0),
        ] {
            block.store(at + place * PLACE, W, u64::from(data)).unwrap();
            let found = block.load(*at, W);
            assert_eq!(
                found,
                Ok(u64::from(wanted & mask)),
                "{at:#x}, place {place}"
            );
        }
    }
}

/// One register of 32 bits at 0x8, one of 16 at 0xC, and one at 0x10 that can only be read.
#[derive(Default)]
struct Sample {
    whole: u32,
    half: u32,
    strays: u64,
}

impl Block for Sample {
    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            0x8 => Some(self.whole),
            0xC => Some(self.half),
            0x10 => Some(0x7654_3210),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            0x8 => self.whole = change.of(self.whole, data),
            0xC => self.half = change.of(self.half, data) & 0xFFFF,
            _ => return None,
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.strays
    }
}

const SAMPLE: Shape = Shape {
    plain: (0x8, u32::MAX),
    written: &[(0x8, u32::MAX), (0xC, 0xFFFF)],
    gaps: &[0x0, 0x4, 0x14, 0xFFC],
    read_only: &[(0x10, u32::MAX)],
};

type Examination = fn(&mut Bent<Sample>) -> Result<(), String>;

#[test]
fn each_examination_finds_its_own_fault() {
    let pairs: [(Examination, Fault); 8] = [
        (Bent::changes_single_bits, Fault::PlacesExchanged),
        (Bent::reads_at_every_place, Fault::OtherPlacesReadZero),
        (
            Bent::takes_a_narrow_store_whole,
            Fault::NarrowWritesItsBytes,
        ),
        (
            Bent::gives_a_narrow_load_its_part,
            Fault::NarrowReadsTheLowest,
        ),
        (Bent::refuses_the_rest, Fault::AnswersEverything),
        (Bent::has_nothing_in_the_gaps, Fault::OnesInTheGaps),
        (Bent::has_no_reserved_bits, Fault::KeepsReservedBits),
        (
            Bent::ignores_a_store_to_what_is_read_only,
            Fault::WritesWhatIsReadOnly,
        ),
    ];
    for (examination, own) in pairs {
        let mut sound = Bent::new(Sample::default(), SAMPLE, None);
        assert_eq!(examination(&mut sound), Ok(()), "{own:?}");
        for (_, fault) in pairs {
            let mut bent = Bent::new(Sample::default(), SAMPLE, Some(fault));
            let answer = examination(&mut bent);
            assert_eq!(
                answer.is_err(),
                fault == own,
                "{own:?} and {fault:?}: {answer:?}"
            );
        }
    }
}

#[test]
fn the_sample_at_its_four_places() {
    single_bits_of_each(Sample::default, SAMPLE.written);
}

#[test]
fn a_part_of_a_register_that_can_only_be_read() {
    let mut sample = Sample::default();
    for (offset, width, wanted) in [(0x11, B, 0x32), (0x12, H, 0x7654), (0x3013, B, 0x76)] {
        assert_eq!(sample.load(offset, width), Ok(wanted));
    }
    assert_eq!(sample.store(0x2010, W, 1), Ok(()));
    assert_eq!(sample.strays, 1);
}
