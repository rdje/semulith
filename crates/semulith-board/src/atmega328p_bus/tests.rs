//! The rules of the registers, once for all devices of the chip: the examinations, the ways to break them, and the
//! comparison of a device with its table of registers. A small device of its own shows that they hold.
use super::*;
use crate::contract::held;

/// A way to break one rule of the registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fault {
    /// SBI and CBI read the register, change their bit, and write all eight.
    SingleBitsWriteAll,
    /// The bits that the chip does not have keep what is written.
    KeepsAbsentBits,
    /// What can only be read is written.
    WritesWhatIsReadOnly,
}

/// What the examinations need to know of a device's registers.
#[derive(Clone, Copy)]
pub struct Shape {
    /// Every register with bits that the chip does not have, and which these are.
    pub absent: &'static [(u16, u8)],
    /// Every register with bits that can only be read, and which these are.
    pub read_only: &'static [(u16, u8)],
}

/// A device with at most one rule of its registers broken.
pub struct Bent<T> {
    pub block: T,
    shape: Shape,
    fault: Option<Fault>,
    /// What stores have changed that they cannot change.
    changed: Vec<(u16, u8)>,
}

impl<T: Registers> Bent<T> {
    pub fn of(block: T, shape: Shape, fault: Option<Fault>) -> Self {
        Self {
            block,
            shape,
            fault,
            changed: Vec::new(),
        }
    }

    fn change(&mut self, at: u16) -> &mut u8 {
        let known = self
            .changed
            .iter()
            .position(|(register, _)| *register == at);
        let index = known.unwrap_or_else(|| {
            self.changed.push((at, 0));
            self.changed.len() - 1
        });
        &mut self.changed[index].1
    }

