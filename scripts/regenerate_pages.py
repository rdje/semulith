#!/usr/bin/env python3
"""Write the generated pages this repository is to stop tracking (GEN-UNTRACK.4): the one documented generation step.

Each page is written by its own generator, which this script runs in the order the pages read one another, stopping at the
first that fails:

  1. the book index (`scripts/gen_book_index.py`), which reads only tracked pages;
  2. each registered unit's materials fragments (`scripts/gen_model_book.py`), for every unit `materials/units.sexp` names,
     with the profile and book directories MATERIALS-BILL judges;
  3. the profile gate reports, then the cross-architecture report, which reads the GC report (`scripts/gate_report.py`);
  4. the knowledge map (`knowledge-map/scripts/gen_knowledge_map.sh`), written where it says the map lives;
  5. the self-test fixtures that copy files only the steps before this one write: the excerpts and the cases' prepared
     inputs (`scripts/write_fixture_copies.py --step generated`, each held to its pin; GEN-UNTRACK.9 d).

On a host that already holds every page, a run rewrites each byte for byte. A fresh clone runs it after
`python3 -B scripts/case_outcome.py --regenerate`, because the reports read what that step rebuilds.

  python3 -B scripts/regenerate_pages.py              write every page (`make generated`)
  python3 -B scripts/regenerate_pages.py --list       print each page's path and the command that writes it
  python3 -B scripts/regenerate_pages.py --pages      print every page file, a unit's materials fragments each by the
                                                      name its generator gives it; `index_corpus.py` reads this, so a
                                                      gate that lists Git's index judges the pages (GEN-UNTRACK.12 a),
                                                      and the fixture copies step 5 writes (GEN-UNTRACK.9 d)
  python3 -B scripts/regenerate_pages.py --reports    print each declared gate report: profile (`-` for a repo-level
                                                      report), gate and path, tab-separated; GATE-REPORT judges these

Exit: 0 every page written; 1 a generator failed, its output shown; 2 the unit registry cannot be read, or (`--pages`)
a unit's fragments cannot be named.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))
import sexp as S  # noqa: E402

ROOT = HERE.parent
UNITS = ROOT / "materials" / "units.sexp"
# The gate reports, in the order they are written: BREADTH reads profiles/rv64i-lab-v0/GC-REPORT.md, so it comes last.
REPORTS = (("rv64i-lab-v0", "G0"), ("rv64i-lab-v0", "G1"), ("rv64i-lab-v0", "GC"), ("rv64gc-lab-v0", "GS"),
           ("netboard-lab-v0", "BOARD"), ("virtboard-lab-v0", "BOARD"), ("computer-lab-v0", "BOARD"), ("alpine-on-virtboard", "LINUX"), (None, "BREADTH"))
MAP_GENERATOR = "knowledge-map/scripts/gen_knowledge_map.sh"
COPIES = "scripts/fixtures/"  # the key of step 5, which writes the generated step's fixture copies


def report_path(profile: str | None, gate: str) -> str:
    if profile is None:
        return "docs/BREADTH-REPORT.md"
    if gate == "LINUX":  # a software system, not a unit
        return f"generated/systems/{profile}/{gate}-REPORT.md"
    return ("generated/" if gate == "BOARD" else "") + f"profiles/{profile}/{gate}-REPORT.md"


def units() -> list[tuple[str, str]]:
    """Each registered unit's id and book directory, as MATERIALS-BILL reads them."""
    forms = [form for form in S.read_file(UNITS) if isinstance(form, list) and form and str(form[0]) == "unit"]
    return [(str(S.field(form, "id", UNITS.name)), str(S.field(form, "book", UNITS.name)).rstrip("/")) for form in forms]


def steps() -> list[tuple[str, list[str], str | None]]:
    """(what it writes, the command, the file its standard output goes to or None) for every page, in order."""
    python = [sys.executable, "-B"]
    out = [("docs/book/src/index.md", [*python, "scripts/gen_book_index.py"], None)]
    for unit, book in units():
        out.append((f"{book}/src/materials/", [*python, "scripts/gen_model_book.py", "--profile-dir", f"profiles/{unit}",
                                                "--book-dir", book], None))
    for profile, gate in REPORTS:
        out.append((report_path(profile, gate), [*python, "scripts/gate_report.py", *([] if profile is None else [profile]),
                                                 "--gate", gate], None))
    map_path = subprocess.run(["bash", MAP_GENERATOR, "--print-map-path"], cwd=ROOT, capture_output=True, text=True,
                              check=True).stdout.strip()
    out.append((Path(map_path).relative_to(ROOT).as_posix(), ["bash", MAP_GENERATOR], map_path))
    out.append((COPIES, [*python, "scripts/write_fixture_copies.py", "--step", "generated", "--out-dir", "."], None))
    return out


def pages() -> list[str]:
    """Every page file the steps write, in order: a unit's materials directory as the fragments its generator names
    (`gen_model_book.fragment_names`, which `generate` holds equal to what it writes), not the directory."""
    import gen_model_book as M  # only here: --list, --reports and the writing run need none of its readers
    named = {}
    for unit, book in units():
        materials = f"{book}/src/materials/"
        named[materials] = [materials + name for name in M.fragment_names(ROOT / "profiles" / unit)]
    import write_fixture_copies as W  # the generated step's fixture copies, each by its path
    named[COPIES] = [row["fixture"] for row in W.rows(ROOT) if row["step"] == "generated"]
    return [path for page, _, _ in steps() for path in named.get(page, [page])]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--list", action="store_true", help="print each page and the command that writes it")
    mode.add_argument("--reports", action="store_true", help="print each declared gate report: profile, gate, path")
    mode.add_argument("--pages", action="store_true", help="print every page file, each materials fragment by name")
    args = parser.parse_args(argv)
    if args.reports:  # the one declaration of which gate reports exist (GEN-UNTRACK.4 a2)
        for profile, gate in REPORTS:
            print(f"{profile or '-'}\t{gate}\t{report_path(profile, gate)}")
        return 0
    if args.pages:
        import gen_model_book as M
        try:
            print("\n".join(pages()))
        except (OSError, S.SexpError, ValueError, subprocess.CalledProcessError, M.GenError) as error:
            print(f"REGENERATE-PAGES: cannot name the pages: {error}", file=sys.stderr)
            return 2
        return 0
    try:
        plan = steps()
    except (OSError, S.SexpError, ValueError, subprocess.CalledProcessError) as error:
        print(f"REGENERATE-PAGES: cannot plan: {error}", file=sys.stderr)
        return 2
    for page, command, stdout_path in plan:
        shown = " ".join(["python3", *command[1:]] if command[0] == sys.executable else command)
        if args.list:
            print(f"{page}\t{shown}{' > ' + page if stdout_path else ''}")
            continue
        done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
        if done.returncode != 0:
            print(f"REGENERATE-PAGES: {shown} failed (exit {done.returncode}):\n{done.stdout}{done.stderr}", file=sys.stderr)
            return 1
        if stdout_path is not None:
            Path(stdout_path).parent.mkdir(parents=True, exist_ok=True)
            Path(stdout_path).write_text(done.stdout)
    if not args.list:
        print(f"REGENERATE-PAGES: {len(plan)} generator(s) run, every page written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
