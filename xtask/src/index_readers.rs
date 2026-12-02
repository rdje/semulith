//! `doctrine/index_readers.tsv` held to the code it describes (`GEN-UNTRACK.12` b). Tests only.
//!
//! Generated files are never tracked, so a reader that lists its files from Git's index alone stops judging each
//! one the day it leaves the index, and still passes: the census (`SEMULITH-GU-0048`) found seven, and slice a
//! restored them. The ledger names every line of gate code that reads the index, its class, and what it does about
//! generated files; these tests fail on a line with no row, on a row whose line is gone, and on a row whose claim
//! no longer holds. `rust.yml` runs `cargo test` with no generated file present, so a reader's pathspecs are met
//! against the names the generation steps give (`scripts/index_corpus.py --named`), never against the disk.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

/// The ledger, relative to the repository root.
const LEDGER: &str = "doctrine/index_readers.tsv";
/// Where gate code lives: the census's roots (`git ls-files -- <root>`).
const ROOTS: &[&str] = &[
    "scripts",
    "xtask/src",
    ".githooks",
    ".github",
    "knowledge-map/scripts",
    "Makefile",
];
/// Data, not code: a file with one of these endings is not scanned.
const DATA: &[&str] = &[".sexp", ".md", ".txt"];
/// Every class a row may carry (the ledger's header defines each).
const CLASSES: &[&str] = &[
    "covered", "spine", "excluded", "none", "history", "ungated", "fixture", "text",
];
/// The driver that runs the neutral spine's scripts over the generated pages (SPINE-PAGES).
const SPINE_DRIVER: &str = "xtask/src/check_spine_pages.rs";
/// An empty field.
const NONE: &str = "—";

/// One ledger row: the file, the site line's trimmed text, and what the ledger says about it.
#[derive(Debug, Clone)]
struct Row {
    file: String,
    text: String,
    class: String,
    pathspecs: String,
    via: String,
    disposition: String,
}

/// One site line in the code: file, 1-based line number, trimmed text.
type Site = (String, usize, String);

/// Whether a line reads Git's index, as the census's pattern decides: it names `ls-files`, `ls-tree`, `"grep"`,
/// `'grep'`, `git grep` or `cat-file`, or it shows a path from the index (`shows_a_path`).
fn is_site(line: &str) -> bool {
    const NEEDLES: &[&str] = &[
        "ls-files", "ls-tree", "\"grep\"", "'grep'", "git grep", "cat-file",
    ];
    NEEDLES.iter().any(|needle| line.contains(needle)) || shows_a_path(line)
}

