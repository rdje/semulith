//! The tick generators against their dossier's expected reads, against their table of registers, and against a
//! second account of the rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use crate::rp2040_bus::PLACE;
use semulith_core::env::AccessWidth::W;

const MICROSECOND: &str =
    include_str!("../../../../profiles/rp2350-ticks-lab-v0/expectations/microsecond.expected.sexp");
const SEVERAL: &str =
    include_str!("../../../../profiles/rp2350-ticks-lab-v0/expectations/several.expected.sexp");
const LONG: &str =
    include_str!("../../../../profiles/rp2350-ticks-lab-v0/expectations/longest.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-ticks-lab-v0/registers.sexp");

/// What came with some cycles, for each group.
type Counted = [u32; 6];

/// Replay `file`: each step first does its own thing and counts the ticks, and then everything that it names is
/// looked at. The digit at the end of a name is the group.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Ticks) -> Counted]) {
    let mut ticks = Ticks::new();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let counted = act(&mut ticks);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let (what, group) = name.split_at(name.len() - 1);
            let group: u64 = group.parse().unwrap();
            let offset = match what {
                "ctrl" => CTRL,
                "cycles" => CYCLES,
                "count" => COUNT,
                "ticks" => {
                    let count = counted[group as usize].to_string();
                    assert_eq!(count, *value, "step {}: {name}", index + 1);
                    continue;
                }
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            let found = ticks.load(EACH * group + offset, W).unwrap() as u32;
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

const EVERY: [Destination; 6] = [
    Destination::Proc0,
    Destination::Proc1,
    Destination::Timer0,
    Destination::Timer1,
    Destination::Watchdog,
    Destination::Riscv,
];

fn cycles(count: u32) -> impl Fn(&mut Ticks) -> Counted {
    move |ticks| {
        let mut counted = [0; 6];
        for _ in 0..count {
            let due = ticks.cycle();
            for (count, destination) in counted.iter_mut().zip(EVERY) {
                *count += u32::from(due.has(destination));
            }
        }
        counted
    }
}

fn stores(list: &'static [(u64, u32)]) -> impl Fn(&mut Ticks) -> Counted {
    move |ticks| {
        for (offset, data) in list {
            ticks.store(*offset, W, (*data).into()).unwrap();
        }
        [0; 6]
    }
}

#[test]
fn a_microsecond_from_the_crystal() {
    hold(
        MICROSECOND,
        &[
            &cycles(1_000),
            &stores(&[(0x1C, 12), (0x18, 1)]),
            &cycles(5),
            &cycles(7),
            &cycles(12_000),
            &stores(&[(0x18 + 3 * PLACE, 1)]),
        ],
    );
}

#[test]
fn groups_with_different_lengths() {
    let start = stores(&[
        (0x1C, 12),
        (0x34, 120),
        (0x40, 1),
        (0x18, 1),
        (0x30, 1),
        (0x3C, 1),
    ]);
    let stop = stores(&[(0x30 + PLACE, 1)]);
    let without = |ticks: &mut Ticks| {
        stop(ticks);
        cycles(1_000)(ticks)
    };
    hold(SEVERAL, &[&start, &cycles(240), &cycles(7), &without]);
}

#[test]
fn the_longest_interval() {
    hold(
        LONG,
        &[
            &stores(&[(0x10, 0xFFFF_FFFF), (0xC, 1)]),
            &cycles(510),
            &cycles(1),
        ],
    );
}

/// The rules once more in another way: a tick comes at each multiple of the length since the group's last start.
#[derive(Clone, Copy, Default)]
struct Second {
    is_enabled: bool,
    length: u64,
    passed: u64,
}

impl Second {
    fn cycle(&mut self) -> bool {
        self.passed += 1;
        self.is_enabled && self.length > 0 && self.passed.is_multiple_of(self.length)
    }

    fn reads(&self) -> [u64; 3] {
        let runs = self.is_enabled && self.length > 0;
        let left = if runs {
            self.length - self.passed % self.length
        } else {
            0
        };
        [
            u64::from(runs) << 1 | u64::from(self.is_enabled),
            self.length,
            left,
        ]
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let (mut ticks, mut second) = (Ticks::new(), [Second::default(); 6]);
    let (mut seed, mut count) = (0x2350_u64, [0; 6]);
    for step in 0..20_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (what, group, small) = (seed >> 60, (seed >> 40) as usize % 6, seed >> 50 & 15);
        let (at, own) = (EACH * group as u64, &mut second[group]);
        match what {
            0 => {
                ticks.store(at + CYCLES, W, small).unwrap();
                (own.length, own.passed) = (small, 0);
            }
            1 => {
                let is_enabled = small > 2;
                ticks.store(at + CTRL, W, is_enabled.into()).unwrap();
                if own.is_enabled != is_enabled {
                    (own.is_enabled, own.passed) = (is_enabled, 0);
                }
            }
            _ => {
                let due = ticks.cycle();
                for ((destination, own), count) in
                    EVERY.into_iter().zip(&mut second).zip(&mut count)
                {
                    let wanted = own.cycle();
                    assert_eq!(due.has(destination), wanted, "step {step}: {destination:?}");
                    *count += u32::from(wanted);
                }
            }
        }
        for (group, own) in second.iter().enumerate() {
            let at = EACH * group as u64;
            let found = [CTRL, CYCLES, COUNT].map(|offset| ticks.load(at + offset, W).unwrap());
            assert_eq!(found, own.reads(), "step {step}, group {group}");
        }
    }
    assert!(
        count.iter().all(|count| *count > 500),
        "only {count:?} ticks"
    );
}

/// The count of stray accesses is the laboratory's, not the block's, so a reset leaves it.
#[test]
fn a_reset_stops_every_group_and_leaves_the_count_of_stray_accesses() {
    let mut ticks = Ticks::new();
    for group in 0..6 {
        ticks.store(EACH * group + CYCLES, W, 1).unwrap();
        ticks.store(EACH * group + CTRL, W, 1).unwrap();
    }
    ticks.load(0x48, W).unwrap();
    ticks.store(0x48, W, 1).unwrap();
    ticks.store(0x8, W, 1).unwrap();
    assert_eq!(cycles(3)(&mut ticks), [3; 6]);
    ticks.reset();
    assert_eq!(cycles(3)(&mut ticks), [0; 6]);
    assert_eq!(ticks.load(CYCLES, W), Ok(0));
    assert_eq!(ticks.off_map(), 3);
}

#[test]
fn single_bits_of_every_length() {
    single_bits_of_each(
        Ticks::new,
        &[0, 1, 2, 3, 4, 5].map(|group| (EACH * group + CYCLES, LONGEST)),
    );
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place(REGISTERS, Ticks::new);
}
