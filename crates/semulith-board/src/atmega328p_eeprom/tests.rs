//! The EEPROM against its dossier's expected steps, against its table of registers, and against a list of bytes beside
//! random programs.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const LETTER: &str =
    include_str!("../../../../profiles/atmega328p-eeprom-lab-v0/expectations/letter.expected.sexp");
const HALVES: &str =
    include_str!("../../../../profiles/atmega328p-eeprom-lab-v0/expectations/halves.expected.sexp");
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-eeprom-lab-v0/registers.sexp");

/// A store and its cycle. For how long the processor stands still.
fn store(eeprom: &mut Eeprom, at: u16, data: u8) -> u32 {
    eeprom.write(at, data, ALL).unwrap();
    eeprom.cycle()
}

/// These stores, one after another. For how long the processor stands still after the last one.
fn stores(eeprom: &mut Eeprom, stores: &[(u16, u8)]) -> u32 {
    stores
        .iter()
        .fold(0, |_, (at, data)| store(eeprom, *at, *data))
}

fn ticks(eeprom: &mut Eeprom, count: u32) -> u32 {
    (0..count).for_each(|_| eeprom.tick());
    0
}

/// The first one, and the second one two cycles later.
fn pair(eeprom: &mut Eeprom, first: u8, second: u8) -> u32 {
    store(eeprom, EECR, first);
    eeprom.cycle();
    store(eeprom, EECR, second)
}

fn end(eeprom: &mut Eeprom) -> u32 {
    while eeprom.is_busy() {
        eeprom.tick();
    }
    0
}

/// A step: what it does, and for how long the processor stands still.
type Act<'a> = &'a dyn Fn(&mut Eeprom) -> u32;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at. `byte` is the one at
/// this address.
fn hold(file: &str, at: usize, mut eeprom: Eeprom, stimulus: &[Act]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let halts = act(&mut eeprom);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "eecr" => eeprom.read(EECR).unwrap().into(),
                "eedr" => eeprom.read(EEDR).unwrap().into(),
                "eearl" => eeprom.read(EEARL).unwrap().into(),
                "eearh" => eeprom.read(EEARH).unwrap().into(),
                "byte" => eeprom.bytes()[at].into(),
                "asks" => eeprom.requests().into(),
                "halts" => halts,
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

#[test]
fn a_byte_that_stays() {
    hold(
        LETTER,
        0x123,
        Eeprom::erased(),
        &[
            &|eeprom| stores(eeprom, &[(EEARL, 0x23), (EEARH, 1), (EEDR, 0x41)]),
            &|eeprom| store(eeprom, EECR, 2),
            &|eeprom| store(eeprom, EECR, 4),
            &|eeprom| store(eeprom, EECR, 2),
            &|eeprom| stores(eeprom, &[(EEARL, 0), (EECR, 1)]),
            &|eeprom| ticks(eeprom, 26_367),
            &|eeprom| ticks(eeprom, 1),
            &|eeprom| {
                eeprom.lose_power();
                0
            },
            &|eeprom| stores(eeprom, &[(EEARL, 0x23), (EEARH, 1), (EECR, 1)]),
        ],
    );
}

#[test]
fn first_erased_and_then_written() {
    hold(
        HALVES,
        0,
        Eeprom::new(Box::new([0x0F; SIZE])),
        &[
            &|eeprom| stores(eeprom, &[(EEDR, 0x3C), (EECR, 0x18)]),
            &|eeprom| pair(eeprom, 0x1C, 0x1A),
            &|eeprom| store(eeprom, EECR, 0x28),
            &end,
            &|eeprom| {
                pair(eeprom, 0x2C, 0x2A);
                end(eeprom)
            },
        ],
    );
}

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }
}

