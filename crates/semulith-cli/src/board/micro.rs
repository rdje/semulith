//! What `semulith board run` does alike for every board with a microcontroller.
//!
//! Such a board starts its program by itself, as the real one does. What a board adds is its own part ([`Runs`]): how a file gets into it, what
//! a step is, when a program has ended or crashed, and what there is to say about the board. The rest is here: who types and what the console
//! shows, the count of the steps, the address at which a run stops, and the order of the report.
use super::live::Live;
use super::script::Script;
use super::{Console, Halt, Request, Typist, SHOW_EVERY, SPENT};
use semulith_board::light::Light;
use std::process::ExitCode;

/// A file or a stream that the command cannot use, and why.
pub type Refusal = (String, String);

/// A board with its program and the power on.
pub trait Runs {
    /// What the terminal has read.
    fn heard(&self) -> &[u8];
    /// The terminal sends these characters too.
    fn type_in(&mut self, keys: &[u8]);
    /// Where the processor that begins is. `None` while it is held in its reset.
    fn pc(&self) -> Option<u64>;
    /// The step of this number: how the run ends with it, if it does.
    ///
    /// # Errors
    /// The program has crashed, or the model has failed.
    fn step(&mut self, step: u64, typist: &mut Typist) -> Result<Option<String>, Halt>;
    /// What the report says of the last exception or trap when the steps are spent.
    fn last(&self) -> Option<String> {
        None
    }
    /// The registers in the first line of the report.
    fn registers(&self) -> String;
    /// What there is to say about the board, a line each.
    fn remarks(&self) -> Vec<String>;
    /// What is still to be done after the remarks, and the lines that say so.
    ///
    /// # Errors
    /// A file that cannot be written.
    fn finish(&self, _request: &Request) -> Result<Vec<String>, Refusal> {
        Ok(Vec::new())
    }
    /// What the script was still waiting for.
    fn left(&self, script: &Script) -> Option<String> {
        script.left()
    }
}

/// What `read` makes of the file of `--serial-script`, or nothing if there is none.
pub fn script<T: Default>(
    request: &Request,
    read: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, Refusal> {
    let Some(path) = &request.serial_script else {
        return Ok(T::default());
    };
    let text = std::fs::read_to_string(path).map_err(|why| why.to_string());
    let all = text.and_then(|text| read(&text));
    all.map_err(|why| (path.clone(), why))
}

/// The bytes of the file at `path`.
pub fn file(path: &str) -> Result<Vec<u8>, Refusal> {
    std::fs::read(path).map_err(|why| (path.to_owned(), why.to_string()))
}

/// Run the board that `made` makes of the request. It gives the typist the script too.
pub fn run<B: Runs>(
    request: &Request,
    made: impl FnOnce(&mut Typist) -> Result<B, Refusal>,
) -> ExitCode {
    let code = report(request, made).unwrap_or_else(|(what, why)| {
        eprintln!("board run: {what}: {why}");
        2
    });
    ExitCode::from(code)
}

fn report<B: Runs>(
    request: &Request,
    made: impl FnOnce(&mut Typist) -> Result<B, Refusal>,
) -> Result<u8, Refusal> {
    let mut typist = Typist {
        script: Script::default(),
        live: None,
    };
    let mut board = made(&mut typist)?;
    // Last, so that nothing is refused with the terminal prepared.
    if let Some(path) = &request.serial_live {
        let live = Live::open(path).map_err(|why| (path.clone(), why.to_string()))?;
        typist.live = Some(live);
    }
    let mut shown = Console::new(std::io::stdout());
    let end = until_it_ends(&mut board, request, &mut typist, &mut shown);
    let console = board.heard();
    shown.show(console);
    if let Some(why) = shown.failed {
        return Err(("standard output".to_owned(), why.to_string()));
    }
    if console.last().is_some_and(|&byte| byte != b'\n') {
        eprintln!(); // the report gets a line of its own on a terminal that shows both
    }
    // The terminal is put back before the report.
    drop(typist.live);
    let (how, code) = match end {
        Ok(how) => (how, 0),
        Err(Halt::Spent(how)) => (how, SPENT),
        Err(Halt::Failed(how)) => (how, 1),
        Err(Halt::Reset(_) | Halt::Snapshot) => unreachable!("these boards have neither"),
    };
    let say = |lines: Vec<String>| lines.iter().for_each(|line| eprintln!("{line}"));
    eprintln!("board run: {how}; {}", board.registers());
    say(board.remarks());
    say(board.finish(request)?);
    say(board.left(&typist.script).into_iter().collect());
    Ok(code)
}

/// Run until the program ends, crashes, or has spent its steps: how it ended, or why it did not.
fn until_it_ends<B: Runs>(
    board: &mut B,
    request: &Request,
    typist: &mut Typist,
    console: &mut Console<std::io::Stdout>,
) -> Result<String, Halt> {
    for step in 1..=request.steps {
        if step % SHOW_EVERY == 0 {
            console.show(board.heard());
            if console.failed.is_some() {
                return Err(Halt::Failed(format!("stopped after {step} steps")));
            }
            let keys = typist.look(step, board.heard());
            board.type_in(&keys.map_err(Halt::Failed)?);
        }
        if let Some(pc) = board.pc().filter(|pc| request.stop_at == Some(*pc)) {
            let steps = step - 1;
            return Ok(format!("stopped at {pc:#x}, after {steps} steps"));
        }
        if let Some(how) = board.step(step, typist)? {
            return Ok(how);
        }
    }
    let steps = request.steps;
    let last = board.last();
    let last = last.map_or_else(String::new, |last| format!("; {last}"));
    Err(Halt::Spent(format!(
        "still running after {steps} steps{last}"
    )))
}

/// Picoseconds in a millisecond.
pub const MILLISECOND: u64 = 1_000_000_000;

/// A time in picoseconds, in seconds with three digits behind the point.
pub fn seconds(time: u64) -> String {
    let time = time / MILLISECOND;
    format!("{}.{:03}", time / 1000, time % 1000)
}

/// How often the light with this name went on, if it did.
pub fn light(name: &str, light: Light) -> Option<String> {
    let now = if light.is_on { "on" } else { "off" };
    let times = light.times;
    (times > 0).then(|| format!("the {name} went on {times} times, and is {now}"))
}

/// A line for each of these things that happened at all.
pub fn counted<const N: usize>(all: [(u64, String); N]) -> impl Iterator<Item = String> {
    let all = all.into_iter().filter(|(count, _)| *count > 0);
    all.map(|(count, what)| format!("{what}: {count}"))
}

#[cfg(test)]
mod tests {
    use super::seconds;

    #[test]
    fn a_time_in_seconds() {
        for (time, said) in [
            (0, "0.000"),
            (999_999_999, "0.000"),
            (7_000_000_000, "0.007"),
            (65_999_999_999, "0.065"),
            (1_023_999_999_999, "1.023"),
            (61_050_000_000_000, "61.050"),
        ] {
            assert_eq!(seconds(time), said);
        }
    }
}
