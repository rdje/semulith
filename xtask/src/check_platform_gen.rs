//! The `PLATFORM-GEN` doctrine's driver, ported from `scripts/check_platform_gen.sh` (`XTASK.6` slice `6w`), which is
//! now a shim of `cargo xtask check-platform-gen`.
//!
//! A board's platform capability manifest (`platform.sexp`) is GENERATED from its canonical inputs — the definition, the
//! composed obligations and the processor dossier's pinned digest — by `scripts/gen_platform.py`; this check regenerates
//! it and refuses the day the committed manifest stops byte-matching its derivation, or the day the generator refuses
//! an input (a stale dossier pin, a profile without endianness, a load-region that is not executable RAM, a console
//! claim the wiring contradicts, a missing or invented time fact). The generator is spawned exactly as the driver
//! spawned it and is not ported. Since `XTASK.13` the controls judge a small frozen tree, never the real board or its
//! processor's dossier, so a damaged real one fails by its own name (ruling 5): `BOARD-VERDICT`'s frozen definition and
//! composed obligations, and a frozen profile the generator prefers to the repository's, pinned by the digest of an untracked
//! directory, with the script's mutations (its `sed` and Python edits as the same first-occurrence replacements), and "no
//! board" told apart from a board whose definition was deleted. Each self-test arm is one `tally.arm(` call,
//! the idiom the `DERIVED-COUNTS` arm total counts.

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use crate::harness::{combined, locale_sorted, orphaned_boards, scratch};

/// The frozen definition and composed obligations the controls judge: the ones `BOARD-VERDICT`'s controls read.
const FROZEN_BOARD: &str = "scripts/fixtures/board-verdict";
/// The frozen processor profile: a board's sibling unit, which `gen_platform.read_processor` prefers to the repository's.
const FROZEN_PROFILE: &str = "scripts/fixtures/platform-gen/rv64i-lab-v0/profile.sexp";
/// The frozen unit's release identity (P4-SYSTEM.20 slice a2): the pin's version is held to it.
const FROZEN_IDENTITY: &str = "scripts/fixtures/platform-gen/rv64i-lab-v0/identity.sexp";
/// The records of `rv64gc-lab-v0`'s contract version 5 the export reads, frozen beside the first contract's (P5-BOARD.13 c2a).
const FROZEN_PRIVILEGED: &str =
    "scripts/fixtures/platform-gen/rv64gc-lab-v0/contract-obligations.sexp";
const EMPTY_DIGEST: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// `python3 scripts/gen_platform.py <args>` from the root, stdout and stderr together as `2>&1` joined them.
fn generator(repo: &Path, args: &[&str]) -> (i32, String) {
    combined(
        Command::new("python3")
            .arg("scripts/gen_platform.py")
            .args(args)
            .current_dir(repo),
    )
}

/// The shell's `$(…)`: every trailing newline removed.
fn captured(text: &str) -> &str {
    text.trim_end_matches('\n')
}

/// `diff -r a b` is silent: the same names with the same bytes on both sides, recursively.
fn same_tree(a: &Path, b: &Path) -> bool {
    let names = |dir: &Path| -> Option<Vec<std::ffi::OsString>> {
        let mut v: Vec<_> = fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|e| e.file_name())
            .collect();
        v.sort();
        Some(v)
    };
    let (Some(na), Some(nb)) = (names(a), names(b)) else {
        return false;
    };
    if na != nb {
        return false;
    }
    na.iter().all(|name| {
        let (pa, pb) = (a.join(name), b.join(name));
        match (pa.is_dir(), pb.is_dir()) {
            (true, true) => same_tree(&pa, &pb),
            (false, false) => fs::read(&pa).ok() == fs::read(&pb).ok(),
            _ => false,
        }
    })
}

/// `sed 's/PAT/REPL/' src > dst`: the first occurrence on every line, the pattern being literal text.
fn sed_literal(src: &Path, dst: &Path, pattern: &str, replacement: &str) {
    let text = fs::read_to_string(src).unwrap_or_default();
    let out: String = text
        .split_inclusive('\n')
        .map(|line| line.replacen(pattern, replacement, 1))
        .collect();
    let _ = fs::write(dst, out);
}

