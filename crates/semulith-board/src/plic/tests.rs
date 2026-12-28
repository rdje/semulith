//! The interrupt controller against its dossier's expected reads, then as devices and programs use it.
//!
//! The values come from the expectation files, which were derived from the specification before this
//! model existed. Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};
use AccessWidth::W;

const LEVEL: &str =
    include_str!("../../../../profiles/riscv-plic-lab-v0/expectations/level.expected.sexp");
const MASKED: &str =
    include_str!("../../../../profiles/riscv-plic-lab-v0/expectations/threshold.expected.sexp");
const COMPLETION: &str =
    include_str!("../../../../profiles/riscv-plic-lab-v0/expectations/completion.expected.sexp");
const CONTEXTS: &str =
    include_str!("../../../../profiles/riscv-plic-lab-v0/expectations/contexts.expected.sexp");

const THRESHOLD_0: u64 = THRESHOLD;
const CLAIM_0: u64 = THRESHOLD + CLAIM;
const CLAIM_1: u64 = CLAIM_0 + CONTEXT_STRIDE;

/// The start of every file: priority 2 for sources 3 and 5, 1 for source 7, and all three enabled
/// for context 0.
fn start() -> Plic {
    let mut plic = Plic::new(Shape {
        sources: 40,
        contexts: 2,
        priority_bits: 3,
    });
    for source in 1..=40 {
        plic.store(PRIORITY + 4 * source, W, 0).unwrap();
    }
    for (offset, data) in [(12, 2), (20, 2), (28, 1), (ENABLE, 0xA8), (THRESHOLD_0, 0)] {
        plic.store(offset, W, data).unwrap();
    }
    plic
}

/// Hold everything a step names to its value. A claim comes first: the other reads follow it.
fn observe(plic: &mut Plic, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = match value.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => value.parse().unwrap(),
        };
        let found = match *name {
            "claim0" => plic.load(CLAIM_0, W).unwrap(),
            "claim1" => plic.load(CLAIM_1, W).unwrap(),
            "pending" => plic.load(PENDING, W).unwrap(),
            "eip0" => u64::from(plic.notifies(0)),
            "eip1" => u64::from(plic.notifies(1)),
            other => panic!("no such name: {other}"),
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

/// Run a file: `stimulus` is what happens before the reads of each of its steps.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Plic)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut plic = start();
    for (index, happens) in stimulus.iter().enumerate() {
        happens(&mut plic);
        observe(&mut plic, index + 1, &steps[index]);
    }
}

fn nothing(_: &mut Plic) {}

fn line(source: usize, asserted: bool) -> impl Fn(&mut Plic) {
    move |plic| plic.drive(source, asserted)
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Plic) {
    move |plic| plic.store(offset, W, data).unwrap()
}

#[test]
fn from_the_first_request_to_the_last_completion() {
    hold(
        LEVEL,
        &[
            &nothing,
            &line(5, true),
            &line(3, true),
            &nothing,
            &nothing,
            &nothing,
            &store(CLAIM_0, 3),
            &line(3, false),
            &nothing,
            &store(CLAIM_0, 3),
        ],
    );
}

#[test]
fn a_claim_does_not_ask_for_the_threshold() {
    let first = |plic: &mut Plic| {
        store(THRESHOLD_0, 2)(plic);
        line(5, true)(plic);
        line(7, true)(plic);
    };
    hold(
        MASKED,
        &[
            &first,
            &store(THRESHOLD_0, 1),
            &store(THRESHOLD_0, 2),
            &nothing,
        ],
    );
}

#[test]
fn a_completion_counts_only_for_an_enabled_source() {
    let while_disabled = |plic: &mut Plic| {
        store(ENABLE, 0x28)(plic);
        store(CLAIM_0, 7)(plic);
    };
    hold(
        COMPLETION,
        &[
            &line(7, true),
            &while_disabled,
            &store(ENABLE, 0xA8),
            &store(CLAIM_0, 7),
        ],
    );
}

#[test]
fn the_first_claim_takes_the_source() {
    let first = |plic: &mut Plic| {
        store(ENABLE + ENABLE_STRIDE, 0x20)(plic);
        store(THRESHOLD_0 + CONTEXT_STRIDE, 0)(plic);
        line(5, true)(plic);
    };
    hold(CONTEXTS, &[&first, &nothing, &nothing, &store(CLAIM_0, 5)]);
}

/// The count of stray accesses is the laboratory's, not the block's, so a reset leaves it.
#[test]
fn a_reset_leaves_the_count_of_stray_accesses() {
    let mut plic = start();
    plic.load(PRIORITY, W).unwrap();
    plic.store(PENDING, W, 0).unwrap();
    plic.reset();
    assert_eq!(plic.off_map(), 2);
}

/// A second, plain account of the block: a table for each thing the text names, and each answer worked
/// out from it by looking at every source in turn.
struct Account {
    on: [bool; 71],
    waiting: [bool; 71],
    taken: [bool; 71],
    priority: [u64; 71],
    enabled: [[bool; 71]; 2],
    threshold: [u64; 2],
}

