//! `run` with the profile of a 32-bit hart through the real binary (`MCU-FE310.1`, `MCU-RP2350.1`): a 32-bit program file does what the library's
//! run of the same guest does, step by step, and a file of the other width is refused by name.

use semulith_verify::guests_e31::{Guest, GUESTS};
use semulith_verify::run_rv64gc::Trace;
use semulith_verify::{guests_hazard3, run_e31, run_hazard3};
use std::path::PathBuf;
use std::process::{Command, Output};

/// A scratch directory of this test's own.
struct Workspace(PathBuf);
impl Workspace {
    fn new(test: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let path = root.join(format!(
            "target/cli-e31-tests/run-{}-{test}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_owned()
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args(args)
        .output()
        .unwrap()
}

/// A 32-bit RISC-V program file with one segment: its header is 52 bytes, its program header 32.
fn elf32(image: &[u8], entry: u32) -> Vec<u8> {
    let mut bytes = vec![0; 84];
    bytes[..7].copy_from_slice(b"\x7fELF\x01\x01\x01");
    for (offset, value) in [(16, 2u16), (18, 243), (40, 52), (42, 32), (44, 1)] {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    let size = u32::try_from(image.len()).unwrap();
    for (offset, value) in [
        (20, 1),
        (24, entry),
        (28, 52),
        (52, 1),
        (56, 84),
        (60, entry),
        (64, entry),
        (68, size),
        (72, size),
        (76, 7),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&u32::to_le_bytes(value));
    }
    bytes.extend_from_slice(image);
    bytes
}

/// What the command prints of a run that the library has made.
fn printed(trace: &Trace) -> String {
    let mut out = String::new();
    for (number, step) in trace.steps.iter().enumerate() {
        out.push_str(&format!(
            "[{number}] [{:?}]: 0x{:016x}\n",
            step.mode, step.pc
        ));
        for (register, value) in &step.writes {
            out.push_str(&format!("x{register} <- 0x{value:016x}\n"));
        }
    }
    out
}

#[test]
fn every_guest_prints_the_librarys_run_with_and_without_events() {
    prints_its_runs("e31-lab-v0", GUESTS, run_e31::run_guest);
}

#[test]
fn every_guest_of_the_hazard3_does_too() {
    let run = run_hazard3::run_guest;
    prints_its_runs("hazard3-lab-v0", guests_hazard3::GUESTS, run);
}

fn prints_its_runs(name: &str, guests: &[Guest], library: fn(&Guest) -> Trace) {
    let work = Workspace::new(name);
    let profile = format!("--profile={name}");
    let mut run = 0;
    // The command cannot make its memory refuse an access.
    for guest in guests.iter().filter(|guest| guest.refusals.is_empty()) {
        let program = elf32(guest.image, u32::try_from(guest.entry).unwrap());
        let program = work.file("guest.elf", &program);
        let steps = format!("--steps={}", guest.executed_steps);
        let base = format!("--base={}", guest.entry);
        let args = ["run", &program, &profile, &steps, &base, "--size=65536"];
        let plain = cli(&args);
        assert!(plain.status.success(), "{}: {plain:?}", guest.name);
        let text = String::from_utf8(plain.stdout).unwrap();
        assert_eq!(text, printed(&library(guest)), "{}", guest.name);
        let stream = work.0.join("events.jsonl");
        let events = format!("--events={}", stream.display());
        let observed = cli(&[&args[..], &[&events]].concat());
        assert!(observed.status.success(), "{}: {observed:?}", guest.name);
        assert_eq!(
            String::from_utf8(observed.stdout).unwrap(),
            text,
            "{}",
            guest.name
        );
        let stream = std::fs::read_to_string(stream).unwrap();
        assert!(
            stream
                .lines()
                .next()
                .unwrap()
                .contains(&format!("\"{name}\"")),
            "{}",
            guest.name
        );
        assert!(
            stream.lines().count() > guest.executed_steps,
            "{}",
            guest.name
        );
        run += 1;
    }
    assert!(run >= 20, "{run} guests ran");
}

#[test]
fn a_program_file_of_the_other_width_is_refused_by_name() {
    let work = Workspace::new("width");
    let narrow = elf32(&[0x13, 0, 0, 0], 0x8000_0000);
    let mut wide = narrow.clone();
    wide[4] = 2;
    let narrow = work.file("narrow.elf", &narrow);
    let wide = work.file("wide.elf", &wide);
    for (file, profile, why) in [
        (
            &wide,
            "--profile=e31-lab-v0",
            "not a 32-bit (ELFCLASS32) file",
        ),
        (
            &wide,
            "--profile=hazard3-lab-v0",
            "not a 32-bit (ELFCLASS32) file",
        ),
        (
            &narrow,
            "--profile=rv64gc-lab-v0",
            "not a 64-bit (ELFCLASS64) file",
        ),
        (
            &narrow,
            "--profile=rv64i-lab-v0",
            "not a 64-bit (ELFCLASS64) file",
        ),
    ] {
        let refused = cli(&["run", file, profile, "--steps=1"]);
        assert_eq!(refused.status.code(), Some(2), "{profile}");
        assert!(refused.stdout.is_empty(), "{profile}");
        let said = String::from_utf8(refused.stderr).unwrap();
        assert!(said.contains(why), "{profile}: {said}");
    }
}
