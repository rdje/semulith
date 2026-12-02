//! The `SPINE-PAGES` doctrine (`GEN-UNTRACK.12` a): the spine's two Markdown checks judge the generated pages too.
//!
//! LIVE-DOC-CURRENCY and TABLE-ARITY list their documents with `git ls-files '*.md'`, and the pages the generation
//! steps write are never tracked (`decision_generated-artifacts-are-never-tracked.md`). Since `GEN-UNTRACK.4` neither
//! has judged the 32 pages `make generated` writes, nor since `.6` e2 a board's map, and nothing said so (census
//! `SEMULITH-GU-0048`). Both scripts belong to the spine `scripts/update_scaffold.sh` re-syncs, so they stay
//! unmodified: this runs each over a scratch index that lists only the generated pages, as
//! `scripts/index_corpus.py --steps-only '*.md'` names them, one that is absent refused by name. The scratch index is
//! built with `git read-tree --empty` and `git update-index --add --info-only`, which write no object and leave Git's
//! own index alone. LIVE-DOC-CURRENCY must pass and count every page, which shows it read the scratch index;
//! TABLE-ARITY's ratchet compares staged files with HEAD, and a page is never staged, so its `--all` count must be 0.
//! Each self-test arm is one `tally.arm(` call, the idiom the `DERIVED-COUNTS` arm total counts in a shim's module.

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use crate::harness::{combined, index_corpus, scratch};

/// The spine's currency check: no tracked document reports its own currency.
const CURRENCY: &str = "scripts/check_live_doc_currency.sh";
/// The spine's table check: every table row has its header's arity.
const ARITY: &str = "scripts/check_table_arity.sh";
/// What `ARITY --all` prints before its count.
const ARITY_TOTAL: &str = "TABLE-ARITY-RATCHET --all (ADVISORY): ";

/// One judgment: 0 every page passes both checks, 1 a page breaches one, 2 refused; the pages judged; what to say.
struct Verdict {
    rc: i32,
    pages: usize,
    lines: Vec<String>,
}

impl Verdict {
    fn refused(lines: Vec<String>) -> Self {
        Self {
            rc: 2,
            pages: 0,
            lines,
        }
    }
    fn text(&self) -> String {
        format!("{}\n__PAGES__ {}", self.lines.join("\n"), self.pages)
    }
}

/// Judges the generated pages the two steps under `base` list (relative to `base`, which is `repo` or a directory
/// inside it) with the two spine scripts, run from `repo` over a scratch index at `work/index`.
fn judge(repo: &Path, base: &Path, work: &Path) -> Verdict {
    let pages = match index_corpus(base, &["*.md"], true) {
        Ok(pages) => pages,
        Err(reason) => return Verdict::refused(reason.lines().map(str::to_owned).collect()),
    };
    if pages.is_empty() {
        return Verdict::refused(vec![
            "no generated page is listed; this check cannot judge an empty set".to_owned(),
        ]);
    }
    let Ok(prefix) = base.strip_prefix(repo) else {
        return Verdict::refused(vec![format!(
            "{} is not inside {}",
            base.display(),
            repo.display()
        )]);
    };
    let index = work.join("index");
    // Every command runs from the repository's top, as a hook's environment expects.
    let run = |program: &str, args: &[String]| {
        combined(
            Command::new(program)
                .args(args)
                .env("GIT_INDEX_FILE", &index)
                .current_dir(repo)
                .stdin(Stdio::null()),
        )
    };
    let (rc, out) = run("git", &["read-tree".to_owned(), "--empty".to_owned()]);
    if rc != 0 {
        return Verdict::refused(vec![format!(
            "git read-tree --empty (scratch index) rc={rc}: {}",
            out.trim()
        )]);
    }
    let mut add: Vec<String> = ["update-index", "--add", "--info-only", "--"]
        .map(str::to_owned)
        .to_vec();
    add.extend(
        pages
            .iter()
            .map(|page| prefix.join(page).display().to_string()),
    );
    let (rc, out) = run("git", &add);
    if rc != 0 {
        return Verdict::refused(vec![format!(
            "git update-index --info-only (scratch index) rc={rc}: {}",
            out.trim()
        )]);
    }
    let mut findings: Vec<String> = Vec::new();
    let (rc, out) = run("bash", &[CURRENCY.to_owned()]);
    let counted = format!("LIVE-DOC-CURRENCY: ok ({} tracked .md files", pages.len());
    match rc {
        0 if out.contains(&counted) => {}
        0 => {
            return Verdict::refused(vec![format!(
                "{CURRENCY} did not judge the {} page(s) alone: {}",
                pages.len(),
                out.trim()
            )])
        }
        1 => findings.extend(out.lines().map(str::to_owned)),
        _ => return Verdict::refused(vec![format!("{CURRENCY} rc={rc}: {}", out.trim())]),
    }
    let (rc, out) = run("bash", &[ARITY.to_owned(), "--all".to_owned()]);
    let total = out
        .lines()
        .find_map(|line| line.strip_prefix(ARITY_TOTAL))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse::<usize>().ok());
    match (rc, total) {
        (0, Some(0)) => {}
        (0, Some(_)) => findings.extend(out.lines().map(str::to_owned)),
        _ => {
            return Verdict::refused(vec![format!(
                "{ARITY} --all rc={rc}, no count: {}",
                out.trim()
            )])
        }
    }
    let _ = fs::remove_file(&index);
    Verdict {
        rc: i32::from(!findings.is_empty()),
        pages: pages.len(),
        lines: findings,
    }
}

