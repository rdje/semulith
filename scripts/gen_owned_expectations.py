#!/usr/bin/env python3
"""Write the 42 owned rv64gc expectation records (GEN-UNTRACK.8 a, decision_run-records-are-the-tracked-outcomes.md).

The spec-side author, scripts/derive_rv64gc_expectations.py, owns 42 of the rv64gc guests' expectation records: the 41
word-route records it retains from its promotion census (OWNED_GUESTS) and env-irq-sources, re-derived on a fixed
parcel budget (PARCEL_OWNED_GUESTS). Each is a generated output of its guest's tracked source: `--check-owned` re-derives
all 42 byte for byte at every commit (GUEST-GEN). They are no longer tracked, so this writes them, and `make sources`
runs it after the definition fragments and before the crates' sources: the author's assembler reads the GC encoding,
which composes the fragments, and gen_guests.py composes these records into the guests' module.

The author is a pinned input of every retained case (each dependency manifest pins it by digest), so it is imported
here unchanged, and each record is the text `check_owned_guest` derives: the derivation `--check-owned` compares, which
reads only the guest's source, never the record it would replace. A canonical record is derived from the tracked unit
alone, so a DERIVE_ENCODING or DERIVE_STATE override is refused. Every record is derived before any is written.

Usage:  scripts/gen_owned_expectations.py [--out-dir DIR]   (default: the repository root, so
        profiles/rv64gc-lab-v0/guests/<guest>.expected.sexp; with DIR, the same paths under DIR)
        scripts/gen_owned_expectations.py --list            (print the 42 paths, one per line, and write nothing)
Exit:   0 written; 2 refused (an override, an absent fragment or encoding, or a derivation the author refuses).
"""
from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GUESTS = "profiles/rv64gc-lab-v0/guests"
OVERRIDES = ("DERIVE_ENCODING", "DERIVE_STATE")


def _author():
    """The pinned author, imported from this repository's scripts/."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import derive_rv64gc_expectations as author  # noqa: E402 — pinned; imported, never changed
    return author


def owned() -> list[str]:
    """The 42 records' paths relative to the root, in the author's order: the one list of them."""
    author = _author()
    return [f"{GUESTS}/{name}.expected.sexp" for name in (*author.OWNED_GUESTS, *author.PARCEL_OWNED_GUESTS)]


def derive() -> list[tuple[str, str]]:
    """(path, text) for every owned record, each derived from its guest's tracked source; raises on the first refusal."""
    author = _author()
    from riscv_asm import AsmError  # noqa: E402 — the author's assembler refuses with it
    try:
        asm = author.Assembler(author.ENCODING)
    except (OSError, AsmError, author.D.DossierError, author._sexp.SexpError) as exc:
        raise SystemExit(f"gen_owned_expectations: unavailable here — the GC encoding does not compose ({exc}); "
                         "`make sources` writes the definition fragments first (after `make refs`)") from None
    records = []
    for path in owned():
        source = ROOT / path.replace(".expected.sexp", ".s")
        try:
            text, _ = author.check_owned_guest(source, asm)
        except (author.Refusal, AsmError, author.D.DossierError, author._sexp.SexpError, OSError) as exc:
            raise SystemExit(f"gen_owned_expectations: REFUSED — {source.relative_to(ROOT)}: {exc}") from None
        records.append((path, text))
    return records


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out-dir", type=Path, help="write under DIR instead of the repository root")
    parser.add_argument("--list", action="store_true", help="print the owned records' paths and write nothing")
    args = parser.parse_args(argv)
    if args.list:
        print("\n".join(owned()))
        return 0
    overridden = [name for name in OVERRIDES if os.environ.get(name)]
    if overridden:
        print(f"gen_owned_expectations: REFUSED — {', '.join(overridden)} set: a canonical record is derived from the "
              "tracked unit only", file=sys.stderr)
        return 2
    try:
        records = derive()
    except SystemExit as stop:
        print(stop, file=sys.stderr)
        return 2
    out = (args.out_dir or ROOT).resolve()
    for path, text in records:
        target = out / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    print(f"gen_owned_expectations: {len(records)} owned record(s) written under {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