/// `sed 's/(dossier-sha256 "[0-9a-f]…")/(dossier-sha256 "<digest>")/' src > dst`: the pin's hex digits — exactly 64 of
/// them, or any run of them — replaced on the first match of every line.
fn sed_pin(src: &Path, dst: &Path, exactly_64: bool, digest: &str) {
    const HEAD: &str = "(dossier-sha256 \"";
    let text = fs::read_to_string(src).unwrap_or_default();
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let mut replaced = false;
        let mut from = 0;
        while let Some(at) = line[from..].find(HEAD) {
            let start = from + at + HEAD.len();
            let hex = line[start..]
                .chars()
                .take_while(char::is_ascii_hexdigit)
                .filter(|c| !c.is_ascii_uppercase())
                .count();
            let end = start + hex;
            if line[end..].starts_with("\")") && (!exactly_64 || hex == 64) {
                out.push_str(&line[..start]);
                out.push_str(digest);
                out.push_str(&line[end..]);
                replaced = true;
                break;
            }
            from = start;
        }
        if !replaced {
            out.push_str(line);
        }
    }
    let _ = fs::write(dst, out);
}

/// `grep -v 'PAT' src > dst`: every line not containing the text.
fn grep_v(src: &Path, dst: &Path, pattern: &str) {
    let text = fs::read_to_string(src).unwrap_or_default();
    let out: String = text
        .split_inclusive('\n')
        .filter(|line| !line.contains(pattern))
        .collect();
    let _ = fs::write(dst, out);
}

fn copy(from: &Path, to_dir: &Path, names: &[&str]) {
    let _ = fs::create_dir_all(to_dir);
    for name in names {
        let _ = fs::copy(from.join(name), to_dir.join(name));
    }
}

struct Tally {
    pass: u32,
    fail: u32,
    verbose: bool,
    /// Every missed arm's report, for a quiet run's refusal (`XTASK.12`).
    misses: Vec<String>,
}

impl Tally {
    /// A missed arm's report: printed at once in a verbose run, kept for a quiet run's refusal (`XTASK.12`).
    fn report(&mut self, report: String) {
        if self.verbose {
            eprintln!("{report}");
        }
        self.misses.push(report);
    }
    /// One arm: the run's exit status must be `expected` and its output must contain `want` — or, with an empty
    /// `want`, there must be no output at all.
    fn arm(&mut self, name: &str, rc: i32, expected: i32, out: &str, want: &str) {
        if want.is_empty() {
            if rc == expected && out.is_empty() {
                self.pass += 1;
                return;
            }
            self.fail += 1;
            self.report(format!("PLATFORM-GEN self-test MISS: {name} — expected rc={expected} and no output, got rc={rc}\n{out}"));
            return;
        }
        if rc == expected && out.contains(want) {
            self.pass += 1;
        } else {
            self.fail += 1;
            self.report(format!("PLATFORM-GEN self-test MISS: {name} — expected rc={expected} (reason: {want}), got rc={rc}\n{out}"));
        }
    }
}

