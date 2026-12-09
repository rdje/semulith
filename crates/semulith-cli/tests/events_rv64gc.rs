//! `run --events` (`LAB-BENCH.2` slice a) through the real binary: the printed trace is the run's
//! without the flag, byte for byte, and the stream is the library's observed run of the same
//! guest — every line after the header equal — so the CLI and the bench can never tell two stories.

use std::path::PathBuf;
use std::process::{Command, Output};

struct Workspace(PathBuf);
impl Workspace {
    /// A scratch directory of its own: the tests of this file run in one process, in parallel.
    fn new(test: &str) -> Self {
        let executable = std::env::current_exe().unwrap();
        let root = executable
            .ancestors()
            .find(|p| p.join("Cargo.toml").is_file() && p.join("crates/semulith-cli").is_dir())
            .expect("test executable stays in this repository");
        let parent = root.join("target/cli-events-tests");
        std::fs::create_dir_all(&parent).unwrap();
        let path = parent.join(format!("run-{}-{test}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

/// Runs the CLI binary Cargo built for these tests.
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args(args)
        .output()
        .unwrap()
}

/// A one-segment ELF64 RISC-V image at `entry` (the snapshot tests' builder).
fn elf(image: &[u8], entry: u64) -> Vec<u8> {
    let mut bytes = vec![0; 120];
    bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    for (offset, value) in [(16, 2u16), (18, 243), (52, 64), (54, 56), (56, 1)] {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    bytes[20..24].copy_from_slice(&1u32.to_le_bytes());
    for (offset, value) in [
        (24, entry),
        (32, 64),
        (72, 120),
        (80, entry),
        (88, entry),
        (96, image.len() as u64),
        (104, image.len() as u64),
        (112, 2),
    ] {
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }
    bytes[64..68].copy_from_slice(&1u32.to_le_bytes());
    bytes[68..72].copy_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(image);
    bytes
}

#[test]
fn the_event_stream_changes_no_output_and_is_the_librarys_observed_run() {
    let work = Workspace::new("stream");
    for name in ["sv39-straddle", "a-lrsc-fault", "smoke-trap", "a-amo-sv39"] {
        let guest = semulith_verify::run_rv64gc::guest(name);
        assert!(
            guest.refusals.is_empty(),
            "{name}: the CLI injects no refusal"
        );
        let program = work.0.join("guest.elf");
        std::fs::write(&program, elf(guest.image, guest.entry)).unwrap();
        let stream = work.0.join("events.jsonl");
        let steps = format!("--steps={}", guest.executed_steps);
        let base = format!("--base={}", guest.entry);
        let common = [
            program.to_str().unwrap(),
            "--profile=rv64gc-lab-v0",
            &steps,
            &base,
            "--size=65536",
        ];
        let plain = cli(&[&["run"][..], &common[..]].concat());
        let events = format!("--events={}", stream.display());
        let observed = cli(&[&["run"][..], &common[..], &[events.as_str()][..]].concat());
        assert!(
            plain.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&plain.stderr)
        );
        assert!(
            observed.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&observed.stderr)
        );
        assert_eq!(
            observed.stdout, plain.stdout,
            "{name}: the printed trace moved"
        );
        let written = std::fs::read_to_string(&stream).unwrap();
        let (_, library) = semulith_verify::events::run_guest_observed(guest);
        let regions = semulith_verify::events::guest_regions(guest);
        let expected = semulith_verify::events::render(
            "rv64gc-lab-v0",
            program.to_str().unwrap(),
            &regions,
            &library,
        );
        assert_eq!(
            written, expected,
            "{name}: the CLI's stream is not the library's observed run"
        );
    }
}

#[test]
fn events_are_refused_by_name_where_they_cannot_be_kept() {
    let work = Workspace::new("refusals");
    let guest = semulith_verify::run_rv64gc::guest("smoke-trap");
    let program = work.0.join("guest.elf");
    std::fs::write(&program, elf(guest.image, guest.entry)).unwrap();
    let base = format!("--base={}", guest.entry);
    let events = format!("--events={}", work.0.join("e.jsonl").display());
    let base_profile = cli(&["run", program.to_str().unwrap(), &base, &events]);
    assert_eq!(base_profile.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&base_profile.stderr)
        .contains("--events follows the rv64gc boundary"));
    let unwritable = format!("--events={}", work.0.join("absent/dir/e.jsonl").display());
    let failed = cli(&[
        "run",
        program.to_str().unwrap(),
        "--profile=rv64gc-lab-v0",
        "--steps=3",
        &base,
        &unwritable,
    ]);
    assert_eq!(failed.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&failed.stderr).contains("cannot write the event stream"));
}

