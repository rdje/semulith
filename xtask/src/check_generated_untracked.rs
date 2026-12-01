//! The `GENERATED-UNTRACKED` doctrine (`GEN-UNTRACK.2`): no generated artifact is tracked.
//!
//! The director's rule of 2026-11-18 forbids tracking a generated artifact, and when this repository adopted it,
//! 1,055 tracked files fell in its declared generated classes (`decision_generated-artifacts-are-never-tracked.md`).
//! Each generated destination is declared in `.gitignore`. A declared path that is still tracked is owned repair
//! debt: `doctrine/generated_repair_ledger.tsv` names the ignore pattern, how many tracked paths that pattern
//! decides, and the `GEN-UNTRACK` leaf that removes them. The ledger records debt; it grants nothing.
//!
//! The probe judges the index, which is what a commit records, forced additions included: `git add -f` puts an
//! ignored path in the index like any other. Git says which index entries the repository's own ignore files
//! ignore (`git ls-files -ci --exclude-per-directory=.gitignore`, never `--exclude-standard`, so a host's global
//! excludes and `.git/info/exclude` cannot move the verdict) and which pattern decided each one
//! (`git check-ignore --no-index -v`). Then:
//!
//! - every such entry falls under a ledger row, and each row's count is exactly what git decides by its pattern:
//!   more means a generated path was added, fewer means a repair landed without lowering its row;
//! - every row is a rule the root `.gitignore` writes, and still matches a tracked path;
//! - the ledger only shrinks: along its first-parent history and then the staged copy, no version adds a row or
//!   raises a count over its predecessor;
//! - each ignore file in the work tree is the one in the index, because git reads ignore rules from the work
//!   tree, and the verdict must be about what is staged.
//!
//! Each self-test arm is one `tally.arm(` call, the idiom the `DERIVED-COUNTS` arm total counts in a shim's module.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::commit_unit::REPOSITORY_VARIABLES;
use crate::harness::scratch;

/// The repair ledger: one row per ignore pattern that still decides tracked paths.
const LEDGER: &str = "doctrine/generated_repair_ledger.tsv";
/// The ignore file whose rules the ledger may own.
const ROOT_IGNORE: &str = ".gitignore";
/// The prefix of every owning leaf.
const OWNER_PREFIX: &str = "GEN-UNTRACK.";

