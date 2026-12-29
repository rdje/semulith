//! The text's example, random programs on both, and designs that are not this timer.
use super::*;
use crate::standin::{self, Design, Reaction};
use crate::tests::{serves, Direct};
use crate::{Port, Repeated};

const CLOCK: Clock = match Clock::new(16_000_000) {
    Some(clock) => clock,
    None => unreachable!(),
};

/// The timer of the stand-in, without a process.
fn timer() -> Direct {
    serves(standin::designs())
}

fn runs(link: Direct, steps: &[Step]) -> Result<Compared, Unequal> {
    let simulator = Simulator::open(link, "timer")?;
    compare(simulator, CLOCK, steps).map(|(seen, _)| seen)
}

/// The rows of the example in the book: the inputs at an edge, the outputs behind it, and what the registers hold then.
fn rows() -> Vec<Vec<u32>> {
    let text = include_str!("../../../../docs/book/src/plan/cosimulation.md");
    let begins = |row: &&str| row.starts_with("| ") && row.as_bytes()[2].is_ascii_digit();
    let table = text.split("### A worked example").nth(1).unwrap();
    let numbers = |row: &str| {
        let words = row.split_whitespace().filter(|word| *word != "|");
        let number = |word: &str| match word {
            "ffffffff" => u32::MAX,
            word => word.parse().unwrap(),
        };
        words.map(number).collect()
    };
    table.lines().filter(begins).map(numbers).collect()
}

#[test]
fn the_example_of_the_text() {
    let rows = rows();
    assert_eq!(rows.len(), 19);
    let simulator = Simulator::open(timer(), "timer").unwrap();
    let names = [
        ("rst_n", 1),
        ("req", 1),
        ("we", 1),
        ("addr", 2),
        ("wdata", 32),
    ];
    let first = names.map(|(name, width)| (name, Value::of(width, 0).unwrap()));
    let mut pins = Clocked::new(simulator, CLOCK, "clk", &first).unwrap();
    let mut model = Timer::default();
    let mut before: Option<Vec<u32>> = None;
    for row in &rows {
        for ((name, width), number) in names.into_iter().zip(&row[1..]) {
            let value = Value::of(width, u128::from(*number)).unwrap();
            pins.drive(name, value).unwrap();
        }
        pins.edge().unwrap();
        if let Some(before) = &before {
            let outputs = ["ready", "rdata", "irq"].map(|name| pins.number(name).unwrap());
            assert_eq!(
                outputs[..],
                [6, 7, 8].map(|at| u128::from(before[at])),
                "{before:?}"
            );
        }
        let is_taken = row[2] == 1 && before.as_ref().is_some_and(|before| before[6] == 0);
        let register = Register::ALL[row[4] as usize];
        let answer = match (row[1], is_taken, row[3]) {
            (0, ..) => {
                model = Timer::default();
                0
            }
            (_, true, 0) => model.read(register),
            (_, true, _) => {
                model.write(register, row[5]);
                0
            }
            _ => {
                model.pass(1);
                0
            }
        };
        let (en, ie, hit) = (model.counts, model.interrupts, model.has_hit);
        assert_eq!(answer, row[7], "{row:?}");
        assert_eq!(u32::from(model.line()), row[8], "{row:?}");
        assert_eq!([model.count, model.compare], row[9..11], "{row:?}");
        assert_eq!([en, ie, hit].map(u32::from), row[11..14], "{row:?}");
        before = Some(row.clone());
    }
    let seen = Compared {
        edges: 19,
        reads: 2,
        rises: 2,
    };
    assert_eq!(runs(timer(), &EXAMPLE), Ok(seen));
}

#[test]
fn a_short_program_and_its_count() {
    let program = [
        Step::Write(Register::Control, 2),
        Step::Reset(3),
        Step::Wait(4),
        Step::Cut(Register::Control, 1),
        Step::Read(Register::Control),
        Step::Read(Register::Count),
    ];
    let seen = Compared {
        edges: 18,
        reads: 2,
        rises: 0,
    };
    assert_eq!(runs(timer(), &program), Ok(seen));
}