    pub fn load(&mut self, at: u16) -> Result<u8, String> {
        let value = self
            .block
            .read(at)
            .ok_or(format!("{at:#x} cannot be read"))?;
        Ok(value ^ *self.change(at))
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Result<(), String> {
        let rows = match self.fault {
            Some(Fault::KeepsAbsentBits) => self.shape.absent,
            Some(Fault::WritesWhatIsReadOnly) => self.shape.read_only,
            _ => &[],
        };
        if let Some((_, mask)) = rows.iter().find(|(register, _)| *register == at) {
            let old = self.load(at)?;
            *self.change(at) ^= (old ^ data) & bits & mask;
        }
        self.block
            .write(at, data, bits)
            .ok_or(format!("{at:#x} cannot be written"))
    }

    /// ST, STS and OUT.
    pub fn store(&mut self, at: u16, data: u8) -> Result<(), String> {
        self.write(at, data, ALL)
    }

    /// SBI and CBI.
    pub fn set_bit(&mut self, at: u16, bit: u32, value: bool) -> Result<(), String> {
        let (mask, new) = (1 << bit, u8::from(value) << bit);
        if self.fault == Some(Fault::SingleBitsWriteAll) {
            let old = self.load(at)?;
            return self.write(at, old & !mask | new, ALL);
        }
        self.write(at, new, mask)
    }

    /// Hold a register to one answer.
    pub fn reads(&mut self, at: u16, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.load(at)?;
        held(found == wanted, || {
            format!("{why}: {at:#x} is {found:#04x}, not {wanted:#04x}")
        })
    }

    /// The bits that the chip does not have read 0, whatever a store or SBI writes.
    pub fn has_no_absent_bits(&mut self) -> Result<(), String> {
        for (at, mask) in self.shape.absent {
            let what = |value: u8| format!("{at:#x} is {value:#04x}, and {mask:#04x} is not there");
            self.store(*at, ALL)?;
            let value = self.load(*at)?;
            held(value & mask == 0, || what(value))?;
            self.set_bit(*at, mask.trailing_zeros(), true)?;
            let value = self.load(*at)?;
            held(value & mask == 0, || what(value))?;
        }
        Ok(())
    }

    /// A store that asks for the opposite changes nothing of what can only be read.
    pub fn ignores_a_store_to_what_is_read_only(&mut self) -> Result<(), String> {
        for (at, mask) in self.shape.read_only {
            let before = self.load(*at)? & mask;
            self.store(*at, !before)?;
            let after = self.load(*at)? & mask;
            held(after == before, || {
                format!("{at:#x} was {before:#04x} and is {after:#04x}")
            })?;
        }
        Ok(())
    }
}

/// Every address among the devices, both ways, against the table in the dossier: a device answers exactly where the
/// table has a register that goes that way.
pub fn every_place<T: Registers>(table: &str, new: impl Fn() -> T) {
    let rows: Vec<_> = table
        .lines()
        .filter(|row| row.contains("(register (id "))
        .collect();
    assert!(!rows.is_empty());
    let field = |row: &str, name: &str| {
        let rest = row.split_once(&format!("({name} ")).expect(name).1;
        rest.split_once(')').expect(name).0.to_owned()
    };
    let number = |text: String| u16::from_str_radix(text.trim_start_matches("0x"), 16).unwrap();
    for at in 0..0x100 {
        let row = rows.iter().find(|row| number(field(row, "at")) == at);
        assert!(row
            .is_none_or(|row| field(row, "width_bits") == "8" && field(row, "access_bits") == "8"));
        let access = row.map(|row| field(row, "access")).unwrap_or_default();
        assert_eq!(
            new().read(at).is_some(),
            access.starts_with("read"),
            "{at:#x} read"
        );
        assert_eq!(
            new().write(at, 0, ALL).is_some(),
            access.ends_with("write"),
            "{at:#x} written"
        );
    }
}

/// A register at 1 that keeps what is written, but for its bit 7, which is not there; flags at 2; and one at 3 that can
/// only be read, but takes stores.
#[derive(Default)]
struct Sample {
    plain: u8,
    flags: u8,
}

impl Registers for Sample {
    fn read(&mut self, at: u16) -> Option<u8> {
        match at {
            1 => Some(self.plain),
            2 => Some(self.flags),
            3 => Some(0x5A),
            _ => None,
        }
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        match at {
            1 => self.plain = kept(self.plain, data, bits) & 0x7F,
            2 => self.flags = left(self.flags, data, bits),
            3 => {}
            _ => return None,
        }
        Some(())
    }
}

const SAMPLE: Shape = Shape {
    absent: &[(1, 0x80)],
    read_only: &[(3, ALL)],
};

/// As each device has it for its own flags.
fn a_single_bit(bent: &mut Bent<Sample>) -> Result<(), String> {
    bent.block.flags = 0b1110;
    bent.set_bit(2, 2, true)?;
    bent.reads(2, 0b1010, "SBI")?;
    bent.set_bit(2, 1, false)?;
    bent.reads(2, 0b1010, "CBI")
}

type Examination = fn(&mut Bent<Sample>) -> Result<(), String>;

#[test]
fn each_examination_finds_its_own_fault() {
    let pairs: [(Examination, Fault); 3] = [
        (a_single_bit, Fault::SingleBitsWriteAll),
        (Bent::has_no_absent_bits, Fault::KeepsAbsentBits),
        (
            Bent::ignores_a_store_to_what_is_read_only,
            Fault::WritesWhatIsReadOnly,
        ),
    ];
    for (examination, own) in pairs {
        assert_eq!(
            examination(&mut Bent::of(Sample::default(), SAMPLE, None)),
            Ok(()),
            "{own:?}"
        );
        for (_, fault) in pairs {
            let answer = examination(&mut Bent::of(Sample::default(), SAMPLE, Some(fault)));
            assert_eq!(
                answer.is_err(),
                fault == own,
                "{own:?} and {fault:?}: {answer:?}"
            );
        }
    }
}

const TABLE: &str = r#"
  (register (id "plain") (at 0x1) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-A"))
  (register (id "flags") (at 0x2) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-A"))
  (register (id "fixed") (at 0x3) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-A"))"#;

#[test]
fn the_sample_is_where_its_table_has_it() {
    every_place(TABLE, Sample::default);
}

#[test]
#[should_panic(expected = "0x3 written")]
fn a_table_that_is_wrong() {
    let row = TABLE.lines().last().unwrap();
    every_place(
        &TABLE.replace(row, &row.replace("read-write", "read")),
        Sample::default,
    );
}

#[test]
fn what_a_store_leaves() {
    assert_eq!((kept(0, 0xFF, ALL), left(0xFF, 0xFF, ALL)), (0xFF, 0));
    assert_eq!(kept(0b1100, 0b1010, ALL), 0b1010);
    assert_eq!(kept(0b1100, 0b1010, 0b0110), 0b1010);
    assert_eq!(kept(0b1100, 0b1010, 0b0100), 0b1000);
    assert_eq!(left(0b1100, 0b1010, ALL), 0b0100);
    assert_eq!(left(0b1100, 0b1010, 0b0100), 0b1100);
    assert_eq!(left(0b1100, 0b1110, 0b0100), 0b1000);
}
