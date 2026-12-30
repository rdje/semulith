//! The guests of the unit `avre-plus-lab-v0`. Each is a program with a record of what every step changes, worked out by hand from Microchip's
//! manuals before the program ran. The processor has to do what the record says, and nothing else.

use crate::decode::{self, is_wide};
use crate::definition::{ALIASES, PATTERNS};
use crate::testing::OPTIONS;
use crate::{asm, Bus, Processor, Step};
use std::collections::{BTreeMap, BTreeSet};

mod checks;

/// A guest: its name, its text and its record.
type Guest = (&'static str, &'static str, &'static str);

macro_rules! guests {
    ($($name:literal),+ $(,)?) => {
        [$((
            $name,
            include_str!(concat!("../../../profiles/avre-plus-lab-v0/guests/", $name, ".s")),
            include_str!(concat!("../../../profiles/avre-plus-lab-v0/guests/", $name, ".expected.sexp")),
        )),+]
    };
}

const GUESTS: [Guest; 21] = guests![
    "asleep",
    "bits",
    "branches",
    "differences",
    "flags",
    "inside",
    "interrupts",
    "jumps",
    "logic",
    "memory",
    "moves",
    "nothing",
    "own",
    "products",
    "rewrite",
    "shifts",
    "skips",
    "stack",
    "sums",
    "tables",
    "wrap",
];

/// What a step changes: a register, a byte of the data, a word of the program, or the cycles that it took.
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

/// A byte as a record writes it, and a word.
fn hex(value: u8) -> String {
    format!("{value:#04x}")
}

fn hex_word(value: u16) -> String {
    format!("{value:#06x}")
}

/// What surroundings do that do not keep a promise of the contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Habit {
    /// LPM gets the other byte of the word.
    TurnsWords,
    /// A load gets the byte beside the one that it asks for.
    AnswersBeside,
    /// A store is done when the next one comes.
    StoresLate,
    /// SBI and CBI write all eight bits of the register.
    WritesWholeRegisters,
    /// An interrupt that has begun still asks.
    KeepsAsking,
    /// Of two interrupts, the one with the higher vector comes first.
    TurnsPriorities,
    /// SLEEP is refused.
    StaysAwake,
    /// SPM stores nothing.
    KeepsItsProgram,
}

/// The registers of the laboratory: the interrupts that ask, how many steps later the first one will, and two marks that a 1 clears.
const ASKS: u16 = 0x30;
const LATER: u16 = 0x31;
const MARKS: u16 = 0x32;

/// The laboratory around the processor.
struct Around {
    program: Vec<u16>,
    data: Vec<u8>,
    later: u8,
    watchdog: u32,
    /// The cycles that had passed before the first access to the data in this step.
    passed: u32,
    access: Option<u32>,
    habit: Option<Habit>,
    late: Option<(u16, u8)>,
}

impl Around {
    /// With this program from address 0 on.
    fn new(words: &[u16], habit: Option<Habit>) -> Self {
        let mut all = Self {
            program: vec![0; 1 << 14],
            data: vec![0; 0x900],
            later: 0,
            watchdog: 0,
            passed: 0,
            access: None,
            habit,
            late: None,
        };
        all.program[..words.len()].copy_from_slice(words);
        all.data[usize::from(MARKS)] = 0x81;
        all
    }

    fn has(&self, habit: Habit) -> bool {
        self.habit == Some(habit)
    }

    fn reached(&mut self) {
        self.access.get_or_insert(self.passed + 1);
    }

    fn put(&mut self, address: u16, value: u8) {
        match address {
            LATER => self.later = value + 1,
            MARKS => self.data[usize::from(MARKS)] &= !value,
            _ => self.data[usize::from(address)] = value,
        }
    }

    /// A step has ended. The answer is the cycle of its first access to the data.
    fn end(&mut self) -> Option<u32> {
        if self.later > 0 {
            self.later -= 1;
            if self.later == 0 {
                self.data[usize::from(ASKS)] |= 1 << 1;
            }
        }
        self.passed = 0;
        self.access.take()
    }
}

impl Bus for Around {
    fn fetch(&mut self, word: u16) -> u16 {
        self.program[usize::from(word)]
    }

    fn pass(&mut self, cycles: u32) {
        self.passed += cycles;
    }

    fn load(&mut self, address: u16) -> u8 {
        self.reached();
        self.data[usize::from(address ^ u16::from(self.has(Habit::AnswersBeside)))]
    }

    fn store(&mut self, address: u16, value: u8) {
        self.reached();
        let now = if self.has(Habit::StoresLate) {
            self.late.replace((address, value))
        } else {
            Some((address, value))
        };
        if let Some((address, value)) = now {
            self.put(address, value);
        }
    }

    fn set_bit(&mut self, address: u16, bit: u8, value: bool) {
        self.reached();
        let (one, old) = (1 << bit, self.data[usize::from(address)]);
        let whole = address != MARKS || self.has(Habit::WritesWholeRegisters);
        let kept = if whole { old & !one } else { 0 };
        self.put(address, kept | u8::from(value) << bit);
    }