/// No register has a value before an edge with a reset, however many edges come without one.
#[test]
fn nothing_is_known_without_a_reset() {
    for reset in [false, true] {
        let simulator = Simulator::open(timer(), "timer").unwrap();
        let first = [
            ("rst_n", 1),
            ("req", 1),
            ("we", 1),
            ("addr", 2),
            ("wdata", 32),
        ];
        let mut first = first.map(|(name, width)| (name, Value::of(width, 0).unwrap()));
        first[0].1 = Value::bit(!reset);
        let mut pins = Clocked::new(simulator, CLOCK, "clk", &first).unwrap();
        for edge in 1..=3 {
            pins.edge().unwrap();
            let is_known = ["ready", "rdata", "irq"].map(|name| pins.number(name).is_ok());
            assert_eq!(is_known, [reset && edge > 1; 3], "edge {edge}");
        }
    }
}

/// What a random program has met, told by the model.
#[derive(Default)]
struct Met {
    clears_at_a_match: u32,
    compares_at_a_match: u32,
    stops_at_a_match: u32,
    enables_at_a_match: u32,
    written_to_its_value: u32,
    ends: u32,
    resets_while_it_counts: u32,
    hits_without_the_line: u32,
}

fn meets(steps: &[Step]) -> Met {
    let (mut met, mut it) = (Met::default(), Timer::default());
    let to = |number: &mut u32, is_so: bool| *number += u32::from(is_so);
    for step in steps {
        let is_due = it.counts && it.count.wrapping_add(1) == it.compare;
        let end = it.counts && it.count > u32::MAX - 3;
        match *step {
            Step::Wait(edges) => {
                to(&mut met.ends, end);
                it.pass(edges.into());
            }
            Step::Reset(_) | Step::Cut(..) => {
                to(&mut met.resets_while_it_counts, it.counts);
                it = Timer::default();
            }
            Step::Read(register) => {
                it.read(register);
                it.pass(1);
            }
            Step::Write(register, data) => {
                match register {
                    Register::Status => to(&mut met.clears_at_a_match, is_due && data & 1 == 1),
                    Register::Compare => to(&mut met.compares_at_a_match, is_due),
                    Register::Control => {
                        to(&mut met.stops_at_a_match, is_due && data & 1 == 0);
                        to(
                            &mut met.enables_at_a_match,
                            is_due && data & 2 != 0 && !it.interrupts,
                        );
                    }
                    Register::Count => to(
                        &mut met.written_to_its_value,
                        it.counts && data == it.compare,
                    ),
                }
                it.write(register, data);
                it.pass(1);
            }
        }
        to(&mut met.hits_without_the_line, it.has_hit && !it.interrupts);
    }
    met
}

#[test]
fn random_programs_and_the_same_again() {
    let program = random(1, 20_000);
    let met = meets(&program);
    let each = [
        met.clears_at_a_match,
        met.compares_at_a_match,
        met.stops_at_a_match,
        met.enables_at_a_match,
        met.written_to_its_value,
        met.ends,
        met.resets_while_it_counts,
        met.hits_without_the_line,
    ];
    assert!(each.iter().all(|times| *times >= 10), "{each:?}");
    let simulator = Simulator::open(Repeated::first(timer()), "timer").unwrap();
    let (seen, link) = compare(simulator, CLOCK, &program).unwrap();
    assert!(
        seen.edges > 40_000 && seen.reads > 4_000 && seen.rises > 300,
        "{seen:?}"
    );
    let simulator = Simulator::open(Repeated::again(timer(), link.said), "timer").unwrap();
    assert_eq!(compare(simulator, CLOCK, &program).unwrap().0, seen);
    assert!(random(2, 100) != random(3, 100) && random(2, 100)[..] == random(2, 200)[..100]);
}

