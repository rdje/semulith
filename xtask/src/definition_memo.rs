//! `scripts/definition_memo.py` holds what it promises (`XTASK.28`): a probe that installs it reads the canonical definition
//! once while its files are unchanged, again after any change, and never keeps a refusal.
use std::path::Path;
use std::process::Command;

#[test]
fn a_kept_context_is_the_one_a_fresh_read_gives() {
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
            .args(["scripts/definition_memo.py", "--self-test"])
            .output()
            .expect("python3 runs");
        assert_eq!(
            String::from_utf8_lossy(&done.stdout),
            "DEFINITION-MEMO --self-test: 6 tests / 0 failures / 0 errors\n",
            "{}",
            String::from_utf8_lossy(&done.stderr)
        );
    }
}