/// The controls of the second contract the export reads (P5-BOARD.13 slice c2a): the frozen board moved onto `rv64gc-lab-v0`
/// exports that processor's facts, and each fact the generator was not taught is refused by the record that states it.
fn privileged_controls(repo: &Path, t: &Path, tally: &mut Tally) {
    let edit = |file: &Path, pairs: &[(&str, &str)]| -> bool {
        let mut text = fs::read_to_string(file).unwrap_or_default();
        // an edit whose text is gone would leave the control judging the unedited board
        let found = pairs.iter().all(|(from, _)| text.contains(from));
        for (from, to) in pairs {
            text = text.replacen(from, to, 1);
        }
        found && fs::write(file, text).is_ok()
    };
    let base = t.join("privileged");
    let (board, unit) = (base.join("board"), base.join("rv64gc-lab-v0"));
    let _ = fs::create_dir_all(&board);
    let _ = fs::create_dir_all(&unit);
    let _ = fs::copy(
        t.join("netboard-lab-v0/board.sexp"),
        board.join("board.sexp"),
    );
    let _ = fs::copy(
        repo.join(FROZEN_PRIVILEGED),
        board.join("contract-obligations.sexp"),
    );
    let _ = fs::copy(repo.join(FROZEN_PROFILE), unit.join("profile.sexp"));
    let _ = fs::copy(repo.join(FROZEN_IDENTITY), unit.join("identity.sexp"));
    let ready = edit(
        &unit.join("profile.sexp"),
        &[
            (
                "(profile (id \"rv64i-lab-v0\")",
                "(profile (id \"rv64gc-lab-v0\")",
            ),
            (
                "(harts 1)",
                "(harts 1) (extensions \"C\") (extensions \"Zicntr\") (extensions \"Sstc\")",
            ),
        ],
    ) && edit(
        &unit.join("identity.sexp"),
        &[(
            "(unit \"rv64i-lab-v0\") (version \"0\")",
            "(unit \"rv64gc-lab-v0\") (version \"2\")",
        )],
    ) && edit(
        &board.join("board.sexp"),
        &[
            (
                "(unit \"rv64i-lab-v0\")\n    (version \"0\")",
                "(unit \"rv64gc-lab-v0\")\n    (version \"2\")",
            ),
            (
                "(contract \"rv64i-lab-env-v0\")\n    (contract-version \"0\")",
                "(contract \"rv64gc-lab-env-v7\")\n    (contract-version \"7\")",
            ),
            (
                "(register-state zeroed-x1-x31)",
                "(register-state cold-reset-state)",
            ),
            (
                "(completion typed-outcome-stop)",
                "(completion idle-or-step-budget)",
            ),
        ],
    );
    let run = |dir: &Path| {
        let out_dir = dir.join("out");
        let (rc, out) = generator(
            repo,
            &[
                "--board-dir",
                &dir.display().to_string(),
                "--out-dir",
                &out_dir.display().to_string(),
            ],
        );
        (
            rc,
            out,
            fs::read_to_string(out_dir.join("platform.sexp")).unwrap_or_default(),
        )
    };
    let (rc, out, manifest) = run(&board);
    let missing: Vec<&str> = [
        "(isa \"rv64ic_zicntr_sstc\")",
        "(extensions \"Zicntr\") (extensions \"Sstc\")",
        "(time (time-source hart-virtual) (ticks-per-step 1)",
        "(timing-fidelity functional-only) (presence offered)",
        "(asynchronous-interrupts hart-internal) (interrupt-controller none)",
        "(register-state cold-reset-state)",
        "(completion idle-or-step-budget)",
        "is an access fault with no side effect",
        "a guest cannot report that it finished",
        "ECALL and EBREAK trap to the guest's own handler",
    ]
    .into_iter()
    .filter(|want| !manifest.contains(want))
    .collect();
    let (rc, out) = if ready && missing.is_empty() {
        (rc, out)
    } else {
        (
            1,
            format!("inputs edited: {ready}; not in the manifest: {missing:?}\n{out}"),
        )
    };
    tally.arm(
        "GREEN a board on the privileged processor exports that processor's facts",
        rc,
        0,
        captured(&out),
        "platform.sexp generated",
    );
    // RED: each a copy of that board with one fact changed; the refusal names the record, or the field, that states it.
    let changed = |case: &str, file: &str, from: &str, to: &str| {
        let case = t.join(format!("privileged-{case}"));
        copy(
            &board,
            &case.join("board"),
            &["board.sexp", "contract-obligations.sexp"],
        );
        copy(
            &unit,
            &case.join("rv64gc-lab-v0"),
            &["profile.sexp", "identity.sexp"],
        );
        if edit(&case.join("board").join(file), &[(from, to)]) {
            let (rc, out, _) = run(&case.join("board"));
            (rc, captured(&out).to_owned())
        } else {
            (-1, format!("the text to change is not in {file}: {from}"))
        }
    };
    let (rc, out) = changed(
        "time",
        "contract-obligations.sexp",
        "(name host_time_visible) (value (false))",
        "(name host_time_visible) (value (true))",
    );
    tally.arm(
        "RED host time visible to the guest is refused, named",
        rc,
        2,
        &out,
        "OB-GC-ENV-VIRTUAL-TIME-V6 pins host_time_visible True",
    );
    let (rc, out) = changed(
        "source",
        "contract-obligations.sexp",
        "(name machine_driven_levels) (value (strs \"MSIP\" \"MTIP\" \"MEIP\" \"SEIP\"))",
        "(name machine_driven_levels) (value (strs \"MSIP\" \"MTIP\" \"MEIP\" \"SEIP\" \"SSIP\"))",
    );
    tally.arm(
        "RED a driven level the generator was not taught is refused, named",
        rc,
        2,
        &out,
        "OB-GC-ENV-INTERRUPT-SOURCES-V6 pins machine_driven_levels",
    );
    let (rc, out) = changed(
        "version",
        "contract-obligations.sexp",
        "(id \"OB-GC-ENV-EVENT-DELIVERY-V7\")",
        "(id \"OB-GC-ENV-EVENT-DELIVERY-V9\")",
    );
    tally.arm(
        "RED a contract version the generator was not taught is refused, named",
        rc,
        2,
        &out,
        "obligation 'OB-GC-ENV-EVENT-DELIVERY-V7' is absent",
    );
    let (rc, out) = changed(
        "fetch",
        "contract-obligations.sexp",
        "\"StorePermission\" \"Fetch\"",
        "\"StorePermission\"",
    );
    tally.arm(
        "RED a device that answers instruction fetches is refused, named",
        rc,
        2,
        &out,
        "OB-GC-ENV-DATA-ACCESS-V4 pins device_refuses",
    );
    let (rc, out) = changed(
        "two",
        "contract-obligations.sexp",
        "(id \"OB-GC-ENV-ORDERING-V7\")",
        "(id \"OB-ENV-ORDERING\")",
    );
    tally.arm(
        "RED a unit with records of two contracts is refused, named",
        rc,
        2,
        &out,
        "records of 2 environment contracts",
    );
    let (rc, out) = changed(
        "stop",
        "board.sexp",
        "(completion idle-or-step-budget)",
        "(completion typed-outcome-stop)",
    );
    tally.arm(
        "RED a stop the processor does not offer is refused, named",
        rc,
        2,
        &out,
        "completion 'typed-outcome-stop' is not what processor 'rv64gc-lab-v0' offers",
    );
    let (rc, out) = changed(
        "reset",
        "board.sexp",
        "(register-state cold-reset-state)",
        "(register-state zeroed-x1-x31)",
    );
    tally.arm(
        "RED the first processor's reset state is refused, named",
        rc,
        2,
        &out,
        "register-state 'zeroed-x1-x31' is not what processor 'rv64gc-lab-v0' offers",
    );
    let (rc, out) = changed(
        "clock",
        "../rv64gc-lab-v0/profile.sexp",
        "(extensions \"Sstc\")",
        "",
    );
    tally.arm(
        "RED a clock with no extension that owns it is refused, named",
        rc,
        2,
        &out,
        "rv64gc-lab-v0 has no Sstc",
    );
    // A board with a timer block (`P5-BOARD.15`): `mtime` is its clock and a test device its end, on the second contract alone.
    let clock = [
        ("  (memory-map\n", "  (device\n    (id \"clint0\")\n    (unit \"sifive-clint-lab-v0\")\n    (kind sifive-clint)\n    (material \"SIFIVE-FU540-C000\")\n    (revision \"v1p5\")\n    (sha256 \"0000000000000000000000000000000000000000000000000000000000000000\")\n    (access-widths 32)\n    (interrupt machine-levels)\n    (backend\n      (rx none)\n      (tx none)))\n\n  (memory-map\n    (region\n      (name \"clint0\")\n      (base \"0x1_0000\")\n      (size \"0x1_0000\")\n      (kind mmio)\n      (executable false)\n      (device \"clint0\"))\n"),
        ("(timers\n    (present false)", "(timers\n    (present true)\n    (device \"clint0\")\n    (frequency-hz 1000)\n    (ticks-per-step 1)"),
    ];
    let on = |case: &str, from: &Path, unit: Option<&Path>, extra: &[(&str, &str)]| {
        let dir = t.join(format!("clocked-{case}"));
        copy(
            from,
            &dir.join("board"),
            &["board.sexp", "contract-obligations.sexp"],
        );
        if let Some(unit) = unit {
            let name = unit.file_name().unwrap_or_default();
            copy(unit, &dir.join(name), &["profile.sexp", "identity.sexp"]);
        }
        let mut pairs = clock.to_vec();
        pairs.extend_from_slice(extra);
        if edit(&dir.join("board/board.sexp"), &pairs) {
            let (rc, out, manifest) = run(&dir.join("board"));
            (rc, format!("{out}{manifest}"))
        } else {
            (-1, "a text to change is gone".to_owned())
        }
    };
    let (rc, out) = on("bare", &board, Some(&unit), &[]);
    let whole = [
        "(time (time-source timer-block) (device \"clint0\") (frequency-hz 1000) (ticks-per-step 1)",
        "(asynchronous-interrupts hart-and-timer-block) (interrupt-controller none)",
        "(completion idle-or-step-budget)",
        "a guest cannot report that it finished",
    ];
    let lost: Vec<&&str> = whole.iter().filter(|want| !out.contains(**want)).collect();
    let (rc, out) = if lost.is_empty() {
        (rc, out)
    } else {
        (1, format!("not in the manifest: {lost:?}\n{out}"))
    };
    tally.arm(
        "GREEN a timer block is the board's clock",
        rc,
        0,
        &out,
        "platform.sexp generated",
    );
    let ends = [
        ("(unit \"lan9118-lab-v0\")", "(unit \"sifive-test-lab-v0\")"),
        ("(kind lan9118)", "(kind sifive-test)"),
        (
            "(completion idle-or-step-budget)",
            "(completion test-device-or-idle-or-step-budget)",
        ),
    ];
    let (rc, out) = on("test", &board, Some(&unit), &ends);
    tally.arm(
        "GREEN a test device is a way to end a run",
        rc,
        0,
        &out,
        "a guest that does not use the test device ends its run",
    );
    let (rc, out) = on("end", &board, Some(&unit), &ends[..2]);
    tally.arm(
        "RED a test device the board's test control does not name is refused, named",
        rc,
        2,
        &out,
        "completion 'idle-or-step-budget' is not what processor 'rv64gc-lab-v0' offers",
    );
    // A board whose devices interrupt through a controller (`P7-COMPUTER.2`).
    let wired = [
        ("(interrupt unconnected)", "(interrupt controller-source)\n    (interrupt-source 3)"),
        ("(unit \"lan9118-lab-v0\")", "(unit \"sifive-test-lab-v0\")"),
        ("(kind lan9118)", "(kind sifive-test)"),
        ("(completion idle-or-step-budget)", "(completion test-device-or-idle-or-step-budget)"),
        ("  (memory-map\n", "  (device\n    (id \"plic0\")\n    (unit \"riscv-plic-lab-v0\")\n    (kind riscv-plic)\n    (material \"RVI-PLIC\")\n    (revision \"1\")\n    (sha256 \"0000000000000000000000000000000000000000000000000000000000000000\")\n    (access-widths 32)\n    (interrupt external-levels)\n    (backend\n      (rx none)\n      (tx none)))\n\n  (memory-map\n    (region\n      (name \"plic0\")\n      (base \"0xc00_0000\")\n      (size \"0x60_0000\")\n      (kind mmio)\n      (executable false)\n      (device \"plic0\"))\n"),
        ("(interrupt-controller\n    (present false)", "(interrupt-controller\n    (present true)\n    (device \"plic0\")\n    (sources 4)\n    (priority-bits 2)\n    (context \"hart 0 in machine mode\")"),
    ];
    let (rc, out) = on("wired", &board, Some(&unit), &wired);
    let whole = [
        "(asynchronous-interrupts hart-and-devices) (interrupt-controller riscv-plic) (device \"plic0\") (sources 4) (priority-bits 2) (context \"hart 0 in machine mode\")",
        "(interrupt controller-source) (interrupt-source 3)",
        "through plic0; no other device does",
    ];
    let lost: Vec<&&str> = whole.iter().filter(|want| !out.contains(**want)).collect();
    let (rc, out) = if lost.is_empty() {
        (rc, out)
    } else {
        (1, format!("not in the manifest: {lost:?}\n{out}"))
    };
    tally.arm(
        "GREEN a controller and what interrupts through it are in the manifest",
        rc,
        0,
        &out,
        "platform.sexp generated",
    );
    let (rc, out) = on(
        "first",
        &t.join("netboard-lab-v0"),
        Some(&t.join("rv64i-lab-v0")),
        &[],
    );
    tally.arm(
        "RED a timer block on the processor without interrupts is refused, named",
        rc,
        2,
        &out,
        "the board declares no absence of timers, and this export does not describe that yet",
    );
}

