#!/usr/bin/env python3
"""Write the crates' generated sources (GEN-UNTRACK.5): the step that runs before the build.

Nine files the crates compile or read are written by five generators, in eight invocations, from tracked inputs only
(the profiles' encoding, state and guest descriptors, the arithmetic module, and the generators' own modules; measured
2026-11-30, target/gen-untrack/gu0032 and gu0033):

  crates/semulith-core/src/definition.rs, definition_rv64gc.rs     scripts/gen_definition.py
  crates/semulith-core/src/state.rs, state_rv64gc.rs               scripts/gen_state.py
  crates/semulith-verify/src/guests.rs, guests_rv64gc.rs           scripts/gen_guests.py
  crates/semulith-core/src/fp/tests/vectors.rs, fixtures.txt       scripts/gen_fp_vectors.py
  crates/semulith-verify/src/m_vectors/vectors.txt                 scripts/gen_m_vectors.py

Each invocation passes the arguments its doctrine driver passes (DEF-GEN, STATE-GEN, GUEST-GEN, FP-VECTORS,
M-VECTORS), so a file written here is the file the doctrine compares with its generator: an invocation that drifted
from its driver is refused there. No generator reads another's output, so the order is only the listing's.

Each generator writes into a scratch directory under target/tmp, and a file is installed (by rename, so a reader never
sees half of one) only when it is missing or its bytes differ. A current file keeps its modification time, so cargo,
which fingerprints a path dependency's sources by that time, recompiles nothing after a run that changed nothing:
`make check` and `make test` run this step first. The bytes are identical under Python 3.11, 3.12 and 3.14 (measured).

  python3 -B scripts/regenerate_sources.py           write every generated source missing or stale (`make sources`)
  python3 -B scripts/regenerate_sources.py --list    print each file and the command that writes it

Exit: 0 every file current; 1 a generator failed, its output shown, and no file installed.
"""
from __future__ import annotations

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
CORE = "crates/semulith-core/src"
VERIFY = "crates/semulith-verify/src"
RV64I = "profiles/rv64i-lab-v0"
RV64GC = "profiles/rv64gc-lab-v0"

# (the generator and its fixed arguments, then each output as (the flag that names it, its path)), in `--list` order.
SOURCES: tuple[tuple[tuple[str, ...], tuple[tuple[str, str], ...]], ...] = (
    (("scripts/gen_definition.py", "--encoding", f"{RV64I}/encoding.sexp", "--state", f"{RV64I}/state.sexp"),
     (("--out", f"{CORE}/definition.rs"),)),
    (("scripts/gen_definition.py", "--encoding", f"{RV64GC}/encoding.sexp", "--state", f"{RV64GC}/state.sexp"),
     (("--out", f"{CORE}/definition_rv64gc.rs"),)),
    (("scripts/gen_state.py", "--state", f"{RV64I}/state.sexp", "--arith", f"{CORE}/arith.rs"),
     (("--out", f"{CORE}/state.rs"),)),
    (("scripts/gen_state.py", "--state", f"{RV64GC}/state.sexp", "--arith", f"{CORE}/arith.rs"),
     (("--out", f"{CORE}/state_rv64gc.rs"),)),
    (("scripts/gen_guests.py", "--encoding", f"{RV64I}/encoding.sexp", "--guests-dir", f"{RV64I}/guests"),
     (("--out", f"{VERIFY}/guests.rs"),)),
    (("scripts/gen_guests.py", "--encoding", f"{RV64GC}/encoding.sexp", "--guests-dir", f"{RV64GC}/guests",
      "--image-format", "bytes"),
     (("--out", f"{VERIFY}/guests_rv64gc.rs"),)),
    (("scripts/gen_fp_vectors.py",),
     (("--out", f"{CORE}/fp/tests/vectors.rs"), ("--fixtures-out", f"{CORE}/fp/tests/fixtures.txt"))),
    (("scripts/gen_m_vectors.py",),
     (("--out", f"{VERIFY}/m_vectors/vectors.txt"),)),
)


def install(fresh: Path, path: Path) -> bool:
    """Moves `fresh` to `path` unless `path` already holds its bytes. Returns whether it wrote. The scratch directory is
    under the repository's own target/, on the same volume, so the move is one atomic rename."""
    if path.is_file() and path.read_bytes() == fresh.read_bytes():
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    os.replace(fresh, path)
    return True


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--list", action="store_true", help="print each file and the command that writes it")
    args = parser.parse_args(argv)
    if args.list:
        for command, outputs in SOURCES:
            shown = " ".join(["python3", "-B", *command, *(word for pair in outputs for word in pair)])
            for _, path in outputs:
                print(f"{path}\t{shown}")
        return 0
    (ROOT / "target/tmp").mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="regenerate-sources.", dir=ROOT / "target/tmp"))
    staged: list[tuple[Path, Path]] = []
    try:
        # Every invocation writes into scratch first, so a failure leaves every file as it was: the set is updated whole
        # or not at all (a generator pins another's input by digest, so half an update could pair stale with fresh).
        for index, (command, outputs) in enumerate(SOURCES):
            fresh = [(scratch / f"{index}-{Path(path).name}", ROOT / path) for _, path in outputs]
            redirect = [word for (flag, _), (temporary, _) in zip(outputs, fresh) for word in (flag, str(temporary))]
            done = subprocess.run([sys.executable, "-B", *command, *redirect], cwd=ROOT, capture_output=True, text=True)
            if done.returncode != 0 or not all(temporary.is_file() for temporary, _ in fresh):
                shown = " ".join(["python3", "-B", *command, *(word for pair in outputs for word in pair)])
                print(f"REGENERATE-SOURCES: {shown} failed (exit {done.returncode}); nothing installed:\n"
                      f"{done.stdout}{done.stderr}", file=sys.stderr)
                return 1
            staged += fresh
        written = sum(install(temporary, path) for temporary, path in staged)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    current = len(staged) - written
    print(f"REGENERATE-SOURCES: {len(SOURCES)} generator invocation(s) run; {written} file(s) written, "
          f"{current} already current")
    return 0


if __name__ == "__main__":
    sys.exit(main())
