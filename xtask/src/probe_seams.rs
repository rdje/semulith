//! No probe checks with an assertion that the change it plants applies (`XTASK.20`). A probe plants a change in a copy of
//! a script, and the gate expects the probe to fail. If the change no longer fits, an assertion inside a test is scored as
//! that expected failure, and `python3 -O` drops assertions altogether. So a guard that has stopped guarding would read as
//! one that works. An error of another kind reads as neither.
use std::fs;
use std::path::Path;

/// The lines of a probe that count a text and assert the number, or raise what a test scores as a failure.
fn asserted(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    let counts = |line: &str| line.contains(".count(");
    (0..lines.len())
        .filter(|&n| {
            let line = lines[n];
            let next = lines.get(n + 1).copied().unwrap_or_default();
            let whole = |line: &str| line.contains(") == 1");
            line.starts_with("assert ") && counts(line) && whole(line)
                || line.starts_with("if ")
                    && counts(line)
                    && (line.contains("raise AssertionError")
                        || next.starts_with("raise AssertionError"))
        })
        .map(|n| n + 1)
        .collect()
}

#[test]
fn the_rule_names_both_forms_and_passes_an_error() {
    assert_eq!(
        asserted("x = 1\n    assert src.count(old) == 1, NAME\n"),
        [2]
    );
    assert_eq!(
        asserted("if src.count(old) != 1:\n    raise AssertionError('once')\n"),
        [1]
    );
    for fine in [
        "if src.count(old) != 1:\n    raise RuntimeError('once')\n",
        "assert hart.count == 1\n",
        "self.assertEqual(text.count(line), 1)\n",
        "# assert src.count(old) == 1\n",
    ] {
        assert!(asserted(fine).is_empty(), "{fine}");
    }
}

#[test]
fn no_probe_asserts_that_its_planted_change_applies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace");
    let mut read = 0;
    let mut bad = Vec::new();
    for entry in fs::read_dir(root.join("scripts")).expect("scripts/") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().expect("a name").to_string_lossy();
        if !name.starts_with("probe_") || path.extension().is_none_or(|end| end != "py") {
            continue;
        }
        read += 1;
        let text = fs::read_to_string(&path).expect("a probe");
        bad.extend(asserted(&text).iter().map(|line| format!("{name}:{line}")));
    }
    assert!(read > 80, "only {read} probes found");
    assert!(bad.is_empty(), "raise an error of another kind:\n{bad:#?}");
}
