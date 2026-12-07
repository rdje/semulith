#!/usr/bin/env python3
"""List the generated blobs a push would publish: every blob the range adds or changes at a declared-generated path.

GEN-UNTRACK.11. Generated artifacts are never tracked (docs/decisions/decision_generated-artifacts-are-never-tracked.md),
but untracking a file does not remove the blobs earlier commits hold. A push publishes every blob in its range, so the
push boundary (`scripts/pre_push.sh`) asks this script first. A path counts as generated when the ignore rules declare it
(`git check-ignore --no-index`, the rules as they stand at the tip). The range is `@{upstream}..HEAD` by default, as the
cadence gate measures it, or `--range A..B`.

The record, `target/push/range-generated.tsv` under the repository root (commit, date, blob, bytes, path; one row per
change, sorted), is written on every run, and its sha256 is printed: the director accepts exactly one record by that
digest (`SEMULITH_PUSH_GENERATED_ACCEPTED`), never an agent on its own judgement.

  python3 -B scripts/push_range_inspect.py [--range A..B]

Exit: 0 the range carries no generated blob; 1 it carries some (counted, bytes, digest printed); 2 the range or the
repository cannot be read.
"""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path
import subprocess
import sys

RECORD = "target/push/range-generated.tsv"


class Refused(Exception):
    """The range cannot be judged (exit 2)."""


def git(*args: str, data: bytes | None = None) -> bytes:
    done = subprocess.run(["git", "--no-pager", "--no-optional-locks", *args], input=data, capture_output=True)
    if done.returncode != 0:
        raise Refused(f"git {' '.join(args[:3])} failed: {done.stderr.decode('utf-8', 'replace').strip()[:200]}")
    return done.stdout


def default_range() -> str:
    try:
        upstream = git("rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}").decode().strip()
    except Refused as error:
        raise Refused("no upstream: the range a push would publish cannot be determined") from error
    return f"{upstream}..HEAD"


def changes(span: str) -> tuple[list[tuple[str, str, str, str]], int]:
    """(commit, date, new blob, path) for every addition or change in the range, against each parent; and the commit count."""
    commits = git("rev-list", "--format=%H %cs", "--no-commit-header", span).decode().split("\n")
    rows = []
    listed = [line.split() for line in commits if line.strip()]
    for commit, date in listed:
        raw = git("diff-tree", "-r", "-z", "--no-abbrev", "--no-commit-id", "--root", "-m", commit)
        fields = raw.split(b"\0")
        index = 0
        while index < len(fields) - 1:
            meta = fields[index].decode()
            if not meta.startswith(":"):
                index += 1
                continue
            parts = meta[1:].split()
            status, new = parts[4], parts[3]
            paths = 2 if status[0] in "RC" else 1
            path = fields[index + paths].decode("utf-8", "surrogateescape")
            index += 1 + paths
            if status[0] in "AMTRC" and set(new) != {"0"}:
                rows.append((commit, date, new, path))
    return rows, len(listed)


def generated(paths: set[str]) -> set[str]:
    if not paths:
        return set()
    done = subprocess.run(["git", "check-ignore", "--no-index", "-z", "--stdin"],
                          input=b"".join(p.encode("utf-8", "surrogateescape") + b"\0" for p in sorted(paths)),
                          capture_output=True)
    if done.returncode not in (0, 1):
        raise Refused(f"git check-ignore failed: {done.stderr.decode('utf-8', 'replace').strip()[:200]}")
    return {p.decode("utf-8", "surrogateescape") for p in done.stdout.split(b"\0") if p}


def sizes(blobs: set[str]) -> dict[str, int]:
    if not blobs:
        return {}
    out = git("cat-file", "--batch-check", data="".join(f"{b}\n" for b in sorted(blobs)).encode()).decode()
    result = {}
    for line in out.splitlines():
        oid, kind, size = line.split()
        if kind != "blob":
            raise Refused(f"{oid} is a {kind}, not a blob")
        result[oid] = int(size)
    return result


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--range", dest="span", help="the commits to inspect, A..B (default: @{upstream}..HEAD)")
    args = parser.parse_args(argv)
    try:
        root = Path(git("rev-parse", "--show-toplevel").decode().strip())
        span = args.span or default_range()
        rows, count = changes(span)
        declared = generated({path for _, _, _, path in rows})
        carried = sorted((c, d, b, p) for c, d, b, p in rows if p in declared)
        size = sizes({b for _, _, b, _ in carried})
    except (Refused, OSError, ValueError, UnicodeError) as error:
        print(f"PUSH-RANGE: REFUSED — {error}", file=sys.stderr)
        return 2
    record = "commit\tdate\tblob\tbytes\tpath\n" + "".join(f"{c}\t{d}\t{b}\t{size[b]}\t{p}\n" for c, d, b, p in carried)
    target = root / RECORD
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(record, "utf-8")
    digest = hashlib.sha256(record.encode("utf-8")).hexdigest()
    if not carried:
        print(f"PUSH-RANGE: clean ({count} commit(s) in {span}, no generated blob); record {RECORD} sha256 {digest}")
        return 0
    blobs = {b for _, _, b, _ in carried}
    commits = {c for c, _, _, _ in carried}
    print(f"PUSH-RANGE: carries {len(blobs)} generated blob(s), {sum(size[b] for b in blobs)} bytes, in {len(commits)} of "
          f"{count} commit(s) in {span}; record {RECORD} sha256 {digest}")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