/// A random program beside a list of bytes. Each register is told here a second time, and so is the sequence: when the
/// last one was written to EEMPE, and when the last write ends.
#[test]
fn any_program() {
    let mut random = Random(0x5EED_1234);
    let mut seen = [0_u32; 6];
    for round in 0..60 {
        let mut eeprom = Eeprom::erased();
        let mut bytes = vec![0xFF_u8; SIZE];
        let (mut address, mut data, mut mode, mut interrupts) = (0_usize, 0_u8, 0_u8, false);
        let (mut key, mut now, mut ends) = (-100_i64, 0_i64, None);
        for _ in 0..2000 {
            // The cycles of the oscillator pass in lumps, so that a program sees many writes.
            let lump = [0, 1, 30, 26_368][random.below(4) as usize];
            ticks(&mut eeprom, lump);
            if let Some((left, at, new, _)) = ends.take() {
                if lump < left {
                    ends = Some((left - lump, at, new, 0));
                } else {
                    bytes[at] = new;
                }
            }
            let is_busy = ends.is_some();
            let mut halts = 0;
            now += 1;
            match random.below(20) {
                0..=2 => {
                    let low = random.below(256) as u8;
                    halts = store(&mut eeprom, EEARL, low);
                    address = if is_busy {
                        address
                    } else {
                        address & 0x300 | usize::from(low)
                    };
                }
                3 => {
                    let high = random.below(256) as u8;
                    halts = store(&mut eeprom, EEARH, high);
                    address = if is_busy {
                        address
                    } else {
                        address & 0xFF | usize::from(high % 4) << 8
                    };
                }
                4..=6 => {
                    data = random.below(256) as u8;
                    halts = store(&mut eeprom, EEDR, data);
                }
                7 if random.below(20) == 0 => {
                    eeprom.reset();
                    (address, data, interrupts, key) = (0, 0, false, -100);
                    mode = if is_busy { mode } else { 0 };
                }
                8..=9 => halts = eeprom.cycle(),
                _ => {
                    // Any store to EECR, with all bits or with one.
                    let value = random.below(256) as u8;
                    let bits = if random.below(2) == 0 {
                        0xFF
                    } else {
                        1 << random.below(6)
                    };
                    eeprom.write(EECR, value, bits).unwrap();
                    halts = eeprom.cycle();
                    let one = |bit: u8| bits & value & bit != 0;
                    let has_key = now - key <= 4;
                    for bit in [0x10, 0x20] {
                        if bits & bit != 0 && !is_busy {
                            mode = mode & !bit | value & bit;
                        }
                    }
                    if bits & 8 != 0 {
                        interrupts = one(8);
                    }
                    if bits & 4 != 0 {
                        key = if one(4) { now } else { -100 };
                    }
                    let wanted = match (is_busy, one(2) && has_key, one(1)) {
                        (false, true, _) => {
                            let (new, time) = match mode {
                                0x10 => (0xFF, 14_400),
                                0x20 => (bytes[address] & data, 14_400),
                                _ => (data, 26_368),
                            };
                            ends = Some((time, address, new, 0));
                            seen[usize::from(mode >> 4)] += 1;
                            2
                        }
                        (false, false, true) => {
                            data = bytes[address];
                            seen[4] += 1;
                            4
                        }
                        _ => 0,
                    };
                    assert_eq!(
                        halts, wanted,
                        "round {round}: {value:#x} with {bits:#x} at {now}"
                    );
                    halts = 0;
                }
            }
            assert_eq!(halts, 0);
            // EEMPE reads 1 for four cycles, the last one of which can still have the strobe.
            let has_key = now - key < 4;
            let control = mode
                | u8::from(interrupts) << 3
                | u8::from(has_key) << 2
                | u8::from(ends.is_some()) << 1;
            let registers = [EECR, EEDR, EEARL, EEARH].map(|at| eeprom.read(at).unwrap());
            assert_eq!(
                registers,
                [control, data, address as u8, (address >> 8) as u8],
                "round {round} at {now}"
            );
            assert_eq!(eeprom.requests(), interrupts && ends.is_none());
            seen[5] += u32::from(eeprom.requests());
        }
        assert_eq!(eeprom.bytes()[..], bytes[..], "round {round}");
    }
    assert!(seen.iter().all(|count| *count > 50), "{seen:?}");
}

/// A reset forgets a store that has not landed.
#[test]
fn a_reset_before_a_store_lands() {
    let mut eeprom = Eeprom::erased();
    for at in [EECR, EEDR, GPIOR0] {
        eeprom.write(at, 0x18, ALL).unwrap();
        eeprom.reset();
        eeprom.cycle();
        assert_eq!(eeprom.read(at), Some(0));
    }
}

/// A store that names some bits of a register leaves the others alone.
#[test]
fn some_bits_of_a_register() {
    for at in [GPIOR0, GPIOR1, GPIOR2, EEDR, EEARL, EEARH] {
        let all = if at == EEARH { 3 } else { 0xFF };
        for bits in [0x01, 0x80, 0x3C, 0x02] {
            for (old, new) in [(0x00, 0xFF), (0xFF, 0x00), (0xA6, 0x59)] {
                let mut eeprom = Eeprom::erased();
                store(&mut eeprom, at, old);
                eeprom.write(at, new, bits).unwrap();
                eeprom.cycle();
                assert_eq!(
                    eeprom.read(at),
                    Some((old & !bits | new & bits) & all),
                    "{at:#x} {bits:#x}"
                );
            }
        }
    }
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Eeprom::erased);
}
