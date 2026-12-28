//! The `BOARD-GEN` doctrine's driver, ported from `scripts/check_board_gen.sh` (`XTASK.6` slice `6v`), which is now a
//! shim of `cargo xtask check-board-gen`.
//!
//! A board's manifest, composed catalogues, hardware description and map are GENERATED from the canonical definition
//! (`profiles/*/board.sexp`) by `scripts/gen_board.py`; this check regenerates them in memory and refuses the day a
//! committed artifact stops byte-matching its derivation — a hand-edited or stale artifact is a running total. The
//! generator is spawned exactly as the driver spawned it and is not ported. Since `XTASK.13` the controls judge a small
//! frozen tree, never the real board or its units, so a damaged real one fails by its own name (ruling 5): `BOARD-VERDICT`'s
//! frozen definition and three tiny part units, which the generator prefers to the repository's: the eight artifacts emitted,
//! two derivations byte-identical, a faithful generation in sync, three hand-edited artifacts and a moved definition
//! named as DRIFT, an overlapping region, an undeclared device, a clock declared in part, an interrupt source that is not there and a composed catalogue its schema refuses (`GEN-UNTRACK.6`)
//! refused at generation, "no board" told apart from a board whose definition was deleted, and the own controls of the
//! tools a board composes through (`merge_records.py`, `discharge_assumptions.py`, `compose_units.py`), of its probes' generator
//! and of `linux_system.py`, which holds a software system's device tree to the board it names, `linux_disk.py`, which makes such a
//! system's disk and judges what a run left on it, `linux_work.py`, which does a system's work on this host, `linux_network.py`, which is the other machine on its network, `linux_entry.py`, which judges how
//! such a system enters its kernel, `linux_firmware.py`, which judges the firmware below it, `board_rules.py`, which keeps the rules of every board, and `workload_suite.py`, which holds
//! a release's workloads to its task tree. HONEST LIMIT, the script's: it says nothing about whether the definition is TRUE. Each self-test arm is one `tally.arm(` call, the idiom the
//! `DERIVED-COUNTS` arm total counts.

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use crate::harness::{combined, locale_sorted, orphaned_boards, scratch, stale_generated_copies};

/// The frozen definition the controls judge: the one `BOARD-VERDICT`'s controls read, so neither reads the real board.
const FROZEN_BOARD: &str = "scripts/fixtures/board-verdict/board.sexp";
/// Five tiny part units beside it, one record each: `gen_board.part_dirs` prefers a board's sibling units to the repository's.
const FROZEN_PARTS: &str = "scripts/fixtures/board-gen";

/// `python3 scripts/gen_board.py <args>` from the root, stdout and stderr together as `2>&1` joined them.
fn generator(repo: &Path, args: &[&str]) -> (i32, String) {
    combined(
        Command::new("python3")
            .arg("scripts/gen_board.py")
            .args(args)
            .current_dir(repo),
    )
}

/// `python3 <tool> --self-test` from the root: one composition tool's own controls.
fn own_tests(repo: &Path, tool: &str) -> (i32, String) {
    combined(
        Command::new("python3")
            .args([tool, "--self-test"])
            .current_dir(repo),
    )
}

/// The shell's `$(…)`: every trailing newline removed.
fn captured(text: &str) -> &str {
    text.trim_end_matches('\n')
}

/// `cp -r src dst`: a directory tree copied, files and directories.
fn copy_tree(src: &Path, dst: &Path) {
    let _ = fs::create_dir_all(dst);
    let Ok(entries) = fs::read_dir(src) else {
        return;
    };
    for entry in entries.flatten() {
        let target = dst.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            let _ = fs::copy(entry.path(), target);
        }
    }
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

/// `printf '\n;; hand edit\n' >> file`.
fn hand_edit(path: &Path) {
    let mut text = fs::read(path).unwrap_or_default();
    text.extend_from_slice(b"\n;; hand edit\n");
    let _ = fs::write(path, text);
}