/// Runs the doctrine: `--self-test` as the first argument runs the arms; anything else runs the check.
/// Exit 0 ok, 1 a tracked generated path or a ledger that does not tell the truth, 2 refused.
pub fn run(root: &Path, args: &[String]) -> ExitCode {
    if args.first().is_some_and(|arg| arg == "--self-test") {
        return if self_test(root, true) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    if !self_test(root, false) {
        eprintln!(
            "GENERATED-UNTRACKED: REFUSED — the check does not discriminate (self-test failed)."
        );
        return ExitCode::from(2);
    }
    let verdict = match probe(root, false) {
        Ok(verdict) => verdict,
        Err(why) => {
            eprintln!("GENERATED-UNTRACKED: REFUSED — {why}");
            return ExitCode::from(2);
        }
    };
    if !verdict.findings.is_empty() {
        eprintln!("GENERATED-UNTRACKED: a generated path is tracked, or the repair ledger does not tell the truth.");
        for finding in &verdict.findings {
            eprintln!("  {finding}");
        }
        eprintln!("  Generated artifacts are never tracked: untrack the path (`git rm --cached`) and regenerate it;");
        eprintln!("  never `git add -f` an ignored path (decision_generated-artifacts-are-never-tracked).");
        return ExitCode::from(1);
    }
    println!("GENERATED-UNTRACKED: ok ({})", verdict.summary());
    ExitCode::SUCCESS
}

/// What one probe found under a root.
struct Verdict {
    /// Index entries the repository's ignore files ignore.
    generated: usize,
    /// Rows in the staged ledger.
    rows: usize,
    /// Ledger versions compared: the committed ones along first-parent history, and the staged one when it differs.
    versions: usize,
    /// One line per breach; empty when the doctrine holds.
    findings: Vec<String>,
}

impl Verdict {
    fn summary(&self) -> String {
        format!(
            "{} generated path(s) still tracked, each owned by one of {} ledger row(s); the ledger never grew across {} version(s)",
            self.generated, self.rows, self.versions
        )
    }
}

/// One ledger row.
struct Row {
    pattern: String,
    tracked: usize,
}

/// Runs git in `root` with global excludes switched off and without optional locks, since inside a pre-commit
/// hook the commit holds the index lock that `git status` would otherwise try to take. A fixture (`isolated`) also drops the variables that
/// would point git at the committing repository when the self-test runs inside a hook; the real check keeps them,
/// because inside a hook they name the index being committed.
fn git(
    root: &Path,
    isolated: bool,
    args: &[&str],
    input: Option<&[u8]>,
) -> Result<(i32, Vec<u8>), String> {
    let mut command = Command::new("git");
    command
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(["-c", "core.excludesFile="])
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if isolated {
        for name in REPOSITORY_VARIABLES {
            command.env_remove(name);
        }
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if let Some(bytes) = input {
        let mut stdin = child.stdin.take().ok_or("git has no stdin")?;
        stdin
            .write_all(bytes)
            .map_err(|error| format!("cannot feed git: {error}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("git did not finish: {error}"))?;
    Ok((output.status.code().unwrap_or(-1), output.stdout))
}

/// Git's output for a command that must succeed.
fn git_ok(root: &Path, isolated: bool, args: &[&str]) -> Result<Vec<u8>, String> {
    let (rc, out) = git(root, isolated, args, None)?;
    if rc == 0 {
        Ok(out)
    } else {
        Err(format!("`git {}` exited {rc}", args.join(" ")))
    }
}

/// The NUL-separated fields of git's `-z` output.
fn fields(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|&byte| byte == 0)
        .filter(|field| !field.is_empty())
        .map(|field| String::from_utf8_lossy(field).into_owned())
        .collect()
}

/// Parses a ledger's text. `at` names the version for findings; rows go to `rows`, defects to `findings`.
fn parse_ledger(text: &str, at: &str, findings: &mut Vec<String>) -> BTreeMap<String, Row> {
    let mut rows = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        let malformed = |why: &str| format!("MALFORMED LEDGER: {at} line {}: {why}", number + 1);
        let [pattern, tracked, owner] = parts[..] else {
            findings.push(malformed(
                "a row is pattern, count and owning leaf, tab-separated",
            ));
            continue;
        };
        let Ok(tracked) = tracked.parse::<usize>() else {
            findings.push(malformed(&format!("`{tracked}` is not a count")));
            continue;
        };
        if pattern.is_empty() || !owner.starts_with(OWNER_PREFIX) {
            findings.push(malformed(&format!(
                "a row needs a pattern and an owner `{OWNER_PREFIX}<n>`"
            )));
            continue;
        }
        if rows
            .insert(
                pattern.to_owned(),
                Row {
                    pattern: pattern.to_owned(),
                    tracked,
                },
            )
            .is_some()
        {
            findings.push(malformed(&format!("`{pattern}` has two rows")));
        }
    }
    rows
}

/// Compares one ledger version with its predecessor: it may drop rows and lower counts, nothing else.
fn compare(
    previous: &BTreeMap<String, Row>,
    next: &BTreeMap<String, Row>,
    at: &str,
    findings: &mut Vec<String>,
) {
    for row in next.values() {
        match previous.get(&row.pattern) {
            None => findings.push(format!("LEDGER GROWTH: {at} adds `{}`", row.pattern)),
            Some(before) if row.tracked > before.tracked => findings.push(format!(
                "LEDGER GROWTH: {at} raises `{}` from {} to {}",
                row.pattern, before.tracked, row.tracked
            )),
            Some(_) => {}
        }
    }
}

/// The ledger's text at `spec` (`<rev>:<path>` or `:<path>` for the index), or the empty string where it is absent.
fn ledger_at(root: &Path, isolated: bool, spec: &str) -> Result<String, String> {
    let (rc, out) = git(root, isolated, &["show", spec], None)?;
    Ok(if rc == 0 {
        String::from_utf8_lossy(&out).into_owned()
    } else {
        String::new()
    })
}

/// Judges the repository at `root`. `Err` refuses: git could not answer.
fn probe(root: &Path, isolated: bool) -> Result<Verdict, String> {
    let mut findings = Vec::new();

    // The ignore files git reads must be the staged ones.
    let status = git_ok(
        root,
        isolated,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--",
            ROOT_IGNORE,
            ":(glob)**/.gitignore",
        ],
    )?;
    for entry in fields(&status) {
        if entry.as_bytes().get(1).is_some_and(|&y| y != b' ') {
            findings.push(format!(
                "UNSTAGED IGNORE RULES: {} differs from the index; stage or revert it, since git reads ignore rules from the work tree",
                entry.get(3..).unwrap_or_default()
            ));
        }
    }

    // The index entries the repository's ignore files ignore, and the rule that decided each.
    let listed = git_ok(
        root,
        isolated,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--ignored",
            "--exclude-per-directory=.gitignore",
        ],
    )?;
    let generated = fields(&listed);
    // Each root rule that decided an entry: its line in the ignore file, and the paths it decided.
    let mut decided: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    if !generated.is_empty() {
        let mut input = generated.join("\0").into_bytes();
        input.push(0);
        let (rc, out) = git(
            root,
            isolated,
            &["check-ignore", "--no-index", "-v", "-z", "--stdin"],
            Some(&input),
        )?;
        if rc != 0 {
            return Err(format!(
                "`git check-ignore` exited {rc} for {} ignored path(s)",
                generated.len()
            ));
        }
        // Records of four fields: source, line, pattern, path.
        let record = fields(&out);
        for chunk in record.chunks(4) {
            let [source, line, pattern, path] = chunk else {
                return Err("`git check-ignore -v -z` printed a short record".to_owned());
            };
            if source == ROOT_IGNORE {
                decided
                    .entry(pattern.clone())
                    .or_insert_with(|| (line.clone(), Vec::new()))
                    .1
                    .push(path.clone());
            } else {
                findings.push(format!(
                    "UNLEDGERED: {path} is generated ({source}:{line} `{pattern}`) and tracked; the ledger owns only rules of {ROOT_IGNORE}"
                ));
            }
        }
    }

    // The staged ledger against what git decides, and against .gitignore.
    let staged_text = ledger_at(root, isolated, &format!(":{LEDGER}"))?;
    let staged = parse_ledger(&staged_text, "the staged ledger", &mut findings);
    let declared: Vec<String> = fs::read_to_string(root.join(ROOT_IGNORE))
        .unwrap_or_default()
        .lines()
        .map(|line| line.trim().to_owned())
        .collect();
    // The paths this index adds over HEAD, to name a forced addition under an owned rule.
    let (rc, added) = git(
        root,
        isolated,
        &["diff", "--cached", "--name-only", "-z", "--diff-filter=A"],
        None,
    )?;
    let added = if rc == 0 { fields(&added) } else { Vec::new() };
    for (pattern, (line, paths)) in &decided {
        let count = paths.len();
        match staged.get(pattern) {
            None => {
                for path in paths {
                    findings.push(format!(
                        "UNLEDGERED: {path} is generated ({ROOT_IGNORE}:{line} `{pattern}`) and tracked, and no ledger row owns it"
                    ));
                }
            }
            Some(row) if count > row.tracked => {
                let new: Vec<&String> = paths.iter().filter(|path| added.contains(path)).collect();
                let named = if new.is_empty() {
                    String::new()
                } else {
                    format!(": {}", new.iter().map(|path| path.as_str()).collect::<Vec<_>>().join(", "))
                };
                findings.push(format!(
                    "ABOVE LEDGER: `{pattern}` decides {count} tracked path(s) and the ledger owns {}; a generated path was added{named}",
                    row.tracked
                ));
            }
            Some(row) if count < row.tracked => findings.push(format!(
                "STALE COUNT: `{pattern}` decides {count} tracked path(s) and the ledger says {}; lower the row to {count}",
                row.tracked
            )),
            Some(_) => {}
        }
    }
    for row in staged.values() {
        if !declared.iter().any(|line| line == &row.pattern) {
            findings.push(format!(
                "UNDECLARED ROW: `{}` is no rule of {ROOT_IGNORE}; the ledger owns only declared destinations",
                row.pattern
            ));
        }
        if !decided.contains_key(&row.pattern) {
            findings.push(format!(
                "STALE ROW: `{}` decides no tracked path; remove the row",
                row.pattern
            ));
        }
    }

    // The ledger only shrinks, along first-parent history and then the staged copy.
    let (rc, log) = git(
        root,
        isolated,
        &[
            "log",
            "--first-parent",
            "--reverse",
            "--format=%H",
            "--",
            LEDGER,
        ],
        None,
    )?;
    let revisions: Vec<String> = if rc == 0 {
        String::from_utf8_lossy(&log)
            .lines()
            .map(str::to_owned)
            .collect()
    } else {
        Vec::new() // no commit yet
    };
    let mut previous: Option<BTreeMap<String, Row>> = None;
    let mut last_text: Option<String> = None;
    let mut versions = 0;
    for revision in &revisions {
        let text = ledger_at(root, isolated, &format!("{revision}:{LEDGER}"))?;
        let at = format!("commit {}", revision.get(..8).unwrap_or(revision));
        let rows = parse_ledger(&text, &at, &mut findings);
        if let Some(before) = &previous {
            compare(before, &rows, &at, &mut findings);
        }
        versions += 1;
        previous = Some(rows);
        last_text = Some(text);
    }
    if last_text.as_deref() != Some(staged_text.as_str()) {
        if let Some(before) = &previous {
            compare(before, &staged, "the staged ledger", &mut findings);
        }
        versions += 1;
    }

    Ok(Verdict {
        generated: generated.len(),
        rows: staged.len(),
        versions,
        findings,
    })
}

/// The self-test's pass and fail counts; `verbose` prints misses on stderr and the summary on stdout.
struct Tally {
    pass: u32,
    fail: u32,
    verbose: bool,
}

impl Tally {
    /// One arm: probing the fixture repository `fixture` must give the verdict `expected` (0 no finding, 1 a
    /// finding), and its findings, or for a green arm its summary, must contain `want`. A refusal is a miss.
    fn arm(&mut self, fixture: &Path, name: &str, expected: i32, want: &str) {
        let (rc, text) = match probe(fixture, true) {
            Ok(verdict) if verdict.findings.is_empty() => (0, verdict.summary()),
            Ok(verdict) => (1, verdict.findings.join("\n")),
            Err(why) => (2, why),
        };
        if rc != expected {
            self.fail += 1;
            if self.verbose {
                eprintln!("GENERATED-UNTRACKED self-test MISS: {name} expected rc={expected} got rc={rc}\n{text}");
            }
        } else if !text.contains(want) {
            self.fail += 1;
            if self.verbose {
                eprintln!("GENERATED-UNTRACKED self-test MISS: {name} right verdict, wrong reason (no {want})\n{text}");
            }
        } else {
            self.pass += 1;
        }
    }
}

/// A fixture repository: a directory under the self-test's scratch with its own git, isolated from any
/// committing repository.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    /// A fresh repository at `base/name`.
    fn new(base: &Path, name: &str) -> std::io::Result<Self> {
        let dir = base.join(name);
        fs::create_dir_all(&dir)?;
        let fixture = Self { dir };
        fixture.git(&["init", "-q"])?;
        Ok(fixture)
    }

    /// Runs git in the fixture; an error unless it exits 0.
    fn git(&self, args: &[&str]) -> std::io::Result<()> {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(&self.dir)
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for name in REPOSITORY_VARIABLES {
            command.env_remove(name);
        }
        let status = command.status()?;
        if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "git {} failed in the fixture",
                args.join(" ")
            )))
        }
    }

    /// Writes `text` at `relative`, creating its directories.
    fn write(&self, relative: &str, text: &str) -> std::io::Result<()> {
        let path = self.dir.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)
    }

    /// Commits everything staged.
    fn commit(&self, message: &str) -> std::io::Result<()> {
        self.git(&["commit", "-q", "--allow-empty", "-m", message])
    }
}

