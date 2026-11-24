//! The `SHARD-FREEZE` doctrine's driver, ported from `scripts/check_changelog_shards.sh` (`XTASK.6` slice `6ad`), which
//! is now a shim of `cargo xtask check-changelog-shards`.
//!
//! The sharded history (`docs/changelog/shard-*.md`, the two live heads `CHANGELOG.md` and `DEV_NOTES.md`, the archive
//! descriptor) is frozen: a committed shard's bytes never change and it never vanishes, no entry lives twice, the archive's
//! identity and retrieval hold, the predecessor chain is complete. The shard manifest is derived, never read
//! (`GEN-UNTRACK.4` e2): `scripts/shard_manifest.py` derives HEAD's from its immutable shard blobs and the working tree's
//! from the shards on disk, and `scripts/check_history_partition.py` judges the partition against the two and the archive
//! descriptor taken through `git show`; `scripts/history_predecessor.py` judges the chain. All three run as the driver ran
//! them and are not ported. The controls write synthetic shards and heads (a committed state is a `before/` copy), derive
//! their manifests the same way, and run the archive and predecessor probe mutations. Each self-test arm is one
//! `tally.arm(` call, the idiom the `DERIVED-COUNTS` arm total counts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::harness::{combined, scratch};

/// `check_shards <root> <shard dir> <manifest> <previous manifest or ""> <heads…>`, the committed archive descriptor's
/// path (or "") first, as `check_history_partition.py` takes them.
fn check_shards(repo: &Path, previous_archives: &str, args: &[&str], both: bool) -> (i32, String) {
    let mut command = Command::new("python3");
    command
        .arg(repo.join("scripts/check_history_partition.py"))
        .arg(previous_archives)
        .args(args)
        .current_dir(repo);
    if both {
        return combined(&mut command);
    }
    match command
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
    {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        ),
        Err(e) => (-1, e.to_string()),
    }
}

/// The shell's `$(…)`: every trailing newline removed.
fn captured(text: &str) -> &str {
    text.trim_end_matches('\n')
}

/// The published revision whose shard manifest, derived from its tree, must equal the copy recorded in it: the control
/// that an empty or wrong committed derivation, which would make the append-only judgement vacuous, cannot pass.
const RECORDED_REVISION: &str = "becb13cc8ea0e7ec01e4e697b0a6c8844e487e53";

/// `scripts/shard_manifest.py <source…>` written to `file`: the derived manifest's path, or the front door's exit code and
/// combined output when it refuses.
fn derive_manifest(repo: &Path, source: &[&str], file: &Path) -> Result<String, (i32, String)> {
    let output = Command::new("python3")
        .arg("-B")
        .arg(repo.join("scripts/shard_manifest.py"))
        .args(source)
        .current_dir(repo)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| (-1, format!("cannot run scripts/shard_manifest.py: {e}")))?;
    if !output.status.success() {
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        return Err((output.status.code().unwrap_or(-1), text));
    }
    fs::write(file, &output.stdout)
        .map(|()| file.display().to_string())
        .map_err(|e| (-1, format!("cannot write {}: {e}", file.display())))
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, text);
}

/// Which control an arm runs: the partition judge over the scratch tree's derived manifests, a revision's derived
/// manifest against the copy recorded in it, an archive probe mutation, or a predecessor probe run (plain, optimized,
/// or a mutation plain or optimized) — the script's `PREDECESSOR_CONTROL`, `PREDECESSOR_OPTIMIZED` and
/// `ARCHIVE_CONTROL` variables.
#[derive(Clone)]
enum Control {
    Shards,
    Revision(String),
    Archive(String),
    Predecessor {
        mutation: Option<String>,
        optimized: bool,
    },
}

struct Tally<'a> {
    repo: &'a Path,
    root: &'a Path,
    control: Control,
    pass: u32,
    fail: u32,
    verbose: bool,
    /// Every missed arm's report, for a quiet run's refusal (`XTASK.12`).
    misses: Vec<String>,
}