/// `p.write_text(p.read_text().replace(a, b))`: every occurrence, as Python's `str.replace` replaces.
fn replace_in(path: &Path, from: &str, to: &str) {
    if let Ok(text) = fs::read_to_string(path) {
        let _ = fs::write(path, text.replace(from, to));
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
            self.report(format!("BOARD-GEN self-test MISS: {name} — expected rc={expected} and no output, got rc={rc}\n{out}"));
            return;
        }
        if rc == expected && out.contains(want) {
            self.pass += 1;
        } else {
            self.fail += 1;
            self.report(format!("BOARD-GEN self-test MISS: {name} — expected rc={expected} (reason: {want}), got rc={rc}\n{out}"));
        }
    }
}

/// What the generator says of the frozen board with `changes` made one after another, and the
/// hardware description that it writes.
fn changed_board(repo: &Path, t: &Path, case: &str, changes: &[(&str, &str)]) -> (i32, String) {
    let (dir, out) = (t.join(case), t.join(format!("{case}-out")));
    let _ = fs::create_dir_all(&dir);
    let mut text = fs::read_to_string(repo.join(FROZEN_BOARD)).unwrap_or_default();
    for (from, to) in changes {
        // an edit whose text is gone would leave the control judging another board
        if !text.contains(from) {
            return (-1, format!("the text to change is gone: {from}"));
        }
        text = text.replacen(from, to, 1);
    }
    let _ = fs::write(dir.join("board.sexp"), text);
    let (dir, shown) = (dir.display().to_string(), out.display().to_string());
    let (rc, said) = generator(repo, &["--board-dir", &dir, "--out-dir", &shown]);
    let hardware = fs::read_to_string(out.join("hardware.sexp")).unwrap_or_default();
    (rc, format!("{said}{hardware}"))
}

/// The controls of a board's clock (`P5-BOARD.15`): the frozen board with a timer block emits it, and a clock declared in
/// part, driven by another device than the one named, or standing still is refused by name.
fn clock_controls(repo: &Path, t: &Path, tally: &mut Tally) {
    let clocked = |case: &str, extra: &[(&str, &str)]| {
        let mut changes = vec![
            ("(unit \"lan9118-lab-v0\")", "(unit \"sifive-clint-lab-v0\")"),
            ("(kind lan9118)", "(kind sifive-clint)"),
            ("(size \"0x100\")", "(size \"0x1_0000\")"),
            // the serial port's line first, and then the timer block's
            ("(interrupt unconnected)", "(interrupt none)"),
            ("(interrupt unconnected)", "(interrupt machine-levels)"),
            (
                "(timers\n    (present false)",
                "(timers\n    (present true)\n    (device \"eth0\")\n    (frequency-hz 1000)\n    (ticks-per-step 1)",
            ),
        ];
        changes.extend_from_slice(extra);
        changed_board(repo, t, &format!("clock-{case}"), &changes)
    };
    let (rc, out) = clocked("whole", &[]);
    tally.arm(
        "GREEN a board with a timer block emits its clock",
        rc,
        0,
        &out,
        "(timers (device \"eth0\") (frequency-hz 1000) (ticks-per-step 1))",
    );
    let (rc, out) = clocked("part", &[("    (frequency-hz 1000)\n", "")]);
    tally.arm(
        "RED a clock declared in part is refused, naming what is missing",
        rc,
        2,
        &out,
        "timers present true, and frequency-hz is missing",
    );
    let (rc, out) = clocked("absent", &[("(present true)", "(present false)")]);
    tally.arm(
        "RED a clock declared and denied is refused, named",
        rc,
        2,
        &out,
        "timers present false, and device, frequency-hz, ticks-per-step is declared",
    );
    let (rc, out) = clocked(
        "levels",
        &[("(interrupt machine-levels)", "(interrupt none)")],
    );
    tally.arm(
        "RED a timer block that drives no level is refused, named",
        rc,
        2,
        &out,
        "timers names ['eth0'], and the devices that drive the hart's machine levels are none",
    );
    let (rc, out) = clocked("still", &[("(ticks-per-step 1)", "(ticks-per-step 0)")]);
    tally.arm(
        "RED a clock that stands still is refused, named",
        rc,
        2,
        &out,
        "a clock has a rate and a pace, each above zero",
    );
}

