#!/usr/bin/env python3
"""List what a gate that reads Git's index must judge: the index's files and the generated ones (GEN-UNTRACK.12 a).

Generated files are never tracked (docs/decisions/decision_generated-artifacts-are-never-tracked.md), so a gate that
lists its documents with `git ls-files` alone stops judging each one the day it leaves the index, and still passes. This
joins to Git's listing every file the two documented generation steps write, as each step names them:

  scripts/regenerate_sources.py --list     the files `make sources` writes
  scripts/regenerate_pages.py --pages      the pages `make generated` writes, each by name

under the same pathspecs, matched as Git matches a pathspec without magic: `*`, `?` and `[...]` cross `/`, as
`fnmatch.fnmatchcase`'s do, and case counts (Git's matching ignores core.ignorecase; measured 2026-12-01); a pathspec
without a wildcard names a file or everything under a directory. A listed file that is absent is refused by name, with
the step that writes it: a gate that skipped it would judge less and still pass. Neither step writes the retained
excerpts or the cases' files (`regenerate_excerpts.py`, `case_outcome.py --regenerate`), so this lists neither;
GEN-UNTRACK.12's census measured what each reader's pathspecs meet among them.

  python3 -B scripts/index_corpus.py [--steps-only | --named] [--] <pathspec>...

prints each file once, in byte order, relative to the repository root; with no pathspec, every file. `--steps-only`
lists the steps' files alone: SPINE-PAGES judges the generated pages so, and a self-test's fixture tree that stubs the
two steps lists so, where Git would list the enclosing repository's index. `--named` lists the names the steps give,
present or not, and opens none of them: the xtask test over `doctrine/index_readers.tsv` asks it which generated files a
reader's pathspecs meet, where `cargo test` runs with none generated (GEN-UNTRACK.12 b). Exit: 0 listed; 1 a listed
file is absent (each named); 2 a list cannot be read.
"""
from __future__ import annotations

from fnmatch import fnmatchcase
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
# Each step: its script, the option that lists what it writes, and the command a reader is told to run.
STEPS = (("scripts/regenerate_sources.py", "--list", "make sources"),
         ("scripts/regenerate_pages.py", "--pages", "make generated"))
WILDCARDS = frozenset("*?[")


class Refused(Exception):
    """A list cannot be read (exit 2)."""


class Absent(Exception):
    """A file a step lists is not on disk (exit 1); `lines` names each one with its step."""

    def __init__(self, lines: list[str]):
        super().__init__("; ".join(lines))
        self.lines = lines


def meets(path: str, pathspecs: list[str] | tuple[str, ...]) -> bool:
    """Whether Git's pathspecs without magic select `path`; no pathspec selects every path."""
    if not pathspecs:
        return True
    for spec in pathspecs:
        if WILDCARDS & set(spec):
            if fnmatchcase(path, spec):
                return True
        elif path == spec.rstrip("/") or path.startswith(spec.rstrip("/") + "/"):
            return True
    return False


def written(root: Path = ROOT) -> dict[str, tuple[str, str]]:
    """Every file the two steps write → (the step's command, its script), as the steps list them."""
    out: dict[str, tuple[str, str]] = {}
    for script, option, command in STEPS:
        if not (root / script).is_file():
            raise Refused(f"{script} is missing: the step `{command}` cannot say what it writes")
        done = subprocess.run([sys.executable, "-B", script, option], cwd=root, capture_output=True, text=True)
        if done.returncode != 0:
            raise Refused(f"{script} {option} exited {done.returncode}: {done.stderr.strip()[:300]}")
        for line in done.stdout.splitlines():
            path = line.split("\t", 1)[0]
            if not path or path.endswith("/"):
                raise Refused(f"{script} {option} listed {path!r}, not a file")
            out.setdefault(path, (command, script))
    return out


def indexed(pathspecs: list[str] | tuple[str, ...], root: Path = ROOT) -> list[str]:
    """Git's index under the pathspecs, from the root."""
    done = subprocess.run(["git", "ls-files", "-z", "--", *pathspecs], cwd=root, capture_output=True)
    if done.returncode != 0:
        raise Refused(f"git ls-files exited {done.returncode}: {done.stderr.decode(errors='replace').strip()[:300]}")
    return [p for p in done.stdout.decode().split("\0") if p]


def named(pathspecs: list[str] | tuple[str, ...] = (), root: Path = ROOT) -> list[str]:
    """The names the steps give under the pathspecs, each once, in byte order, whether written yet or not."""
    return sorted(path for path in written(root) if meets(path, pathspecs))


def files(pathspecs: list[str] | tuple[str, ...] = (), root: Path = ROOT, *, index: bool = True) -> list[str]:
    """The index's files and the steps' files under the pathspecs, each once, in byte order; Absent names any listed
    file not on disk, Refused a list that cannot be read."""
    steps = {path: step for path, step in written(root).items() if meets(path, pathspecs)}
    absent = [f"ABSENT {path}: `{command}` writes it ({script}); run it first"
              for path, (command, script) in sorted(steps.items()) if not (root / path).is_file()]
    if absent:
        raise Absent(absent)
    return sorted(set(indexed(pathspecs, root) if index else []) | set(steps))


def main(argv: list[str]) -> int:
    index = "--steps-only" not in argv and "--named" not in argv
    specs = [a for a in argv if a not in ("--steps-only", "--named")]
    if specs[:1] == ["--"]:
        specs = specs[1:]
    if any(a.startswith("-") for a in specs):
        print(__doc__, file=sys.stderr)
        return 2
    if "--steps-only" in argv and "--named" in argv:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        listed = named(specs) if "--named" in argv else files(specs, index=index)
    except Absent as error:
        for line in error.lines:
            print(f"INDEX-CORPUS: {line}", file=sys.stderr)
        return 1
    except (Refused, OSError, UnicodeError) as error:
        print(f"INDEX-CORPUS: REFUSED — {error}", file=sys.stderr)
        return 2
    sys.stdout.write("".join(f"{path}\n" for path in listed))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