    fn program(&mut self, address: u16) -> u8 {
        let other = usize::from(self.has(Habit::TurnsWords));
        self.fetch(address >> 1).to_le_bytes()[usize::from(address & 1) ^ other]
    }

    fn store_program(&mut self, address: u16, value: u16) -> u32 {
        if !self.has(Habit::KeepsItsProgram) {
            self.program[usize::from(address >> 1)] = value;
        }
        3
    }

    fn interrupt(&mut self) -> Option<u16> {
        let asks = self.data[usize::from(ASKS)];
        let first = if self.has(Habit::TurnsPriorities) {
            asks.checked_ilog2()?
        } else {
            (1..8).find(|n| asks >> n & 1 != 0)?
        };
        if !self.has(Habit::KeepsAsking) {
            self.data[usize::from(ASKS)] = asks & !(1 << first);
        }
        Some(2 * first as u16)
    }

    fn sleep(&mut self) -> bool {
        !self.has(Habit::StaysAwake)
    }

    fn watchdog_reset(&mut self) {
        self.watchdog += 1;
    }
}

/// Everything that a record can name, but for what only a step has. Of the data, the bytes that are not zero.
fn state(cpu: &Processor, around: &Around) -> Written {
    let registers = cpu.registers().iter().enumerate();
    let mut all: Written = registers.map(|(n, r)| (format!("r{n}"), hex(*r))).collect();
    let stands = if cpu.is_asleep() { "asleep" } else { "runs" };
    all.extend([
        ("sp".into(), hex_word(cpu.sp())),
        ("sreg".into(), hex(cpu.sreg())),
        ("state".into(), stands.into()),
        ("undefined".into(), cpu.undefined_results().to_string()),
        ("watchdog".into(), around.watchdog.to_string()),
    ]);
    let data = around
        .data
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte != 0);
    all.extend(data.map(|(at, byte)| (format!("data {at:#06x}"), hex(*byte))));
    all
}

/// What a step of the processor did.
struct Seen {
    what: Step,
    before: Written,
    after: Written,
    /// The row of the instruction table for what stood at the address.
    row: usize,
}

/// Run `text` for `steps` steps.
fn run(text: &str, steps: usize) -> Vec<Seen> {
    run_in(text, steps, None)
}

/// The same in surroundings with a habit.
fn run_in(text: &str, steps: usize, habit: Option<Habit>) -> Vec<Seen> {
    let words = asm::assemble(0, text).expect("a guest").halfwords();
    let mut around = Around::new(&words, habit);
    let mut cpu = Processor::new(OPTIONS);
    let mut before = state(&cpu, &around);
    let mut all = Vec::new();
    for _ in 0..steps {
        let (at, program) = (cpu.pc(), around.program.clone());
        let word = program[usize::from(at)];
        let size = if is_wide(decode::table(), word) { 2 } else { 1 };
        let what = cpu.step(&mut around);
        let access = around.end();
        let now = state(&cpu, &around);
        let mut after = now.clone();
        // An instruction goes on behind itself, and everything else stays where it is.
        let next = if what == Step::Instruction {
            at + size
        } else {
            at
        };
        before.insert("pc".into(), hex_word(next));
        after.insert("pc".into(), hex_word(cpu.pc()));
        after.insert("cycles".into(), cpu.cost().to_string());
        after.extend(access.map(|n| ("access".into(), n.to_string())));
        if let Step::Reserved(_) = what {
            after.insert("state".into(), NO_INSTRUCTION.into());
        }
        let words = program.iter().zip(&around.program).enumerate();
        for (at, (old, new)) in words.filter(|(_, (old, new))| old != new) {
            before.insert(format!("program {at:#06x}"), hex_word(*old));
            after.insert(format!("program {at:#06x}"), hex_word(*new));
        }
        all.push(Seen {
            what,
            before: std::mem::replace(&mut before, now),
            after,
            row: usize::from(decode::table()[usize::from(word)]),
        });
    }
    all
}

/// What a record says of a processor that met a word without a meaning.
const NO_INSTRUCTION: &str = "stands before a word that is no instruction";

/// Whether a step did what its record says: every value that it names, and nothing that it does not name.
fn judge(step: &Expected, seen: &Seen) -> Result<(), String> {
    let word = first(&step.insn);
    let fits = match seen.what {
        Step::Instruction => mnemonics(seen.row).contains(word),
        Step::Interrupt(vector) => step.insn == format!("interrupt {}", vector / 2),
        Step::Asleep => word == "asleep",
        Step::Reserved(_) => word == ".word",
        Step::Stopped => false,
    };
    if !fits {
        return Err(format!("{}: the processor did {:?}", step.insn, seen.what));
    }
    let zero = hex(0);
    let of = |all: &Written, name: &String| {
        let there = all.get(name).cloned();
        there.or(name.starts_with("data ").then(|| zero.clone()))
    };
    let names = seen.before.keys().chain(seen.after.keys());
    for name in names.chain(step.writes.keys()).collect::<BTreeSet<_>>() {
        let expected = step.writes.get(name).cloned();
        let expected = expected.or_else(|| of(&seen.before, name));
        let after = of(&seen.after, name);
        if expected != after {
            return Err(format!(
                "{}: {name} is {after:?} and not {expected:?}",
                step.insn
            ));
        }
    }
    Ok(())
}

