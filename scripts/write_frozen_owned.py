#!/usr/bin/env python3
"""Write GUEST-GEN's frozen owned records, each derived from its frozen guest source and held to its pin (GEN-UNTRACK.9 c).

The author probes judge a frozen corpus (`scripts/frozen_owned.py`, XTASK.13 b4 and b5): 42 frozen guest sources under
`scripts/fixtures/guest-gen/owned/profiles/rv64gc-lab-v0/guests/` and, beside each, its expectation record. Every record
is the pinned deriver's output on its frozen source (`derive_rv64gc_expectations.py`, imported here and never changed),
derived under DEF-GEN's frozen encoding exactly as the probes point the deriver: generated, so never tracked
(docs/decisions/decision_generated-artifacts-are-never-tracked.md). `scripts/fixtures/guest-gen/owned-records.tsv` pins
each record by the sha256 of its reviewed bytes; a derivation that differs is refused by name and nothing is written, so a
changed deriver or frozen source fails here, as the frozen record made it fail before.

When every record is already present with its pinned bytes, nothing is derived: the step copies them out as they are.
It runs after the fixture copies' stage of `make sources` (`scripts/regenerate_sources.py`): DEF-GEN's frozen encoding
composes the fragment copies that stage writes.

  python3 -B scripts/write_frozen_owned.py --out-dir DIR    write the 42 records under DIR, at their paths
  python3 -B scripts/write_frozen_owned.py --list           print each record's path

Exit: 0 written (or listed); 1 a derivation differs from its pin or fails (each named; nothing written); 2 the
manifest cannot be read.
"""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
MANIFEST = "scripts/fixtures/guest-gen/owned-records.tsv"
PREFIX = "scripts/fixtures/guest-gen/owned/"


class Refused(Exception):
    """The manifest cannot be read (exit 2)."""


def rows(root: Path = ROOT) -> list[tuple[str, str]]:
    """(record path, pinned sha256) for every record, in order; a malformed row refuses the manifest."""
    path = root / MANIFEST
    if not path.is_file():
        raise Refused(f"{MANIFEST} is missing")
    out, seen = [], set()
    for number, line in enumerate(path.read_text("utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 2:
            raise Refused(f"{MANIFEST}:{number}: {len(fields)} field(s), want 2 (record, sha256)")
        record, digest = fields
        if not record.startswith(PREFIX) or not record.endswith(".expected.sexp") or ".." in record.split("/"):
            raise Refused(f"{MANIFEST}:{number}: {record!r} is not a frozen owned record under {PREFIX}")
        if len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
            raise Refused(f"{MANIFEST}:{number}: {digest!r} is not a sha256")
        if record in seen:
            raise Refused(f"{MANIFEST}:{number}: {record} is listed twice")
        seen.add(record)
        out.append((record, digest))
    return out


def _digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def current(root: Path, listed: list[tuple[str, str]]) -> bool:
    """Whether every record is present here with its pinned bytes."""
    for record, digest in listed:
        path = root / record
        if path.is_symlink() or not path.is_file() or _digest(path.read_bytes()) != digest:
            return False
    return True


def derive(listed: list[tuple[str, str]]) -> tuple[dict[str, bytes], list[str]]:
    """Each record derived from its frozen source under the frozen tree; returns (bytes by record, refusals)."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import derive_rv64gc_expectations as author  # noqa: E402 — pinned by every retained case; imported, never changed
    import frozen_owned  # noqa: E402 — points the author at the frozen tree, and restores it
    from riscv_asm import AsmError  # noqa: E402 — the author's assembler refuses with it
    written: dict[str, bytes] = {}
    refused: list[str] = []
    with frozen_owned.rooted(author):
        try:
            asm = author.Assembler(author.ENCODING)
        except (OSError, AsmError, author.D.DossierError, author._sexp.SexpError) as exc:
            return {}, [f"the frozen encoding does not compose ({exc}); `make sources` writes the fragment copies first"]
        for record, digest in listed:
            source = ROOT / record.replace(".expected.sexp", ".s")
            try:
                text, _ = author.check_owned_guest(source, asm)
            except (author.Refusal, AsmError, author.D.DossierError, author._sexp.SexpError, OSError) as exc:
                refused.append(f"DERIVE {record}: {exc}")
                continue
            data = text.encode("utf-8")
            if _digest(data) != digest:
                refused.append(f"PIN {record}: the derivation reads {_digest(data)[:16]}…, the manifest pins "
                               f"{digest[:16]}…; review the change in the author probes' terms, then re-pin the row")
                continue
            written[record] = data
    return written, refused


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--out-dir", type=Path, help="write every record under this directory, at its path")
    group.add_argument("--list", action="store_true", help="print each record's path")
    args = parser.parse_args(argv)
    try:
        listed = rows()
    except (Refused, OSError, UnicodeError) as error:
        print(f"FROZEN-OWNED: REFUSED — {error}", file=sys.stderr)
        return 2
    if args.list:
        sys.stdout.write("".join(f"{record}\n" for record, _ in listed))
        return 0
    if current(ROOT, listed):
        written, how = {record: (ROOT / record).read_bytes() for record, _ in listed}, "already held their pins"
    else:
        written, refused = derive(listed)
        if refused:
            for why in refused:
                print(f"FROZEN-OWNED: {why}", file=sys.stderr)
            print(f"FROZEN-OWNED: {len(refused)} of {len(listed)} record(s) refused; nothing written", file=sys.stderr)
            return 1
        how = "derived from their frozen sources"
    for record, data in written.items():
        target = args.out_dir / record
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    print(f"FROZEN-OWNED: {len(written)} record(s) written, {how}, each equal to its pin")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
