//! Every tracked shell script parses under bash 3.2, the bash macOS ships and GitHub's Mac runners use
//! (P4-SYSTEM.25 a). That bash reads a here-document inside `$( … )` as shell text, so a lone apostrophe, an odd
//! double quote or a backtick in the embedded program ends the parse, and bash 5 accepts the same file. The first
//! hosted Mac run of `make refs` found it; two scripts had carried it since October. The rule below judges the text on
//! any host. Where `/bin/bash` is that version, it judges each script as well.
use std::path::Path;
use std::process::Command;

/// The tracked shell scripts: by suffix, or by a first line that names bash or sh.
fn scripts(root: &Path) -> Vec<(String, String)> {
    let listed = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z"])
        .output()
        .expect("git runs")
        .stdout;
    let listed = String::from_utf8(listed).expect("paths are UTF-8");
    let mut found = Vec::new();
    for path in listed
        .split('\0')
        .filter(|p| !p.is_empty() && !p.starts_with("vendor/"))
    {
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        let first = text.lines().next().unwrap_or("");
        let shell = first.starts_with("#!") && (first.ends_with("bash") || first.ends_with("/sh"));
        if path.ends_with(".sh") || path.ends_with(".bash") || shell {
            found.push((path.to_owned(), text));
        }
    }
    found
}

/// The word that ends the here-document `line` opens inside a substitution it leaves open, if it opens one.
fn embedded(line: &str) -> Option<String> {
    let at = line.find("<<")?;
    let (before, rest) = (
        &line[..at],
        line[at + 2..].trim_start_matches('-').trim_start(),
    );
    if rest.starts_with('<') || line.trim_start().starts_with('#') {
        return None;
    }
    let open = before
        .rfind("$(")
        .into_iter()
        .chain(before.rfind("<("))
        .max()?;
    let depth = before[open + 1..]
        .chars()
        .fold(0i32, |d, c| d + i32::from(c == '(') - i32::from(c == ')'));
    let word: String = rest
        .trim_start_matches(['\'', '"'])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (depth > 0 && !word.is_empty()).then_some(word)
}

/// What bash 3.2 would misread: the line the here-document opens on, and why.
fn misread(text: &str) -> Vec<String> {
    let (lines, mut found, mut i) = (text.lines().collect::<Vec<_>>(), Vec::new(), 0);
    while i < lines.len() {
        if let Some(word) = embedded(lines[i]) {
            let end = (i + 1..lines.len())
                .find(|&j| lines[j].trim() == word)
                .unwrap_or(lines.len());
            let body = lines[i + 1..end].join("\n");
            let count = |c: char| body.matches(c).count();
            for (mark, bad) in [
                ("apostrophe", count('\'') % 2 == 1),
                ("double quote", count('"') % 2 == 1),
            ] {
                if bad {
                    found.push(format!(
                        "line {}: an odd {mark} in a here-document inside a substitution",
                        i + 1
                    ));
                }
            }
            if count('`') > 0 {
                found.push(format!(
                    "line {}: a backtick in a here-document inside a substitution",
                    i + 1
                ));
            }
            i = end;
        }
        i += 1;
    }
    found
}

/// A `grep -q` that reads a pipe in a script that sets `pipefail` (XTASK.29). It exits at its first match, the writer
/// takes SIGPIPE if it still writes, and the pipeline then reports a failure where the text was found: a busy host
/// decides. `head -1` writes once, before its reader can leave. A here-string has no writer to kill.
fn raced(text: &str) -> Vec<String> {
    let (mut found, mut held, mut opened) = (Vec::new(), String::new(), 0);
    if !text.contains("pipefail") {
        return found;
    }
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        if held.is_empty() {
            opened = i + 1;
        }
        held.push_str(line.trim_end_matches('\\'));
        if line.ends_with('\\') || line.ends_with('|') {
            continue;
        }
        let parts: Vec<&str> = held.split('|').collect();
        for pair in parts.windows(2) {
            let words: Vec<&str> = pair[1].split_whitespace().collect();
            let words = words.strip_prefix(&["command"]).unwrap_or(&words);
            let quiet = words.first() == Some(&"grep")
                && words[1..]
                    .iter()
                    .take_while(|w| w.starts_with('-'))
                    .any(|w| *w == "--quiet" || (!w.starts_with("--") && w.contains('q')));
            let once = pair[0]
                .rsplit(['(', ';', '!'])
                .next()
                .is_some_and(|w| w.trim_start().starts_with("head -1 "));
            if quiet && !pair[0].is_empty() && !once {
                found.push(format!("line {opened}: `grep -q` reads a pipe"));
            }
        }
        held.clear();
    }
    found
}

