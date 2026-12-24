//! The timer block against its dossier's expected reads, then as a program uses it.
//!
//! The values come from the expectation files, which were derived from the manual before this model
//! existed. Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};
use AccessWidth::{D, W};

const TIMER: &str =
    include_str!("../../../../profiles/sifive-clint-lab-v0/expectations/timer.expected.sexp");
const SOFTWARE: &str =
    include_str!("../../../../profiles/sifive-clint-lab-v0/expectations/software.expected.sexp");
const HALVES: &str =
    include_str!("../../../../profiles/sifive-clint-lab-v0/expectations/halves.expected.sexp");

/// Hold everything a step names to its value: a register by a load, a level of hart 0 as it is.
fn observe(clint: &mut Clint, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = match value.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => value.parse().unwrap(),
        };
        let found = match *name {
            "mtime" => clint.load(MTIME, D).unwrap(),
            "mtimecmp" => clint.load(MTIMECMP, D).unwrap(),
            "msip" => clint.load(MSIP, W).unwrap(),
            "mtip" => u64::from(clint.timer_pending(0)),
            "msip-pending" => u64::from(clint.software_pending(0)),
            other => panic!("no such name: {other}"),
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

#[test]
fn the_counter_the_comparison_and_the_wrap_around() {
    let steps = steps(TIMER);
    assert_eq!(steps.len(), 7);
    let mut clint = Clint::new(1);
    clint.tick(99);
    clint.reset();
    observe(&mut clint, 1, &steps[0]);
    assert!(steps[1].is_empty(), "mtimecmp stays unpinned");
    clint.store(MTIMECMP, D, 5).unwrap();
    clint.tick(4);
    observe(&mut clint, 3, &steps[2]);
    clint.tick(1);
    observe(&mut clint, 4, &steps[3]);
    clint.store(MTIMECMP, D, 6).unwrap();
    observe(&mut clint, 5, &steps[4]);
    clint.store(MTIME, D, u64::MAX).unwrap();
    observe(&mut clint, 6, &steps[5]);
    clint.tick(1);
    observe(&mut clint, 7, &steps[6]);
}

#[test]
fn the_software_interrupt() {
    let steps = steps(SOFTWARE);
    assert_eq!(steps.len(), 3);
    let mut clint = Clint::new(1);
    clint.store(MSIP, W, 1).unwrap();
    clint.reset();
    observe(&mut clint, 1, &steps[0]);
    clint.store(MSIP, W, 0xFFFF_FFFF).unwrap();
    observe(&mut clint, 2, &steps[1]);
    clint.store(MSIP, W, 0xFFFF_FFFE).unwrap();
    observe(&mut clint, 3, &steps[2]);
}

#[test]
fn a_new_compare_value_in_three_halves() {
    let steps = steps(HALVES);
    assert_eq!(steps.len(), 4);
    let mut clint = Clint::new(1);
    clint.store(MTIMECMP, D, 0x20).unwrap();
    clint.tick(16);
    observe(&mut clint, 1, &steps[0]);
    for (number, offset, half) in [(2, 0, 0xFFFF_FFFF), (3, 4, 1), (4, 0, 8)] {
        clint.store(MTIMECMP + offset, W, half).unwrap();
        observe(&mut clint, number, &steps[number - 1]);
    }
}

/// A handler that asks for the next tick a thousand ticks later is called once for each.
#[test]
fn a_periodic_timer_keeps_its_period() {
    let mut clint = Clint::new(2);
    clint.store(MTIMECMP + 8, D, 1000).unwrap();
    let mut calls = Vec::new();
    for _ in 0..10_500 {
        clint.tick(1);
        if clint.timer_pending(1) {
            let due = clint.load(MTIMECMP + 8, D).unwrap();
            calls.push(clint.mtime());
            clint.store(MTIMECMP + 8, D, due + 1000).unwrap();
            assert!(!clint.timer_pending(1), "served");
        }
    }
    assert_eq!(calls, (1..=10).map(|n| n * 1000).collect::<Vec<_>>());
    assert!(clint.timer_pending(0), "hart 0 never set a time");
    assert_eq!(clint.off_map(), 0);
}

/// Every offset of the block, at every width: answered, refused or reserved as the map says, for a
/// machine with any number of harts.
#[test]
fn every_offset_of_the_block() {
    for harts in [1, 5, MOST_HARTS] {
        let mut clint = Clint::new(harts);
        let (msips, compares) = (4 * harts as u64, MTIMECMP + 8 * harts as u64);
        for offset in 0..0x1_0000 {
            for width in [AccessWidth::B, AccessWidth::H, W, D] {
                let before = clint.off_map();
                let answer = clint.load(offset, width).map(|_| clint.off_map() - before);
                let wide = matches!(width, W | D);
                let wanted = match offset {
                    _ if !offset.is_multiple_of(width.bytes()) => Err(Failure::Misaligned),
                    _ if offset < msips && width != W => Err(Failure::AccessFault),
                    _ if offset < msips => Ok(0),
                    MTIMECMP.. if offset < compares && !wide => Err(Failure::AccessFault),
                    MTIMECMP.. if offset < compares => Ok(0),
                    MTIME..=0xBFFF if !wide => Err(Failure::AccessFault),
                    MTIME..=0xBFFF => Ok(0),
                    _ => Ok(1),
                };
                assert_eq!(answer, wanted, "{harts} harts, {offset:#x}, {width:?}");
            }
        }
    }
}

#[test]
#[should_panic(expected = "0 harts")]
fn a_block_serves_a_hart() {
    let _ = Clint::new(0);
}