#[test]
fn the_stream_reads_back_as_a_summary_and_a_chrome_trace() {
    let work = Workspace::new("readback");
    let guest = semulith_verify::run_rv64gc::guest("svade-forms");
    let program = work.0.join("guest.elf");
    std::fs::write(&program, elf(guest.image, guest.entry)).unwrap();
    let stream = work.0.join("events.jsonl");
    let steps = format!("--steps={}", guest.executed_steps);
    let base = format!("--base={}", guest.entry);
    let events = format!("--events={}", stream.display());
    let run = cli(&[
        "run",
        program.to_str().unwrap(),
        "--profile=rv64gc-lab-v0",
        &steps,
        &base,
        "--size=65536",
        &events,
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let written = std::fs::read_to_string(&stream).unwrap();
    let summary = cli(&["events", "summary", stream.to_str().unwrap()]);
    assert!(
        summary.status.success(),
        "{}",
        String::from_utf8_lossy(&summary.stderr)
    );
    assert_eq!(
        String::from_utf8(summary.stdout).unwrap(),
        semulith_verify::events::summary::summary(&written).unwrap()
    );
    let trace = cli(&["events", "chrome-trace", stream.to_str().unwrap()]);
    assert!(
        trace.status.success(),
        "{}",
        String::from_utf8_lossy(&trace.stderr)
    );
    assert!(semulith_verify::json::parse(&String::from_utf8(trace.stdout).unwrap()).is_ok());
    let not_a_stream = work.0.join("guest.elf");
    let refused = cli(&["events", "summary", not_a_stream.to_str().unwrap()]);
    assert!(refused.status.code() == Some(1) || refused.status.code() == Some(2));
    let usage = cli(&["events", "teleport", stream.to_str().unwrap()]);
    assert_eq!(usage.status.code(), Some(2));
}

#[test]
fn an_elf_session_streams_what_the_cli_writes_for_the_same_elf() {
    // The bench's runtime view runs an uploaded ELF in `Session::elf`: the CLI with the session's
    // laboratory (16 MiB at 0x80000000) writes the same stream, header included, for the same steps.
    use semulith_verify::session::{Session, ELF_BASE, ELF_REGION_BYTES};
    let work = Workspace::new("session");
    for name in ["sv39-straddle", "svade-forms", "smoke-trap"] {
        let guest = semulith_verify::run_rv64gc::guest(name);
        assert_eq!(
            guest.entry, ELF_BASE,
            "{name}: linked where an ELF session begins"
        );
        let program = work.0.join("guest.elf");
        let bytes = elf(guest.image, guest.entry);
        std::fs::write(&program, &bytes).unwrap();
        let stream = work.0.join("events.jsonl");
        let steps = format!("--steps={}", guest.executed_steps);
        let size = format!("--size={ELF_REGION_BYTES}");
        let events = format!("--events={}", stream.display());
        let path = program.to_str().unwrap();
        let run = cli(&[
            "run",
            path,
            "--profile=rv64gc-lab-v0",
            &steps,
            &size,
            &events,
        ]);
        assert!(
            run.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let mut session = Session::elf(path, &bytes).unwrap();
        let mut stepped = session.header();
        stepped.push('\n');
        let mut done = 0;
        while done < guest.executed_steps {
            let n = 9.min(guest.executed_steps - done);
            stepped.push_str(&session.step(n));
            done += n;
        }
        assert_eq!(
            std::fs::read_to_string(&stream).unwrap(),
            stepped,
            "{name}: the session's stream is not the CLI's"
        );
    }
}
