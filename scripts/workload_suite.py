#!/usr/bin/env python3
"""What a release claims that its machine can be used for (systems/<id>.sexp with the schema workload-suite, P7-COMPUTER.1).

  workload_suite.py --check        each suite fits its schema and its task tree
  workload_suite.py --list         the workloads, each with its owner and what it needs
  workload_suite.py --self-test    the controls: a suite wrong in one way each

A suite is written before the devices exist, so that the claim cannot grow or shrink to fit what was built. The schema holds the form. This script holds the rest: names stand once, every
workload is owned by a leaf of the suite's own tree, every leaf that builds something has a workload, and what the suite needs is needed by the leaf that builds it first."""
from __future__ import annotations

from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = "schema/workload-suite.sexp"
BUILDS = {"block": 2, "network": 4, "restart": 5, "snapshot": 6}  # what a workload may need: the leaf of the tree that brings it
FRAME = (1, 7)                                                    # the leaf that writes the suite, and the one that reports on it


def text(form, name: str) -> list[str]:
    return [str(f[1]) for f in form if isinstance(f, list) and f and str(f[0]) == name]


def suites(root: Path = ROOT) -> list[Path]:
    return [path for path in sorted((root / "systems").glob("*.sexp")) if any(isinstance(f, list) and f and str(f[0]) == "suite" for f in S.read_file(path))]


def judge(said: str, name: str, tree: str | None, schema) -> list[str]:
    """What is wrong with one suite. `tree` is the text of its task tree."""
    faults = [str(error) for error in Schema.validate_text(said, *schema, name)]
    if faults:
        return faults
    forms = [f for f in S.parse(said, name) if isinstance(f, list) and f]
    heads = [f for f in forms if str(f[0]) == "suite"]
    if len(heads) != 1:
        return [f"{len(heads)} suites in one file"]
    if text(heads[0], "id") != [name]:
        faults.append(f"the suite calls itself {text(heads[0], 'id')[0]}")
    of = text(heads[0], "tree")[0]
    if tree is None:
        return [*faults, f"no task tree {of}"]
    leaves = {int(n) for n in re.findall(rf"^- ID: `{re.escape(of)}\.(\d+)`", tree, re.M)}
    work = [f for f in forms if str(f[0]) == "workload"]
    ids = [text(w, "id")[0] for w in work]
    faults += [f"{i} stands {ids.count(i)} times" for i in sorted(set(ids)) if ids.count(i) > 1]
    owners = {}
    for i, w in zip(ids, work):
        owner, _, leaf = text(w, "owner")[0].rpartition(".")
        needs = text(w, "needs")
        if owner != of or int(leaf) not in leaves - set(FRAME):
            faults.append(f"{i}: {owner}.{leaf} is no leaf of {of} that builds anything")
            continue
        owners.setdefault(int(leaf), []).append(i)
        faults += [f"{i} belongs to .{leaf} and needs `{need}`, which .{BUILDS[need]} brings later" for need in needs if BUILDS[need] > int(leaf)]
    faults += [f"{of}.{leaf} has no workload" for leaf in sorted(leaves - set(FRAME) - set(owners))]
    needed = {need for w in work for need in text(w, "needs")}
    faults += [f"no workload needs `{need}`" for need in BUILDS if need not in needed]
    if not any(str(f[0]) == "outside" for f in forms):
        faults.append("it does not say what is outside")
    return faults


def check(root: Path = ROOT) -> list[str]:
    schema, faults = Schema.load_schema(root / SCHEMA), []
    found = suites(root)
    for path in found:
        said = path.read_text()
        named = re.search(r'\(tree "([A-Z0-9-]+)"\)', said)
        tree = root / "docs/tasks" / f"{named[1]}.md" if named else None
        faults += [f"{path.stem}: {fault}" for fault in judge(said, path.stem, tree.read_text() if tree and tree.is_file() else None, schema)]
    return faults if found else ["no suite in systems/"]


