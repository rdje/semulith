//! Asks a simulator whether it does things in the order that the book's chapter "A design beside a model" wants.
//!
//! `semulith-order PROGRAM [ARGUMENT ...]` starts the program, which has to speak the messages and to have the design `order`: the text of
//! `examples/cosimulation/order.sv`.
//!
//! It ends with 0 if both rules are kept, 1 if one is not, 2 for a wrong command line, and 3 if the simulator fails.
use semulith_cosim::order::{check, Broken};
use semulith_cosim::{Process, Simulator};
use std::process::{Command, ExitCode};
use std::time::Duration;

/// An answer that takes longer is none.
const LIMIT: Duration = Duration::from_secs(20);

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let Some(program) = words.next().filter(|word| !word.starts_with('-')) else {
        eprintln!("usage: semulith-order PROGRAM [ARGUMENT ...]");
        return ExitCode::from(2);
    };
    let link = Process::start(Command::new(program).args(words), LIMIT);
    let simulator = link.and_then(|link| Simulator::open(link, "order"));
    let checked = simulator.map_err(Broken::Failed).and_then(|simulator| {
        let name = simulator.program().to_owned();
        check(simulator).map(|kept| (name, kept))
    });
    match checked {
        Ok((name, kept)) => {
            println!("{name}: {} times two inputs changed at one time, and nobody saw one without the other", kept.together);
            println!("{name}: {} times an input changed when the design's own clock rose, and came behind it", kept.behind);
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("semulith-order: {why}");
            ExitCode::from(if matches!(why, Broken::Failed(_)) {
                3
            } else {
                1
            })
        }
    }
}