impl Account {
    fn best(&self, context: usize) -> usize {
        let mut best = 0;
        for source in 1..=70 {
            let may = self.waiting[source] && self.enabled[context][source];
            if may && self.priority[source] > self.priority[best] {
                best = source;
            }
        }
        best
    }

    /// 32 of the flags as a register shows them.
    fn word(flags: &[bool; 71], word: usize) -> u64 {
        let of_word = flags.iter().enumerate().skip(32 * word).take(32);
        of_word.fold(0, |bits, (n, flag)| bits | u64::from(*flag) << (n % 32))
    }
}

/// Seventy sources and two contexts under random use: every claim, pending word and notification is
/// what the plain account says.
#[test]
fn random_use_agrees_with_a_plain_account() {
    let mut plic = Plic::new(Shape {
        sources: 70,
        contexts: 2,
        priority_bits: 3,
    });
    let mut account = Account {
        on: [false; 71],
        waiting: [false; 71],
        taken: [false; 71],
        priority: [0; 71],
        enabled: [[false; 71]; 2],
        threshold: [0; 2],
    };
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let (mut claims, mut again, mut notified) = (0, 0, 0);
    for round in 0..40_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let source = (seed >> 8) as usize % 70 + 1;
        let context = (seed >> 20) as usize & 1;
        let data = seed >> 32;
        let threshold = THRESHOLD + CONTEXT_STRIDE * context as u64;
        match seed % 8 {
            0 | 1 => {
                plic.drive(source, true);
                account.on[source] = true;
            }
            2 => {
                plic.drive(source, false);
                account.on[source] = false;
            }
            3 => {
                plic.store(4 * source as u64, W, data).unwrap();
                account.priority[source] = data & 7;
            }
            4 => {
                let word = source / 32;
                let offset = ENABLE + ENABLE_STRIDE * context as u64 + 4 * word as u64;
                plic.store(offset, W, data).unwrap();
                let enabled = &mut account.enabled[context];
                for bit in 0..32 {
                    if (1..=70).contains(&(32 * word + bit)) {
                        enabled[32 * word + bit] = data >> bit & 1 != 0;
                    }
                }
                let read = plic.load(offset, W);
                assert_eq!(read, Ok(Account::word(enabled, word)), "round {round}");
            }
            5 => {
                plic.store(threshold, W, data & 0xFB).unwrap();
                account.threshold[context] = data & 3;
            }
            6 => {
                let best = account.best(context);
                let claimed = plic.load(threshold + CLAIM, W);
                assert_eq!(claimed, Ok(best as u64), "round {round}");
                if best != 0 {
                    account.waiting[best] = false;
                    account.taken[best] = true;
                    claims += 1;
                }
            }
            _ => {
                // The next source that was claimed, or if there is none any source.
                let next = (source..=70).find(|other| account.taken[*other]);
                let done = next.unwrap_or(source);
                plic.store(threshold + CLAIM, W, done as u64).unwrap();
                if account.taken[done] && account.enabled[context][done] {
                    account.taken[done] = false;
                    again += u32::from(account.on[done]);
                }
            }
        }
        for source in 1..=70 {
            account.waiting[source] |= account.on[source] && !account.taken[source];
        }
        for word in 0..3 {
            let wanted = Account::word(&account.waiting, word);
            let read = plic.load(PENDING + 4 * word as u64, W);
            assert_eq!(read, Ok(wanted), "round {round}, word {word}");
        }
        for context in 0..2 {
            let wanted = account.priority[account.best(context)] > account.threshold[context];
            assert_eq!(plic.notifies(context), wanted, "round {round}");
            notified += u32::from(wanted);
        }
    }
    assert!(
        claims > 1000 && again > 500 && notified > 10_000,
        "{claims}, {again}, {notified}"
    );
    assert_eq!(plic.off_map(), 0);
}

/// The FE310-G002's block (manual v1p7, chapter 10): 52 sources, one context, seven priorities.
#[test]
fn the_block_takes_the_shape_of_the_fe310() {
    let mut plic = Plic::new(Shape {
        sources: 52,
        contexts: 1,
        priority_bits: 3,
    });
    for (offset, wanted) in [
        (PRIORITY + 4 * 52, 7),
        (ENABLE, 0xFFFF_FFFE),
        (ENABLE + 4, 0x001F_FFFF),
        (THRESHOLD_0, 7),
    ] {
        plic.store(offset, W, u64::from(u32::MAX)).unwrap();
        assert_eq!(plic.load(offset, W), Ok(wanted), "{offset:#x}");
    }
    assert_eq!(plic.off_map(), 0);
    // Tables 25 and 30: nothing follows the last source, the second word, or the only context.
    let strays = [PRIORITY + 4 * 53, PENDING + 8, ENABLE + 8, CLAIM_1];
    for (count, offset) in (1..).zip(strays) {
        assert_eq!(plic.load(offset, W), Ok(0));
        assert_eq!(plic.off_map(), count, "{offset:#x}");
    }
}
