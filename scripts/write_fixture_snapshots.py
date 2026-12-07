#!/usr/bin/env python3
"""Write the golden snapshots four generator self-tests compare with, each regenerated and held to its pin (GEN-UNTRACK.9 e).

STATE-GEN, GUEST-GEN, DEF-GEN and BOOK-INDEX each judge their generator on a frozen family of inputs under
`scripts/fixtures/` (XTASK.13, ruling 5), and each keeps the generator's output on those inputs beside them: a golden
snapshot. A snapshot is generated, so it is never tracked (docs/decisions/decision_generated-artifacts-are-never-tracked.md).
This step runs each family's generator on its frozen inputs, with the arguments its self-test holds the snapshot to, and
installs the output only when its digest equals the pin of the reviewed bytes in `scripts/fixtures/generated-snapshots.tsv`;
a regeneration that differs is refused by name and nothing is written, so a changed generator fails here, as the frozen
snapshot made its self-test fail before. When every snapshot already holds its pin, nothing runs.

It is a stage of `make sources` (`scripts/regenerate_sources.py`) after the fixture copies: GUEST-GEN's and DEF-GEN's
commands read DEF-GEN's frozen encoding, which composes the fragment copies that stage writes.

  python3 -B scripts/write_fixture_snapshots.py --out-dir DIR    write the four snapshots under DIR, at their paths
  python3 -B scripts/write_fixture_snapshots.py --list           print each snapshot's path

Exit: 0 written (or listed); 1 a regeneration differs from its pin or fails (each named; nothing written); 2 the manifest
cannot be read or names a snapshot this step has no command for.
"""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
MANIFEST = "scripts/fixtures/generated-snapshots.tsv"
DEF = "scripts/fixtures/def-gen/profiles/rv64gc-lab-v0"
# Each snapshot: its generator and the arguments its self-test holds it to; `--out` is added, pointing into scratch.
COMMANDS: dict[str, list[str]] = {
    "scripts/fixtures/state-gen/rv64gc/state_rv64gc.rs": [
        "scripts/gen_state.py", "--state", "scripts/fixtures/state-gen/rv64gc/state.sexp",
        "--arith", "scripts/fixtures/state-gen/arith.rs"],                                        # check_state_gen.rs
    "scripts/fixtures/guest-gen/rv64gc/guests_rv64gc.rs": [
        "scripts/gen_guests.py", "--encoding", f"{DEF}/encoding.sexp", "--guests-dir", "scripts/fixtures/guest-gen/rv64gc",
        "--image-format", "bytes"],                                                               # check_guest_gen.rs
    "scripts/fixtures/def-gen/crates/semulith-core/src/definition_rv64gc.rs": [
        "scripts/gen_definition.py", "--encoding", f"{DEF}/encoding.sexp", "--state", f"{DEF}/state.sexp"],  # DEF-GEN
    "scripts/fixtures/book-index/book/src/index.md": [
        "scripts/gen_book_index.py", "--book", "scripts/fixtures/book-index/book",
        "--glossary", "scripts/fixtures/book-index/GLOSSARY.md"],                                  # check_book_index.rs
}


class Refused(Exception):
    """The manifest cannot be read (exit 2)."""


def rows(root: Path = ROOT) -> list[tuple[str, str]]:
    """(snapshot path, pinned sha256) for every snapshot, in order; a malformed row refuses the manifest."""
    path = root / MANIFEST
    if not path.is_file():
        raise Refused(f"{MANIFEST} is missing")
    out, seen = [], set()
    for number, line in enumerate(path.read_text("utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 2:
            raise Refused(f"{MANIFEST}:{number}: {len(fields)} field(s), want 2 (snapshot, sha256)")
        snapshot, digest = fields
        if snapshot not in COMMANDS:
            raise Refused(f"{MANIFEST}:{number}: no command for {snapshot!r}")
        if len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
            raise Refused(f"{MANIFEST}:{number}: {digest!r} is not a sha256")
        if snapshot in seen:
            raise Refused(f"{MANIFEST}:{number}: {snapshot} is listed twice")
        seen.add(snapshot)
        out.append((snapshot, digest))
    return out


def _digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def current(root: Path, listed: list[tuple[str, str]]) -> bool:
    """Whether every snapshot is present here with its pinned bytes."""
    for snapshot, digest in listed:
        path = root / snapshot
        if path.is_symlink() or not path.is_file() or _digest(path.read_bytes()) != digest:
            return False
    return True


def regenerate(listed: list[tuple[str, str]]) -> tuple[dict[str, bytes], list[str]]:
    """Each snapshot regenerated from its frozen inputs into scratch; returns (bytes by snapshot, refusals)."""
    (ROOT / "target/tmp").mkdir(parents=True, exist_ok=True)
    written: dict[str, bytes] = {}
    refused: list[str] = []
    with tempfile.TemporaryDirectory(prefix="fixture-snapshots-", dir=ROOT / "target/tmp") as work:
        for index, (snapshot, digest) in enumerate(listed):
            out = Path(work) / f"{index}-{Path(snapshot).name}"
            done = subprocess.run([sys.executable, "-B", *COMMANDS[snapshot], "--out", str(out)], cwd=ROOT,
                                  capture_output=True, text=True)
            if done.returncode != 0 or not out.is_file():
                refused.append(f"GENERATE {snapshot}: exit {done.returncode}: {(done.stdout + done.stderr).strip()[:300]}")
                continue
            data = out.read_bytes()
            if _digest(data) != digest:
                refused.append(f"PIN {snapshot}: the regeneration reads {_digest(data)[:16]}…, the manifest pins "
                               f"{digest[:16]}…; review the change in its self-test's terms, then re-pin the row")
                continue
            written[snapshot] = data
    return written, refused


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--out-dir", type=Path, help="write every snapshot under this directory, at its path")
    group.add_argument("--list", action="store_true", help="print each snapshot's path")
    args = parser.parse_args(argv)
    try:
        listed = rows()
    except (Refused, OSError, UnicodeError) as error:
        print(f"FIXTURE-SNAPSHOTS: REFUSED — {error}", file=sys.stderr)
        return 2
    if args.list:
        sys.stdout.write("".join(f"{snapshot}\n" for snapshot, _ in listed))
        return 0
    if current(ROOT, listed):
        written, how = {s: (ROOT / s).read_bytes() for s, _ in listed}, "already held their pins"
    else:
        written, refused = regenerate(listed)
        if refused:
            for why in refused:
                print(f"FIXTURE-SNAPSHOTS: {why}", file=sys.stderr)
            print(f"FIXTURE-SNAPSHOTS: {len(refused)} of {len(listed)} snapshot(s) refused; nothing written", file=sys.stderr)
            return 1
        how = "regenerated from their frozen inputs"
    for snapshot, data in written.items():
        target = args.out_dir / snapshot
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    print(f"FIXTURE-SNAPSHOTS: {len(written)} snapshot(s) written, {how}, each equal to its pin")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