/// The extended regular expression `\bshow\b["']?,? *(&format!\(|f)?["']:`, which `grep -E` reads with
/// backtracking: `git show ":$f"`, `"show", &format!(":{LEDGER}")`, `'show', ':receipt.md'`. Each optional part is
/// tried present and absent, so a part that could also be the closing quote never hides a match.
fn shows_a_path(line: &str) -> bool {
    let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let bytes = line.as_bytes();
    let mut from = 0;
    while let Some(found) = line[from..].find("show") {
        let start = from + found;
        let end = start + "show".len();
        from = start + 1;
        if (start > 0 && word(bytes[start - 1])) || (end < bytes.len() && word(bytes[end])) {
            continue;
        }
        let after = &line[end..];
        let quoted: &[&str] = match after.strip_prefix(['"', '\'']) {
            Some(rest) => &[rest, after],
            None => &[after],
        };
        for rest in quoted {
            let commas: &[&str] = match rest.strip_prefix(',') {
                Some(more) => &[more, rest],
                None => &[rest],
            };
            for rest in commas {
                let rest = rest.trim_start_matches(' ');
                let groups = [
                    rest.strip_prefix("&format!("),
                    rest.strip_prefix('f'),
                    Some(rest),
                ];
                for rest in groups.into_iter().flatten() {
                    if rest
                        .strip_prefix(['"', '\''])
                        .is_some_and(|tail| tail.starts_with(':'))
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// The scanned files: Git's index under the roots, less data files.
fn code_files(root: &Path) -> Vec<String> {
    let listed = Command::new("git")
        .args(["ls-files", "-z", "--"])
        .args(ROOTS)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .expect("git ls-files runs");
    assert!(
        listed.status.success(),
        "git ls-files under the roots failed"
    );
    String::from_utf8_lossy(&listed.stdout)
        .split('\0')
        .filter(|path| !path.is_empty() && !DATA.iter().any(|ending| path.ends_with(ending)))
        .map(str::to_owned)
        .collect()
}

/// Every site line in the files, in file then line order.
fn sites(root: &Path, files: &[String]) -> Vec<Site> {
    let mut out = Vec::new();
    for file in files {
        let bytes = std::fs::read(root.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        for (index, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if is_site(line) {
                out.push((file.clone(), index + 1, line.trim().to_owned()));
            }
        }
    }
    out
}

/// The ledger's rows; a malformed row is a finding, never a skip.
fn parse(text: &str) -> (Vec<Row>, Vec<String>) {
    let (mut rows, mut findings) = (Vec::new(), Vec::new());
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if let [file, text, class, pathspecs, via, disposition] = fields[..] {
            rows.push(Row {
                file: file.to_owned(),
                text: text.to_owned(),
                class: class.to_owned(),
                pathspecs: pathspecs.to_owned(),
                via: via.to_owned(),
                disposition: disposition.to_owned(),
            });
        } else {
            findings.push(format!(
                "{LEDGER}:{}: {} field(s), want 6: {line}",
                index + 1,
                fields.len()
            ));
        }
    }
    (rows, findings)
}

/// Each site line has a row and each row a line, counted: a file holding a line twice needs two rows.
fn judge_lines(sites: &[Site], rows: &[Row]) -> Vec<String> {
    let mut left: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for row in rows {
        *left
            .entry((row.file.as_str(), row.text.as_str()))
            .or_default() += 1;
    }
    let mut findings = Vec::new();
    for (file, line, text) in sites {
        match left.get_mut(&(file.as_str(), text.as_str())) {
            Some(count) if *count > 0 => *count -= 1,
            _ => findings.push(format!(
                "UNLISTED {file}:{line}: {text} — a line that reads Git's index has no row in {LEDGER}"
            )),
        }
    }
    for ((file, text), count) in left {
        for _ in 0..count {
            findings.push(format!(
                "STALE {file}: {text} — a row of {LEDGER} whose line is gone"
            ));
        }
    }
    findings
}

/// What each row claims: a known class; a none row's pathspecs meet no file the steps name; a covered row's file
/// holds its listing; a spine row's script is one SPINE-PAGES runs; an excluded row says why. `named` answers which
/// generated files pathspecs meet; `holds` whether a file's text contains a string.
fn judge_rows(
    rows: &[Row],
    named: &dyn Fn(&[&str]) -> Vec<String>,
    holds: &dyn Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut findings = Vec::new();
    for row in rows {
        let at = format!("{}: {}", row.file, row.text);
        if !CLASSES.contains(&row.class.as_str()) {
            findings.push(format!("CLASS {at}: unknown class {:?}", row.class));
            continue;
        }
        let empty = |field: &str| field.trim().is_empty() || field == NONE;
        match row.class.as_str() {
            "none" if empty(&row.pathspecs) => {
                findings.push(format!("NONE {at}: a none row names no pathspec"));
            }
            "none" => {
                let specs: Vec<&str> = row.pathspecs.split_whitespace().collect();
                let met = named(&specs);
                if !met.is_empty() {
                    findings.push(format!(
                        "MEETS {at}: its pathspecs ({}) meet {} file(s) the generation steps write, e.g. {}; \
                         read them (covered) or declare why not (excluded)",
                        row.pathspecs,
                        met.len(),
                        met[0]
                    ));
                }
            }
            "covered" if empty(&row.via) || !holds(&row.file, &row.via) => findings.push(format!(
                "COVERED {at}: its file does not hold its listing {:?}",
                row.via
            )),
            "spine" if empty(&row.via) || !holds(SPINE_DRIVER, &row.via) => findings.push(format!(
                "SPINE {at}: {SPINE_DRIVER} does not run {:?}",
                row.via
            )),
            "excluded" if empty(&row.disposition) => {
                findings.push(format!("EXCLUDED {at}: no reason given"));
            }
            _ => {}
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the workspace root")
    }

    fn ledger() -> Vec<Row> {
        let text = std::fs::read_to_string(workspace().join(LEDGER)).expect("the ledger");
        let (rows, malformed) = parse(&text);
        assert!(malformed.is_empty(), "{}", malformed.join("\n"));
        rows
    }

    /// The names the generation steps give under the pathspecs, written or not (`index_corpus.py --named`).
    fn named(specs: &[&str]) -> Vec<String> {
        let listed = Command::new("python3")
            .args(["-B", "scripts/index_corpus.py", "--named", "--"])
            .args(specs)
            .current_dir(workspace())
            .stdin(Stdio::null())
            .output()
            .expect("python3 runs");
        assert!(
            listed.status.success(),
            "index_corpus.py --named {specs:?}: {}",
            String::from_utf8_lossy(&listed.stderr)
        );
        String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn holds(file: &str, needle: &str) -> bool {
        std::fs::read_to_string(workspace().join(file)).is_ok_and(|text| text.contains(needle))
    }

    #[test]
    fn every_line_that_reads_the_index_is_a_ledger_row_and_every_row_a_line() {
        let root = workspace();
        let files = code_files(root);
        assert!(
            files.len() > 400,
            "the scan lists {} code file(s)",
            files.len()
        );
        let found = sites(root, &files);
        let findings = judge_lines(&found, &ledger());
        assert!(
            findings.is_empty(),
            "{} finding(s):\n{}",
            findings.len(),
            findings.join("\n")
        );
    }

    #[test]
    fn what_each_row_says_about_generated_files_holds() {
        // The control: were the steps' names empty here, every none row would pass unjudged.
        assert!(
            named(&["*.md"]).len() > 30,
            "the steps name the generated pages"
        );
        let rows = ledger();
        // Each distinct set of pathspecs is asked once: each answer runs both steps' listings.
        let mut answers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for row in rows.iter().filter(|row| row.class == "none") {
            let specs: Vec<&str> = row.pathspecs.split_whitespace().collect();
            if !specs.is_empty() {
                answers
                    .entry(specs.join(" "))
                    .or_insert_with(|| named(&specs));
            }
        }
        let asked = |specs: &[&str]| answers.get(&specs.join(" ")).cloned().unwrap_or_default();
        let findings = judge_rows(&rows, &asked, &holds);
        assert!(
            findings.is_empty(),
            "{} finding(s):\n{}",
            findings.len(),
            findings.join("\n")
        );
    }

    fn row(file: &str, text: &str, class: &str, pathspecs: &str, via: &str, why: &str) -> Row {
        Row {
            file: file.to_owned(),
            text: text.to_owned(),
            class: class.to_owned(),
            pathspecs: pathspecs.to_owned(),
            via: via.to_owned(),
            disposition: why.to_owned(),
        }
    }

    #[test]
    fn the_pattern_is_the_census_pattern() {
        for line in [
            r#"git ls-files '*.md'"#,
            r#".args(["ls-tree", "-r", "HEAD"])"#,
            r#"Command::new("grep")"#,
            r#"['grep', '-c']"#,
            r#"git grep --cached -h"#,
            r#"git cat-file -p"#,
            r#"git show ":$f" | count"#,
            r#"git(root, &["show", &format!(":{LEDGER}")])"#,
            r#"self.invoke(['show', ':receipt.md'])"#,
            r#"[str(wrapper), 'show', ':' + logical]"#,
            r#"run(["git", "show", f":{path}"])"#,
            r#"{"show": 1}"#,
        ] {
            assert!(is_site(line), "a site: {line}");
        }
        for line in [
            "grep -c x file",
            "showcase(\":x\")",
            "git show HEAD:path",
            "show_ ':x'",
            "the index lists files",
        ] {
            assert!(!is_site(line), "not a site: {line}");
        }
    }

    #[test]
    fn the_judges_discriminate() {
        let site = |file: &str, text: &str| (file.to_owned(), 1, text.to_owned());
        let base = vec![row("a.py", "git ls-files", "text", NONE, NONE, "prose")];
        // GREEN: one line, one row.
        assert!(judge_lines(&[site("a.py", "git ls-files")], &base).is_empty());
        // RED: a line with no row; a row whose line is gone; a line held twice with one row.
        let unlisted = judge_lines(
            &[site("a.py", "git ls-files"), site("b.py", "ls-tree")],
            &base,
        );
        assert!(
            unlisted.len() == 1 && unlisted[0].starts_with("UNLISTED b.py:1"),
            "{unlisted:?}"
        );
        let stale = judge_lines(&[], &base);
        assert!(
            stale.len() == 1 && stale[0].starts_with("STALE a.py"),
            "{stale:?}"
        );
        let twice = judge_lines(
            &[site("a.py", "git ls-files"), site("a.py", "git ls-files")],
            &base,
        );
        assert!(
            twice.len() == 1 && twice[0].starts_with("UNLISTED"),
            "{twice:?}"
        );

        let named = |specs: &[&str]| -> Vec<String> {
            if specs.contains(&"*.md") {
                vec!["docs/page.md".to_owned()]
            } else {
                Vec::new()
            }
        };
        let holds = |file: &str, needle: &str| file == "c.py" && needle == "index_corpus";
        let green = [
            row("n.py", "x", "none", "docs/tasks", NONE, "leaves"),
            row(
                "c.py",
                "x",
                "covered",
                "*.md",
                "index_corpus",
                "joins the steps",
            ),
            row(
                "e.py",
                "x",
                "excluded",
                NONE,
                NONE,
                "the question is the index",
            ),
            row("h.py", "x", "history", NONE, NONE, NONE),
        ];
        assert!(judge_rows(&green, &named, &holds).is_empty());
        let red = [
            ("MEETS", row("n.py", "x", "none", "*.md", NONE, "pages")),
            ("NONE", row("n.py", "x", "none", NONE, NONE, "no pathspec")),
            (
                "COVERED",
                row("d.py", "x", "covered", "*.md", "index_corpus", "claims"),
            ),
            (
                "COVERED",
                row("c.py", "x", "covered", "*.md", NONE, "no listing"),
            ),
            (
                "SPINE",
                row("s.sh", "x", "spine", "*.md", "scripts/elsewhere.sh", ""),
            ),
            ("EXCLUDED", row("e.py", "x", "excluded", NONE, NONE, NONE)),
            ("CLASS", row("u.py", "x", "unknown", NONE, NONE, NONE)),
        ];
        for (want, bad) in red {
            let findings = judge_rows(std::slice::from_ref(&bad), &named, &holds);
            assert!(
                findings.len() == 1 && findings[0].starts_with(want),
                "{want}: {findings:?}"
            );
        }
        let (rows, malformed) = parse("#file\ttext\nx\ty\tz\n");
        assert!(rows.is_empty() && malformed.len() == 1, "{malformed:?}");
    }
}