impl Tally<'_> {
    /// A missed arm's report: printed at once in a verbose run, kept for a quiet run's refusal (`XTASK.12`).
    fn report(&mut self, report: String) {
        if self.verbose {
            eprintln!("{report}");
        }
        self.misses.push(report);
    }
    /// The script's `run`.
    fn run(&self) -> (i32, String) {
        match &self.control {
            Control::Predecessor {
                mutation,
                optimized,
            } => {
                let mut command = Command::new("python3");
                if *optimized {
                    command.arg("-O");
                }
                command.arg("scripts/probe_history_predecessor.py");
                if let Some(m) = mutation {
                    command.args(["--mutation", m]);
                }
                combined(command.current_dir(self.repo))
            }
            Control::Archive(mutation) => combined(
                Command::new("python3")
                    .args(["scripts/probe_history_archive.py", "--mutation", mutation])
                    .current_dir(self.repo),
            ),
            Control::Shards => {
                let current = match derive_manifest(
                    self.repo,
                    &["--tree", &self.root.display().to_string()],
                    &self.root.join("current.sha256"),
                ) {
                    Ok(path) => path,
                    Err(refused) => return refused,
                };
                let before = self.root.join("before");
                let prev = if before.is_dir() {
                    match derive_manifest(
                        self.repo,
                        &["--tree", &before.display().to_string()],
                        &self.root.join("prev.sha256"),
                    ) {
                        Ok(path) => path,
                        Err(refused) => return refused,
                    }
                } else {
                    String::new()
                };
                check_shards(
                    self.repo,
                    "",
                    &[
                        &self.root.display().to_string(),
                        "docs/changelog",
                        &current,
                        &prev,
                        "CHANGELOG.md",
                        "DEV_NOTES.md",
                    ],
                    true,
                )
            }
            Control::Revision(revision) => {
                let derived = match derive_manifest(
                    self.repo,
                    &["--revision", revision],
                    &self.root.join("revision.sha256"),
                ) {
                    Ok(path) => fs::read(path).unwrap_or_default(),
                    Err(refused) => return refused,
                };
                let recorded = Command::new("git")
                    .args(["show", &format!("{revision}:docs/changelog/SHARDS.sha256")])
                    .current_dir(self.repo)
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .map(|o| o.stdout);
                let rows = derived.iter().filter(|b| **b == b'\n').count();
                match recorded {
                    Some(recorded) if recorded == derived => (
                        0,
                        format!("DERIVED {revision}: {rows} row(s), equal to the manifest recorded in it"),
                    ),
                    Some(_) => (
                        1,
                        format!("DIFFERS {revision}: the derived manifest ({rows} row(s)) is not the one recorded in it"),
                    ),
                    None => (2, format!("UNRECORDED {revision}: Git cannot show its recorded manifest")),
                }
            }
        }
    }

    /// One arm: the control's run must exit `expected` and contain `want`.
    fn arm(&mut self, name: &str, expected: i32, want: &str) {
        let (rc, out) = self.run();
        let out = captured(&out);
        if rc != expected {
            self.fail += 1;
            self.report(format!(
                "SHARD-FREEZE self-test MISS: {name} expected rc={expected} got rc={rc}\n{out}"
            ));
        } else if !out.contains(want) {
            self.fail += 1;
            self.report(format!("SHARD-FREEZE self-test MISS: {name} right verdict, wrong reason (no {want})\n{out}"));
        } else {
            self.pass += 1;
        }
    }
}

