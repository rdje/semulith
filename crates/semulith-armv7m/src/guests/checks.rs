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
        guest: "itself",
        step: 16,
        of: "r1",
        without: "0xffffffff",
    },
    Shown {
        rule: "INSTRUCTIONS",
        guest: "arith",
        step: 3,
        of: "r2",
        without: "0x7fffffff",
    },
    Shown {
        rule: "STACKS",
        guest: "system",
        step: 66,
        of: "r4",
        without: "0x20004000",
    },
    Shown {
        rule: "STACK-ALIGNED",
        guest: "system",
        step: 3,
        of: "psp",
        without: "0x20001007",
    },
    Shown {
        rule: "RESET",
        guest: "system",
        step: 1,
        of: "r1",
        without: "0x00000000",
    },
    Shown {
        rule: "RESET-UNKNOWN",
        guest: "escalation",
        step: 2,
        of: "mem 0x20003ff4",
        without: "0x00000000",
    },
    Shown {
        rule: "PC-READS",
        guest: "arith",
        step: 47,
        of: "r6",
        without: "0x000001b4",
    },
    Shown {
        rule: "THUMB",
        guest: "faults",
        step: 134,
        of: "lr",
        without: "0xffffffff",
    },
    Shown {
        rule: "PRIVILEGE",
        guest: "system",
        step: 76,
        of: "r1",
        without: "0x20004000",
    },
    Shown {
        rule: "LOGIC-FLAGS",
        guest: "arith",
        step: 5,
        of: "apsr",
        without: "0x00000000",
    },
    Shown {
        rule: "BORROW",
        guest: "arith",
        step: 9,
        of: "apsr",
        without: "0x00000000",
    },
    Shown {
        rule: "SHIFT-BY-REGISTER",
        guest: "logic",
        step: 19,
        of: "r4",
        without: "0xfffffffe",
    },
    Shown {
        rule: "CONSTANTS",
        guest: "moves",
        step: 6,
        of: "apsr",
        without: "0x80000000",
    },
    Shown {
        rule: "SATURATION",
        guest: "saturate",
        step: 6,
        of: "apsr",
        without: "0x00000000",
    },
    Shown {
        rule: "GE-FLAGS",
        guest: "parallel",
        step: 41,
        of: "r4",
        without: "0x01ff0180",
    },
    Shown {
        rule: "DIVISION",
        guest: "products",
        step: 15,
        of: "r4",
        without: "0xfffffff1",
    },
    Shown {
        rule: "CONDITIONS",
        guest: "branches",
        step: 4,
        of: "pc",
        without: "0x00000108",
    },
    Shown {
        rule: "BLOCKS",
        guest: "blocks",
        step: 48,
        of: "r7",
        without: "0x00000022",
    },
    Shown {
        rule: "BLOCK-FLAGS",
        guest: "blocks",
        step: 73,
        of: "apsr",
        without: "0x60000000",
    },
    Shown {
        rule: "BLOCK-SAVED",
        guest: "calls",
        step: 41,
        of: "mem 0x20000ffc",
        without: "0x01000000",
    },
    Shown {
        rule: "ENDIAN",
        guest: "memory",
        step: 14,
        of: "r3",
        without: "0x0000bbbb",
    },
    Shown {
        rule: "UNALIGNED",
        guest: "addressing",
        step: 58,
        of: "r3",
        without: "0xaabb99aa",
    },
    Shown {
        rule: "ALIGNED",
        guest: "faults",
        step: 42,
        of: "lr",
        without: "0xffffffff",
    },
    Shown {
        rule: "BASE-MOVES",
        guest: "addressing",
        step: 7,
        of: "mem 0x20000104",
        without: "0x00000000",
    },
    Shown {
        rule: "LIST-ORDER",
        guest: "memory",
        step: 25,
        of: "mem 0x20003fec",
        without: "0x0000004d",
    },
    Shown {
        rule: "LIST-BASE",
        guest: "memory",
        step: 30,
        of: "r0",
        without: "0x20000010",
    },
    Shown {
        rule: "STM-BASE",
        guest: "memory",
        step: 32,
        of: "mem 0x20000014",
        without: "0x20000018",
    },
    Shown {
        rule: "LOAD-PC",
        guest: "branches",
        step: 82,
        of: "pc",
        without: "0x00000001",
    },
    Shown {
        rule: "LINK",
        guest: "branches",
        step: 77,
        of: "lr",
        without: "0x00000000",
    },
    Shown {
        rule: "EXCLUSIVE",
        guest: "lists",
        step: 28,
        of: "r5",
        without: "0x00000000",
    },
    Shown {
        rule: "EXCLUSIVE-SIZE",
        guest: "lists",
        step: 30,
        of: "r5",
        without: "0x00000001",
    },
    Shown {
        rule: "UNDEFINED",
        guest: "faults",
        step: 49,
        of: "lr",
        without: "0xffffffff",
    },
    Shown {
        rule: "UNPREDICTABLE",
        guest: "faults",
        step: 12,
        of: "lr",
        without: "0xffffffff",
    },
    Shown {
        rule: "HINTS",
        guest: "system",
        step: 44,
        of: "cycles",
        without: "0",
    },
    Shown {
        rule: "NO-COPROCESSOR",
        guest: "faults",
        step: 57,
        of: "r4",
        without: "0x00010000",
    },
    Shown {
        rule: "BREAKPOINT",
        guest: "escalation",
        step: 13,
        of: "r5",
        without: "0x40000000",
    },
    Shown {
        rule: "PRIORITY",
        guest: "priorities",
        step: 18,
        of: "ipsr",
        without: "16",
    },
    Shown {
        rule: "PRIORITY-BITS",
        guest: "itself",
        step: 19,
        of: "r1",
        without: "0xffffffff",
    },
    Shown {
        rule: "PREEMPTION",
        guest: "priorities",
        step: 24,
        of: "lr",
        without: "0xfffffff9",
    },
    Shown {
        rule: "GROUPS",
        guest: "groups",
        step: 22,
        of: "r7",
        without: "0x00000000",
    },
    Shown {
        rule: "MASK",
        guest: "tick",
        step: 18,
        of: "mem 0x20003ff8",
        without: "0x0000012e",
    },
    Shown {
        rule: "BASEPRI",
        guest: "system",
        step: 21,
        of: "basepri",
        without: "0x40",
    },
    Shown {
        rule: "FRAME",
        guest: "calls",
        step: 5,
        of: "mem 0x20003ff8",
        without: "0x00000108",
    },
    Shown {
        rule: "FRAME-ALIGNED",
        guest: "calls",
        step: 15,
        of: "mem 0x20003ff4",
        without: "0x01000000",
    },
    Shown {
        rule: "RETURN-CODES",
        guest: "calls",
        step: 28,
        of: "lr",
        without: "0xfffffff9",
    },
    Shown {
        rule: "ENTRY-KEEPS",
        guest: "tick",
        step: 19,
        of: "r3",
        without: "0x00000000",
    },
    Shown {
        rule: "TAIL-CHAIN",
        guest: "priorities",
        step: 20,
        of: "cycles",
        without: "24",
    },
    Shown {
        rule: "NO-LATE-ARRIVAL",
        guest: "late",
        step: 28,
        of: "lr",
        without: "0xfffffff9",
    },
    Shown {
        rule: "WHOLE-INSTRUCTIONS",
        guest: "late",
        step: 9,
        of: "mem 0x20003fec",
        without: "0x0000010e",
    },
    Shown {
        rule: "FAULT-KINDS",
        guest: "faults",
        step: 23,
        of: "r4",
        without: "0x00000100",
    },
    Shown {
        rule: "FAULT-WHOLE",
        guest: "faults",
        step: 20,
        of: "mem 0x20003ff8",
        without: "0x00000114",
    },
    Shown {
        rule: "ESCALATION",
        guest: "escalation",
        step: 4,
        of: "r5",
        without: "0x00000000",
    },
    Shown {
        rule: "PRECISE",
        guest: "faults",
        step: 21,
        of: "r7",
        without: "0x00000000",
    },
    Shown {
        rule: "LOCKUP",
        guest: "lockup",
        step: 2,
        of: "pc",
        without: "0x000000c4",
    },
    Shown {
        rule: "RETURN-VALUE",
        guest: "returns",
        step: 4,
        of: "lr",
        without: "0xfffffff9",
    },
    Shown {
        rule: "SLEEP",
        guest: "system",
        step: 33,
        of: "r3",
        without: "0xe000e200",
    },
    Shown {
        rule: "EVENTS",
        guest: "system",
        step: 40,
        of: "cycles",
        without: "0",
    },
    Shown {
        rule: "PRIVATE-BUS",
        guest: "protection",
        step: 40,
        of: "ipsr",
        without: "4",
    },
    Shown {
        rule: "REGIONS",
        guest: "protection",
        step: 23,
        of: "ipsr",
        without: "0",
    },
    Shown {
        rule: "SUBREGIONS",
        guest: "protection",
        step: 22,
        of: "r1",
        without: "0x00000001",
    },
    Shown {
        rule: "NO-EXECUTION",
        guest: "protection",
        step: 57,
        of: "ipsr",
        without: "3",
    },
    Shown {
        rule: "TIMER",
        guest: "tick",
        step: 19,
        of: "r3",
        without: "0x00000018",
    },
    Shown {
        rule: "TIMER-FLAG",
        guest: "tick",
        step: 16,
        of: "r3",
        without: "0x00010007",
    },
    Shown {
        rule: "NO-TRACE",
        guest: "itself",
        step: 27,
        of: "r1",
        without: "0x40000000",
    },
    Shown {
        rule: "FLOAT-CLOSED",
        guest: "float-frames",
        step: 3,
        of: "r1",
        without: "0x00010000",
    },
    Shown {
        rule: "FLOAT-CONTEXT",
        guest: "float-frames",
        step: 12,
        of: "lr",
        without: "0xfffffff9",
    },
    Shown {
        rule: "FLOAT-WAITS",
        guest: "float-frames",
        step: 16,
        of: "mem 0x20003fb8",
        without: "0x40400000",
    },
    Shown {
        rule: "FLOAT-KEEPS",
        guest: "float-frames",
        step: 16,
        of: "cycles",
        without: "1",
    },
    Shown {
        rule: "FLOAT-ROUND",
        guest: "float",
        step: 84,
        of: "s26",
        without: "0x3eaaaaab",
    },
    Shown {
        rule: "FLOAT-FUSED",
        guest: "float",
        step: 35,
        of: "s8",
        without: "0x00000000",
    },
    Shown {
        rule: "FLOAT-FLAGS",
        guest: "float",
        step: 89,
        of: "fpscr",
        without: "0x00000001",
    },
    Shown {
        rule: "FLOAT-COMPARE",
        guest: "float",
        step: 44,
        of: "fpscr",
        without: "0x80000010",
    },
    Shown {
        rule: "FLOAT-CONVERT",
        guest: "float",
        step: 50,
        of: "s11",
        without: "0x00000003",
    },
    Shown {
        rule: "CYCLES",
        guest: "float",
        step: 16,
        of: "cycles",
        without: "1",
    },
    Shown {
        rule: "REFILL",
        guest: "branches",
        step: 4,
        of: "cycles",
        without: "4",
    },
    Shown {
        rule: "DIVIDE-TIME",
        guest: "tick",
        step: 11,
        of: "cycles",
        without: "2",
    },
    Shown {
        rule: "ENTRY-TIME",
        guest: "tick",
        step: 18,
        of: "cycles",
        without: "15",
    },
    Shown {
        rule: "RETURN-TIME",
        guest: "float-frames",
        step: 18,
        of: "cycles",
        without: "12",
    },
    Shown {
        rule: "SAVE-TIME",
        guest: "float-frames",
        step: 23,
        of: "cycles",
        without: "1",
    },
    Shown {
        rule: "FETCH",
        guest: "rewrite",
        step: 15,
        of: "r0",
        without: "0x00000001",
    },
    Shown {
        rule: "BUS",
        guest: "faults",
        step: 20,
        of: "lr",
        without: "0xffffffff",
    },
    Shown {
        rule: "COMPARISON",
        guest: "moves",
        step: 3,
        of: "r8",
        without: "0x00000000",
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
const AROUND: [(&str, &str, Habit); 6] = [
    ("ENV-DATA", "memory", Habit::TurnsBytes),
    ("ENV-ORDER", "rewrite", Habit::StoresLate),
    ("ENV-REFUSAL", "faults", Habit::AnswersAnywhere),
    ("ENV-RESET", "moves", Habit::StartsEmpty),
    ("ENV-LINES", "priorities", Habit::HoldsLine),
    ("ENV-TIME", "tick", Habit::TakesTime),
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
    let contract = include_str!("../../../../profiles/cortex-m4-lab-v0/contract-obligations.sexp");
    let declared: BTreeSet<String> = contract
        .split("(required_checks \"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').expect("its end")].into())
        .collect();
    let rules = SHOWN.iter().map(|shown| shown.rule);
    let all: Vec<&str> = rules.chain(AROUND.map(|(promise, ..)| promise)).collect();
    let here: BTreeSet<String> = all
        .iter()
        .flat_map(|id| ["POS", "NEG"].map(|sign| format!("CHK-M4-{id}-{sign}")))
        .collect();
    assert_eq!(declared, here);
    assert_eq!(here.len(), 2 * all.len(), "a promise stands there once");
}