/// A board lets much time pass at once. That has to be the same as edge by edge.
#[test]
fn time_that_passes_at_once() {
    let mut times = 0;
    for (count, compare) in [(0, 3), (5, 5), (u32::MAX, 0), (u32::MAX - 2, 7), (9, 8)] {
        for edges in 0..20 {
            let start = Timer {
                count,
                compare,
                counts: true,
                interrupts: true,
                has_hit: false,
            };
            let (mut whole, mut each) = (start.clone(), start);
            whole.pass(edges);
            (0..edges).for_each(|_| each.pass(1));
            assert_eq!(whole, each, "{edges} edges from {count:#x} to {compare:#x}");
            times += u32::from(whole.line());
        }
    }
    assert_eq!(times, 17 + 19 + 10);
    let mut round = Timer::default();
    round.write(Register::Count, 7);
    round.write(Register::Compare, 7);
    round.write(Register::Control, 3);
    round.pass((1 << 32) - 1);
    assert_eq!((round.count, round.line()), (6, false));
    round.pass(1);
    assert_eq!((round.count, round.line()), (7, true));
    let mut long = round.clone();
    long.write(Register::Status, 1);
    long.pass(5 << 32);
    assert_eq!((long.count, long.line()), (8, true));
}

/// The timer with one output spoiled.
struct Spoiled(standin::Timer, u64, fn(u64, &[Value], &mut [Value]));

impl Design for Spoiled {
    fn ports(&self) -> Vec<Port> {
        self.0.ports()
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        let mut reaction = self.0.react(time, inputs);
        self.1 += u64::from(reaction.outputs[0] == Value::bit(true));
        (self.2)(self.1, inputs, &mut reaction.outputs);
        reaction
    }
}

fn spoiled(spoils: fn() -> Box<dyn Design>) -> Result<Compared, Unequal> {
    let link = serves(vec![("timer", spoils)]);
    runs(link, &EXAMPLE)
}

fn new(spoils: fn(u64, &[Value], &mut [Value])) -> Box<dyn Design> {
    Box::new(Spoiled(standin::Timer::default(), 0, spoils))
}

#[test]
fn designs_that_are_not_this_timer() {
    let differs = |edge, name, design, model| {
        Err(Unequal::Output {
            edge,
            name,
            design,
            model,
        })
    };
    let bit = Value::bit;
    // Always ready.
    let it = spoiled(|| new(|_, _, outputs| outputs[0] = Value::bit(true)));
    assert_eq!(it, differs(1, "ready", bit(true), 0));
    // Its answers have no level.
    let it = spoiled(|| new(|_, _, outputs| outputs[1] = Value::unknown(32)));
    assert_eq!(it, differs(1, "rdata", Value::unknown(32), 0));
    // It never interrupts.
    let it = spoiled(|| new(|_, _, outputs| outputs[2] = Value::bit(false)));
    assert_eq!(it, differs(8, "irq", bit(false), 1));
    // Its line falls with the clock.
    let it = spoiled(|| {
        new(|_, inputs, outputs| {
            if inputs[0] == Value::bit(false) {
                outputs[2] = Value::bit(false);
            }
        })
    });
    let Err(Unequal::Stray(change)) = it else {
        panic!("{it:?}");
    };
    assert_eq!((change.port, change.value), (8, bit(false)));
    assert_eq!(change.time, (8 * 62_500_000) + 31_250_000);
    // It is no timer at all.
    let it = spoiled(|| Box::new(standin::Register::default()));
    assert!(
        matches!(it, Err(Unequal::Simulator(Error::Asked(_)))),
        "{it:?}"
    );
}

#[test]
fn the_words_of_a_difference() {
    let output = Unequal::Output {
        edge: 9,
        name: "rdata",
        design: Value::unknown(2),
        model: 17,
    };
    assert_eq!(
        output.to_string(),
        "behind edge 9 the design has rdata = xx, and the model 0x11"
    );
    let stray = Unequal::Stray(Change {
        time: 5,
        port: 8,
        value: Value::bit(true),
    });
    assert!(stray
        .to_string()
        .starts_with("an output changes without an edge: Change { time: 5,"));
    assert_eq!(
        Unequal::from(Error::Over).to_string(),
        Error::Over.to_string()
    );
}