/// The RED/GREEN controls over synthetic shards and heads, their manifests derived as the real run derives them, then a
/// published revision's derivation, then the archive and predecessor probe runs.
fn self_test(repo: &Path, verbose: bool) -> bool {
    let Ok(t) = scratch(repo, "target/doctrine-selftest", "shardfreeze") else {
        eprintln!("SHARD-FREEZE self-test: cannot create a scratch directory under target/doctrine-selftest");
        return false;
    };
    let sdir = t.join("docs/changelog");
    let head = t.join("CHANGELOG.md");
    let head2 = t.join("DEV_NOTES.md");
    // A fresh scratch tree: two shards and both heads, nothing committed.
    let reset = || {
        let _ = fs::remove_dir_all(t.join("docs"));
        let _ = fs::remove_dir_all(t.join("before"));
        write(
            &sdir.join("2026-09-a.md"),
            "# shard\n\n## entry-old\nbody\n",
        );
        write(
            &sdir.join("shard-0001.md"),
            "# shard\n\n## entry-older\nbody\n",
        );
        write(&head, "# CHANGELOG.md\n\n## entry-new\nbody\n");
        write(&head2, "# DEV_NOTES.md\n\n## entry-live\nbody\n");
    };
    // The committed state: the scratch shards as they are now, copied under `before/`.
    let commit = || {
        let committed = t.join("before/docs/changelog");
        let _ = fs::create_dir_all(&committed);
        for entry in fs::read_dir(&sdir).into_iter().flatten().flatten() {
            let _ = fs::copy(entry.path(), committed.join(entry.file_name()));
        }
    };
    let mut tally = Tally {
        repo,
        root: &t,
        control: Control::Shards,
        pass: 0,
        fail: 0,
        verbose,
        misses: Vec::new(),
    };
    reset();
    tally.arm(
        "GREEN frozen shards, nothing committed yet",
        0,
        "__CHECKED__ 2",
    );
    reset();
    commit();
    let mut edited = fs::read(sdir.join("shard-0001.md")).unwrap_or_default();
    edited.push(b'x');
    let _ = fs::write(sdir.join("shard-0001.md"), edited);
    tally.arm("RED   a committed shard edited", 1, "MODIFIED ROW");
    reset();
    write(
        &sdir.join("shard-0002.md"),
        "# shard\n\n## entry-oldest\nbody\n",
    );
    commit();
    let _ = fs::remove_file(sdir.join("shard-0002.md"));
    tally.arm("RED   a committed shard removed", 1, "REMOVED ROW");
    reset();
    write(
        &t.join("docs/other.md"),
        "# not a shard\n\n## entry-elsewhere\nx\n",
    );
    write(
        &sdir.join("nested/shard-0009.md"),
        "# not a shard\n\n## entry-nested\nx\n",
    );
    tally.arm(
        "GREEN a page outside the shard directory is not a shard",
        0,
        "__CHECKED__ 2",
    );
    reset();
    write(
        &sdir.join("shard 0002.md"),
        "# shard\n\n## entry-spaced\nx\n",
    );
    tally.arm(
        "RED   a shard path no manifest row can carry",
        2,
        "cannot be a manifest row",
    );
    reset();
    write(&head, "# CHANGELOG.md\n\n## entry-old\nalso here\n");
    tally.arm(
        "RED   an entry duplicated across head and shard",
        1,
        "DUPLICATED ENTRY",
    );
    reset();
    tally.arm(
        "GREEN two live heads share one frozen partition",
        0,
        "__CHECKED__ 2",
    );
    reset();
    write(
        &sdir.join("shard-0002.md"),
        "# DEV_NOTES shard — probe\n\n## entry-live\nstolen from the live head\n",
    );
    tally.arm(
        "RED   a shard carrying either live head's entry",
        1,
        "DUPLICATED ENTRY",
    );
    reset();
    commit();
    tally.arm("GREEN committed shards unchanged", 0, "__CHECKED__ 2");
    tally.control = Control::Revision(RECORDED_REVISION.to_owned());
    tally.arm(
        "GREEN a published revision derives the manifest recorded in it",
        0,
        "equal to the manifest recorded in it",
    );
    tally.control = Control::Revision("0".repeat(40));
    tally.arm(
        "RED   a revision Git cannot read refuses",
        2,
        "Git read failed",
    );
    tally.control = Control::Archive("green".to_owned());
    tally.arm(
        "GREEN archive green",
        0,
        "identity/retrieval/predecessor/numbering passed",
    );
    tally.control = Control::Archive("missing-object".to_owned());
    tally.arm(
        "RED archive missing-object",
        1,
        "archive object coverage differs",
    );
    tally.control = Control::Archive("object-digest".to_owned());
    tally.arm(
        "RED archive object-digest",
        1,
        "archive object digest differs",
    );
    tally.control = Control::Archive("unknown-field".to_owned());
    tally.arm(
        "RED archive unknown-field",
        1,
        "unknown archive descriptor fields",
    );
    tally.control = Control::Archive("unsafe-path".to_owned());
    tally.arm("RED archive unsafe-path", 1, "unsafe archive path");
    tally.control = Control::Archive("string-count".to_owned());
    tally.arm(
        "RED archive string-count",
        1,
        "archive counts must be positive integers",
    );
    tally.control = Control::Archive("duplicate-key".to_owned());
    tally.arm("RED archive duplicate-key", 1, "duplicate descriptor key");
    tally.control = Control::Archive("oversized-index".to_owned());
    tally.arm(
        "RED archive oversized-index",
        1,
        "archive index exceeds bound",
    );
    tally.control = Control::Archive("duplicate-member".to_owned());
    tally.arm(
        "RED archive duplicate-member",
        1,
        "duplicate archive member",
    );
    tally.control = Control::Archive("extra-member".to_owned());
    tally.arm("RED archive extra-member", 1, "extra archive member");
    tally.control = Control::Archive("unsafe-member".to_owned());
    tally.arm("RED archive unsafe-member", 1, "unsafe archive member path");
    tally.control = Control::Archive("shard-digest".to_owned());
    tally.arm(
        "RED archive shard-digest",
        1,
        "archived shard digest differs",
    );
    tally.control = Control::Archive("expansion-bound".to_owned());
    tally.arm(
        "RED archive expansion-bound",
        1,
        "archive expansion exceeds bound",
    );
    tally.control = Control::Archive("missing-index".to_owned());
    tally.arm("RED archive missing-index", 1, "missing archive index");
    tally.control = Control::Archive("previous-descriptor".to_owned());
    tally.arm(
        "RED archive previous-descriptor",
        1,
        "changed or removed committed archive descriptor",
    );
    tally.control = Control::Archive("duplicate-heading".to_owned());
    tally.arm("RED archive duplicate-heading", 1, "DUPLICATED ENTRY");
    tally.control = Control::Archive("duplicate-location".to_owned());
    tally.arm(
        "RED archive duplicate-location",
        1,
        "DUPLICATE ARCHIVED PATH",
    );
    tally.control = Control::Archive("invalid-deflate".to_owned());
    tally.arm(
        "RED archive invalid-deflate",
        1,
        "unreadable archive object (public normal/optimized)",
    );
    tally.control = Control::Predecessor {
        mutation: None,
        optimized: false,
    };
    tally.arm("GREEN complete predecessor controls", 0, "OK");
    tally.control = Control::Predecessor {
        mutation: None,
        optimized: true,
    };
    tally.arm("GREEN optimized predecessor controls", 0, "OK");
    tally.control = Control::Predecessor {
        mutation: Some("no-predecessor".to_owned()),
        optimized: false,
    };
    tally.arm("RED omitted no-predecessor", 1, "FAILED (failures=");
    tally.control = Control::Predecessor {
        mutation: Some("no-predecessor".to_owned()),
        optimized: true,
    };
    tally.arm(
        "RED optimized omitted no-predecessor",
        1,
        "FAILED (failures=",
    );
    tally.control = Control::Predecessor {
        mutation: Some("no-order".to_owned()),
        optimized: false,
    };
    tally.arm("RED omitted no-order", 1, "FAILED (failures=");
    tally.control = Control::Predecessor {
        mutation: Some("no-order".to_owned()),
        optimized: true,
    };
    tally.arm("RED optimized omitted no-order", 1, "FAILED (failures=");
    tally.control = Control::Predecessor {
        mutation: Some("no-staged-partition".to_owned()),
        optimized: false,
    };
    tally.arm("RED omitted no-staged-partition", 1, "FAILED (failures=");
    tally.control = Control::Predecessor {
        mutation: Some("no-staged-partition".to_owned()),
        optimized: true,
    };
    tally.arm(
        "RED optimized omitted no-staged-partition",
        1,
        "FAILED (failures=",
    );
    tally.control = Control::Predecessor {
        mutation: Some("ignore-git-error".to_owned()),
        optimized: false,
    };
    tally.arm("RED omitted ignore-git-error", 1, "FAILED (failures=");
    tally.control = Control::Predecessor {
        mutation: Some("ignore-git-error".to_owned()),
        optimized: true,
    };
    tally.arm(
        "RED optimized omitted ignore-git-error",
        1,
        "FAILED (failures=",
    );
    tally.control = Control::Predecessor {
        mutation: Some("no-shard-wrapper".to_owned()),
        optimized: false,
    };
    tally.arm("RED omitted no-shard-wrapper", 1, "FAILED (failures=");
    tally.control = Control::Predecessor {
        mutation: Some("no-shard-wrapper".to_owned()),
        optimized: true,
    };
    tally.arm(
        "RED optimized omitted no-shard-wrapper",
        1,
        "FAILED (failures=",
    );
    let _ = fs::remove_dir_all(&t);
    if verbose {
        println!(
            "SHARD-FREEZE --self-test: {} pass / {} fail",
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

/// `git show HEAD:<path> > <file>`, or no file when the object is not there (the shell's `2>/dev/null` kept).
fn committed(root: &Path, object: &str, file: &Path) -> Option<PathBuf> {
    let shown = Command::new("git")
        .args(["show", &format!("HEAD:{object}")])
        .current_dir(root)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match shown {
        Ok(o) if o.status.success() && fs::write(file, &o.stdout).is_ok() => {
            Some(file.to_path_buf())
        }
        _ => {
            let _ = fs::remove_file(file);
            None
        }
    }
}

/// `cargo xtask check-changelog-shards [--self-test]`: the shell driver's verdict lines and exit statuses.
pub fn run(root: &Path, args: &[String]) -> ExitCode {
    if args.first().is_some_and(|arg| arg == "--self-test") {
        return if self_test(root, true) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    if !root.join("CHANGELOG.md").is_file() {
        println!("SHARD-FREEZE: ok (no CHANGELOG.md yet)");
        return ExitCode::SUCCESS;
    }
    if !self_test(root, false) {
        eprintln!("SHARD-FREEZE: REFUSED — the check does not discriminate (self-test failed).");
        return ExitCode::from(2);
    }
    let dir = root.join("target/history-check");
    let _ = fs::create_dir_all(&dir);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let pid = std::process::id();
    let prev_file = dir.join(format!("previous.{pid}-{stamp}"));
    let current_file = dir.join(format!("current.{pid}-{stamp}"));
    let archives_file = dir.join(format!("archives.{pid}-{stamp}"));
    let archives = committed(root, "docs/history/archives.json", &archives_file)
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    // Both manifests derived (`GEN-UNTRACK.4` e2): HEAD's from its immutable shard blobs, the working tree's from disk.
    let derived = derive_manifest(root, &["--revision", "HEAD"], &prev_file).and_then(|prev| {
        derive_manifest(
            root,
            &["--tree", &root.display().to_string()],
            &current_file,
        )
        .map(|current| (prev, current))
    });
    let (prev, current) = match derived {
        Ok(pair) => pair,
        Err((_, why)) => {
            for file in [&prev_file, &current_file, &archives_file] {
                let _ = fs::remove_file(file);
            }
            eprintln!("SHARD-FREEZE: REFUSED — the shard manifest could not be derived, so the freeze cannot be judged.");
            for line in captured(&why).lines() {
                eprintln!("  {line}");
            }
            return ExitCode::from(2);
        }
    };
    let (rc, out) = check_shards(
        root,
        &archives,
        &[
            &root.display().to_string(),
            "docs/changelog",
            &current,
            &prev,
            "CHANGELOG.md",
            "DEV_NOTES.md",
        ],
        false,
    );
    for file in [&prev_file, &current_file, &archives_file] {
        let _ = fs::remove_file(file);
    }
    let out = captured(&out);
    let count = out
        .lines()
        .find_map(|l| l.strip_prefix("__CHECKED__ "))
        .unwrap_or("0");
    let body: Vec<&str> = out
        .lines()
        .filter(|l| !l.starts_with("__CHECKED__ "))
        .collect();
    if rc == 2 {
        eprintln!("SHARD-FREEZE: REFUSED — the shard corpus could not be read, so the freeze cannot be judged.");
        for line in &body {
            eprintln!("  {line}");
        }
        return ExitCode::from(2);
    }
    if rc != 0 {
        eprintln!("SHARD-FREEZE: the sharded history is thawed, incomplete, or rewritten.");
        for line in &body {
            eprintln!("  {line}");
        }
        eprintln!("  Live and archived shards are authoritative. Restore the bytes and committed descriptor");
        eprintln!(
            "  to make the check pass; shard_history.py grows the partition, it never rewrites it."
        );
        return ExitCode::from(1);
    }
    // `predecessor="$(python3 scripts/history_predecessor.py)"`: stdout captured, stderr through.
    let predecessor = Command::new("python3")
        .arg("scripts/history_predecessor.py")
        .current_dir(root)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output();
    let (prc, ptext) = match predecessor {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        ),
        Err(e) => (127, e.to_string()),
    };
    let ptext = captured(&ptext);
    if prc != 0 {
        eprintln!("{ptext}");
        return ExitCode::from(u8::try_from(prc).unwrap_or(1));
    }
    println!("{ptext}");
    println!("SHARD-FREEZE: ok ({count} shard row(s) frozen, 2 heads + shards append-only, exactly partitioned)");
    ExitCode::SUCCESS
}
