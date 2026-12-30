//! The guests of the unit `cortex-m0plus-lab-v0`. Each is a program with a record of what every step changes, worked out by hand from Arm's
//! manuals before the program ran. The processor has to do what the record says, and nothing else.

use crate::decode::{self, is_wide};
use crate::definition::PATTERNS;
use crate::testing::{Machine, Memory, M0P, RAM};
use crate::{asm, Step};
use semulith_core::env::{BoundaryError, Environment, Request, Response};
use std::collections::{BTreeMap, BTreeSet};

mod checks;

/// A guest: its name, its text and its record.
type Guest = (&'static str, &'static str, &'static str);

macro_rules! guests {
    ($($name:literal),+ $(,)?) => {
        [$((
            $name,
            include_str!(concat!("../../../profiles/cortex-m0plus-lab-v0/guests/", $name, ".s")),
            include_str!(concat!("../../../profiles/cortex-m0plus-lab-v0/guests/", $name, ".expected.sexp")),
        )),+]
    };
}

const GUESTS: [Guest; 16] = guests![
    "arith",
    "branches",
    "calls",
    "faults",
    "itself",
    "late",
    "lockup",
    "logic",
    "memory",
    "moves",
    "priorities",
    "protection",
    "returns",
    "rewrite",
    "system",
    "tick",
];

/// What a step changes: a register, a word of memory, or the cycles that it took.
type Written = BTreeMap<String, String>;

/// One step of a record.
#[derive(Clone)]
struct Expected {
    insn: String,
    writes: Written,
}

/// The value between two quotes that follows `head`.
fn quoted<'a>(text: &'a str, head: &str) -> &'a str {
    let at = text.find(head).expect("the field") + head.len();
    &text[at..at + text[at..].find('"').expect("its end")]
}

/// The steps of a record.
fn record(text: &str) -> Vec<Expected> {
    let mut steps = Vec::new();
    for part in text.split("(step (n ").skip(1) {
        let number = steps.len() + 1;
        assert!(
            part.starts_with(&format!("{number})")),
            "steps count from 1"
        );
        let mut writes = Written::new();
        for write in part.split("(write (reg \"").skip(1) {
            let (reg, rest) = write.split_once('"').expect("a name");
            let before = writes.insert(reg.into(), quoted(rest, "(value \"").into());
            assert!(before.is_none(), "step {number} names {reg} twice");
        }
        steps.push(Expected {
            insn: quoted(part, "(insn \"").into(),
            writes,
        });
    }
    assert!(!steps.is_empty(), "a record has steps");
    steps
}

/// A word as a record writes it.
fn hex(value: u32) -> String {
    format!("{value:#010x}")
}

/// Everything of a processor that a record can name, but for memory.
fn state(m: &Machine) -> Written {
    let cpu = &m.cpu;
    let [msp, psp] = cpu.stacks();
    let mut all: Written = (0..13).map(|n| (format!("r{n}"), hex(cpu.r(n)))).collect();
    let bits = |register: u32, mask: u32| (cpu.xpsr() & mask) >> register;
    all.extend([
        ("msp".into(), hex(msp)),
        ("psp".into(), hex(psp)),
        ("lr".into(), hex(cpu.r(14))),
        ("apsr".into(), hex(cpu.apsr())),
        ("ipsr".into(), bits(0, 0x3F).to_string()),
        ("thumb".into(), bits(24, 1 << 24).to_string()),
        ("primask".into(), u32::from(cpu.primask).to_string()),
        (
            "control".into(),
            (u32::from(cpu.spsel) << 1 | u32::from(cpu.npriv)).to_string(),
        ),
    ]);
    all
}

/// The words of the memory for data that are not zero.
fn words(m: &mut Machine) -> BTreeMap<u32, u32> {
    (RAM..RAM + 0x4000)
        .step_by(4)
        .map(|at| (at, m.memory.word(at)))
        .filter(|(_, word)| *word != 0)
        .collect()
}

/// What a step of the processor did.
struct Seen {
    what: Step,
    before: Written,
    after: Written,
    cycles: u32,
    /// The row of the instruction table for what stood at the address.
    row: usize,
}

/// What surroundings do that do not keep a promise of the contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Habit {
    /// A load gives its bytes in the other order.
    TurnsBytes,
    /// A store is done when the next one comes.
    StoresLate,
    /// Where nothing is, a load gives 0, and a store ends well.
    AnswersAnywhere,
    /// The vector table is not there yet when the processor leaves its reset.
    StartsEmpty,
    /// The line of interrupt 0 is high.
    HoldsLine,
    /// A cycle passes behind each step.
    TakesTime,
}

/// The memory of the tests, with a habit.
struct Around<'a> {
    memory: &'a mut Memory,
    habit: Option<Habit>,
    late: &'a mut Option<Request>,
}

