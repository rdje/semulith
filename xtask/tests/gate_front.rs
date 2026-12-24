//! The gate's front, as its checks meet it (`XTASK.27`): this binary under the name `cargo`, first on the `PATH`, with a
//! stand-in for the real cargo behind it that fails if two of its runs overlap.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Gate {
    dir: PathBuf,
}

impl Gate {
    fn new(name: &str, stand_in: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("gate-front-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("front")).expect("a scratch directory");
        fs::copy(env!("CARGO_BIN_EXE_xtask"), dir.join("front/cargo")).expect("the front");
        let real = dir.join("real-cargo");
        fs::write(
            &real,
            format!("#!/bin/sh\ncd '{}'\n{stand_in}\n", dir.display()),
        )
        .expect("the stand-in");
        fs::set_permissions(&real, fs::Permissions::from_mode(0o755)).expect("its mode");
        Self { dir }
    }

    fn cargo(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(self.dir.join("front/cargo"));
        command
            .args(arguments)
            .env("SEMULITH_GATE_CARGO", self.dir.join("real-cargo"))
            .env("SEMULITH_GATE_CARGO_LOCK", self.dir.join("lock"))
            .env_remove("SEMULITH_GATE_CARGO_HELD");
        command
    }

    fn asked(&self) -> String {
        fs::read_to_string(self.dir.join("asked")).unwrap_or_default()
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn text(output: &Output) -> String {
    String::from_utf8_lossy(&[output.stdout.as_slice(), &output.stderr].concat()).into_owned()
}

#[test]
fn a_real_cargo_runs_alone() {
    let gate = Gate::new(
        "alone",
        "mkdir busy || { echo two at once; exit 9; }\nsleep 0.05\nrmdir busy\necho \"$@\" >> asked",
    );
    let running: Vec<_> = (0..8)
        .map(|n| {
            gate.cargo(&["doc", &n.to_string()])
                .spawn()
                .expect("a front")
        })
        .collect();
    for mut child in running {
        assert!(child.wait().expect("its end").success());
    }
    assert_eq!(gate.asked().lines().count(), 8);
}

#[test]
fn an_xtask_command_starts_no_cargo_and_waits_for_none() {
    let gate = Gate::new("xtask", "echo \"$@\" >> asked");
    let held = fs::File::create(gate.dir.join("lock")).expect("the lock");
    held.lock().expect("held here");
    let output = gate.cargo(&["xtask", "sexp"]).output().expect("the front");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        text(&output).starts_with("usage: cargo xtask sexp"),
        "{}",
        text(&output)
    );
    assert_eq!(gate.asked(), "");
}

#[test]
fn a_cargo_that_calls_cargo_does_not_wait_for_itself() {
    let gate = Gate::new(
        "nested",
        "echo \"$@\" >> asked\n[ \"$1\" = outer ] && exec ./front/cargo inner\nexit 0",
    );
    let output = gate.cargo(&["outer"]).output().expect("the front");
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(gate.asked(), "outer\ninner\n");
}

#[test]
fn a_failure_keeps_its_code_and_a_signal_is_a_failure() {
    let gate = Gate::new("codes", "[ \"$1\" = dies ] && kill -9 $$\nexit 101");
    let code = |argument| gate.cargo(&[argument]).status().expect("the front").code();
    assert_eq!(code("build"), Some(101));
    assert_eq!(code("dies"), Some(1));
    let mut missing = gate.cargo(&["build"]);
    missing.env("SEMULITH_GATE_CARGO", gate.dir.join("nowhere"));
    assert_eq!(missing.status().expect("the front").code(), Some(127));
}
