//! Compares the timer of the book's chapter "A design beside a model" in another simulator with the model.
//!
//! `semulith-timer [--seed N] [--steps N] [--hertz N] [--limit SECONDS] PROGRAM [ARGUMENT ...]` starts the program, which has to speak the
//! messages and to have a design `timer`. It runs the text's example, then a random program, and that one again: the second time every
//! answer has to be the same, word for word.
//!
//! It ends with 0 if all is the same, 1 at a difference, 2 for a wrong command line, and 3 if the simulator fails.
use semulith_cosim::timer::{compare, random, Compared, Step, Unequal, EXAMPLE};
use semulith_cosim::{Clock, Error, Process, Repeated, Rule, Simulator};
use std::process::{Command, ExitCode};
use std::time::Duration;

const USAGE: &str = "usage: semulith-timer [--seed N] [--steps N] [--hertz N] [--limit SECONDS] PROGRAM [ARGUMENT ...]";

struct Wanted {
    seed: u64,
    steps: usize,
    clock: Clock,
    limit: Duration,
    program: Vec<String>,
}

fn wanted(mut words: impl Iterator<Item = String>) -> Option<Wanted> {
    let (mut seed, mut steps, mut hertz, mut limit) = (1, 2_000, 16_000_000, 20);
    let first = loop {
        let word = words.next()?;
        let number = match word.as_str() {
            "--seed" => &mut seed,
            "--steps" => &mut steps,
            "--hertz" => &mut hertz,
            "--limit" => &mut limit,
            _ if word.starts_with('-') => return None,
            _ => break word,
        };
        *number = words.next()?.parse().ok()?;
    };
    Some(Wanted {
        seed,
        steps: usize::try_from(steps).ok()?,
        clock: Clock::new(hertz)?,
        limit: Duration::from_secs(limit),
        program: std::iter::once(first).chain(words).collect(),
    })
}

fn runs(
    wanted: &Wanted,
    steps: &[Step],
    earlier: Option<Vec<String>>,
) -> Result<(String, Compared, Vec<String>), Unequal> {
    let mut command = Command::new(&wanted.program[0]);
    let process = Process::start(command.args(&wanted.program[1..]), wanted.limit)?;
    let link = match earlier {
        None => Repeated::first(process),
        Some(said) => Repeated::again(process, said),
    };
    let simulator = Simulator::open(link, "timer")?;
    let name = simulator.program().to_owned();
    let (seen, link) = compare(simulator, wanted.clock, steps)?;
    Ok((name, seen, link.said))
}

fn all(wanted: &Wanted) -> Result<(), Unequal> {
    let (name, seen, _) = runs(wanted, &EXAMPLE, None)?;
    println!(
        "{name}: the example of the text agrees over {} edges",
        seen.edges
    );
    let steps = random(wanted.seed, wanted.steps);
    let (_, seen, said) = runs(wanted, &steps, None)?;
    println!(
        "seed {}: {} random steps agree over {} edges, with {} reads, and the interrupt line rose {} times",
        wanted.seed,
        steps.len(),
        seen.edges,
        seen.reads,
        seen.rises
    );
    runs(wanted, &steps, Some(said))?;
    println!("the same again: every answer is the same, word for word");
    Ok(())
}

fn main() -> ExitCode {
    let Some(wanted) = wanted(std::env::args().skip(1)) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match all(&wanted) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("semulith-timer: {why}");
            match why {
                Unequal::Simulator(Error::Breaks(Rule::Repeats, _)) => ExitCode::from(1),
                Unequal::Simulator(_) => ExitCode::from(3),
                _ => ExitCode::from(1),
            }
        }
    }
}