impl Environment for Around<'_> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        match (self.habit, request) {
            (Some(Habit::TurnsBytes), Request::Load { width, .. }) => {
                let answer = self.memory.request(request)?;
                let Response::Load(data) = answer else {
                    return Ok(answer);
                };
                Ok(Response::Load(
                    data.swap_bytes() >> (64 - 8 * width.bytes()),
                ))
            }
            (Some(Habit::StoresLate), Request::Store { .. }) => {
                let before = self.late.replace(request);
                before.map_or(Ok(Response::StoreDone), |r| self.memory.request(r))
            }
            (Some(Habit::AnswersAnywhere), Request::Load { .. }) => {
                self.memory.request(request).or(Ok(Response::Load(0)))
            }
            (Some(Habit::AnswersAnywhere), Request::Store { .. }) => {
                self.memory.request(request).or(Ok(Response::StoreDone))
            }
            _ => self.memory.request(request),
        }
    }
}

/// Run `text` for `steps` steps.
fn run(text: &str, steps: usize) -> Vec<Seen> {
    run_in(text, steps, None)
}

/// The same in surroundings with a habit.
fn run_in(text: &str, steps: usize, habit: Option<Habit>) -> Vec<Seen> {
    let program = asm::assemble(0, text).expect("a guest");
    let mut m = Machine::with_image(M0P, &program.halfwords());
    assert_eq!(Some(m.cpu.pc()), program.value("start"), "where it begins");
    if habit == Some(Habit::StartsEmpty) {
        m.memory.set_word(0, 0);
        m.memory.set_word(4, 0);
        m.cpu.reset(&mut m.memory).expect("the contract");
    }
    m.cpu
        .drive(u32::from(habit == Some(Habit::HoldsLine)), false);
    let mut late = None;
    let mut before = state(&m);
    let mut memory = words(&mut m);
    let mut all = Vec::new();
    for _ in 0..steps {
        let at = m.cpu.pc();
        let [first, second] = [at, at.wrapping_add(2)].map(|at| m.memory.half(at));
        let next = at.wrapping_add(if is_wide(first) { 4 } else { 2 });
        let mut around = Around {
            memory: &mut m.memory,
            habit,
            late: &mut late,
        };
        let what = m.cpu.step(&mut around).expect("the contract");
        let cycles = m.cpu.cost();
        if habit == Some(Habit::TakesTime) {
            m.cpu.pass(1);
        }
        let (now, there) = (state(&m), words(&mut m));
        let mut after = now.clone();
        for addr in memory.keys().chain(there.keys()) {
            let word = |of: &BTreeMap<u32, u32>| hex(of.get(addr).copied().unwrap_or(0));
            before.insert(format!("mem {addr:#010x}"), word(&memory));
            after.insert(format!("mem {addr:#010x}"), word(&there));
        }
        before.insert("pc".into(), hex(next));
        after.insert("pc".into(), hex(m.cpu.pc()));
        let row = row(first, second);
        all.push(Seen {
            what,
            before: std::mem::replace(&mut before, now),
            after,
            cycles,
            row,
        });
        memory = there;
    }
    all
}

/// Whether a step did what its record says: every value that it names, and nothing that it does not name.
fn judge(step: &Expected, seen: &Seen) -> Result<(), String> {
    let names = PATTERNS.get(seen.row).map(|p| mnemonics(p.syntax));
    let word = first(&step.insn);
    if is_named(step) && !names.is_some_and(|names| names.iter().any(|name| name == word)) {
        return Err(format!(
            "{}: the processor read another instruction",
            step.insn
        ));
    }
    let mut after = seen.after.clone();
    match seen.what {
        Step::Instruction => {
            after.insert("cycles".into(), seen.cycles.to_string());
        }
        // The manuals give no time to an instruction that ends in a fault or a call. The record says it where it is known.
        Step::Exception(_) if step.writes.contains_key("cycles") => {
            after.insert("cycles".into(), seen.cycles.to_string());
        }
        Step::Exception(_) => {}
        Step::LockedUp => {
            after.insert("state".into(), "locked up".into());
        }
        Step::Asleep | Step::Halted(_) => return Err(format!("{:?}", seen.what)),
    }
    for name in after
        .keys()
        .chain(step.writes.keys())
        .collect::<BTreeSet<_>>()
    {
        let expected = step.writes.get(name).or(seen.before.get(name));
        if expected != after.get(name) {
            return Err(format!(
                "{}: {name} is {:?} and not {expected:?}",
                step.insn,
                after.get(name)
            ));
        }
    }
    Ok(())
}

/// The row of the instruction with these halfwords.
fn row(first: u32, second: u32) -> usize {
    usize::from(if is_wide(first) {
        decode::wide(first << 16 | second)
    } else {
        decode::table()[first as usize]
    })
}

/// Whether a step of a record is an instruction with a name: not an exception that begins by itself, nor a halfword without a meaning.
fn is_named(step: &Expected) -> bool {
    !matches!(first(&step.insn), "fetch" | "exception" | ".hword")
}

/// The first word of `text`.
fn first(text: &str) -> &str {
    text.split(' ').next().expect("a word")
}