struct Tally<'a> {
    repo: &'a Path,
    base: &'a Path,
    pass: u32,
    fail: u32,
    verbose: bool,
    /// Every missed arm's report, for a quiet run's refusal (`XTASK.12`).
    misses: Vec<String>,
}

impl Tally<'_> {
    /// One arm: judging the fixture's pages must give `expected` and contain `want`.
    fn arm(&mut self, name: &str, expected: i32, want: &str) {
        let verdict = judge(self.repo, self.base, &self.base.join("work"));
        let out = verdict.text();
        let miss = if verdict.rc != expected {
            format!("expected rc={expected} got rc={}", verdict.rc)
        } else if !out.contains(want) {
            format!("right verdict, wrong reason (no {want})")
        } else {
            self.pass += 1;
            return;
        };
        self.fail += 1;
        let report = format!("SPINE-PAGES self-test MISS: {name} {miss}\n{out}");
        if self.verbose {
            eprintln!("{report}");
        }
        self.misses.push(report);
    }
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, text);
}

/// The RED/GREEN controls: a fixture whose two steps are stubs listing a page and a map, judged by the real scripts.
fn self_test(repo: &Path, verbose: bool) -> bool {
    let Ok(t) = scratch(repo, "target/doctrine-selftest", "spine-pages") else {
        eprintln!("SPINE-PAGES self-test: cannot create a scratch directory under target/doctrine-selftest");
        return false;
    };
    let _ = fs::create_dir_all(t.join("work"));
    let _ = fs::create_dir_all(t.join("scripts"));
    let _ = fs::copy(
        repo.join("scripts/index_corpus.py"),
        t.join("scripts/index_corpus.py"),
    );
    write(
        &t.join("scripts/regenerate_sources.py"),
        "print('profiles/q/map.md\\tpython3 -B scripts/gen_board.py')\n",
    );
    write(
        &t.join("scripts/regenerate_pages.py"),
        "print('docs/page.md')\n",
    );
    let table = "# A page\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n";
    write(&t.join("profiles/q/map.md"), "# A map\n");
    let mut tally = Tally {
        repo,
        base: &t,
        pass: 0,
        fail: 0,
        verbose,
        misses: Vec::new(),
    };
    write(&t.join("docs/page.md"), table);
    tally.arm("GREEN two clean pages pass both checks", 0, "__PAGES__ 2");
    write(
        &t.join("docs/page.md"),
        &format!("{table}\n- Last updated: `2026-07-30`\n"),
    );
    tally.arm(
        "RED   a page that reports its own currency",
        1,
        "reports its own currency",
    );
    write(&t.join("docs/page.md"), &format!("{table}| 1 | 2 | 3 |\n"));
    tally.arm(
        "RED   a page whose table row outgrows its header",
        1,
        "1 arity-defective row(s)",
    );
    let _ = fs::remove_file(t.join("docs/page.md"));
    tally.arm(
        "RED   a listed page that is absent is refused by name",
        2,
        "ABSENT docs/page.md: `make generated` writes it",
    );
    write(&t.join("scripts/regenerate_sources.py"), "");
    write(&t.join("scripts/regenerate_pages.py"), "");
    tally.arm(
        "RED   no generated page at all is refused, never passed",
        2,
        "cannot judge an empty set",
    );
    let _ = fs::remove_dir_all(&t);
    if verbose {
        println!(
            "SPINE-PAGES --self-test: {} pass / {} fail",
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

/// `cargo xtask check-spine-pages [--self-test]`: exit 0 every generated page passes both spine checks, 1 a page
/// breaches one, 2 refused.
pub fn run(root: &Path, args: &[String]) -> ExitCode {
    if args.first().is_some_and(|arg| arg == "--self-test") {
        return if self_test(root, true) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    if !self_test(root, false) {
        eprintln!("SPINE-PAGES: REFUSED — the check does not discriminate (self-test failed).");
        return ExitCode::from(2);
    }
    let Ok(work) = scratch(root, "target/doctrine-selftest", "spine-pages-index") else {
        eprintln!("SPINE-PAGES: REFUSED — cannot create a scratch directory under target/doctrine-selftest");
        return ExitCode::from(2);
    };
    let verdict = judge(root, root, &work);
    let _ = fs::remove_dir_all(&work);
    match verdict.rc {
        0 => {
            println!(
                "SPINE-PAGES: ok ({} generated page(s): {CURRENCY} passes, {ARITY} --all finds 0 arity-defective rows)",
                verdict.pages
            );
            ExitCode::SUCCESS
        }
        1 => {
            eprintln!("SPINE-PAGES: a generated page breaches a spine check.");
            for line in &verdict.lines {
                eprintln!("  {line}");
            }
            eprintln!("  Fix the page's generator (`python3 -B scripts/regenerate_pages.py --list` names it), then");
            eprintln!("  `make generated`; a generated page is never edited by hand.");
            ExitCode::from(1)
        }
        _ => {
            eprintln!("SPINE-PAGES: REFUSED — the generated pages cannot be judged.");
            for line in &verdict.lines {
                eprintln!("  {line}");
            }
            ExitCode::from(2)
        }
    }
}