/// The ledger's header, as the real one writes it.
const HEADER: &str = "#pattern\ttracked\towner\n";
/// The fixtures' root ignore rules: one generated destination, `/out/*`.
const IGNORE: &str = "/target\n/out/*\n";

/// A repository with one authored file, the declared destination and an empty ledger, committed.
fn clean(base: &Path, name: &str) -> std::io::Result<Fixture> {
    let repo = Fixture::new(base, name)?;
    repo.write(ROOT_IGNORE, IGNORE)?;
    repo.write("src.txt", "authored\n")?;
    repo.write(LEDGER, HEADER)?;
    repo.git(&["add", ROOT_IGNORE, "src.txt", LEDGER])?;
    repo.commit("clean")?;
    Ok(repo)
}

/// A repository whose two generated files under `/out/*` are tracked and owned by a ledger row, committed. The
/// ledger's first version already holds the row, as the real ledger's first version held the census.
fn owned(base: &Path, name: &str) -> std::io::Result<Fixture> {
    let repo = Fixture::new(base, name)?;
    repo.write(ROOT_IGNORE, IGNORE)?;
    repo.write("src.txt", "authored\n")?;
    repo.write("out/a.bin", "a\n")?;
    repo.write("out/b.bin", "b\n")?;
    repo.write(LEDGER, &format!("{HEADER}/out/*\t2\tGEN-UNTRACK.3\n"))?;
    repo.git(&["add", ROOT_IGNORE, "src.txt", LEDGER])?;
    repo.git(&["add", "-f", "out/a.bin", "out/b.bin"])?;
    repo.commit("owned debt")?;
    Ok(repo)
}