/// The RED/GREEN controls over a scratch copy of the real board: the definition and the composed obligations the export
/// derives from (the processor unit resolves to the repository's dossier, so the digest pin verifies live).
fn self_test(repo: &Path, verbose: bool) -> bool {
    let Ok(t) = scratch(repo, "target/doctrine-selftest", "platformgen") else {
        eprintln!("PLATFORM-GEN self-test: cannot create a scratch directory under target/doctrine-selftest");
        return false;
    };
    // Every board here sits beside the frozen profile. Its directory is untracked, so its dossier digest is the empty one,
    // and the frozen board is pinned to that: the pin stays load-bearing, and the real dossier is never read.
    let board = t.join("netboard-lab-v0");
    let _ = fs::create_dir_all(&board);
    let _ = fs::create_dir_all(t.join("rv64i-lab-v0"));
    let _ = fs::copy(
        repo.join(FROZEN_PROFILE),
        t.join("rv64i-lab-v0/profile.sexp"),
    );
    let _ = fs::copy(
        repo.join(FROZEN_IDENTITY),
        t.join("rv64i-lab-v0/identity.sexp"),
    );
    sed_pin(
        &repo.join(FROZEN_BOARD).join("board.sexp"),
        &board.join("board.sexp"),
        false,
        EMPTY_DIGEST,
    );
    copy(
        &repo.join(FROZEN_BOARD),
        &board,
        &["contract-obligations.sexp"],
    );
    let p = |rel: &str| t.join(rel).display().to_string();
    let mut tally = Tally {
        pass: 0,
        fail: 0,
        verbose,
        misses: Vec::new(),
    };
    // GREEN: the generator emits the manifest from the frozen inputs.
    let (rc, out) = generator(
        repo,
        &["--board-dir", &p("netboard-lab-v0"), "--out-dir", &p("out")],
    );
    tally.arm(
        "GREEN the generator emits the manifest from the frozen inputs",
        rc,
        0,
        captured(&out),
        "platform.sexp generated",
    );
    // GREEN: determinism — a second derivation is byte-identical.
    let _ = Command::new("python3")
        .args([
            "scripts/gen_platform.py",
            "--board-dir",
            &p("netboard-lab-v0"),
            "--out-dir",
            &p("out2"),
        ])
        .current_dir(repo)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let (rc, out) = if same_tree(&t.join("out"), &t.join("out2")) {
        (0, String::new())
    } else {
        (1, "nondeterministic".to_owned())
    };
    tally.arm("GREEN two derivations are byte-identical", rc, 0, &out, "");
    // GREEN: a faithful generation is judged in sync — derive, then re-derive against it.
    let (rc, out) = generator(
        repo,
        &[
            "--check",
            "--board-dir",
            &p("netboard-lab-v0"),
            "--out-dir",
            &p("out"),
        ],
    );
    tally.arm(
        "GREEN a faithful generation is judged in sync",
        rc,
        0,
        captured(&out),
        "byte-exact",
    );
    // RED: a hand-edited manifest is detected and named: the generation just judged in sync, with one comment added.
    copy(&t.join("out"), &t.join("d1"), &["platform.sexp"]);
    let mut edited = fs::read(t.join("d1/platform.sexp")).unwrap_or_default();
    edited.extend_from_slice(b"\n;; hand edit\n");
    let _ = fs::write(t.join("d1/platform.sexp"), edited);
    let (rc, out) = generator(
        repo,
        &[
            "--check",
            "--board-dir",
            &p("netboard-lab-v0"),
            "--out-dir",
            &p("d1"),
        ],
    );
    tally.arm(
        "RED a hand-edited platform.sexp is refused, naming DRIFT",
        rc,
        1,
        captured(&out),
        "platform.sexp: DRIFT",
    );
    // RED: a board.sexp edit against that same generation is drift, named: the definition moved, the export did not.
    let _ = fs::copy(board.join("board.sexp"), t.join("board-kept.sexp"));
    sed_literal(
        &t.join("board-kept.sexp"),
        &board.join("board.sexp"),
        "(id \"netboard-lab-v0\")",
        "(id \"netboard-lab-v9\")",
    );
    let (rc, out) = generator(
        repo,
        &[
            "--check",
            "--board-dir",
            &p("netboard-lab-v0"),
            "--out-dir",
            &p("out"),
        ],
    );
    tally.arm(
        "RED a moved definition against a stale export is refused, naming DRIFT",
        rc,
        1,
        captured(&out),
        "DRIFT",
    );
    let _ = fs::copy(t.join("board-kept.sexp"), board.join("board.sexp"));
    // RED: a stale dossier pin is refused by name — the pin is load-bearing, not display.
    copy(&board, &t.join("d3"), &["contract-obligations.sexp"]);
    sed_pin(
        &board.join("board.sexp"),
        &t.join("d3/board.sexp"),
        true,
        "0000000000000000000000000000000000000000000000000000000000000000",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("d3"), "--out-dir", &p("d3o")]);
    tally.arm(
        "RED a stale dossier-sha256 pin is refused, named",
        rc,
        2,
        captured(&out),
        "STALE",
    );
    // RED: the pin's version is held to the unit's identity (P4-SYSTEM.20 slice a2): a board pinning a version the unit
    // does not name is refused by name. Only the processor's version line is indented four spaces.
    copy(&board, &t.join("d5"), &["contract-obligations.sexp"]);
    sed_literal(
        &board.join("board.sexp"),
        &t.join("d5/board.sexp"),
        "    (version \"0\")",
        "    (version \"9\")",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("d5"), "--out-dir", &p("d5o")]);
    tally.arm(
        "RED a processor version the unit's identity does not name is refused, named",
        rc,
        2,
        captured(&out),
        "version pin DISAGREES",
    );
    // RED: a processor unit with no identity states no version to hold the pin to, and is refused by name.
    copy(
        &board,
        &t.join("d6/units/netboard-lab-v0"),
        &["board.sexp", "contract-obligations.sexp"],
    );
    let _ = fs::create_dir_all(t.join("d6/units/rv64i-lab-v0"));
    let _ = fs::copy(
        repo.join(FROZEN_PROFILE),
        t.join("d6/units/rv64i-lab-v0/profile.sexp"),
    );
    let (rc, out) = generator(
        repo,
        &[
            "--board-dir",
            &p("d6/units/netboard-lab-v0"),
            "--out-dir",
            &p("d6o"),
        ],
    );
    tally.arm(
        "RED a processor unit with no identity.sexp is refused, named",
        rc,
        2,
        captured(&out),
        "identity.sexp is missing",
    );
    // RED: a processor profile without endianness is refused by name — the untracked sibling unit hashes zero inputs,
    // so the pin is set to that digest and the arm isolates the endianness refusal from the pin refusal.
    copy(
        &board,
        &t.join("d4/units/netboard-lab-v0"),
        &["contract-obligations.sexp"],
    );
    let _ = fs::create_dir_all(t.join("d4/units/rv64i-lab-v0"));
    let _ = fs::copy(
        repo.join(FROZEN_IDENTITY),
        t.join("d4/units/rv64i-lab-v0/identity.sexp"),
    );
    if let Ok(src) = fs::read_to_string(repo.join(FROZEN_PROFILE)) {
        if src.contains("(endianness little) ") {
            let _ = fs::write(
                t.join("d4/units/rv64i-lab-v0/profile.sexp"),
                src.replace("(endianness little) ", ""),
            );
        }
    }
    sed_pin(
        &board.join("board.sexp"),
        &t.join("d4/units/netboard-lab-v0/board.sexp"),
        false,
        EMPTY_DIGEST,
    );
    let (rc, out) = generator(
        repo,
        &[
            "--board-dir",
            &p("d4/units/netboard-lab-v0"),
            "--out-dir",
            &p("d4o"),
        ],
    );
    tally.arm(
        "RED a profile without endianness is refused, naming the owner",
        rc,
        2,
        captured(&out),
        "'endianness' is absent",
    );
    // RED: a boot load-region that is not executable RAM is refused by name.
    copy(&board, &t.join("d5"), &["contract-obligations.sexp"]);
    sed_literal(
        &board.join("board.sexp"),
        &t.join("d5/board.sexp"),
        "(load-region \"ram0\")",
        "(load-region \"eth0\")",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("d5"), "--out-dir", &p("d5o")]);
    tally.arm(
        "RED a load-region that is not executable RAM is refused",
        rc,
        2,
        captured(&out),
        "executable RAM",
    );
    // RED: a test-control claim the wiring contradicts — console capture over a recording sink.
    copy(&board, &t.join("d6"), &["contract-obligations.sexp"]);
    if let Ok(src) = fs::read_to_string(board.join("board.sexp")) {
        let _ = fs::write(
            t.join("d6/board.sexp"),
            src.replace("(tx host-console)", "(tx recording-sink)"),
        );
    }
    let (rc, out) = generator(repo, &["--board-dir", &p("d6"), "--out-dir", &p("d6o")]);
    tally.arm(
        "RED console capture without a host-console backend is refused",
        rc,
        2,
        captured(&out),
        "host-console",
    );
    // RED: a composed unit missing the obligation the time facts derive from is refused by name.
    copy(&board, &t.join("d7"), &["board.sexp"]);
    grep_v(
        &board.join("contract-obligations.sexp"),
        &t.join("d7/contract-obligations.sexp"),
        "(id \"OB-ENV-VIRTUAL-TIME\")",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("d7"), "--out-dir", &p("d7o")]);
    tally.arm(
        "RED a missing time obligation is refused, named",
        rc,
        2,
        captured(&out),
        "OB-ENV-VIRTUAL-TIME",
    );
    // RED: a time source other than "none" is a shape the generator cannot emit.
    copy(&board, &t.join("d8"), &["board.sexp"]);
    sed_literal(
        &board.join("contract-obligations.sexp"),
        &t.join("d8/contract-obligations.sexp"),
        "(name time_source) (value (str \"none\"))",
        "(name time_source) (value (str \"host\"))",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("d8"), "--out-dir", &p("d8o")]);
    tally.arm(
        "RED a non-none time source is refused, named",
        rc,
        2,
        captured(&out),
        "other than",
    );
    privileged_controls(repo, &t, &mut tally);
    // GREEN: a tree that declares no board reads as one, and says so.
    let _ = fs::create_dir_all(t.join("none/profiles/a-unit"));
    let (rc, out) = judge(repo, &t.join("none"));
    tally.arm(
        "GREEN a tree with no board reads as none",
        rc,
        0,
        &out,
        "no board declares itself yet",
    );
    // RED: a generated manifest with no definition beside it is a deleted board, not "no board", and it is named.
    let _ = fs::create_dir_all(t.join("gone/profiles"));
    let _ = fs::create_dir_all(t.join("gone/generated/profiles/a-board"));
    let _ = fs::write(
        t.join("gone/generated/profiles/a-board/platform.sexp"),
        "(platform)\n",
    );
    let (rc, out) = judge(repo, &t.join("gone"));
    tally.arm(
        "RED a manifest whose board.sexp is gone is refused by name",
        rc,
        1,
        &out,
        "profiles/a-board/board.sexp: missing",
    );
    let _ = fs::remove_dir_all(&t);
    if verbose {
        println!(
            "PLATFORM-GEN --self-test: {} pass / {} fail",
            tally.pass, tally.fail
        );
    } else {
        // A quiet run names every missed arm before the caller's refusal line (`XTASK.12`).
        for report in &tally.misses {
            eprintln!("{report}");
        }
    }
    tally.fail == 0
}

