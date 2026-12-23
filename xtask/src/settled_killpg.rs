//! `scripts/settle_killpg.py` holds what it promises (XTASK.26): in a probe, and in every Python the probe starts,
//! `os.killpg` asks again while macOS answers EPERM for a group that is already gone, and an EPERM that stays is
//! raised. `python -I`, the collector's own launcher, is untouched.
use std::path::Path;
use std::process::Command;

const PROGRAM: &str = r#"
import os, subprocess, sys
answers = [PermissionError(1, "refused"), PermissionError(1, "refused"), ProcessLookupError(3, "gone")]
def killpg(group, number):
    raise answers.pop(0)
os.killpg = killpg
import settle_killpg
try:
    os.killpg(1, 9)
except ProcessLookupError:
    print("asked", 3 - len(answers), "times")
def lasting(group, number):
    raise PermissionError(1, "refused")
hook = __import__("runpy").run_path(str(settle_killpg.HOOK / "usercustomize.py"))
try:
    hook["ask_again"](lasting, 0.05)(1, 9)
except PermissionError:
    print("lasting raised")
SHOW = "import os; print(getattr(os.killpg, 'asks_again', False))"
for flags in ([], ["-O"], ["-I"]):
    print("child", *flags, subprocess.run([sys.executable, "-B", *flags, "-c", SHOW], capture_output=True, text=True).stdout.strip())
"#;

#[test]
fn a_transient_refusal_is_asked_again_in_a_probe_and_its_children() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("root");
    let done = Command::new("python3")
        .current_dir(root.join("scripts"))
        .env_remove("PYTHONPATH")
        .args(["-B", "-c", PROGRAM])
        .output()
        .expect("python3 runs");
    assert_eq!(
        String::from_utf8_lossy(&done.stdout),
        "asked 3 times\nlasting raised\nchild True\nchild -O True\nchild -I False\n",
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}
