//! What the doctrine modules ported from bash share (`XTASK.6`): a scratch directory under `target/` in
//! place of the scripts' `mktemp -d`, and a child's exit code with its combined output in place of their
//! `out="$(… 2>&1)"; rc=$?`, the system `sort` for the scripts' locale-collated order, and the external
//! hasher (`sha256sum`, else `shasum -a 256`) the scripts hashed with, two of Python's string
//! methods the ported inline scripts relied on, and what a gate that lists Git's index must judge,
//! the generated files included (`index_corpus`) — no new crate.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// A fresh directory `<root>/<under>/<prefix>.<unique>`, created empty, as the scripts' `mktemp -d` made.
pub fn scratch(root: &Path, under: &str, prefix: &str) -> std::io::Result<PathBuf> {
    let base = root.join(under);
    fs::create_dir_all(&base)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    for attempt in 0..100u32 {
        let dir = base.join(format!("{prefix}.{}-{stamp}-{attempt}", std::process::id()));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::other("no free scratch directory"))
}

/// Runs a command with stdin closed and returns its exit code (`-1` for a signal or a failure to start)
/// and its standard output followed by its standard error.
pub fn combined(command: &mut Command) -> (i32, String) {
    match command.stdin(Stdio::null()).output() {
        Ok(output) => {
            let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            (output.status.code().unwrap_or(-1), text)
        }
        Err(error) => (
            -1,
            format!("cannot run {:?}: {error}", command.get_program()),
        ),
    }
}

/// Sorts lines with the system `sort`, so the order is the locale's collation, as the script's was.
pub fn locale_sorted(lines: Vec<String>) -> Vec<String> {
    if lines.is_empty() {
        return lines;
    }
    let child = Command::new("sort")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return lines;
    };
    let mut input = lines.join("\n");
    input.push('\n');
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    match child.wait_with_output() {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect(),
        _ => lines,
    }
}

/// The hasher the script would pick: `sha256sum` when on `PATH`, else `shasum -a 256`.
pub struct Hasher {
    program: &'static str,
    args: &'static [&'static str],
}

impl Hasher {
    /// The first hasher that hashes `/dev/null` successfully, as the script's preflight required.
    pub fn find() -> Option<Self> {
        let candidates = [
            Hasher {
                program: "sha256sum",
                args: &[],
            },
            Hasher {
                program: "shasum",
                args: &["-a", "256"],
            },
        ];
        // The script chose by `command -v`, then required the chosen one to work: a hasher that exists but
        // fails is a refusal, not a fall-through to the next.
        let chosen = candidates.into_iter().find(|h| on_path(h.program))?;
        let works = Command::new(chosen.program)
            .args(chosen.args)
            .arg("/dev/null")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        works.then_some(chosen)
    }

    /// The first space-separated field of the hasher's first output line (the script's `cut -d' ' -f1`);
    /// the hasher's own errors pass through on stderr.
    pub fn digest(&self, path: &Path) -> String {
        Command::new(self.program)
            .args(self.args)
            .arg(path)
            .stdin(Stdio::null())
            .stderr(Stdio::inherit())
            .output()
            .map(|output| {
                let text = String::from_utf8_lossy(&output.stdout).into_owned();
                let line = text.lines().next().unwrap_or("");
                line.split(' ').next().unwrap_or("").to_owned()
            })
            .unwrap_or_default()
    }
}

/// Whether `program` is an executable file in a `PATH` directory (the script's `command -v`).
pub fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|dir| {
            fs::metadata(dir.join(program)).is_ok_and(|meta| meta.is_file() && executable(&meta))
        })
    })
}

/// Whether a file's mode lets someone execute it.
#[cfg(unix)]
fn executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    meta.permissions().mode() & 0o111 != 0
}

/// Without Unix modes (the wasm32 build of the workspace) a regular file is taken as executable.
#[cfg(not(unix))]
fn executable(_: &fs::Metadata) -> bool {
    true
}

