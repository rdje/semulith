//! The promises of the unit's contract, each with two checks. The first asks whether the step of a guest that shows the rule does what its record
//! says. The second puts there what a processor without the rule would have done, and that has to be refused.

use super::{judge, record, run, run_in, Habit, GUESTS};
use std::collections::BTreeSet;

/// A rule, the guest and the step that show it, what the step changes, and what it would be without the rule.
struct Shown {
    rule: &'static str,
    guest: &'static str,
    step: usize,
    of: &'static str,
    without: &'static str,
}

const SHOWN: &[Shown] = &[
    Shown {
        rule: "CONFIG",
        guest: "wrap",
        step: 1,
        of: "pc",
        without: "0xffff",
    },
    Shown {
        rule: "INSTRUCTIONS",
        guest: "sums",
        step: 3,
        of: "r16",
        without: "0x7f",
    },
    Shown {
        rule: "NAMES",
        guest: "logic",
        step: 14,
        of: "sreg",
        without: "0x35",
    },
    Shown {
        rule: "REGISTERS-ARE-DATA",
        guest: "inside",
        step: 2,
        of: "r5",
        without: "0x00",
    },
    Shown {
        rule: "OWN-ADDRESSES",
        guest: "inside",
        step: 6,
        of: "sreg",
        without: "0x00",
    },
    Shown {
        rule: "DEVICE-ADDRESSES",
        guest: "skips",
        step: 7,
        of: "data 0x003e",
        without: "0x00",
    },
    Shown {
        rule: "PAIRS",
        guest: "sums",
        step: 10,
        of: "r25",
        without: "0x7f",
    },
    Shown {
        rule: "BORROW",
        guest: "differences",
        step: 3,
        of: "sreg",
        without: "0x34",
    },
    Shown {
        rule: "HALF-CARRY",
        guest: "sums",
        step: 3,
        of: "sreg",
        without: "0x0c",
    },
    Shown {
        rule: "SIGN",
        guest: "differences",
        step: 8,
        of: "sreg",
        without: "0x28",
    },
    Shown {
        rule: "ZERO-OF-MANY",
        guest: "differences",
        step: 4,
        of: "sreg",
        without: "0x02",
    },
    Shown {
        rule: "LOGIC-FLAGS",
        guest: "logic",
        step: 6,
        of: "sreg",
        without: "0x29",
    },
    Shown {
        rule: "COUNTING-KEEPS-C",
        guest: "differences",
        step: 18,
        of: "sreg",
        without: "0x0c",
    },
    Shown {
        rule: "SHIFTS",
        guest: "shifts",
        step: 2,
        of: "sreg",
        without: "0x01",
    },
    Shown {
        rule: "PRODUCTS",
        guest: "products",
        step: 4,
        of: "sreg",
        without: "0x00",
    },
    Shown {
        rule: "FRACTIONS",
        guest: "products",
        step: 12,
        of: "r1",
        without: "0xa0",
    },
    Shown {
        rule: "T-CARRIES-A-BIT",
        guest: "moves",
        step: 9,
        of: "r17",
        without: "0x21",
    },
    Shown {
        rule: "POINTER-MOVES",
        guest: "memory",
        step: 6,
        of: "r18",
        without: "0x22",
    },
    Shown {
        rule: "POINTER-LOADS-ITSELF",
        guest: "own",
        step: 4,
        of: "r26",
        without: "0x5a",
    },
    Shown {
        rule: "STACK",
        guest: "stack",
        step: 3,
        of: "sp",
        without: "0x08ff",
    },
    Shown {
        rule: "RETURN-ADDRESS",
        guest: "stack",
        step: 7,
        of: "data 0x08fe",
        without: "0x01",
    },
    Shown {
        rule: "JUMPS",
        guest: "jumps",
        step: 1,
        of: "pc",
        without: "0x0002",
    },
    Shown {
        rule: "END-OF-PROGRAM",
        guest: "wrap",
        step: 2,
        of: "pc",
        without: "0x4000",
    },
    Shown {
        rule: "BRANCHES",
        guest: "branches",
        step: 37,
        of: "pc",
        without: "0x002b",
    },
    Shown {
        rule: "SKIPS",
        guest: "skips",
        step: 4,
        of: "pc",
        without: "0x0005",
    },
    Shown {
        rule: "PROGRAM-BYTES",
        guest: "tables",
        step: 5,
        of: "r17",
        without: "0x34",
    },
    Shown {
        rule: "WRITING-PROGRAMS",
        guest: "rewrite",
        step: 7,
        of: "program 0x0008",
        without: "0x4395",
    },
    Shown {
        rule: "ONE-BIT",
        guest: "bits",
        step: 2,
        of: "data 0x0032",
        without: "0x00",
    },
    Shown {
        rule: "RESET",
        guest: "inside",
        step: 10,
        of: "r20",
        without: "0x00",
    },
    Shown {
        rule: "RESET-REGISTERS",
        guest: "moves",
        step: 1,
        of: "r20",
        without: "0xff",
    },
    Shown {
        rule: "INTERRUPT",
        guest: "interrupts",
        step: 7,
        of: "sreg",
        without: "0x80",
    },
    Shown {
        rule: "MASK",
        guest: "interrupts",
        step: 9,
        of: "pc",
        without: "0x0004",
    },
    Shown {
        rule: "AFTER-SEI",
        guest: "interrupts",
        step: 6,
        of: "r17",
        without: "0x01",
    },
    Shown {
        rule: "AFTER-RETI",
        guest: "interrupts",
        step: 12,
        of: "r17",
        without: "0x02",
    },
    Shown {
        rule: "AFTER-A-STORE",
        guest: "interrupts",
        step: 29,
        of: "pc",
        without: "0x0118",
    },
    Shown {
        rule: "STATUS-NOT-SAVED",
        guest: "interrupts",
        step: 11,
        of: "sreg",
        without: "0x80",
    },
    Shown {
        rule: "SLEEP",
        guest: "asleep",
        step: 8,
        of: "data 0x08ff",
        without: "0x06",
    },
    Shown {
        rule: "SLEEP-MASKED",
        guest: "asleep",
        step: 16,
        of: "state",
        without: "runs",
    },
    Shown {
        rule: "WATCHDOG",
        guest: "asleep",
        step: 10,
        of: "watchdog",
        without: "0",
    },
    Shown {
        rule: "BREAKPOINT",
        guest: "asleep",
        step: 11,
        of: "state",
        without: "stopped",
    },
    Shown {
        rule: "NO-INSTRUCTION",
        guest: "nothing",
        step: 2,
        of: "pc",
        without: "0x0002",
    },
    Shown {
        rule: "CYCLES",
        guest: "memory",
        step: 3,
        of: "cycles",
        without: "1",
    },
    Shown {
        rule: "SKIP-TIME",
        guest: "skips",
        step: 4,
        of: "cycles",
        without: "2",
    },
    Shown {
        rule: "ENTRY-TIME",
        guest: "asleep",
        step: 8,
        of: "cycles",
        without: "4",
    },
    Shown {
        rule: "ACCESS-TIME",
        guest: "memory",
        step: 3,
        of: "access",
        without: "1",
    },
    Shown {
        rule: "FETCH",
        guest: "rewrite",
        step: 9,
        of: "r20",
        without: "0x00",
    },
    Shown {
        rule: "COMPARISON",
        guest: "moves",
        step: 3,
        of: "r1",
        without: "0x00",
    },
];

