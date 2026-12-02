#!/usr/bin/env python3
"""Write the self-test fixtures that copy generated files, each from its live file and only while it holds its pin.

A fragile doctrine's self-test judges frozen copies (XTASK.13, ruling 5), so that a damaged or moved live file fails the
real check by name instead of making the self-test refuse. Some of those copies are of generated files, which are never
tracked (docs/decisions/decision_generated-artifacts-are-never-tracked.md). GEN-UNTRACK.9 keeps the frozen bytes without
tracking them: `scripts/fixtures/generated-copies.tsv` holds one row per copy, the fixture's path, the live generated file
it copies, and the sha256 of the bytes that were reviewed. This step writes each fixture from its live file when the live
file's digest equals the pin, and refuses by name when it does not: the live file changed, so review the change in the
self-test's terms, then re-pin the row. It also refuses a live file that is absent, naming the step that writes it. Every
fixture of a step is checked before any is written.

Each row names the step that writes it, because its live file must exist first: `sources` rows copy files `make sources`
writes, and are its last stage (`scripts/regenerate_sources.py`); `generated` rows copy files that exist only after the
excerpts' and the cases' regeneration (GEN-UNTRACK.9 d), and `make generated` writes them (`scripts/regenerate_pages.py`).

  python3 -B scripts/write_fixture_copies.py --step STEP --out-dir DIR    write that step's fixtures under DIR
  python3 -B scripts/write_fixture_copies.py [--step STEP] --list         print each fixture path (of that step)

Exit: 0 written (or listed); 1 a live file is absent or holds other bytes than its pin (each named; nothing written);
2 the manifest cannot be read.
"""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
MANIFEST = "scripts/fixtures/generated-copies.tsv"
FIELDS = ("fixture", "live", "sha256", "step")
STEPS = ("sources", "generated")


class Refused(Exception):
    """The manifest cannot be read (exit 2)."""


def rows(root: Path = ROOT) -> list[dict[str, str]]:
    """The manifest's rows, in order; a malformed one refuses the whole manifest."""
    path = root / MANIFEST
    if not path.is_file():
        raise Refused(f"{MANIFEST} is missing")
    out, seen = [], set()
    for number, line in enumerate(path.read_text("utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != len(FIELDS):
            raise Refused(f"{MANIFEST}:{number}: {len(fields)} field(s), want {len(FIELDS)} ({', '.join(FIELDS)})")
        row = dict(zip(FIELDS, fields))
        if not row["fixture"].startswith("scripts/fixtures/") or ".." in row["fixture"].split("/"):
            raise Refused(f"{MANIFEST}:{number}: {row['fixture']!r} is not a path under scripts/fixtures/")
        if len(row["sha256"]) != 64 or any(c not in "0123456789abcdef" for c in row["sha256"]):
            raise Refused(f"{MANIFEST}:{number}: {row['sha256']!r} is not a sha256")
        if row["step"] not in STEPS:
            raise Refused(f"{MANIFEST}:{number}: step {row['step']!r} is not one of {', '.join(STEPS)}")
        if row["fixture"] in seen:
            raise Refused(f"{MANIFEST}:{number}: {row['fixture']} is listed twice")
        seen.add(row["fixture"])
        out.append(row)
    return out


def check(root: Path, row: dict[str, str]) -> str | None:
    """Why this row's fixture cannot be written from its live file, or None."""
    live = root / row["live"]
    if live.is_symlink() or not live.is_file():
        return f"ABSENT {row['live']}: the live file {row['fixture']} copies is not here; run the step that writes it first"
    digest = hashlib.sha256(live.read_bytes()).hexdigest()
    if digest != row["sha256"]:
        return (f"PIN {row['fixture']}: {row['live']} reads {digest[:16]}…, the manifest pins {row['sha256'][:16]}…; "
                f"review the change in the self-test's terms, then re-pin the row")
    return None


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--out-dir", type=Path, help="write every fixture under this directory, at its path")
    group.add_argument("--list", action="store_true", help="print each fixture path")
    parser.add_argument("--step", choices=STEPS, help="only the rows this step writes (required with --out-dir)")
    args = parser.parse_args(argv)
    if args.out_dir is not None and args.step is None:
        parser.error("--out-dir needs --step")
    try:
        listed = rows()
    except (Refused, OSError, UnicodeError) as error:
        print(f"FIXTURE-COPIES: REFUSED — {error}", file=sys.stderr)
        return 2
    if args.step is not None:
        listed = [row for row in listed if row["step"] == args.step]
    if args.list:
        sys.stdout.write("".join(f"{row['fixture']}\n" for row in listed))
        return 0
    problems = [why for why in (check(ROOT, row) for row in listed) if why]
    if problems:
        for why in problems:
            print(f"FIXTURE-COPIES: {why}", file=sys.stderr)
        print(f"FIXTURE-COPIES: {len(problems)} of {len(listed)} row(s) refused; nothing written", file=sys.stderr)
        return 1
    for row in listed:
        target = args.out_dir / row["fixture"]
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((ROOT / row["live"]).read_bytes())
    print(f"FIXTURE-COPIES: {len(listed)} fixture(s) written, each equal to its pin")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
