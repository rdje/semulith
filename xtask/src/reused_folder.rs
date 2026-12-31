//! `scripts/reused_folder.py` holds what it promises (`XTASK.36`): every test of a class finds the folder as it was built,
//! whatever the test before it did, and nothing is left behind. And no script makes a folder for every single test, which
//! had cost 1.6 million file events for a commit.
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn a_restored_folder_is_the_one_that_was_built() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("root");
    for optimized in [false, true] {
        let mut command = Command::new("python3");
        command.current_dir(root).arg("-B");
        if optimized {
            command.arg("-O");
        }
        let done = command
            .args(["scripts/reused_folder.py", "--self-test"])
            .output()
            .expect("python3 runs");
        assert_eq!(
            String::from_utf8_lossy(&done.stdout),
            "REUSED-FOLDER --self-test: 8 tests / 0 failures / 0 errors\n",
            "{}",
            String::from_utf8_lossy(&done.stderr)
        );
    }
}

/// The setups that make a folder for every test: the line of each `def setUp` that makes one and is not reused.
fn made_for_each_test(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let inside = |line: &&&str| line.is_empty() || line.starts_with("        ");
    (0..lines.len())
        .filter(|&n| {
            lines[n] == "    def setUp(self):"
                && (n == 0 || lines[n - 1] != "    @reused_folder")
                && lines[n + 1..]
                    .iter()
                    .take_while(inside)
                    .any(|line| line.contains("TemporaryDirectory(") || line.contains("mkdtemp("))
        })
        .map(|n| n + 1)
        .collect()
}

#[test]
fn the_rule_names_a_folder_for_each_test_and_passes_a_reused_one() {
    let made = "    def setUp(self):\n\n        self.d = TemporaryDirectory(dir=base)\n";
    assert_eq!(made_for_each_test(made), [1]);
    assert_eq!(
        made_for_each_test("    def setUp(self):\n        self.d = tempfile.mkdtemp()\n"),
        [1]
    );
    for fine in [
        format!("    @reused_folder\n{made}"),
        "    def setUp(self):\n        self.folder()\n\n    @reused_folder\n    def folder(self):\n        TemporaryDirectory()\n"
            .to_owned(),
        "    def setUp(self):\n        self.x = 1\n\n    def test_one(self):\n        TemporaryDirectory()\n".to_owned(),
    ] {
        assert!(made_for_each_test(&fine).is_empty(), "{fine}");
    }
}

#[test]
fn no_probe_makes_a_folder_for_every_test() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("root");
    let (mut reused, mut bad) = (0, Vec::new());
    for entry in fs::read_dir(root.join("scripts")).expect("scripts/") {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|end| end != "py") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("a script");
        reused += text
            .lines()
            .filter(|&line| line == "    @reused_folder")
            .count();
        bad.extend(
            made_for_each_test(&text)
                .into_iter()
                .map(|line| format!("{}:{line}", path.display())),
        );
    }
    assert!(reused > 40, "the search found {reused} reused folders");
    assert!(
        bad.is_empty(),
        "a new folder for every test; put `@reused_folder` above the setUp (scripts/reused_folder.py):\n{}",
        bad.join("\n")
    );
}