/// Run these guests against their records. The answer is the rows of the instruction table that none of them runs to its end.
fn idle(guests: &[Guest]) -> Vec<&'static str> {
    let mut rows = BTreeSet::new();
    for (name, text, expected) in guests {
        let steps = record(expected);
        for (i, (step, seen)) in steps.iter().zip(run(text, steps.len())).enumerate() {
            if let Err(why) = judge(step, &seen) {
                panic!("{name}, step {}: {why}", i + 1);
            }
            let row = PATTERNS.get(seen.row).map_or("", |p| p.name);
            // A fault or a call is all that these do.
            let ends = matches!(row, "svc" | "bkpt" | "udf-1" | "udf-2");
            if is_named(step) && (ends || seen.what == Step::Instruction) {
                rows.insert(row);
            }
        }
    }
    let all = PATTERNS.iter().map(|p| p.name);
    all.filter(|name| !rows.contains(name)).collect()
}

#[test]
fn every_guest_does_what_its_record_says() {
    assert_eq!(idle(&GUESTS), [""; 0], "no guest runs these");
}

#[test]
fn an_instruction_that_no_guest_runs_is_named() {
    // This guest moves nothing with a sign, and its LDRB and BKPT end in a fault.
    let faults = GUESTS.iter().filter(|(name, ..)| *name == "faults");
    let idle = idle(&faults.copied().collect::<Vec<_>>());
    for (row, is_idle) in [
        ("sxtb", true),
        ("ldrb-immediate", true),
        ("bkpt", false),
        ("mov-immediate", false),
    ] {
        assert_eq!(idle.contains(&row), is_idle, "{row}");
    }
}

/// Another value of the same kind.
fn other(value: &str) -> String {
    match value.strip_prefix("0x") {
        Some(digits) => hex(u32::from_str_radix(digits, 16).expect("a word") ^ 0x10),
        None => format!("{value}1"),
    }
}

#[test]
fn a_record_with_a_wrong_or_a_missing_value_is_refused() {
    for (name, text, expected) in GUESTS {
        let steps = record(expected);
        for (i, (step, seen)) in steps.iter().zip(run(text, steps.len())).enumerate() {
            for (reg, value) in &step.writes {
                let mut wrong = step.clone();
                wrong.writes.insert(reg.clone(), other(value));
                let at = format!("{name}, step {}: {reg}", i + 1);
                assert!(judge(&wrong, &seen).is_err(), "{at}");
                // Without the value, the record says that nothing changes.
                wrong.writes.remove(reg);
                let free = reg == "cycles" && matches!(seen.what, Step::Exception(_));
                let same = seen.before.get(reg) == Some(value) || free;
                assert_eq!(judge(&wrong, &seen).is_ok(), same, "{at}");
            }
            // Nor may it name what the processor does not have.
            let mut more = step.clone();
            more.writes.insert("r15".into(), hex(0));
            assert!(judge(&more, &seen).is_err(), "{name}, step {}", i + 1);
            let mut another = step.clone();
            another.insn = format!("x{}", step.insn);
            assert!(judge(&another, &seen).is_err(), "{name}, step {}", i + 1);
        }
    }
}

#[test]
fn every_guest_runs_the_same_again() {
    for (name, text, expected) in GUESTS {
        let steps = record(expected).len();
        for (one, two) in run(text, steps).iter().zip(run(text, steps)) {
            assert_eq!((one.what, one.cycles), (two.what, two.cycles), "{name}");
            assert_eq!(one.after, two.after, "{name}");
        }
    }
}

/// The mnemonics that a row of the instruction table stands for.
fn mnemonics(syntax: &str) -> Vec<String> {
    let word = syntax.split(' ').next().expect("a word").to_lowercase();
    match word.as_str() {
        "bcond" => asm::CONDITIONS.iter().map(|c| format!("b{c}")).collect(),
        "cpsie/cpsid" => vec!["cpsie".into(), "cpsid".into()],
        _ => vec![word],
    }
}

/// Whether the scope of a profile has each name of the instruction table once, and counts them.
fn fits(profile: &str) -> bool {
    let from = profile.find("(scope ").expect("a scope");
    let scope = &profile[from..from + profile[from..].find("(decision ").expect("its end")];
    let mut declared: Vec<String> = scope
        .lines()
        .filter(|line| line.starts_with("    (") && !line.contains("(comment "))
        // Every second piece stands between two quotes.
        .flat_map(|line| line.split('"').skip(1).step_by(2))
        .map(String::from)
        .collect();
    declared.sort();
    let there: BTreeSet<String> = PATTERNS.iter().flat_map(|p| mnemonics(p.syntax)).collect();
    let counted = format!("(count_total {})", there.len());
    declared.iter().eq(&there) && scope.contains(&counted)
}

#[test]
fn the_scope_of_the_profile_is_the_instruction_table() {
    let profile = include_str!("../../../profiles/cortex-m0plus-lab-v0/profile.sexp");
    assert!(fits(profile));
    for (old, new) in [
        ("(moves \"mov\")", "(moves \"mov\") (moves \"mov\")"),
        ("(moves \"mov\")", ""),
        ("(moves \"mov\")", "(moves \"mov\") (moves \"movt\")"),
        ("(count_total 77)", "(count_total 78)"),
    ] {
        assert!(!fits(&profile.replace(old, new)), "{old}: {new}");
    }
}
