//! Compares two descriptions of a design in two simulators, whatever the design is.
//!
//! `semulith-compare DESIGN --a "PROGRAM ARGUMENT ..." --b "PROGRAM ARGUMENT ..." [--reset NAME[:1]] [--clock NAME] [--steps N] [--seed N]
//! [--hertz N] [--limit SECONDS]` starts both programs, which have to speak the messages and to have a design `DESIGN`. Both get the same random
//! inputs, and every output that both have must be the same just before each edge. The words of a program are divided at spaces. The reset is
//! on while its input is 0, or with `:1` while it is 1. Without `--reset` there is none. Without
//! `--steps` there are 20,000 edges.
//!
//! It ends with 0 if all is the same, 1 at a difference, 2 for a wrong command line or designs that cannot be compared, and 3 if a simulator
//! fails.
use semulith_cosim::pair::{compare, shared, Apart, Plan, SIDES};
use semulith_cosim::{Clock, Error, Port, Process, Simulator};
use std::process::{Command, ExitCode};
use std::time::Duration;

const USAGE: &str = "usage: semulith-compare DESIGN --a \"PROGRAM ARGUMENT ...\" --b \"PROGRAM ARGUMENT ...\" [--reset NAME[:1]] [--clock NAME] [--steps N] [--seed N] [--hertz N] [--limit SECONDS]";

struct Wanted {
    design: String,
    programs: [String; 2],
    plan: Plan,
    limit: Duration,
}

fn wanted(mut words: impl Iterator<Item = String>) -> Option<Wanted> {
    let (mut design, mut a, mut b) = (None, None, None);
    let (mut clock, mut reset) = ("clk".to_owned(), None);
    let (mut steps, mut seed, mut hertz, mut limit) = (20_000, 1, 16_000_000, 20);
    while let Some(word) = words.next() {
        let number = match word.as_str() {
            "--a" => {
                a = Some(words.next()?);
                continue;
            }
            "--b" => {
                b = Some(words.next()?);
                continue;
            }
            "--clock" => {
                clock = words.next()?;
                continue;
            }
            "--reset" => {
                let name = words.next()?;
                reset = Some(match name.strip_suffix(":1") {
                    Some(name) => (name.to_owned(), true),
                    None => (name, false),
                });
                continue;
            }
            "--steps" => &mut steps,
            "--seed" => &mut seed,
            "--hertz" => &mut hertz,
            "--limit" => &mut limit,
            _ if word.starts_with('-') || design.is_some() => return None,
            _ => {
                design = Some(word);
                continue;
            }
        };
        *number = words.next()?.parse().ok()?;
    }
    Some(Wanted {
        design: design?,
        programs: [a?, b?],
        plan: Plan {
            clock: Clock::new(hertz)?,
            pin: clock,
            reset,
            edges: steps,
            seed,
        },
        limit: Duration::from_secs(limit),
    })
}

fn start(program: &str, wanted: &Wanted) -> Result<Simulator<Process>, Error> {
    let mut words = program.split_whitespace();
    let mut command = Command::new(words.next().unwrap_or_default());
    let process = Process::start(command.args(words), wanted.limit)?;
    Simulator::open(process, &wanted.design)
}

fn names(ports: &[Port]) -> String {
    let names = ports.iter().map(|port| match port.width {
        1 => port.name.clone(),
        width => format!("{}[{width}]", port.name),
    });
    names.collect::<Vec<_>>().join(" ")
}

fn all(wanted: &Wanted) -> Result<(), Apart> {
    let open = |side: usize| {
        let simulator = start(&wanted.programs[side], wanted);
        simulator.map_err(|why| Apart::Simulator(side, why))
    };
    let simulators = [open(0)?, open(1)?];
    for (simulator, side) in simulators.iter().zip(SIDES) {
        println!("{side}: {}", simulator.program());
    }
    let ports = shared([simulators[0].ports(), simulators[1].ports()])?;
    println!("inputs: {}", names(&ports.inputs));
    println!("compared: {}", names(&ports.outputs));
    for (alone, side) in ports.alone.iter().zip(SIDES) {
        if !alone.is_empty() {
            println!("only in {side}, not compared: {}", names(alone));
        }
    }
    let agreed = compare(simulators, &wanted.plan)?;
    println!(
        "seed {}: the two are the same at {} edges",
        wanted.plan.seed, agreed.edges
    );
    for output in agreed.outputs {
        let changes = match output.changes {
            0 => "never changed, so this says little about it".to_owned(),
            times => format!("changed {times} times"),
        };
        let unknown = match output.unknown {
            0 => String::new(),
            times => format!(", and was unknown in both {times} times"),
        };
        println!("  {} {changes}{unknown}", output.name);
    }
    Ok(())
}

fn main() -> ExitCode {
    let Some(wanted) = wanted(std::env::args().skip(1)) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let Err(why) = all(&wanted) else {
        return ExitCode::SUCCESS;
    };
    match why {
        Apart::Outputs(_) => {
            println!("seed {}: {why}", wanted.plan.seed);
            ExitCode::from(1)
        }
        Apart::Ports(_) => {
            eprintln!("semulith-compare: {why}");
            ExitCode::from(2)
        }
        Apart::Simulator(..) => {
            eprintln!("semulith-compare: {why}");
            ExitCode::from(3)
        }
    }
}
