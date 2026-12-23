"""Run a probe again from a root of frozen data and live code (XTASK.13, ruling 5's rule).

A probe that builds its fixture from the live tree refuses whole when one live file is damaged, instead of leaving that to the
check that owns the file. A probe whose modules each resolve the repository from their own path cannot be pointed at a copy one
module at a time; run from a root that holds the frozen data and today's code, every one of them resolves to it.

  rc = frozen_probe.rerun(__file__, "matched-gpr-property")
  if rc is not None: return rc        # it ran there; None means this process is that run

The data is slice n's frozen copy (scripts/fixtures/profile-consistency/div-capture-retention/runtime) and the named fixture
beside it, which adds what that copy lacks and never replaces one of its files. The code is every script loaded when `rerun` is
called, with the start-up hook one of them installs in its children: a module imported later is absent there and fails by name.
"""
from __future__ import annotations

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import probe_div_command as Command

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "scripts/fixtures/profile-consistency"
MARK = ".frozen-root"
HOOK = "scripts/settled_killpg/usercustomize.py"  # what settle_killpg hands to every child it starts


def loaded_scripts() -> list[str]:
    """The path of every loaded module that is a file directly in scripts/, relative to the root."""
    files = {Path(module.__file__).resolve() for module in list(sys.modules.values()) if getattr(module, "__file__", None)}
    return sorted(path.relative_to(ROOT).as_posix() for path in files if path.parent == ROOT / "scripts")


def build(root: Path, fixture: str) -> None:
    """The frozen data, the fixture's additions and the loaded code, at `root`."""
    Command.copy_frozen(root, *loaded_scripts(), HOOK)
    additions = sorted(path for path in (FIXTURES / fixture).rglob("*") if path.is_file())
    if not additions or any(path.suffix != ".frozen" for path in additions):
        raise RuntimeError(f"the fixture {fixture} is empty or holds a file without its .frozen suffix")
    for path in additions:
        target = root / path.relative_to(FIXTURES / fixture).with_suffix("")
        if target.exists():
            raise RuntimeError(f"the fixture {fixture} replaces a file of the frozen copy: {target.relative_to(root)}")
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, target)
    (root / MARK).touch()


def rerun(probe: str, fixture: str) -> int | None:
    """The exit status of `probe`, run again with this process's arguments from a frozen root; None inside one."""
    if (ROOT / MARK).is_file():
        return None
    base = ROOT / "target/tmp"
    base.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="frozen-probe-", dir=base) as directory:
        root = Path(directory).resolve()
        build(root, fixture)
        mode = ["-O"] * sys.flags.optimize
        script = root / Path(probe).resolve().relative_to(ROOT)
        sys.stdout.flush()
        return subprocess.run([sys.executable, *mode, "-B", str(script), *sys.argv[1:]], cwd=root, check=False).returncode
