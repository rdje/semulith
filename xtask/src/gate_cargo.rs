//! The `cargo` that the gate's checks find first on their `PATH` (`XTASK.27`).
//!
//! Every ported check is a shim of `cargo xtask <check>`. `cargo run` puts its binary in place anew each time, so two at
//! once race for it: one finds no file, or is killed (measured 2026-10-27). So the gate ran every check whose script
//! names cargo in one line, and by the last port that was all of them. The gate now builds this crate once and puts a
//! private copy of it on the checks' `PATH` under the name `cargo`. Called by that name it does two things:
//!
//! - `cargo xtask …` is this program with the rest of the arguments. No cargo runs, so any number may at once.
//! - Any other command goes to the real cargo, one at a time across the whole gate, as in the old line.
//!
//! The lock is the kernel's, on an open file, so it ends with its holder however that ends. A cargo that a held cargo
//! starts takes no second lock: its caller already holds it.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitCode};

/// The real cargo, and the mark that this is a gate's front and not a cargo that someone renamed.
pub const REAL: &str = "SEMULITH_GATE_CARGO";
/// The file whose lock a real cargo runs under.
pub const LOCK: &str = "SEMULITH_GATE_CARGO_LOCK";
/// Set for what a real cargo starts.
pub const HELD: &str = "SEMULITH_GATE_CARGO_HELD";

/// What a call by the name of cargo asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    /// This program, with these arguments.
    Xtask(Vec<OsString>),
    /// The real cargo, with these arguments.
    Cargo(Vec<OsString>),
}

/// Read a command line. `None` when this program was not called by the name of cargo inside a gate.
pub fn call(mut arguments: impl Iterator<Item = OsString>, in_a_gate: bool) -> Option<Call> {
    let name = arguments.next()?;
    if !in_a_gate || Path::new(&name).file_name() != Some(OsStr::new("cargo")) {
        return None;
    }
    let mut rest: Vec<OsString> = arguments.collect();
    if rest.first().is_some_and(|first| first == "xtask") {
        rest.remove(0);
        return Some(Call::Xtask(rest));
    }
    Some(Call::Cargo(rest))
}

/// This process's own call.
pub fn own_call() -> Option<Call> {
    call(std::env::args_os(), std::env::var_os(REAL).is_some())
}

/// Run the real cargo with `arguments`, alone.
pub fn alone(arguments: &[OsString]) -> ExitCode {
    let (Some(real), Some(lock)) = (std::env::var_os(REAL), std::env::var_os(LOCK)) else {
        eprintln!("xtask: called as cargo, but {REAL} or {LOCK} is not set");
        return ExitCode::from(2);
    };
    let held = if std::env::var_os(HELD).is_some() {
        None
    } else {
        match File::create(&lock).and_then(|file| file.lock().map(|()| file)) {
            Ok(file) => Some(file),
            Err(error) => {
                eprintln!("xtask: cannot lock {}: {error}", Path::new(&lock).display());
                return ExitCode::from(2);
            }
        }
    };
    let status = Command::new(&real).args(arguments).env(HELD, "1").status();
    drop(held);
    match status {
        // A signal has no code, and is never a success.
        Ok(status) => ExitCode::from(
            status
                .code()
                .and_then(|c| u8::try_from(c).ok())
                .unwrap_or(1),
        ),
        Err(error) => {
            eprintln!("xtask: cannot run {}: {error}", Path::new(&real).display());
            ExitCode::from(127)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{call, Call};
    use std::ffi::OsString;

    fn asked(line: &[&str], in_a_gate: bool) -> Option<Call> {
        call(line.iter().map(OsString::from), in_a_gate)
    }

    #[test]
    fn only_the_name_cargo_inside_a_gate_is_a_front() {
        let rest = || vec![OsString::from("--check")];
        assert_eq!(
            asked(&["/w/front/cargo", "xtask", "--check"], true),
            Some(Call::Xtask(rest()))
        );
        assert_eq!(
            asked(&["cargo", "xtask"], true),
            Some(Call::Xtask(Vec::new()))
        );
        assert_eq!(
            asked(&["cargo", "--check"], true),
            Some(Call::Cargo(rest()))
        );
        assert_eq!(asked(&["cargo"], true), Some(Call::Cargo(Vec::new())));
        assert_eq!(asked(&["cargo", "xtask"], false), None);
        assert_eq!(asked(&["target/debug/xtask", "xtask"], true), None);
        assert_eq!(asked(&["target/cargo/xtask", "check"], true), None);
        assert_eq!(asked(&[], true), None);
    }
}