def self_test() -> int:
    passed = failed = 0
    schema = Schema.load_schema(ROOT / SCHEMA)
    tree = "".join(f"- ID: `T-TREE.{n}` — a leaf\n" for n in range(1, 8))
    work = lambda i, leaf, *needs: (f'(workload (id "W-{i}") (owner "T-TREE.{leaf}") {" ".join(f"(needs {need})" for need in needs)} (does "a") (expects "b") (found-by document) (derivation "c"))\n')  # noqa: E731
    head = '(suite (id "small-v0") (gate SYSTEM) (tree "T-TREE") (statement "a") (rule "b"))\n'
    good = head + work("A", 2, "block") + work("B", 3, "block") + work("C", 4, "network") + work("D", 5, "restart", "block") + work("E", 6, "snapshot") + '(outside (statement "d"))\n'

    def arm(what: str, said: str, word: str, leaves: str | None = tree) -> None:
        nonlocal passed, failed
        found = judge(said, "small-v0", leaves, schema)
        ok = (not found) if not word else len(found) == 1 and word in found[0]
        passed, failed = passed + ok, failed + (not ok)
        print(f"  {'pass' if ok else 'FAIL'}  {what}" + ("" if ok else f": {found}"))

    def changed(old: str, new: str) -> str:
        assert good.count(old) == 1, old
        return good.replace(old, new)

    arm("GREEN a small suite", good, "")
    arm("RED another name than its file's", changed('"small-v0"', '"other-v0"'), "calls itself other-v0")
    arm("RED two suites in one file", good + head, "2 suites in one file")
    arm("RED a tree that is not there", good, "no task tree T-TREE", None)
    arm("RED one name twice", good + work("A", 3, "block"), "W-A stands 2 times")
    arm("RED a leaf that is not there", good + work("F", 8, "block"), "T-TREE.8 is no leaf")
    arm("RED the leaf that only writes the suite", good + work("F", 1, "block"), "T-TREE.1 is no leaf")
    arm("RED a leaf of another tree", good + work("F", 3, "block").replace("T-TREE.3", "T-OTHER.3"), "T-OTHER.3 is no leaf")
    arm("RED a leaf without a workload", changed(work("B", 3, "block"), ""), "T-TREE.3 has no workload")
    arm("RED a need that comes later", good + work("F", 3, "network"), "which .4 brings later")
    arm("RED one need twice", good + work("F", 3, "block", "block"), "needs")
    arm("RED a workload that needs nothing", good + work("F", 3), "needs")
    arm("RED a device that nothing needs", changed(work("C", 4, "network"), work("C", 4, "block")), "no workload needs `network`")
    arm("RED nothing said of what is outside", changed('(outside (statement "d"))\n', ""), "does not say what is outside")
    arm("RED a workload without its derivation", changed(work("B", 3, "block"), work("B", 3, "block").replace(' (derivation "c")', "")), "derivation")
    arm("RED a result found by the model", changed(work("B", 3, "block"), work("B", 3, "block").replace("found-by document", "found-by model")), "model")
    print(f"WORKLOAD-SUITE --self-test: {passed} pass / {failed} fail")
    return failed != 0


def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if sys.argv[1:] == ["--list"]:
        for path in suites():
            for w in (f for f in S.read_file(path) if isinstance(f, list) and f and str(f[0]) == "workload"):
                print(f"{text(w, 'id')[0]:20} {text(w, 'owner')[0]:16} {', '.join(text(w, 'needs')):28} {text(w, 'found-by')[0]}")
        return 0
    if sys.argv[1:] != ["--check"]:
        print(__doc__, file=sys.stderr)
        return 2
    faults = check()
    print("\n".join([*faults, f"WORKLOAD-SUITE --check: {len(faults)} fault(s)"]))
    return bool(faults)


if __name__ == "__main__":
    raise SystemExit(main())