/// Builds every arm's repository under `base`.
fn fixtures(base: &Path) -> std::io::Result<Vec<Fixture>> {
    let mut built = Vec::new();

    built.push(clean(base, "clean")?);
    built.push(owned(base, "owned")?);

    let forced = clean(base, "forced")?;
    forced.write("out/new.bin", "new\n")?;
    forced.git(&["add", "-f", "out/new.bin"])?;
    built.push(forced);

    let above = owned(base, "above")?;
    above.write("out/c.bin", "c\n")?;
    above.git(&["add", "-f", "out/c.bin"])?;
    built.push(above);

    let stale_count = owned(base, "stale-count")?;
    stale_count.git(&["rm", "-q", "--cached", "out/b.bin"])?;
    built.push(stale_count);

    let repaired = owned(base, "repaired")?;
    repaired.git(&["rm", "-q", "--cached", "out/b.bin"])?;
    repaired.write(LEDGER, &format!("{HEADER}/out/*\t1\tGEN-UNTRACK.3\n"))?;
    repaired.git(&["add", LEDGER])?;
    built.push(repaired);

    let stale_row = owned(base, "stale-row")?;
    stale_row.git(&["rm", "-q", "--cached", "out/a.bin", "out/b.bin"])?;
    built.push(stale_row);

    let undeclared = owned(base, "undeclared")?;
    undeclared.write(
        LEDGER,
        &format!("{HEADER}/out/*\t2\tGEN-UNTRACK.3\n/gen/*\t1\tGEN-UNTRACK.4\n"),
    )?;
    undeclared.git(&["add", LEDGER])?;
    built.push(undeclared);

    let new_row = owned(base, "new-row")?;
    new_row.write(ROOT_IGNORE, &format!("{IGNORE}/gen/*\n"))?;
    new_row.write("gen/x.bin", "x\n")?;
    new_row.write(
        LEDGER,
        &format!("{HEADER}/out/*\t2\tGEN-UNTRACK.3\n/gen/*\t1\tGEN-UNTRACK.4\n"),
    )?;
    new_row.git(&["add", ROOT_IGNORE, LEDGER])?;
    new_row.git(&["add", "-f", "gen/x.bin"])?;
    built.push(new_row);

    let history = owned(base, "history")?;
    history.write("out/c.bin", "c\n")?;
    history.write(LEDGER, &format!("{HEADER}/out/*\t3\tGEN-UNTRACK.3\n"))?;
    history.git(&["add", "-f", "out/c.bin"])?;
    history.git(&["add", LEDGER])?;
    history.commit("a commit that grew the ledger, made without the hook")?;
    built.push(history);

    let unstaged = owned(base, "unstaged")?;
    unstaged.write(ROOT_IGNORE, &format!("{IGNORE}/more/*\n"))?;
    built.push(unstaged);

    let malformed = owned(base, "malformed")?;
    malformed.write(LEDGER, &format!("{HEADER}/out/*\t2\n"))?;
    malformed.git(&["add", LEDGER])?;
    built.push(malformed);

    let nested = clean(base, "nested")?;
    nested.write("bench/.gitignore", "x.wasm\n")?;
    nested.write("bench/x.wasm", "wasm\n")?;
    nested.git(&["add", "bench/.gitignore"])?;
    nested.git(&["add", "-f", "bench/x.wasm"])?;
    built.push(nested);

    let local_exclude = clean(base, "local-exclude")?;
    local_exclude.write(".git/info/exclude", "src.txt\n")?;
    built.push(local_exclude);

    Ok(built)
}