#[test]
fn every_rule_is_shown_by_a_step_and_refuses_the_opposite() {
    for shown in SHOWN {
        let (name, text, expected) = GUESTS
            .into_iter()
            .find(|(name, ..)| *name == shown.guest)
            .expect("a guest");
        let steps = record(expected);
        let step = &steps[shown.step - 1];
        let seen = run(text, shown.step).pop().expect("a step");
        let at = format!("{}, {name} step {}", shown.rule, shown.step);
        assert_eq!(judge(step, &seen), Ok(()), "{at}");
        let mut opposite = step.clone();
        let before = opposite
            .writes
            .insert(shown.of.into(), shown.without.into());
        assert_ne!(before.as_deref(), Some(shown.without), "{at}");
        assert!(
            judge(&opposite, &seen).is_err(),
            "{at}: the opposite passes"
        );
    }
}

/// What the processor expects of its surroundings, a guest, and surroundings that do not keep it.
const AROUND: [(&str, &str, Habit); 8] = [
    ("ENV-PROGRAM", "tables", Habit::TurnsWords),
    ("ENV-DATA", "memory", Habit::AnswersBeside),
    ("ENV-ORDER", "memory", Habit::StoresLate),
    ("ENV-BITS", "bits", Habit::WritesWholeRegisters),
    ("ENV-TAKEN", "interrupts", Habit::KeepsAsking),
    ("ENV-URGENT", "interrupts", Habit::TurnsPriorities),
    ("ENV-SLEEP", "asleep", Habit::StaysAwake),
    ("ENV-WRITING", "rewrite", Habit::KeepsItsProgram),
];

#[test]
fn a_guest_notices_surroundings_that_break_a_promise() {
    for (promise, guest, habit) in AROUND {
        let (_, text, expected) = GUESTS
            .into_iter()
            .find(|(name, ..)| *name == guest)
            .expect("a guest");
        let steps = record(expected);
        let holds = |habit| {
            let seen = run_in(text, steps.len(), habit);
            steps
                .iter()
                .zip(&seen)
                .all(|(s, seen)| judge(s, seen).is_ok())
        };
        assert!(holds(None), "{promise}: {guest}");
        assert!(!holds(Some(habit)), "{promise}: {guest} and {habit:?}");
    }
}

#[test]
fn every_promise_of_the_contract_has_its_two_checks() {
    let contract = include_str!("../../../../profiles/avre-plus-lab-v0/contract-obligations.sexp");
    let declared: BTreeSet<String> = contract
        .split("(required_checks \"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').expect("its end")].into())
        .collect();
    let rules = SHOWN.iter().map(|shown| shown.rule);
    let all: Vec<&str> = rules.chain(AROUND.map(|(promise, ..)| promise)).collect();
    let here: BTreeSet<String> = all
        .iter()
        .flat_map(|id| ["POS", "NEG"].map(|sign| format!("CHK-AVR-{id}-{sign}")))
        .collect();
    assert_eq!(declared, here);
    assert_eq!(here.len(), 2 * all.len(), "a promise stands there once");
}
