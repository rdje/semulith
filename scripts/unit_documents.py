#!/usr/bin/env python3
"""Where a unit's documents are (GEN-UNTRACK.14 b).

A unit's authored documents live in `profiles/<unit>/`. A document the repository generates lives at
`generated/profiles/<unit>/`, the one ignored directory for generated files: a board composes its requirements,
obligations, sources and encoding there, under the names every other unit authors by hand. A check that walks
`profiles/*/` alone would pass without having judged the board, so each one asks here.

  find(repo, name)      every unit's document of that name, authored or generated, sorted by unit
  home(unit_dir, repo)  the directory a unit's generated documents live in: for a unit under `profiles/`, its place under
                        `generated/`; for any other directory (a scratch or a frozen unit), the directory itself

A unit that holds one name in both places is refused: one of the two is a stale copy, and choosing one would hide it.
"""
from __future__ import annotations

from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
GENERATED = "generated"


class TwoCopies(Exception):
    """One document of one unit exists in both places."""


def home(unit_dir: Path, repo: Path = REPO) -> Path:
    unit_dir = unit_dir.resolve()
    if unit_dir.parent == (repo / "profiles").resolve():
        return repo / GENERATED / "profiles" / unit_dir.name
    return unit_dir


def find(repo: Path, name: str) -> list[Path]:
    authored = {p.parent.name: p for p in (repo / "profiles").glob(f"*/{name}")}
    generated = {p.parent.name: p for p in (repo / GENERATED / "profiles").glob(f"*/{name}")}
    both = sorted(authored.keys() & generated.keys())
    if both:
        raise TwoCopies(f"{name} of {', '.join(both)} is in profiles/ and in {GENERATED}/profiles/: a generated document "
                        f"lives under {GENERATED}/ only, so delete the copy in profiles/")
    return [path for _, path in sorted({**authored, **generated}.items())]
