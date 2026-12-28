//! The memory that is programmed once against its dossier's expected reads, then against an account that reads
//! the procedure from a diary.
//!
//! The values come from the expectation files, which were derived from the manual by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use std::collections::{BTreeMap, BTreeSet};
use AccessWidth::{B, H, W};

const PROGRAMMING: &str =
    include_str!("../../../../profiles/sifive-otp-lab-v0/expectations/programming.expected.sexp");
const READ_TIMES: &str =
    include_str!("../../../../profiles/sifive-otp-lab-v0/expectations/read-times.expected.sexp");
const LOCK_FILE: &str =
    include_str!("../../../../profiles/sifive-otp-lab-v0/expectations/lock.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/sifive-otp-lab-v0/registers.sexp");

const HZ: u64 = 16_000_000;

/// What a step does before its reads.
enum Act {
    Reset,
    Store(u64, u32),
    Cycles(u64),
    Read(u64, AccessWidth),
}
use Act::{Cycles, Read, Reset, Store};

fn hold(file: &str, content: &[u8], stimulus: &[&[Act]]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut otp = Otp::new(content);
    let mut value = 0;
    for (index, acts) in stimulus.iter().enumerate() {
        for act in *acts {
            match *act {
                Reset => otp.reset(),
                Store(offset, data) => otp.store(offset, W, data.into()).unwrap(),
                Cycles(count) => otp.advance(count, HZ),
                Read(offset, width) => value = otp.read(offset, width).unwrap(),
            }
        }
        observe(&mut otp, value, index + 1, &steps[index]);
    }
}