/// The controls of a board's interrupts (`P7-COMPUTER.2`): the frozen board with a controller and a source emits both, and a
/// controller that nobody drives the levels for, or a source that is absent, taken or nowhere, is refused by name.
fn interrupt_controls(repo: &Path, t: &Path, tally: &mut Tally) {
    let wired = |case: &str, extra: &[(&str, &str)]| {
        let mut changes = vec![
            ("(unit \"lan9118-lab-v0\")", "(unit \"riscv-plic-lab-v0\")"),
            ("(kind lan9118)", "(kind riscv-plic)"),
            ("(base \"0x1002_0000\")", "(base \"0xc00_0000\")"),
            ("(size \"0x100\")", "(size \"0x60_0000\")"),
            ("(interrupt unconnected)", "(interrupt controller-source)\n    (interrupt-source 3)"),
            ("(interrupt unconnected)", "(interrupt external-levels)"),
            (
                "(interrupt-controller\n    (present false)",
                "(interrupt-controller\n    (present true)\n    (device \"eth0\")\n    (sources 4)\n    (priority-bits 2)\n    (context \"hart 0 in machine mode\")",
            ),
        ];
        changes.extend_from_slice(extra);
        changed_board(repo, t, &format!("wired-{case}"), &changes)
    };
    let (rc, out) = wired("whole", &[]);
    let whole = [
        "(interrupt-controller (device \"eth0\") (sources 4) (priority-bits 2) (context \"hart 0 in machine mode\"))",
        "(interrupt controller-source) (interrupt-source 3)",
    ];
    let lost: Vec<&&str> = whole.iter().filter(|want| !out.contains(**want)).collect();
    let rc = if lost.is_empty() { rc } else { 1 };
    tally.arm(
        "GREEN a board with an interrupt controller emits it and its sources",
        rc,
        0,
        &format!("{lost:?} {out}"),
        "[] ",
    );
    for (case, name, change, want) in [
        (
            "part",
            "RED a controller declared in part is refused, naming what is missing",
            ("    (sources 4)\n", ""),
            "interrupt-controller present true, and sources is missing",
        ),
        (
            "levels",
            "RED a controller that drives no level is refused, named",
            ("(interrupt external-levels)", "(interrupt none)"),
            "interrupt-controller names ['eth0'], and the devices that drive the hart's external levels are none",
        ),
        (
            "empty",
            "RED a controller without a source is refused, named",
            ("(sources 4)", "(sources 0)"),
            "a controller has a source",
        ),
        (
            "beyond",
            "RED a source that the controller does not have is refused, named",
            ("(interrupt-source 3)", "(interrupt-source 5)"),
            "is source 5, and the interrupt controller has 4",
        ),
        (
            "nowhere",
            "RED a source without its number is refused, named",
            ("\n    (interrupt-source 3)", ""),
            "declares its interrupt controller-source and no interrupt-source: the two go together",
        ),
        (
            "denied",
            "RED a number on a device that is no source is refused, named",
            ("(interrupt controller-source)", "(interrupt none)"),
            "declares its interrupt none and an interrupt-source: the two go together",
        ),
    ] {
        let (rc, out) = wired(case, &[change]);
        tally.arm(name, rc, 2, &out, want);
    }
    let text = fs::read_to_string(repo.join(FROZEN_BOARD)).unwrap_or_default();
    // the frozen board's second device once more, under another name and at another place, as the source that the serial port is
    let nic = text
        .split("\n\n")
        .find(|part| part.contains("(id \"eth0\")"));
    let second = nic
        .unwrap_or_default()
        .replacen("(id \"eth0\")", "(id \"nic1\")", 1)
        .replacen(
            "(interrupt unconnected)",
            "(interrupt controller-source)\n    (interrupt-source 3)",
            1,
        );
    let region = "(region\n      (name \"nic1\")\n      (base \"0x100\")\n      (size \"0x100\")\n      (kind mmio)\n      (executable false)\n      (device \"nic1\"))";
    let (rc, out) = wired(
        "taken",
        &[(
            "  (memory-map\n",
            format!("{second}\n\n  (memory-map\n    {region}\n").as_str(),
        )],
    );
    tally.arm(
        "RED two devices that are one source are refused, both named",
        rc,
        2,
        &out,
        "devices 'uart0' and 'nic1' are both source 3",
    );
}