/// The first word of `text`.
fn first(text: &str) -> &str {
    text.split(' ').next().expect("a word")
}

/// The names that a program can write for a row of the instruction table: its own, and those that the manual gives to some of its forms.
fn mnemonics(row: usize) -> BTreeSet<String> {
    let Some(row) = PATTERNS.get(row) else {
        return BTreeSet::new();
    };
    let own = first(row.syntax);
    let others = ALIASES.iter().filter(|alias| first(alias.is) == own);
    let all = others.map(|alias| first(alias.syntax)).chain([own]);
    all.map(str::to_lowercase).collect()
}

/// Run these guests against their records. The answer is the rows of the instruction table that none of them runs, and the names that none has.
fn idle(guests: &[Guest]) -> BTreeSet<String> {
    let mut idle: BTreeSet<String> = (0..PATTERNS.len()).flat_map(mnemonics).collect();
    idle.extend(PATTERNS.iter().map(|p| format!("the row {}", p.name)));
    for (name, text, expected) in guests {
        let steps = record(expected);
        for (i, (step, seen)) in steps.iter().zip(run(text, steps.len())).enumerate() {
            if let Err(why) = judge(step, &seen) {
                panic!("{name}, step {}: {why}", i + 1);
            }
            if seen.what == Step::Instruction {
                idle.remove(&format!("the row {}", PATTERNS[seen.row].name));
                idle.remove(first(&step.insn));
            }
        }
    }
    idle
}

#[test]
fn every_guest_does_what_its_record_says() {
    assert_eq!(idle(&GUESTS), BTreeSet::new(), "no guest runs these");
}

#[test]
fn an_instruction_that_no_guest_runs_is_named() {
    // This guest stands before a word that is no instruction, and runs one that is.
    let nothing = GUESTS.iter().filter(|(name, ..)| *name == "nothing");
    let idle = idle(&nothing.copied().collect::<Vec<_>>());
    assert_eq!(idle.len(), 111 + 86 - 2);
    for name in ["inc", "the row inc"] {
        assert!(!idle.contains(name), "{name}");
    }
}

/// Another value of the same kind.
fn other(value: &str) -> String {
    match value.strip_prefix("0x") {
        Some(digits) => {
            let number = u32::from_str_radix(digits, 16).expect("a number") ^ 0x10;
            format!("{number:#0width$x}", width = value.len())
        }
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
                let nothing = reg.starts_with("data ") && value == "0x00";
                let before = seen.before.get(reg);
                let same = before == Some(value) || before.is_none() && nothing;
                assert_eq!(judge(&wrong, &seen).is_ok(), same, "{at}");
            }
            // Nor may it name what the processor does not have.
            let mut more = step.clone();
            more.writes.insert("r32".into(), hex(0));
            assert!(judge(&more, &seen).is_err(), "{name}, step {}", i + 1);
            let mut another = step.clone();
            another.insn = format!("x{}", step.insn);
            assert!(judge(&another, &seen).is_err(), "{name}, step {}", i + 1);
        }
    }
}

#[test]
fn an_interrupt_with_another_number_is_refused() {
    let (_, text, expected) = GUESTS[6];
    let steps = record(expected);
    let at = steps.iter().position(|s| s.insn == "interrupt 1");
    let at = at.expect("an interrupt");
    let seen = run(text, at + 1).pop().expect("a step");
    let mut step = steps[at].clone();
    assert_eq!(judge(&step, &seen), Ok(()));
    step.insn = "interrupt 2".into();
    assert!(judge(&step, &seen).is_err());
}

#[test]
fn every_guest_runs_the_same_again() {
    for (name, text, expected) in GUESTS {
        let steps = record(expected).len();
        for (one, two) in run(text, steps).iter().zip(run(text, steps)) {
            assert_eq!(one.what, two.what, "{name}");
            assert_eq!(one.after, two.after, "{name}");
        }
    }
}

/// Whether the scope of a profile has each name of the instructions once, and counts them.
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
    let there: BTreeSet<String> = (0..PATTERNS.len()).flat_map(mnemonics).collect();
    let counted = format!("(count_total {})", there.len());
    declared.iter().eq(&there) && scope.contains(&counted)
}

#[test]
fn the_scope_of_the_profile_is_the_instruction_table() {
    let profile = include_str!("../../../profiles/avre-plus-lab-v0/profile.sexp");
    assert!(fits(profile));
    for (old, new) in [
        ("(moves \"mov\")", "(moves \"mov\") (moves \"mov\")"),
        ("(moves \"mov\")", ""),
        ("(moves \"mov\")", "(moves \"mov\") (moves \"elpm\")"),
        ("(count_total 111)", "(count_total 112)"),
    ] {
        assert!(!fits(&profile.replace(old, new)), "{old}: {new}");
    }
}