/// Hold everything a step names to its value: a register of the dossier's table by a load.
fn observe(otp: &mut Otp, value: u64, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, wanted) in pinned {
        let wanted = match wanted.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => wanted.parse().unwrap(),
        };
        let found = match *name {
            "word" => otp.read(0x14, W).unwrap(),
            "value" => value,
            "cycles" => otp.cycles(),
            register => {
                let table = of_part(REGISTERS);
                let register = table.iter().find(|row| row.name == register).unwrap();
                otp.load(register.at, W).unwrap()
            }
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

#[test]
fn two_bits_by_the_procedure() {
    hold(
        PROGRAMMING,
        &[],
        &[
            &[Reset],
            &[
                Cycles(6),
                Store(LOCK, 1),
                Store(MRR, 4),
                Store(MPP, 0),
                Store(VPPEN, 0),
                Cycles(320),
                Store(A, 5),
                Store(D, 0x100),
                Store(CK, 1),
                Cycles(800),
                Store(CK, 0),
            ],
            &[Store(D, 1), Store(CK, 1), Cycles(800), Store(CK, 0)],
            &[Read(0x14, W)],
            &[Store(LOCK, 0)],
            &[Reset],
        ],
    );
}

#[test]
fn the_cycles_of_a_read() {
    let settings = [0x0B, 0x14, 0x3F].map(|rsctrl| [Store(RSCTRL, rsctrl)]);
    hold(
        READ_TIMES,
        &[],
        &[&[Reset], &settings[0], &settings[1], &settings[2]],
    );
}

#[test]
fn a_lock_that_comes_too_early() {
    hold(
        LOCK_FILE,
        &0x1234_5678_u32.to_le_bytes(),
        &[
            &[Read(0, W), Cycles(5), Store(LOCK, 1)],
            &[Cycles(1), Store(LOCK, 1)],
            &[Read(0, W)],
            &[Store(LOCK, 0), Read(2, H)],
        ],
    );
}

#[test]
#[should_panic(expected = "the memory has 8 KiB")]
fn there_is_no_memory_with_more_bytes() {
    let _ = Otp::new(&[0; SIZE + 1]);
}

#[test]
fn a_read_behind_the_end_is_refused() {
    let mut otp = Otp::new(&[0xFF; SIZE]);
    assert_eq!(otp.read(SIZE as u64 - 4, W), Ok(0xFFFF_FFFF));
    assert_eq!(otp.read(SIZE as u64, B), Err(Failure::AccessFault));
}

/// Such a read is no read, so the lock is free. The count of stray accesses is the laboratory's, not the block's.
#[test]
fn a_reset_leaves_the_memory_and_the_count_of_stray_accesses() {
    let mut otp = Otp::new(&[0x5A]);
    otp.load(0x38, W).unwrap();
    for (offset, data) in [(LOCK, 1), (MRR, 4), (D, 1)] {
        otp.store(offset, W, data).unwrap();
    }
    otp.advance(1_000, HZ);
    otp.store(CK, W, 1).unwrap();
    otp.advance(1_000, HZ);
    otp.reset();
    assert_eq!(otp.off_map(), 1);
    otp.off_map = 0;
    assert_eq!(otp, Otp::new(&[0x5A]));
    otp.read(0, W).unwrap();
    otp.reset();
    otp.store(LOCK, W, 1).unwrap();
    assert_eq!(otp.load(LOCK, W), Ok(1));
    assert_eq!(otp.words()[0], 0x5A);
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place_of(&of_part(REGISTERS), 0x1000, |access, offset, width| {
        let mut otp = Otp::new(&[]);
        let answer = match access {
            Access::Write => otp.store(offset, width, 0),
            _ => otp.load(offset, width).map(|_| ()),
        };
        answer.map(|()| otp.off_map() == 0)
    });
}

/// 37 MHz: a cycle is no whole number of picoseconds, and 50 us are 1850 cycles.
#[test]
fn a_pulse_can_come_cycle_by_cycle() {
    for (cycles, wanted) in [(1849, 0), (1850, 1)] {
        let mut otp = Otp::new(&[]);
        for (offset, data) in [(LOCK, 1), (MRR, 4), (D, 1)] {
            otp.store(offset, W, data).unwrap();
        }
        (0..740).for_each(|_| otp.advance(1, 37_000_000));
        otp.store(CK, W, 1).unwrap();
        (0..cycles).for_each(|_| otp.advance(1, 37_000_000));
        otp.store(CK, W, 0).unwrap();
        assert_eq!(otp.words()[0], wanted, "{cycles} cycles");
    }
}

/// What has happened, in the words of the procedure.
enum Entry {
    /// A register has another value.
    Change(u64),
    /// `otp_ck` is brought high.
    Rise,
    /// Time has passed, in picoseconds, with a clock that the memory is made for, or not.
    Time(u128, bool),
}

/// The block as a diary, and a set of bits that are 1.
struct Account {
    values: BTreeMap<u64, u64>,
    diary: Vec<Entry>,
    ones: BTreeSet<(u64, u32)>,
    now: u64,
    /// The cycle in which the last read is over.
    over: u64,
}

impl Account {
    fn new() -> Self {
        let (values, diary, ones) = (BTreeMap::new(), Vec::new(), BTreeSet::new());
        let mut account = Self {
            values,
            diary,
            ones,
            now: 0,
            over: 0,
        };
        account.reset();
        account
    }

    fn reset(&mut self) {
        self.values = [(0x20, 1), (0x34, 1)].into();
        self.diary = vec![Entry::Change(0x18)];
        self.over = self.now;
    }

    fn value(&self, offset: u64) -> u64 {
        self.values.get(&offset).copied().unwrap_or(0)
    }

    fn word(&self, place: u64) -> u64 {
        (0..32)
            .filter(|bit| self.ones.contains(&(place, *bit)))
            .map(|bit| 2_u64.pow(bit))
            .sum()
    }

    fn pass(&mut self, cycles: u64, hz: u64) {
        self.now += cycles;
        let is_right = (1_000_000..=37_000_000).contains(&hz);
        let (all, hz) = (u128::from(cycles) * 10_u128.pow(12), u128::from(hz));
        let time = all / hz + u128::from(all % hz != 0);
        self.diary.push(Entry::Time(time, is_right));
    }

    /// Steps 1 to 5 of the procedure, read backwards from the falling edge. True if they are all there.
    fn follows_the_procedure(&self) -> bool {
        let time = |entry: &Entry| {
            if let Entry::Time(time, _) = entry {
                *time
            } else {
                0
            }
        };
        let Some(rise) = self
            .diary
            .iter()
            .rposition(|entry| matches!(entry, Entry::Rise))
        else {
            return false;
        };
        let (before, during) = self.diary.split_at(rise);
        let during = &during[1..];
        let is_steady = during
            .iter()
            .all(|entry| matches!(entry, Entry::Time(_, true)));
        let voltages = before.iter().rev();
        let settled =
            voltages.take_while(|entry| !matches!(entry, Entry::Change(0x18 | 0x1C | 0x24)));
        let set = [(0x00, 1), (0x18, 4), (0x1C, 0), (0x24, 0)];
        is_steady
            && during.iter().map(time).sum::<u128>() >= 50_000_000
            && settled.map(time).sum::<u128>() >= 20_000_000
            && set
                .iter()
                .all(|(offset, value)| self.value(*offset) == *value)
    }

    /// True if a bit is programmed.
    fn store(&mut self, offset: u64, data: u64) -> bool {
        let data = match offset {
            0x00 if self.now < self.over => 0,
            0x00 => data % 2,
            0x34 => data % 64,
            0x30 => return false,
            _ => data,
        };
        let before = self.values.insert(offset, data).unwrap_or(0);
        if offset != 0x04 {
            if before != data {
                self.diary.push(Entry::Change(offset));
            }
            return false;
        }
        match (before % 2, data % 2) {
            (0, 1) => self.diary.push(Entry::Rise),
            (1, 0) => {
                let bits: Vec<u32> = (0..32)
                    .filter(|bit| self.value(0x2C) >> bit & 1 == 1)
                    .collect();
                let is_done = bits.len() == 1 && self.follows_the_procedure();
                if is_done {
                    self.ones.insert((self.value(0x28) % 2048, bits[0]));
                }
                // What was before the last change of a voltage matters no more.
                let last = self
                    .diary
                    .iter()
                    .rposition(|entry| matches!(entry, Entry::Change(0x18 | 0x1C | 0x24)));
                self.diary.drain(..last.unwrap_or(0));
                return is_done;
            }
            _ => {}
        }
        false
    }

    fn read(&mut self, place: u64, bytes: u64) -> u64 {
        if self.value(0) == 1 {
            return 0;
        }
        let rsctrl = self.value(0x34);
        let long = [8, 16, 32]
            .into_iter()
            .filter(|weight| rsctrl / weight % 2 == 1)
            .count() as u64;
        self.over = self.now + 2_u64.pow((rsctrl % 8) as u32) * (3 + 2 * long);
        self.word(place / 4) / 256_u64.pow((place % 4) as u32) % 256_u64.pow(bytes as u32)
    }
}

#[test]
fn random_uses_agree_with_a_diary() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |limit: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) % limit
    };
    let (mut otp, mut account) = (Otp::new(&[]), Account::new());
    let (mut done, mut refused, mut early) = (0, 0, 0);
    let mut plan: Vec<Act> = Vec::new();
    for round in 0..60_000 {
        let act = plan.pop().unwrap_or_else(|| match next(12) {
            0 => {
                // The procedure, with a slip in every second one.
                let mut steps = vec![
                    Cycles(1200),
                    Store(LOCK, 1),
                    Store(MRR, 4),
                    Store(MPP, 0),
                    Store(VPPEN, 0),
                    Cycles(320 + next(2) * next(9)),
                    Store(A, [next(4), next(1 << 32)][next(2) as usize] as u32),
                    Store(D, 1 << next(32)),
                    Store(CK, 1 + 2 * next(2) as u32),
                    Cycles(800 + next(2) * next(6000)),
                    Store(CK, 2 * next(2) as u32),
                    Store(LOCK, 0),
                ];
                let place = next(steps.len() as u64) as usize;
                match next(8) {
                    0 | 1 => drop(steps.remove(place)),
                    2 => steps.swap(place, next(12) as usize),
                    3 => steps.insert(place, Store(4 * next(14), next(5) as u32)),
                    _ => {}
                }
                steps.reverse();
                plan = steps;
                Cycles(1)
            }
            1 if next(40) == 0 => Reset,
            1..=3 => Cycles([1, 5, 319, 799][next(4) as usize]),
            4..=6 => {
                let (width, bytes) = [(B, 1), (H, 2), (W, 4)][next(3) as usize];
                Read(
                    [next(16), next(0x2000)][next(2) as usize] / bytes * bytes,
                    width,
                )
            }
            _ => Store(
                4 * next(14),
                [next(5), next(1 << 32)][next(2) as usize] as u32,
            ),
        });
        match act {
            Reset => {
                otp.reset();
                account.reset();
            }
            Cycles(cycles) => {
                let hz = [HZ, HZ, HZ, HZ, HZ, HZ, HZ, 900_000 + next(38_000_000)][next(8) as usize];
                otp.advance(cycles, hz);
                account.pass(cycles, hz);
            }
            Read(offset, width) => {
                let wanted = account.read(offset, width.bytes());
                assert_eq!(
                    otp.read(offset, width),
                    Ok(wanted),
                    "round {round}: {offset:#x}"
                );
            }
            Store(offset, data) => {
                let is_edge = offset == CK && account.value(CK) % 2 == 1 && data % 2 == 0;
                early += u32::from(offset == LOCK && data % 2 == 1 && account.now < account.over);
                otp.store(offset, W, data.into()).unwrap();
                let is_done = account.store(offset, data.into());
                done += u32::from(is_done);
                refused += u32::from(is_edge && !is_done);
            }
        }
        for offset in (0..0x38).step_by(4) {
            let wanted = match offset {
                Q => account.word(account.value(A) % 2048),
                _ => account.value(offset),
            };
            assert_eq!(
                otp.load(offset, W),
                Ok(wanted),
                "round {round}: {offset:#x}"
            );
        }
    }
    let ones: u32 = otp.words().iter().map(|word| word.count_ones()).sum();
    assert_eq!(ones as usize, account.ones.len());
    assert!(
        done > 1_000 && refused > 800 && early > 200,
        "{done}, {refused}, {early}"
    );
}
