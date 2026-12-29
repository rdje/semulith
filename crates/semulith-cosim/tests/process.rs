//! The stand-in as a child process: what it says arrives, and a process that misbehaves is an error within the limit.
use semulith_cosim::{Clock, Clocked, Error, Process, Rule, Simulator, Value};
use std::process::Command;
use std::time::{Duration, Instant};

fn start(words: &[&str], limit: u64) -> Result<Process, Error> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_semulith-standin"));
    Process::start(command.args(words), Duration::from_millis(limit))
}

#[test]
fn a_register_in_a_process_of_its_own() {
    let simulator = Simulator::open(start(&[], 20_000).unwrap(), "register").unwrap();
    let first = [
        ("rst_n", Value::bit(false)),
        ("next", Value::of(8, 0).unwrap()),
    ];
    let mut pins = Clocked::new(simulator, Clock::new(16_000_000).unwrap(), "clk", &first).unwrap();
    pins.edge().unwrap();
    pins.drive("rst_n", Value::bit(true)).unwrap();
    for number in 1..=200 {
        pins.drive("next", Value::of(8, number).unwrap()).unwrap();
        pins.edge().unwrap();
        assert_eq!(pins.number("held"), Ok(number - 1));
    }
    assert!(pins.bye().is_ok());
}

#[test]
fn a_process_that_says_nothing_more() {
    let begin = Instant::now();
    let mut it = Simulator::open(start(&["silent", "3"], 1_000).unwrap(), "register").unwrap();
    assert_eq!(it.run(5), Err(Error::Silent(Duration::from_millis(1_000))));
    assert_eq!(it.run(6), Err(Error::Over));
    drop(it);
    assert!(begin.elapsed() >= Duration::from_millis(1_000));
}

#[test]
fn a_process_that_ends_without_a_word() {
    let mut it = Simulator::open(start(&["ends", "3"], 20_000).unwrap(), "register").unwrap();
    assert_eq!(it.run(5), Err(Error::Ended));
}

#[test]
fn a_process_that_writes_no_text() {
    let mut it = Simulator::open(start(&["noise", "3"], 20_000).unwrap(), "register").unwrap();
    assert!(matches!(it.run(5), Err(Error::Breaks(Rule::Form, _))));
}

/// A program that ends with a failure at its start, and one that is not there.
#[test]
fn a_process_that_is_no_simulator() {
    let link = start(&["dances"], 20_000).unwrap();
    assert!(matches!(
        Simulator::open(link, "register"),
        Err(Error::Ended)
    ));
    let nothing = Process::start(
        &mut Command::new("./there-is-no-such-program"),
        Duration::from_secs(1),
    );
    assert!(matches!(nothing, Err(Error::Start(_))));
}

/// The farewell was said, and the process still reports a failure.
#[test]
fn a_process_that_does_not_end_well() {
    let it = Simulator::open(start(&["fails", "0"], 20_000).unwrap(), "register").unwrap();
    assert!(matches!(it.bye(), Err(Error::Ended)));
    let it = Simulator::open(start(&[], 20_000).unwrap(), "register").unwrap();
    assert!(it.bye().is_ok());
}