#[test]
fn the_race_rule_names_each_pipe_and_passes_a_here_string() {
    let script = |line: &str| format!("set -uo pipefail\n{line}\n");
    for line in [
        "printf '%s' \"$out\" | grep -qF \"$want\" || ok=0",
        "git log | command grep -iEq x",
        "git log \\\n  | grep -v -q x",
        "git log |\n  grep --quiet x",
        "a || b | grep -q x",
    ] {
        assert_eq!(
            raced(&script(line)),
            ["line 2: `grep -q` reads a pipe"],
            "{line}"
        );
    }
    for line in [
        "grep -qF \"$want\" <<<\"$out\" || ok=0",
        "false || grep -q x file",
        "# printf | grep -q x",
        "if ! head -1 \"$f\" | grep -qE x; then",
        "git log | grep -c x",
        "git log | grep x | sort",
    ] {
        assert!(raced(&script(line)).is_empty(), "{line}");
    }
    assert!(raced("printf x | grep -q x\n").is_empty());
}

#[test]
fn no_script_reads_a_pipe_with_grep_q_under_pipefail() {
    // One script plants the shape in a copy of another, as that check's own control.
    const PLANTED: &str =
        "docs/tasks/artifacts/waiver_routing/run_waiver_routing_probes.sh: line 106: ";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace");
    let found: Vec<String> = scripts(root)
        .iter()
        .flat_map(|(path, text)| {
            raced(text)
                .into_iter()
                .map(move |why| format!("{path}: {why}"))
        })
        .collect();
    let bad: Vec<&String> = found.iter().filter(|f| !f.starts_with(PLANTED)).collect();
    assert!(bad.is_empty(), "a busy host may refuse:\n{bad:#?}");
    assert_eq!(found.len(), 1, "the planted one is still there");
}

#[test]
fn the_rule_names_each_misread_mark_and_passes_a_read() {
    let doc = |body: &str| format!("x=\"$(python3 - \"$a\" <<'PY'\n{body}\nPY\n)\"\n");
    assert_eq!(
        misread(&doc("# the ledger's table")),
        ["line 1: an odd apostrophe in a here-document inside a substitution"]
    );
    assert_eq!(
        misread(&doc("print(\"\"\")")),
        ["line 1: an odd double quote in a here-document inside a substitution"]
    );
    assert_eq!(
        misread(&doc("# `x`")),
        ["line 1: a backtick in a here-document inside a substitution"]
    );
    assert!(misread(&doc("print('a', \"b\")")).is_empty());
    assert!(
        misread("IFS= read -r -d '' x <<'PY' || true\n# the ledger's `table`\nPY\n").is_empty()
    );
    assert_eq!(misread("done < <(python3 - <<'PY'\nit's\nPY\n)\n").len(), 1);
}

#[test]
fn every_tracked_shell_script_parses_under_the_oldest_bash_a_host_runs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace");
    let scripts = scripts(root);
    assert!(
        scripts.len() > 60,
        "only {} shell scripts found",
        scripts.len()
    );
    let mut bad: Vec<String> = scripts
        .iter()
        .flat_map(|(path, text)| {
            misread(text)
                .into_iter()
                .map(move |why| format!("{path}: {why}"))
        })
        .collect();
    let version = Command::new("/bin/bash")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    if version.is_ok_and(|v| v.contains("version 3.")) {
        for (path, _) in &scripts {
            let run = Command::new("/bin/bash")
                .current_dir(root)
                .args(["-n", path])
                .output()
                .expect("/bin/bash runs");
            if !run.status.success() {
                bad.push(format!(
                    "{path}: {}",
                    String::from_utf8_lossy(&run.stderr)
                        .lines()
                        .next()
                        .unwrap_or("no message")
                ));
            }
        }
    }
    assert!(bad.is_empty(), "bash 3.2 cannot read:\n{}", bad.join("\n"));
}
