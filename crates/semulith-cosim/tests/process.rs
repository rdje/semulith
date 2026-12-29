//! The stand-in as a child process: what it says arrives, and a process that misbehaves is an error within the limit.
use semulith_cosim::{Clock, Clocked, Error, Process, Rule, Simulator, Value};
use std::io::Write;
use std::process::{Command, Stdio};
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

fn compares(words: &[&str]) -> (Option<i32>, String, String) {
    let done = Command::new(env!("CARGO_BIN_EXE_semulith-timer"))
        .args(words)
        .output()
        .unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (done.status.code(), text(done.stdout), text(done.stderr))
}

/// The comparison of the timer, with the stand-in as the other simulator.
#[test]
fn the_timer_in_two_processes() {
    let standin = env!("CARGO_BIN_EXE_semulith-standin");
    let (status, said, wrong) = compares(&["--seed", "7", "--steps", "500", standin]);
    assert_eq!((status, wrong.as_str()), (Some(0), ""));
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].ends_with(": the example of the text agrees over 19 edges"));
    assert!(lines[1].starts_with("seed 7: 500 random steps agree over "));
    assert_eq!(
        lines[2..],
        ["the same again: every answer is the same, word for word"]
    );
}

#[test]
fn a_comparison_that_cannot_be_made() {
    let standin = env!("CARGO_BIN_EXE_semulith-standin");
    for words in [
        &[][..],
        &["--seed"],
        &["--seed", "x", standin],
        &["--fast", standin],
        &["--hertz", "0", standin],
    ] {
        let (status, said, wrong) = compares(words);
        assert_eq!((status, said.as_str()), (Some(2), ""), "{words:?}");
        assert!(wrong.starts_with("usage: semulith-timer "));
    }
    let (status, _, wrong) = compares(&[standin, "ends", "9"]);
    assert_eq!(
        (status, wrong.as_str()),
        (Some(3), "semulith-timer: the simulator has ended\n")
    );
}

/// A timer that never interrupts, and a simulator that never says the same twice.
#[test]
fn a_comparison_that_finds_something() {
    let standin = env!("CARGO_BIN_EXE_semulith-standin");
    let (status, said, wrong) = compares(&[standin, "deaf", "0"]);
    assert_eq!((status, said.as_str()), (Some(1), ""));
    assert_eq!(
        wrong,
        "semulith-timer: behind edge 8 the design has irq = 0, and the model 0x1\n"
    );
    let (status, said, wrong) = compares(&["--steps", "5", standin, "restless", "1"]);
    assert_eq!((status, said.lines().count()), (Some(1), 2), "{wrong}");
    assert!(wrong.starts_with("semulith-timer: the answer breaks the rule Repeats: "));
}

/// Another seed is another program.
#[test]
fn a_comparison_with_another_seed() {
    let standin = env!("CARGO_BIN_EXE_semulith-standin");
    let line = |seed| {
        let (_, said, _) = compares(&["--steps", "50", "--seed", seed, standin]);
        said.lines().nth(1).unwrap()[7..].to_owned()
    };
    assert_ne!(line("3"), line("4"));
}

/// The simulator that the book gives as an example is one that the comparison takes.
#[test]
fn the_simulator_of_the_book_agrees_with_the_model() {
    let example = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/cosimulation/timer.py"
    );
    let run = Command::new(env!("CARGO_BIN_EXE_semulith-timer"))
        .args(["--steps", "300", "python3", "-B", example])
        .output()
        .unwrap();
    let said = String::from_utf8(run.stdout).unwrap();
    assert!(
        run.status.success() && said.contains("the same again"),
        "{said}"
    );
    // What it does not take ends with the code of the text.
    for (requests, code) in [
        ("hello 1", "error version "),
        ("hello 0\nopen clock", "error name "),
        ("hello 0\nopen timer\nset 0 irq=0", "error direction "),
        ("hello 0\nopen timer\nset 0 addr=0", "error width "),
        ("hello 0\nopen timer\nset 0 clk=x", "error state "),
        ("hello 0\nopen timer\nrun 5\nset 4 clk=0", "error past "),
        (
            "hello 0\nopen timer\nset 5 clk=0\nset 4 clk=0",
            "error past ",
        ),
        ("hello 0\nrun 5", "error syntax "),
        ("hello 0\nopen timer\nrun soon", "error syntax "),
    ] {
        let mut child = Command::new("python3")
            .args(["-B", example])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let text = format!("{requests}\nbye\n");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        let mut last = said.lines().rev();
        assert_eq!(last.next(), Some("ok"), "{requests}: {said}");
        assert!(last.next().unwrap().starts_with(code), "{requests}: {said}");
        assert!(out.status.success(), "{requests}");
    }
}

/// The check of the order as a program: a simulator that keeps it, one without the design, and one that is none.
#[test]
fn the_order_is_checked() {
    let run = |words: &[&str]| {
        let done = Command::new(env!("CARGO_BIN_EXE_semulith-order"))
            .args(words)
            .output()
            .unwrap();
        let [said, noted] = [done.stdout, done.stderr].map(|text| String::from_utf8(text).unwrap());
        (done.status.code(), said, noted)
    };
    let standin = env!("CARGO_BIN_EXE_semulith-standin");
    let (code, said, noted) = run(&[standin]);
    assert_eq!(
        (code, said.matches("200 times").count()),
        (Some(0), 2),
        "{noted}"
    );
    let (code, _, noted) = run(&[standin, "torn", "0"]);
    assert!(
        code == Some(1) && noted.contains("rule 3"),
        "{code:?}: {noted}"
    );
    let (code, _, noted) = run(&[standin, "ends", "9"]);
    assert!(
        code == Some(3) && noted.contains("has ended"),
        "{code:?}: {noted}"
    );
    assert_eq!(
        run(&[standin, "fails", "0"]).0,
        Some(3),
        "it hears the farewell"
    );
    assert_eq!(run(&["./there-is-no-such-program"]).0, Some(3));
    assert_eq!(run(&[]).0, Some(2));
    assert_eq!(run(&["--steps", "5"]).0, Some(2));
}