/// The RED/GREEN controls over a scratch copy of the frozen tree.
fn self_test(repo: &Path, verbose: bool) -> bool {
    let Ok(t) = scratch(repo, "target/doctrine-selftest", "boardgen") else {
        eprintln!(
            "BOARD-GEN self-test: cannot create a scratch directory under target/doctrine-selftest"
        );
        return false;
    };
    let _ = fs::create_dir_all(t.join("board"));
    let _ = fs::copy(repo.join(FROZEN_BOARD), t.join("board/board.sexp"));
    copy_tree(&repo.join(FROZEN_PARTS), &t);
    let p = |rel: &str| t.join(rel).display().to_string();
    let mut tally = Tally {
        pass: 0,
        fail: 0,
        verbose,
        misses: Vec::new(),
    };
    // GREEN: the generator emits all eight artifacts from the real definition.
    let (rc, out) = generator(repo, &["--board-dir", &p("board"), "--out-dir", &p("out")]);
    tally.arm(
        "GREEN the generator emits the artifacts from the frozen definition",
        rc,
        0,
        captured(&out),
        "8 artifact(s)",
    );
    // GREEN: determinism — a second derivation is byte-identical.
    let _ = Command::new("python3")
        .args([
            "scripts/gen_board.py",
            "--board-dir",
            &p("board"),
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
    // GREEN: a faithful generation is judged in sync.
    let (rc, out) = generator(
        repo,
        &[
            "--check",
            "--board-dir",
            &p("board"),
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
    // RED: a hand-edited hardware description is detected and named.
    copy_tree(&t.join("out"), &t.join("d1"));
    hand_edit(&t.join("d1/hardware.sexp"));
    let (rc, out) = generator(
        repo,
        &["--check", "--board-dir", &p("board"), "--out-dir", &p("d1")],
    );
    tally.arm(
        "RED a hand-edited hardware.sexp is refused, naming DRIFT",
        rc,
        1,
        captured(&out),
        "hardware.sexp: DRIFT",
    );
    // RED: a hand-edited composed catalogue is detected and named.
    copy_tree(&t.join("out"), &t.join("d2"));
    hand_edit(&t.join("d2/requirements.sexp"));
    let (rc, out) = generator(
        repo,
        &["--check", "--board-dir", &p("board"), "--out-dir", &p("d2")],
    );
    tally.arm(
        "RED a hand-edited composed catalogue is refused, naming DRIFT",
        rc,
        1,
        captured(&out),
        "requirements.sexp: DRIFT",
    );
    // RED: a hand-edited manifest is detected and named.
    copy_tree(&t.join("out"), &t.join("d3"));
    hand_edit(&t.join("d3/composition.sexp"));
    let (rc, out) = generator(
        repo,
        &["--check", "--board-dir", &p("board"), "--out-dir", &p("d3")],
    );
    tally.arm(
        "RED a hand-edited manifest is refused, naming DRIFT",
        rc,
        1,
        captured(&out),
        "composition.sexp: DRIFT",
    );
    // RED: a board.sexp edit against stale artifacts is drift, named — the definition moved, the map did not.
    let _ = fs::copy(t.join("board/board.sexp"), t.join("board-moved.sexp"));
    replace_in(
        &t.join("board/board.sexp"),
        "(base \"0x1002_0000\")",
        "(base \"0x1002_1000\")",
    );
    let (rc, out) = generator(
        repo,
        &[
            "--check",
            "--board-dir",
            &p("board"),
            "--out-dir",
            &p("out"),
        ],
    );
    tally.arm(
        "RED a moved definition against stale artifacts is refused, naming DRIFT",
        rc,
        1,
        captured(&out),
        "DRIFT",
    );
    let _ = fs::copy(t.join("board-moved.sexp"), t.join("board/board.sexp"));
    // RED: an overlapping region is refused by name, at generation, before any artifact.
    let _ = fs::create_dir_all(t.join("overlap"));
    let _ = fs::copy(t.join("board/board.sexp"), t.join("overlap/board.sexp"));
    replace_in(
        &t.join("overlap/board.sexp"),
        "(base \"0x1002_0000\")",
        "(base \"0x1001_0800\")",
    );
    let (rc, out) = generator(
        repo,
        &["--board-dir", &p("overlap"), "--out-dir", &p("ovo")],
    );
    tally.arm(
        "RED an overlapping region is refused, naming both regions",
        rc,
        2,
        captured(&out),
        "overlap",
    );
    // RED: a region that runs past the end of the address space is refused by name (P5-BOARD.13).
    let _ = fs::create_dir_all(t.join("wrap"));
    let _ = fs::copy(t.join("board/board.sexp"), t.join("wrap/board.sexp"));
    replace_in(
        &t.join("wrap/board.sexp"),
        "(base \"0x1002_0000\")",
        "(base \"0xffff_ffff_ffff_ff80\")",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("wrap"), "--out-dir", &p("wro")]);
    tally.arm(
        "RED a region past the end of the address space is refused, named",
        rc,
        2,
        captured(&out),
        "runs past the end of the 64-bit address",
    );
    // RED: an mmio region naming an undeclared device is refused by name.
    let _ = fs::create_dir_all(t.join("ghost"));
    let _ = fs::copy(t.join("board/board.sexp"), t.join("ghost/board.sexp"));
    replace_in(
        &t.join("ghost/board.sexp"),
        "(device \"eth0\")",
        "(device \"eth9\")",
    );
    let (rc, out) = generator(repo, &["--board-dir", &p("ghost"), "--out-dir", &p("gho")]);
    tally.arm(
        "RED an mmio region naming an undeclared device is refused by name",
        rc,
        2,
        captured(&out),
        "undeclared device",
    );
    clock_controls(repo, &t, &mut tally);
    interrupt_controls(repo, &t, &mut tally);
    // RED: a part whose requirement loads but composes into a catalogue its schema refuses is refused at generation, by
    // the composed file's name. An untracked board directory is in no index-scoped gate's corpus, so the composer judges
    // what it writes (`GEN-UNTRACK.6`). The parts sit beside their own copy of the definition, which prefers them.
    let _ = fs::create_dir_all(t.join("badpart/board"));
    let _ = fs::copy(repo.join(FROZEN_BOARD), t.join("badpart/board/board.sexp"));
    copy_tree(&repo.join(FROZEN_PARTS), &t.join("badpart"));
    replace_in(
        &t.join("badpart/sifive-uart-lab-v0/requirements.sexp"),
        " (obligation_ids \"OB-UART-MAP\")",
        "",
    );
    let (rc, out) = generator(
        repo,
        &["--board-dir", &p("badpart/board"), "--out-dir", &p("bpo")],
    );
    tally.arm(
        "RED a composed catalogue its schema refuses is refused at generation, by name",
        rc,
        2,
        captured(&out),
        "the composed requirements.sexp is refused",
    );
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
    let _ = fs::create_dir_all(t.join("gone/generated/profiles/a-board"));
    let _ = fs::create_dir_all(t.join("gone/profiles"));
    let _ = fs::write(
        t.join("gone/generated/profiles/a-board/composition.sexp"),
        "(composition)\n",
    );
    let (rc, out) = judge(repo, &t.join("gone"));
    tally.arm(
        "RED a manifest whose board.sexp is gone is refused by name",
        rc,
        1,
        &out,
        "profiles/a-board/board.sexp: missing",
    );
    // RED: a generated file left beside the sources, where it was written before GEN-UNTRACK.14 b, is named.
    for dir in ["two/profiles/a-board", "two/generated/profiles/a-board"] {
        let _ = fs::create_dir_all(t.join(dir));
        let _ = fs::write(t.join(dir).join("map.md"), "a map\n");
    }
    let (rc, out) = judge(repo, &t.join("two"));
    tally.arm(
        "RED a generated file left beside the sources is refused by name",
        rc,
        1,
        &out,
        "profiles/a-board/map.md: a stale copy",
    );
    // The three tools a board composes through carry their own controls, which no gate ran before `P5-BOARD.13` c1.
    let (rc, out) = own_tests(repo, "scripts/merge_records.py");
    tally.arm(
        "GREEN merge_records.py's own controls",
        rc,
        0,
        &out,
        "merge_records --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/discharge_assumptions.py");
    tally.arm(
        "GREEN discharge_assumptions.py's own controls",
        rc,
        0,
        &out,
        "discharge_assumptions --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/gen_probes.py");
    tally.arm(
        "GREEN gen_probes.py's own controls",
        rc,
        0,
        &out,
        "gen_probes --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/linux_system.py");
    tally.arm(
        "GREEN linux_system.py's own controls",
        rc,
        0,
        &out,
        "LINUX-SYSTEM --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/linux_disk.py");
    tally.arm(
        "GREEN linux_disk.py's own controls",
        rc,
        0,
        &out,
        "LINUX-DISK --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/linux_work.py");
    tally.arm(
        "GREEN linux_work.py's own controls",
        rc,
        0,
        &out,
        "LINUX-WORK --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/linux_network.py");
    tally.arm(
        "GREEN linux_network.py's own controls",
        rc,
        0,
        &out,
        "linux_network --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/linux_entry.py");
    tally.arm(
        "GREEN linux_entry.py's own controls",
        rc,
        0,
        &out,
        "LINUX-ENTRY --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/linux_firmware.py");
    tally.arm(
        "GREEN linux_firmware.py's own controls",
        rc,
        0,
        &out,
        "LINUX-FIRMWARE --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/workload_suite.py");
    tally.arm(
        "GREEN workload_suite.py's own controls",
        rc,
        0,
        &out,
        "WORKLOAD-SUITE --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/board_rules.py");
    tally.arm(
        "GREEN board_rules.py's own controls",
        rc,
        0,
        &out,
        "BOARD-RULES --self-test: ",
    );
    let (rc, out) = own_tests(repo, "scripts/compose_units.py");
    tally.arm(
        "GREEN compose_units.py's own controls",
        rc,
        0,
        &out,
        "compose_units --self-test: ",
    );
    let _ = fs::remove_dir_all(&t);
    if verbose {
        println!(
            "BOARD-GEN --self-test: {} pass / {} fail",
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

/// `profiles/*/composition.sexp` with no `board.sexp` beside it. The manifest is only ever generated from a board, so this is
/// a board whose definition was deleted, which must not read as "no board declares itself" (ruling 5: `XTASK.13`).
fn orphaned(root: &Path) -> Vec<String> {
    orphaned_boards(root, "composition.sexp")
        .into_iter()
        .map(|unit| format!("{unit}/board.sexp"))
        .collect()
}

/// The real run's verdict over the units under `root`, as (status, what it prints); the generator runs from `repo`.
fn judge(repo: &Path, root: &Path) -> (i32, String) {
    let stale = stale_generated_copies(root);
    if !stale.is_empty() {
        let names: Vec<String> = stale
            .iter()
            .map(|path| {
                format!(
                    "{path}: a stale copy, generated/{path} is the generated file; delete this one"
                )
            })
            .collect();
        return (
            1,
            format!(
                "{}\nBOARD-GEN: FAIL — a unit's generated document is in two places.",
                names.join("\n")
            ),
        );
    }
    let gone = orphaned(root);
    if !gone.is_empty() {
        let names: Vec<String> = gone
            .iter()
            .map(|path| {
                format!("{path}: missing, though its generated composition.sexp is present")
            })
            .collect();
        return (
            1,
            format!(
                "{}\nBOARD-GEN: FAIL — a board's canonical definition is gone.",
                names.join("\n")
            ),
        );
    }
    let defs = boards(root);
    if defs.is_empty() {
        return (0, "BOARD-GEN: ok (no board declares itself yet)".to_owned());
    }
    let (rc, out) = generator(repo, &["--check"]);
    if rc != 0 {
        return (
            1,
            format!(
                "{}\nBOARD-GEN: FAIL — a generated board artifact is out of sync with its canonical definition.",
                captured(&out)
            ),
        );
    }
    (
        0,
        format!(
            "BOARD-GEN: ok ({} board(s) — manifest, composed catalogues, hardware description and map all byte-exact functions of the canonical definition)",
            defs.len()
        ),
    )
}

/// The software systems of `systems/`, each against the board it names (`P6-LINUX.1`): a device tree is a second map of a
/// board, so it is judged beside the first. With them the contracts for a kernel's entry (`P6-LINUX.3`) and for the
/// firmware (`P6-LINUX.2`), the workloads that a release claims (`P7-COMPUTER.1`), and the rules that every board keeps (`BOARD-COMPOSE.1`). Offline: this reads the documents and
/// no download.
fn systems(repo: &Path) -> (i32, String) {
    let check = |script| {
        combined(
            Command::new("python3")
                .args([script, "--check"])
                .current_dir(repo),
        )
    };
    let said = [
        "scripts/linux_system.py",
        "scripts/linux_entry.py",
        "scripts/linux_firmware.py",
        "scripts/workload_suite.py",
        "scripts/board_rules.py",
    ]
    .map(check);
    // The first that is not 0, whatever its sign: -1 is a check that could not run.
    let rc = said.iter().map(|one| one.0).find(|&rc| rc != 0);
    (rc.unwrap_or(0), said.map(|one| one.1).join("\n"))
}

/// `cargo xtask check-board-gen [--self-test]`: the shell driver's verdict lines and exit statuses.
pub fn run(root: &Path, args: &[String]) -> ExitCode {
    if args.first().is_some_and(|arg| arg == "--self-test") {
        return if self_test(root, true) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    // Re-run the controls before judging: a check that no longer discriminates must refuse, not pass.
    if !self_test(root, false) {
        eprintln!("BOARD-GEN: REFUSED — the check does not discriminate (self-test failed).");
        return ExitCode::from(2);
    }
    let (rc, out) = judge(root, root);
    if rc != 0 {
        eprintln!("{out}");
        return ExitCode::from(1);
    }
    println!("{out}");
    let (rc, out) = systems(root);
    if rc != 0 {
        eprintln!("{}\nBOARD-GEN: FAIL — a software system's documents do not describe the board it names, or the contract for the entry or the firmware is broken, or a suite of workloads does not fit its task tree, or the catalogue of the boards' rules is wrong.", captured(&out));
        return ExitCode::from(1);
    }
    println!("{}", captured(&out));
    ExitCode::SUCCESS
}