/// The arms, each against a fixture repository built fresh under the self-test's scratch. Returns whether every
/// arm held.
fn self_test(root: &Path, verbose: bool) -> bool {
    let mut tally = Tally {
        pass: 0,
        fail: 0,
        verbose,
    };
    let base = match scratch(root, "target/doctrine-selftest", "generated-untracked") {
        Ok(dir) => dir,
        Err(error) => {
            if verbose {
                eprintln!(
                    "GENERATED-UNTRACKED self-test: cannot create a scratch directory: {error}"
                );
            }
            return false;
        }
    };
    let built = match fixtures(&base) {
        Ok(built) => built,
        Err(error) => {
            if verbose {
                eprintln!("GENERATED-UNTRACKED self-test: cannot build the fixtures: {error}");
            }
            let _ = fs::remove_dir_all(&base);
            return false;
        }
    };
    let [clean, owned, forced, above, stale_count, repaired, stale_row, undeclared, new_row, history, unstaged, malformed, nested, local_exclude] =
        &built[..]
    else {
        let _ = fs::remove_dir_all(&base);
        return false;
    };
    tally.arm(
        &clean.dir,
        "GREEN nothing generated is tracked",
        0,
        "0 generated path(s)",
    );
    tally.arm(
        &owned.dir,
        "GREEN tracked generated paths, each owned",
        0,
        "2 generated path(s) still tracked, each owned by one of 1 ledger row(s)",
    );
    tally.arm(
        &forced.dir,
        "RED   a forced addition no row owns",
        1,
        "UNLEDGERED: out/new.bin is generated (.gitignore:2 `/out/*`)",
    );
    tally.arm(
        &above.dir,
        "RED   a forced addition under an owned rule",
        1,
        "ABOVE LEDGER: `/out/*` decides 3 tracked path(s) and the ledger owns 2; a generated path was added: out/c.bin",
    );
    tally.arm(
        &stale_count.dir,
        "RED   a repair that did not lower its row",
        1,
        "STALE COUNT: `/out/*` decides 1",
    );
    tally.arm(
        &repaired.dir,
        "GREEN a repair that lowered its row",
        0,
        "1 generated path(s) still tracked",
    );
    tally.arm(
        &stale_row.dir,
        "RED   a repaired class whose row stayed",
        1,
        "STALE ROW: `/out/*`",
    );
    tally.arm(
        &undeclared.dir,
        "RED   a row for a rule .gitignore does not write",
        1,
        "UNDECLARED ROW: `/gen/*`",
    );
    tally.arm(
        &new_row.dir,
        "RED   a new row in the staged ledger",
        1,
        "LEDGER GROWTH: the staged ledger adds `/gen/*`",
    );
    tally.arm(
        &history.dir,
        "RED   a committed version that raised a count",
        1,
        "raises `/out/*` from 2 to 3",
    );
    tally.arm(
        &unstaged.dir,
        "RED   an ignore rule changed but not staged",
        1,
        "UNSTAGED IGNORE RULES: .gitignore",
    );
    tally.arm(
        &malformed.dir,
        "RED   a row without its owner",
        1,
        "MALFORMED LEDGER: the staged ledger line 2",
    );
    tally.arm(
        &nested.dir,
        "RED   a path a nested ignore file declares",
        1,
        "UNLEDGERED: bench/x.wasm is generated (bench/.gitignore:1",
    );
    tally.arm(
        &local_exclude.dir,
        "GREEN a host's local excludes do not count",
        0,
        "0 generated path(s)",
    );
    let _ = fs::remove_dir_all(&base);
    if verbose {
        println!(
            "GENERATED-UNTRACKED --self-test: {} pass / {} fail",
            tally.pass, tally.fail
        );
    }
    tally.fail == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ledger_row_is_pattern_count_and_owner() {
        let mut findings = Vec::new();
        let rows = parse_ledger(
            "#pattern\ttracked\towner\n/out/*\t2\tGEN-UNTRACK.3\n",
            "t",
            &mut findings,
        );
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(rows["/out/*"].tracked, 2);
        for bad in [
            "/out/*\t2\n",
            "/out/*\ttwo\tGEN-UNTRACK.3\n",
            "/out/*\t2\tXTASK.3\n",
            "\t2\tGEN-UNTRACK.3\n",
        ] {
            let mut findings = Vec::new();
            parse_ledger(bad, "t", &mut findings);
            assert_eq!(findings.len(), 1, "{bad:?}");
        }
    }

    #[test]
    fn a_version_may_drop_rows_and_lower_counts_only() {
        let mut findings = Vec::new();
        let before = parse_ledger(
            "/a\t3\tGEN-UNTRACK.3\n/b\t1\tGEN-UNTRACK.4\n",
            "t",
            &mut findings,
        );
        let shrunk = parse_ledger("/a\t2\tGEN-UNTRACK.3\n", "t", &mut findings);
        compare(&before, &shrunk, "t", &mut findings);
        assert!(findings.is_empty(), "{findings:?}");
        let grown = parse_ledger(
            "/a\t4\tGEN-UNTRACK.3\n/c\t1\tGEN-UNTRACK.5\n",
            "t",
            &mut findings,
        );
        compare(&before, &grown, "t", &mut findings);
        assert_eq!(findings.len(), 2, "{findings:?}");
    }

    #[test]
    fn git_fields_split_on_nul() {
        assert_eq!(fields(b"a\0b c\0\0"), ["a", "b c"]);
        assert!(fields(b"").is_empty());
    }

    /// Every file `make sources` writes is declared by an ignore rule (`GEN-UNTRACK.8` a). The probe judges the index
    /// against the rules, so an output the step gains without its rule could be staged unseen: this holds the step's
    /// own list (`scripts/regenerate_sources.py --list`) to the rules, which git reads from the work tree here.
    #[test]
    fn every_file_the_regeneration_step_writes_is_declared_ignored() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the workspace root");
        let listed = Command::new("python3")
            .args(["-B", "scripts/regenerate_sources.py", "--list"])
            .current_dir(root)
            .output()
            .expect("python3 lists the regeneration step's files");
        assert!(
            listed.status.success(),
            "regenerate_sources.py --list failed"
        );
        let written: Vec<String> = String::from_utf8_lossy(&listed.stdout)
            .lines()
            .filter_map(|line| line.split('\t').next())
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect();
        assert!(!written.is_empty(), "the step lists no file");
        let mut input = written.join("\0").into_bytes();
        input.push(0);
        let (rc, out) = git(
            root,
            false,
            &["check-ignore", "--no-index", "-z", "--stdin"],
            Some(&input),
        )
        .expect("git check-ignore runs");
        assert!(rc == 0 || rc == 1, "git check-ignore exited {rc}");
        let ignored: std::collections::BTreeSet<String> = fields(&out).into_iter().collect();
        let undeclared: Vec<&String> = written
            .iter()
            .filter(|path| !ignored.contains(*path))
            .collect();
        assert!(
            undeclared.is_empty(),
            "{} file(s) `make sources` writes match no ignore rule: {undeclared:?}. Declare each in .gitignore.",
            undeclared.len()
        );
    }
}
