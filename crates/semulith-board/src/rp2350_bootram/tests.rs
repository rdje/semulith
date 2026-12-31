//! The boot RAM against its dossier's expected reads, against its table of registers, and against a second
//! account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::registers::tests::of_part;
use crate::rp2040_bus::PLACE;
use semulith_core::env::AccessWidth::{B, D, H, W};
use semulith_core::env::Failure;

const LOCKED: &str =
    include_str!("../../../../profiles/rp2350-bootram-lab-v0/expectations/locks.expected.sexp");
const KEPT: &str =
    include_str!("../../../../profiles/rp2350-bootram-lab-v0/expectations/memory.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-bootram-lab-v0/registers.sexp");

/// What a step does, and what it has read.
type Act<'a> = &'a dyn Fn(&mut BootRam) -> Vec<u64>;

/// Replay `file`: each step first does its own thing and tells what it has read, and then everything that it
/// names is looked at.
fn hold(file: &str, stimulus: &[Act]) {
    let mut ram = BootRam::default();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let read = act(&mut ram);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "first" => read[0],
                "second" => read[1],
                "write_once0" => ram.load(WRITE_ONCE0, W).unwrap(),
                "write_once1" => ram.load(WRITE_ONCE0 + 4, W).unwrap(),
                "bootlock_stat" => ram.load(BOOTLOCK_STAT, W).unwrap(),
                "word_0" => ram.load(0, W).unwrap(),
                "word_3fc" => ram.load(0x3FC, W).unwrap(),
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                found as u32 & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

fn reads(list: &'static [u64]) -> impl Fn(&mut BootRam) -> Vec<u64> {
    move |ram| list.iter().map(|at| ram.load(*at, W).unwrap()).collect()
}

fn stores(list: &'static [(u64, u64)]) -> impl Fn(&mut BootRam) -> Vec<u64> {
    move |ram| {
        for (at, data) in list {
            ram.store(*at, W, *data).unwrap();
        }
        Vec::new()
    }
}

#[test]
fn two_programs_that_want_the_flash() {
    const SEVENTH: u64 = BOOTLOCK0 + 28;
    const FIRST: u64 = BOOTLOCK0 + 4;
    hold(
        LOCKED,
        &[
            &|_| Vec::new(),
            &reads(&[SEVENTH]),
            &reads(&[FIRST, FIRST]),
            &stores(&[(FIRST, 0)]),
            &reads(&[FIRST]),
            &stores(&[(BOOTLOCK_STAT, 0xFF)]),
        ],
    );
}

#[test]
fn what_stays_and_what_does_not() {
    let reset = |ram: &mut BootRam| {
        ram.reset();
        Vec::new()
    };
    hold(
        KEPT,
        &[
            &stores(&[(0, 0x1234_5678), (0x3FC, 0x9ABC_DEF0)]),
            &stores(&[(2 * PLACE, 0xF), (0x3FC + 3 * PLACE, 0xF000_0000)]),
            &stores(&[(WRITE_ONCE0, 5), (WRITE_ONCE0, 2)]),
            &stores(&[(WRITE_ONCE0 + 3 * PLACE, 7), (WRITE_ONCE0, 0)]),
            &reset,
        ],
    );
}

/// Every place of the block, both ways and in every width: the memory, the registers of the table, and nothing
/// else.
#[test]
fn everything_is_where_the_dossier_has_it() {
    let words = REGISTERS.replace(
        "(access_bits 8) (access_bits 16) (access_bits 32)",
        "(access_bits 32)",
    );
    assert_ne!(
        words, REGISTERS,
        "a register of this chip is reached by every width"
    );
    let registers = of_part(&words);
    assert_eq!(registers.len(), 11);
    let mut ram = BootRam::new();
    for offset in 0..4 * PLACE {
        let word = (offset % PLACE) & !3;
        let is_there = word < 0x400 || registers.iter().any(|register| register.has(word));
        for width in [B, H, W, D] {
            let wanted = match width {
                _ if !offset.is_multiple_of(width.bytes()) => Err(Failure::Misaligned),
                D => Err(Failure::AccessFault),
                _ => Ok(is_there),
            };
            for is_store in [false, true] {
                let before = ram.off_map();
                let answer = if is_store {
                    ram.store(offset, width, 0)
                } else {
                    ram.load(offset, width).map(|_| ())
                };
                let answer = answer.map(|()| ram.off_map() == before);
                assert_eq!(answer, wanted, "{width:?} at {offset:#x}");
            }
        }
    }
}

/// The rules once more in another way: bytes, bits and names in lists.
#[derive(Default)]
struct Second {
    bytes: std::collections::BTreeMap<u64, u8>,
    once: std::collections::BTreeSet<(u64, u32)>,
    taken: std::collections::BTreeSet<u64>,
}

impl Second {
    /// What a store does that brings `count` bytes, at the place `how`.
    fn store(&mut self, at: u64, how: u64, count: u64, data: u32) {
        // A register sees the bytes repeated.
        let byte = |lane: u64| (data >> (8 * (lane % count))) as u8;
        let bits = (0..32).filter(|bit| byte(bit / 8) >> (bit % 8) & 1 != 0);
        match at & !3 {
            0..0x400 => {
                for one in at..at + count {
                    let (old, new) = (self.bytes.get(&one).copied().unwrap_or(0), byte(one - at));
                    self.bytes
                        .insert(one, [new, old ^ new, old | new, old & !new][how as usize]);
                }
            }
            word @ (0x800 | 0x804) if how != 3 => {
                self.once.extend(bits.map(|bit| (word, bit as u32)))
            }
            0x808 => {
                let is_one = |lock: u64| byte(0) >> lock & 1 != 0;
                for lock in 0..8 {
                    let is_free = !self.taken.contains(&lock);
                    let is_free = [
                        is_one(lock),
                        is_free != is_one(lock),
                        is_free || is_one(lock),
                        is_free && !is_one(lock),
                    ];
                    if is_free[how as usize] {
                        self.taken.remove(&lock);
                    } else {
                        self.taken.insert(lock);
                    }
                }
            }
            word @ 0x80C..0x82C => {
                self.taken.remove(&((word - 0x80C) / 4));
            }
            _ => {}
        }
    }

    fn load(&mut self, at: u64, count: u64) -> u64 {
        let word = at & !3;
        let number: u64 = match word {
            0..0x400 => (0..4)
                .map(|lane| {
                    u64::from(self.bytes.get(&(word + lane)).copied().unwrap_or(0)) << (8 * lane)
                })
                .sum(),
            0x800 | 0x804 => (0..32)
                .filter(|bit| self.once.contains(&(word, *bit)))
                .map(|bit| 1 << bit)
                .sum(),
            0x808 => (0..8)
                .filter(|lock| !self.taken.contains(lock))
                .map(|lock| 1 << lock)
                .sum(),
            _ => {
                let lock = (word - 0x80C) / 4;
                u64::from(self.taken.insert(lock)) << lock
            }
        };
        number >> (8 * (at % 4)) & ((1 << (8 * count)) - 1)
    }
}

#[test]
fn twenty_thousand_accesses_beside_a_second_account() {
    let (mut ram, mut second) = (BootRam::new(), Second::default());
    let mut seed = 0x2350_u64;
    for step in 0..20_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (width, data) = ([B, H, W][(seed >> 60) as usize % 3], (seed >> 20) as u32);
        let count = width.bytes();
        let near =
            [0, 0x3F0, 0x800, 0x808, 0x80C, 0x81C][(seed >> 56) as usize % 6] + (seed >> 52 & 15);
        let (at, how) = ((near / count * count).min(0x82C - count), seed >> 50 & 3);
        if seed >> 49 & 1 == 0 {
            let data = if at & !3 == 0x800 { data & 0x11 } else { data };
            ram.store(at + how * PLACE, width, data.into()).unwrap();
            second.store(at, how, count, data);
        } else {
            let found = ram.load(at + how * PLACE, width).unwrap();
            assert_eq!(
                found,
                second.load(at, count),
                "step {step}: {width:?} at {at:#x}"
            );
        }
        if seed >> 40 & 0x1FF == 0 {
            ram.reset();
            (second.once, second.taken) = Default::default();
        }
    }
    assert_eq!(ram.off_map(), 0);
}
