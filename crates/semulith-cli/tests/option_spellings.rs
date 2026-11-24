//! The real binary reads what its usage says (`P4-SYSTEM.14` a50-c1): `--name VALUE` and
//! `--name=VALUE` are one request, and a value option with no value is refused by name.
//!
//! The guest these tests run is built here, from the tracked `svade-forms` program the verify crate
//! embeds, never read from `evidence/`: the captures stay local and ignored, so a fresh clone holds
//! no case's `guest.elf` (`GEN-UNTRACK.3` d).

use std::path::PathBuf;
use std::process::{Command, Output};

use semulith_verify::guests_rv64gc::GUESTS;

/// The tracked `svade-forms` guest as an ELF the laboratory's loader reads: one `PT_LOAD` segment at
/// the entry, then the section header table the loader requires, in the compact layout of the loader's
/// own round-trip fixture (`semulith_verify::elf`'s tests), not `scripts/riscv_asm.py`'s padded one.
/// Its program bytes and entry equal those of `evidence/rv64gc-svade-v2/guest.elf`, and they are all
/// the loader hands to `run`. Written under Cargo's scratch directory for integration tests, inside the
/// target directory on the repository's volume, one file per test, since the tests run in parallel.
fn svade_guest(test: &str) -> PathBuf {
    let guest = GUESTS
        .iter()
        .find(|g| g.name == "svade-forms")
        .expect("the verify crate embeds the svade-forms guest");
    let path =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("option-spellings-{test}.elf"));
    std::fs::write(&path, elf64(guest.entry, guest.image)).unwrap();
    path
}

/// EHDR, one PHDR, the payload, the section-name table and three zeroed section headers.
fn elf64(entry: u64, payload: &[u8]) -> Vec<u8> {
    const EHDR: u64 = 64;
    const PHDR: u64 = 56;
    let names = b"\0.text\0.shstrtab\0";
    let text = EHDR + PHDR;
    let shoff = text + payload.len() as u64 + names.len() as u64;
    let mut out = vec![0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    out.extend_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    out.extend_from_slice(&243u16.to_le_bytes()); // EM_RISCV
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(&EHDR.to_le_bytes());
    out.extend_from_slice(&shoff.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for half in [EHDR as u16, PHDR as u16, 1, 64, 3, 2] {
        out.extend_from_slice(&half.to_le_bytes());
    }
    out.extend_from_slice(&1u32.to_le_bytes()); // PT_LOAD
    out.extend_from_slice(&7u32.to_le_bytes()); // R|W|X
    for word in [
        text,
        entry,
        entry,
        payload.len() as u64,
        payload.len() as u64,
        0x1000,
    ] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(payload);
    out.extend_from_slice(names);
    out.extend_from_slice(&[0u8; 3 * 64]);
    out
}

/// Runs the CLI binary Cargo built for these tests. Cargo names its path; where Cargo puts test executables is
/// not an interface (1.100 moved them, and a path climbed from this test's own executable found nothing).
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn run_reads_both_spellings_the_same() {
    let elf = svade_guest("spellings");
    let elf = elf.to_str().unwrap();
    let spaced = cli(&["run", elf, "--profile", "rv64gc-lab-v0", "--steps", "3"]);
    let joined = cli(&["run", elf, "--profile=rv64gc-lab-v0", "--steps=3"]);
    assert!(
        joined.status.success(),
        "{}",
        String::from_utf8_lossy(&joined.stderr)
    );
    assert!(!joined.stdout.is_empty());
    assert_eq!(spaced.stdout, joined.stdout);
    assert_eq!(spaced.status.code(), joined.status.code());
}

#[test]
fn bundle_reads_both_spellings_the_same() {
    let spaced = cli(&[
        "bundle",
        "--guest",
        "a-lrsc-pair",
        "--mutate",
        "none",
        "--profile",
        "rv64gc-lab-v0",
    ]);
    let joined = cli(&[
        "bundle",
        "--guest=a-lrsc-pair",
        "--mutate=none",
        "--profile=rv64gc-lab-v0",
    ]);
    assert!(
        joined.status.success(),
        "{}",
        String::from_utf8_lossy(&joined.stderr)
    );
    assert_eq!(spaced.stdout, joined.stdout);
}

#[test]
fn a_value_option_with_no_value_is_a_usage_refusal_by_name() {
    let done = cli(&["bundle", "--guest"]);
    assert_eq!(done.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&done.stderr).starts_with("--guest needs a value\n"));
}

#[test]
fn an_unknown_option_stays_its_commands_refusal() {
    let done = cli(&["run", "x.elf", "--nope"]);
    assert_eq!(done.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&done.stderr).starts_with("run: unknown option --nope\n"));
}

#[test]
fn trace_walks_prints_each_page_table_read_on_its_own_line() {
    let elf = svade_guest("walks");
    let elf = elf.to_str().unwrap();
    let plain = cli(&["run", elf, "--profile", "rv64gc-lab-v0", "--steps", "137"]);
    let walks = cli(&[
        "run",
        elf,
        "--profile",
        "rv64gc-lab-v0",
        "--steps",
        "137",
        "--trace-walks",
    ]);
    assert!(walks.status.success());
    let plain = String::from_utf8_lossy(&plain.stdout);
    let walks = String::from_utf8_lossy(&walks.stdout);
    assert!(!plain.contains("ptw["));
    assert!(walks
        .lines()
        .any(|l| l.starts_with("ptw[0x") && l.contains("] -> 0x")));
    assert!(walks.starts_with(plain.as_ref()));
}