/// Python's `str.splitlines()`: every line break it recognises, none kept.
pub fn py_splitlines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let end = match c {
            '\r' => {
                if chars.peek().is_some_and(|&(_, next)| next == '\n') {
                    chars.next();
                    Some(at + 2)
                } else {
                    Some(at + 1)
                }
            }
            '\n' | '\u{0b}' | '\u{0c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => Some(at + c.len_utf8()),
            _ => None,
        };
        if let Some(end) = end {
            lines.push(&text[start..at]);
            start = end;
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// Python's `str.strip()`: the characters `str.isspace()` accepts.
pub fn py_strip(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// Every file a gate that lists Git's index must judge under `pathspecs`, relative to `root` (`GEN-UNTRACK.12` a): the
/// index's, and the files the two documented generation steps write, as `scripts/index_corpus.py` lists them, matched
/// as Git matches a pathspec. Generated files are never tracked, so a listing from the index alone stops judging each
/// one the day it leaves the index, and still passes. `Err` holds one line per listed file that is absent, naming the
/// step that writes it, or why a list cannot be read. `steps_only` leaves Git out, for a self-test's fixture tree that
/// stubs the two steps: Git would list the enclosing repository's index there.
pub fn index_corpus(
    root: &Path,
    pathspecs: &[&str],
    steps_only: bool,
) -> Result<Vec<String>, String> {
    let mut command = Command::new("python3");
    command.args(["-B", "scripts/index_corpus.py"]);
    if steps_only {
        command.arg("--steps-only");
    }
    let listed = command
        .arg("--")
        .args(pathspecs)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run python3 scripts/index_corpus.py: {e}"))?;
    if !listed.status.success() {
        let reason = String::from_utf8_lossy(&listed.stderr);
        return Err(reason
            .lines()
            .map(|line| line.strip_prefix("INDEX-CORPUS: ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    Ok(String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

/// The generated `.sexp` files `make sources` writes, relative to `root`, as `scripts/regenerate_sources.py --list` names
/// them (`GEN-UNTRACK.6`, `.7`). They are ignored, so a corpus read from Git's index misses them, and the definition
/// fragments and a board's manifest, hardware description and platform export are the only documents of their schemas.
/// A listed file that is absent fails the caller by name, with the step: a corpus test that skipped it would pass on
/// less. A root without the step (an older tree a test is pointed at) has none.
#[cfg(test)]
pub fn regenerated_sexp(root: &Path) -> Vec<String> {
    if !root.join("scripts/regenerate_sources.py").is_file() {
        return Vec::new();
    }
    let listed = Command::new("python3")
        .args(["-B", "scripts/regenerate_sources.py", "--list"])
        .current_dir(root)
        .output()
        .expect("python3 lists the regeneration step's files");
    assert!(
        listed.status.success(),
        "regenerate_sources.py --list failed: {}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let paths: Vec<String> = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| line.split('\t').next())
        .filter(|path| path.ends_with(".sexp"))
        .map(str::to_owned)
        .collect();
    let missing: Vec<&str> = paths
        .iter()
        .filter(|path| !root.join(path).is_file())
        .map(String::as_str)
        .collect();
    assert!(
        missing.is_empty(),
        "{} generated file(s) missing: {}. Write them from the repository root with `make sources` \
         (python3 -B scripts/regenerate_sources.py); never by hand.",
        missing.len(),
        missing.join(", ")
    );
    paths
}

/// Every `.sexp` file a corpus test reads: the ones Git's index lists (`git ls-files -z '*.sexp'`) and the regenerated
/// ones (`regenerated_sexp`), in byte order, each once.
#[cfg(test)]
pub fn sexp_corpus(root: &Path) -> Vec<String> {
    let listed = Command::new("git")
        .args(["ls-files", "-z", "*.sexp"])
        .current_dir(root)
        .output()
        .expect("git ls-files");
    assert!(listed.status.success(), "git ls-files failed");
    let mut files: Vec<String> = String::from_utf8_lossy(&listed.stdout)
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .chain(regenerated_sexp(root))
        .collect();
    files.sort();
    files.dedup();
    files
}

/// The boards whose generated `manifest` is present though their definition is gone, as `profiles/<board>` in the locale's
/// order: a deleted definition must not read as "no board declares itself" (ruling 5, `XTASK.13`). A board's generated
/// files live in `generated/profiles/<board>/` (`GEN-UNTRACK.14` b); one left in `profiles/<board>/` counts too.
pub fn orphaned_boards(root: &Path, manifest: &str) -> Vec<String> {
    let mut found = std::collections::BTreeSet::new();
    for place in ["generated/profiles", "profiles"] {
        for entry in std::fs::read_dir(root.join(place))
            .into_iter()
            .flatten()
            .flatten()
        {
            let unit = format!("profiles/{}", entry.file_name().to_string_lossy());
            if entry.path().join(manifest).is_file()
                && !root.join(&unit).join("board.sexp").is_file()
            {
                found.insert(unit);
            }
        }
    }
    locale_sorted(found.into_iter().collect())
}

/// Every file of `profiles/<unit>/` that `generated/profiles/<unit>/` holds too: a generated file left where it was written
/// before `GEN-UNTRACK.14` b, which a reader could take for the current one.
pub fn stale_generated_copies(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let units = std::fs::read_dir(root.join("generated/profiles"));
    for unit in units.into_iter().flatten().flatten() {
        let files = std::fs::read_dir(unit.path());
        for file in files.into_iter().flatten().flatten() {
            let old = format!(
                "profiles/{}/{}",
                unit.file_name().to_string_lossy(),
                file.file_name().to_string_lossy()
            );
            if root.join(&old).is_file() {
                found.push(old);
            }
        }
    }
    locale_sorted(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the workspace root")
    }

    fn owned(paths: &[&str]) -> Result<Vec<String>, String> {
        Ok(paths.iter().map(|p| (*p).to_owned()).collect())
    }

    /// The RED/GREEN controls of the listing every index reader shares (`GEN-UNTRACK.12` a), on a fixture tree whose
    /// two steps are stubs: a file only a step lists is listed, under Git's pathspec rules; one that is absent is named
    /// with the step that writes it; a step that is missing, fails or lists a directory is refused.
    #[test]
    fn the_index_corpus_lists_what_the_steps_write_and_names_what_is_absent() {
        let t = scratch(workspace(), "target/doctrine-selftest", "indexcorpus")
            .expect("a scratch directory");
        let put = |path: &str, text: &str| {
            let path = t.join(path);
            fs::create_dir_all(path.parent().expect("a parent")).expect("a fixture directory");
            fs::write(path, text).expect("a fixture file");
        };
        fs::create_dir_all(t.join("scripts")).expect("a fixture directory");
        fs::copy(
            workspace().join("scripts/index_corpus.py"),
            t.join("scripts/index_corpus.py"),
        )
        .expect("the listing copied into the fixture");
        put(
            "scripts/regenerate_sources.py",
            "print('profiles/q/encoding.sexp\\tpython3 -B scripts/gen_board.py')\nprint('profiles/q/map.md\\tx')\n",
        );
        put("scripts/regenerate_pages.py", "print('docs/page.md')\n");
        for written in [
            "profiles/q/encoding.sexp",
            "profiles/q/map.md",
            "docs/page.md",
        ] {
            put(written, "");
        }
        let list = |specs: &[&str]| index_corpus(&t, specs, true);
        assert_eq!(
            list(&["profiles/*/encoding.sexp"]),
            owned(&["profiles/q/encoding.sexp"])
        );
        assert_eq!(
            list(&["*.md"]),
            owned(&["docs/page.md", "profiles/q/map.md"]),
            "Git's `*` crosses `/`"
        );
        assert_eq!(
            list(&["docs"]),
            owned(&["docs/page.md"]),
            "a pathspec without a wildcard names a directory"
        );
        assert_eq!(
            list(&["*.MD"]),
            owned(&[]),
            "case counts, as in Git's matching"
        );
        fs::remove_file(t.join("profiles/q/encoding.sexp")).expect("the written file removed");
        let absent =
            list(&["profiles/*/encoding.sexp"]).expect_err("an absent written file is refused");
        assert!(
            absent.contains("ABSENT profiles/q/encoding.sexp: `make sources` writes it"),
            "{absent}"
        );
        assert_eq!(
            list(&["*.md"]).map(|v| v.len()),
            Ok(2),
            "an absent file no pathspec meets is not this reader's"
        );
        put("scripts/regenerate_pages.py", "print('docs/')\n");
        let directory = list(&["*.md"]).expect_err("a step listing a directory is refused");
        assert!(directory.contains("not a file"), "{directory}");
        put("scripts/regenerate_pages.py", "import sys\nsys.exit(3)\n");
        let failed = list(&["*.md"]).expect_err("a step that fails is refused");
        assert!(failed.contains("--pages exited 3"), "{failed}");
        fs::remove_file(t.join("scripts/regenerate_pages.py")).expect("the stub removed");
        let missing = list(&["*.md"]).expect_err("a missing step is refused");
        assert!(
            missing.contains("regenerate_pages.py is missing"),
            "{missing}"
        );
        let _ = fs::remove_dir_all(&t);
    }

    /// For each pathspec: the index's files `index_corpus.meets` keeps, against the files `git ls-files` lists.
    const AGREE: &str = r#"import sys
sys.path.insert(0, "scripts")
import index_corpus as I
every = I.indexed([])
for spec in sys.argv[1:]:
    mine, gits = [p for p in every if I.meets(p, [spec])], I.indexed([spec])
    print(spec, len(gits), "agree" if mine == gits else f"DIFFER {sorted(set(mine) ^ set(gits))[:5]}")
"#;

    /// The listing selects files as Git selects them, for every pathspec an index reader passes it: over the index,
    /// `index_corpus.meets` keeps exactly what `git ls-files -- <pathspec>` lists.
    #[test]
    fn the_index_corpus_matches_pathspecs_as_git_does() {
        let specs = [
            "*.md",
            "*.sexp",
            "profiles/*/encoding.sexp",
            "definitions/**/*.sem.sexp",
        ];
        let done = Command::new("python3")
            .args(["-B", "-c", AGREE])
            .args(specs)
            .current_dir(workspace())
            .output()
            .expect("python3 runs");
        let out = String::from_utf8_lossy(&done.stdout);
        assert!(
            done.status.success(),
            "{out}{}",
            String::from_utf8_lossy(&done.stderr)
        );
        assert_eq!(
            out.lines().filter(|l| l.ends_with(" agree")).count(),
            specs.len(),
            "{out}"
        );
    }
}
