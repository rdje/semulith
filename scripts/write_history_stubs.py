#!/usr/bin/env python3
"""Write the history seals' navigation stubs, each derived from its authenticated seal and held to its pin.

GEN-UNTRACK.10. A seal retires closed history into a tracked descriptor and object and leaves a short navigation page
at each former path. The page is a pure function of the descriptor and the object, and the descriptor pins its bytes,
so it is generated: never tracked (docs/decisions/decision_history-seals-stay-their-stubs-are-generated.md). This step
authenticates each seal's descriptor and object, derives every stub with the seal's own reader, and writes it; a seal
that fails to authenticate, or a stub whose derivation misses its pin, is refused by name and nothing is written.

Two seals: the qualification seal (`qualification_history_archive.py`, 4 stubs, slice a) and the P4 task-history seal
(`task_history_archive.py`, 12 stubs, slice b). It is a job of `make sources` (`scripts/regenerate_sources.py`); the readers keep verifying the stubs on disk.

  python3 -B scripts/write_history_stubs.py --out-dir DIR    write every stub under DIR, at its path
  python3 -B scripts/write_history_stubs.py --list           print each stub's path

Exit: 0 written (or listed); 1 a seal refused (named; nothing written).
"""
from __future__ import annotations

import argparse
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import qualification_history_archive  # noqa: E402 — each seal's own reader derives its stubs
import task_history_archive  # noqa: E402

# Each seal: (its name, its reader, the stubs' paths from the reader's constants, the call that derives them).
SEALS = [("qualification", qualification_history_archive, qualification_history_archive.RETIRED,
          qualification_history_archive.derive_stubs),
         ("task-history", task_history_archive, task_history_archive.PATHS, task_history_archive.derive_stubs)]


def paths() -> list[str]:
    """Every stub's path, from the readers' own constants: listing needs no seal to authenticate."""
    return sorted(name for _, _, names, _ in SEALS for name in names)


def derive(root: Path = ROOT) -> dict[str, bytes]:
    """Every stub, derived from its authenticated seal; raises the reader's refusal naming the seal."""
    stubs: dict[str, bytes] = {}
    for name, reader, _, derive_stubs in SEALS:
        try:
            for path, body in derive_stubs(root).items():
                stubs[path] = body
        except reader.ArchiveRefused as error:
            raise reader.ArchiveRefused(f"{name} seal: {error}") from error
    return stubs


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--out-dir", type=Path, help="write every stub under this directory, at its path")
    group.add_argument("--list", action="store_true", help="print each stub's path")
    args = parser.parse_args(argv)
    if args.list:
        sys.stdout.write("".join(f"{path}\n" for path in paths()))
        return 0
    try:
        stubs = derive()
    except (qualification_history_archive.ArchiveRefused, OSError) as error:
        print(f"HISTORY-STUBS: REFUSED — {error}; nothing written", file=sys.stderr)
        return 1
    for path, body in sorted(stubs.items()):
        target = args.out_dir / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(body)
    print(f"HISTORY-STUBS: {len(stubs)} stub(s) written, each derived from its authenticated seal and equal to its pin")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