/// `profiles/*/board.sexp`, in the shell glob's order (the locale's collation).
fn boards(root: &Path) -> Vec<String> {
    let found: Vec<String> = fs::read_dir(root.join("profiles"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().join("board.sexp").is_file())
                .map(|e| format!("profiles/{}/board.sexp", e.file_name().to_string_lossy()))
                .collect()
        })
        .unwrap_or_default();
    locale_sorted(found)
}

/// `profiles/*/platform.sexp` with no `board.sexp` beside it. The manifest is only ever generated from a board, so this is a
/// board whose definition was deleted, which must not read as "no board declares itself" (ruling 5: `XTASK.13`).
fn orphaned(root: &Path) -> Vec<String> {
    orphaned_boards(root, "platform.sexp")
        .into_iter()
        .map(|unit| format!("{unit}/board.sexp"))
        .collect()
}

/// The real run's verdict over the units under `root`, as (status, what it prints); the generator runs from `repo`.
fn judge(repo: &Path, root: &Path) -> (i32, String) {
    let gone = orphaned(root);
    if !gone.is_empty() {
        let names: Vec<String> = gone
            .iter()
            .map(|path| format!("{path}: missing, though its generated platform.sexp is present"))
            .collect();
        return (
            1,
            format!(
                "{}\nPLATFORM-GEN: FAIL — a board's canonical definition is gone.",
                names.join("\n")
            ),
        );
    }
    let defs = boards(root);
    if defs.is_empty() {
        return (
            0,
            "PLATFORM-GEN: ok (no board declares itself yet)".to_owned(),
        );
    }
    let (rc, out) = generator(repo, &["--check"]);
    if rc != 0 {
        return (
            1,
            format!(
                "{}\nPLATFORM-GEN: FAIL — a platform capability manifest is out of sync with its canonical inputs.",
                captured(&out)
            ),
        );
    }
    (
        0,
        format!(
            "PLATFORM-GEN: ok ({} board(s) — the platform capability manifest is a byte-exact function of its canonical inputs, the dossier pin verified live)",
            defs.len()
        ),
    )
}

/// `cargo xtask check-platform-gen [--self-test]`: the shell driver's verdict lines and exit statuses.
pub fn run(root: &Path, args: &[String]) -> ExitCode {
    if args.first().is_some_and(|arg| arg == "--self-test") {
        return if self_test(root, true) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    if !self_test(root, false) {
        eprintln!("PLATFORM-GEN: REFUSED — the check does not discriminate (self-test failed).");
        return ExitCode::from(2);
    }
    let (rc, out) = judge(root, root);
    if rc != 0 {
        eprintln!("{out}");
        return ExitCode::from(1);
    }
    println!("{out}");
    ExitCode::SUCCESS
}
