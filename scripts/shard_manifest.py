#!/usr/bin/env python3
"""Print the live shard manifest of a revision's tree or of a working tree: derived, never read.

The one derivation is `history_archive.live_manifest` (GEN-UNTRACK.4 e). This front door feeds it
`history_predecessor`'s bounded snapshot readers, so SHARD-FREEZE's driver can hand the unchanged
partition checker the manifest of HEAD's immutable shard blobs and that of the shards on disk.

Usage: shard_manifest.py --revision REV | --tree DIR
Exit 0 with the `sha256sum` rows on stdout. Exit 2 with `SHARD-MANIFEST: REFUSED — <why>` on stderr
when a read fails: a failed Git read is never an empty manifest, which would make the freeze vacuous.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import sys

import history_archive as H
import history_predecessor as P


def derive(revision: str | None = None, tree: Path | None = None) -> bytes:
    """The manifest rows of `revision` (read through Git) or of the working tree at `tree`."""
    if revision is not None:
        if not revision or revision.startswith('-'):
            raise P.HistoryRefused(f'not a revision: {revision!r}')
        snapshot = P.git_snapshot(P.ROOT, revision)
    else:
        if not tree.is_dir():
            raise P.HistoryRefused(f'not a directory: {tree}')
        snapshot = P.working_snapshot(tree.resolve())
    return H.manifest_bytes(H.live_manifest(snapshot))


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument('--revision', help='a revision whose tree Git reads')
    source.add_argument('--tree', type=Path, help='a working tree whose shards are read from disk')
    args = parser.parse_args(argv[1:])
    try:
        rows = derive(args.revision, args.tree)
    except (P.HistoryRefused, H.ArchiveRefused, OSError, UnicodeError, ValueError) as exc:
        print(f'SHARD-MANIFEST: REFUSED — {exc}', file=sys.stderr)
        return 2
    sys.stdout.buffer.write(rows)
    return 0


if __name__ == '__main__':
    raise SystemExit(main(sys.argv))
