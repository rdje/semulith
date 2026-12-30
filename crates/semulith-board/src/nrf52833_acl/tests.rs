//! The access control lists against the dossier's expected values, against its table of registers, and against a second
//! account of their rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::BTreeMap;

const PROTECT: &str =
    include_str!("../../../../profiles/nrf52833-acl-lab-v0/expectations/protect.expected.sexp");
const FIRST: &str =
    include_str!("../../../../profiles/nrf52833-acl-lab-v0/expectations/first.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-acl-lab-v0/registers.sexp");

/// What a program does, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    Reset,
    /// An access that is tried, by its name in the file.
    Try(&'static str, Asker, Access),
}
use Act::{Cycles, Reset, Set, Try};
use Asker::{Debugger, Processor};

const READ: Act = Try("read", Processor, Access::Read);
const FETCH: Act = Try("fetch", Processor, Access::Fetch);
const WRITE: Act = Try("write", Processor, Access::Write);
const ERASE: Act = Try("erase", Processor, Access::Erase);

fn number(answer: Answer) -> u32 {
    match answer {
        Answer::Allowed => 0,
        Answer::BusFault => 1,
        Answer::ReadsZero => 2,
        Answer::Ignored => 3,
    }
}

fn hold(file: &str, place: u32, stimulus: &[&[Act]]) {
    replay(
        REGISTERS,
        file,
        &mut Lists::new(),
        stimulus,
        |lists, act| {
            match *act {
                Set(name, data) => {
                    let offset = offset_of(REGISTERS, name);
                    lists.store(offset, W, data.into()).unwrap();
                }
                Cycles(count) => lists.advance(count),
                Reset => lists.reset(),
                Try(name, asker, access) => {
                    return Some((name, number(lists.ask(asker, access, place))));
                }
            }
            None
        },
    );
}

#[test]
fn a_page_is_protected() {
    hold(
        PROTECT,
        0x2FFC,
        &[
            &[READ, FETCH, WRITE, ERASE],
            &[
                Set("addr0", 0x2000),
                Set("size0", 0x1000),
                Set("perm0", 2),
                Cycles(1),
                WRITE,
            ],
            &[Cycles(1), READ, FETCH, WRITE, ERASE],
            &[
                Set("addr0", 0x3000),
                Set("perm0", 4),
                Cycles(2),
                READ,
                WRITE,
            ],
            &[
                Set("addr7", 0x2000),
                Set("size7", 0x1000),
                Set("perm7", 4),
                Cycles(2),
                READ,
                FETCH,
                WRITE,
            ],
            &[Reset, READ, WRITE],
        ],
    );
}

#[test]
fn the_first_two_pages_are_locked() {
    hold(
        FIRST,
        0x1FFC,
        &[
            &[
                Set("size3", 0),
                Set("size3", 0x2000),
                Set("perm3", 6),
                Cycles(2),
                READ,
                WRITE,
            ],
            &[
                Set("addr3", 0),
                Cycles(2),
                READ,
                WRITE,
                Try("debug_read", Debugger, Access::Read),
                Try("debug_write", Debugger, Access::Write),
            ],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Lists::new);
}

/// A second account: the writes since the last reset, with their times. What a page allows is worked out from them anew
/// for each question.
#[derive(Default)]
struct Second {
    now: u64,
    writes: Vec<(u64, usize, &'static str, u32)>,
}

impl Second {
    /// The one write that counts, and its time.
    fn counts(&self, region: usize, name: &str) -> Option<(u64, u32)> {
        self.writes
            .iter()
            .find(|(_, r, n, data)| *r == region && *n == name && (name == "addr" || *data != 0))
            .map(|(time, _, _, data)| (*time, *data))
    }

    /// The pages that a region protects now, and from what.
    fn pages(&self, region: usize) -> Option<(std::ops::Range<u32>, u32)> {
        let (a, start) = self.counts(region, "addr")?;
        let (b, size) = self.counts(region, "size")?;
        let (c, forbids) = self.counts(region, "perm")?;
        let is_late = self.now >= a.max(b).max(c) + 2;
        let is_whole = start & 0xFFF == 0 && size & 0xFFF == 0 && size <= 0x4_0000;
        (is_late && is_whole).then(|| {
            let first = start >> 12;
            (first..(first + (size >> 12)).min(128), forbids)
        })
    }

    fn forbids(&self, page: u32) -> u32 {
        (0..8)
            .filter_map(|region| self.pages(region))
            .filter(|(pages, _)| pages.contains(&page))
            .fold(0, |bits, (_, forbids)| bits | forbids)
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3ACC_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut lists, mut second) = (Lists::new(), Second::default());
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    for step in 0..20_000 {
        match next(40) {
            0 => {
                lists.reset();
                second.writes.clear();
            }
            1..=12 => {
                let cycles = next(4).into();
                lists.advance(cycles);
                second.now += cycles;
            }
            _ => {
                let region = next(8) as usize;
                let name = ["addr", "size", "perm"][next(3) as usize];
                let page = [next(4), next(4), 126 + next(4), next(128)][next(4) as usize];
                let data = match name {
                    "addr" => page << 12 | [0, 0, 0, 0, 0, 4, 0x800][next(7) as usize],
                    "size" => match next(8) {
                        0 => 0,
                        1 => next(0x3000),
                        2 => 0x3_F000 + (next(4) << 12),
                        _ => (1 + next(4)) << 12,
                    },
                    _ => next(8) & 6,
                };
                let offset = offset_of(REGISTERS, &format!("{name}{region}"));
                lists.store(offset, W, data.into()).unwrap();
                second.writes.push((second.now, region, name, data));
                let kept = second.counts(region, name).map_or(0, |(_, data)| data);
                assert_eq!(
                    lists.load(offset, W),
                    Ok(kept.into()),
                    "step {step}: {name}{region}"
                );
            }
        }
        for page in [0, 1, 2, 3, 63, 64, 126, 127, next(128)] {
            let bits = second.forbids(page);
            let address = page << 12 | next(1024) << 2;
            for (access, bit) in [
                (Access::Read, 4),
                (Access::Fetch, 4),
                (Access::Write, 2),
                (Access::Erase, 2),
            ] {
                let wanted = match (bits & bit != 0, bit) {
                    (false, _) => [Answer::Allowed; 2],
                    (true, 4) => [Answer::BusFault, Answer::ReadsZero],
                    (true, _) => [Answer::BusFault, Answer::Ignored],
                };
                let found = [Processor, Debugger].map(|asker| lists.ask(asker, access, address));
                assert_eq!(found, wanted, "step {step}: {access:?} at {address:#x}");
            }
            *seen
                .entry(["free", "no writes", "no reads", "locked"][bits as usize / 2])
                .or_default() += 1;
        }
        let is_kept = (0..128).any(|page| second.forbids(page) & 2 != 0);
        assert_eq!(
            lists.ask_for_all(Processor) != Answer::Allowed,
            is_kept,
            "step {step}: everything"
        );
    }
    assert!(
        seen.len() == 4 && seen.values().all(|count| *count > 1000),
        "{seen:?}"
    );
}
