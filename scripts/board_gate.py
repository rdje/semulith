#!/usr/bin/env python3
"""The `BOARD` gate's report over one board (P5-BOARD.7), generated from pinned inputs.

ROADMAP.md, P5: "devices and composition pass their applicable gates; small firmware probes pass; no silently incompatible
CPU/environment assumption remains". Five axes, each measured from files and never asserted:

  B-PROCESSOR    the unit `board.sexp` pins (version, dossier digest) is the one here, and its own gate reads `passed`
  B-DEVICES      every requirement of every device unit is implemented or not applicable, and every check its obligations
                 declare is realized by the registry `board-gate.sexp` names for it
  B-COMPOSITION  `board_verdict.py` accepts the composition, and a test runs the laboratory's programs on the board
  B-FIRMWARE     each firmware probe has its program and its record, some probe reaches each device, a test runs them all
                 and a test gives planted faults to their owner
  B-RELEASE      a recorded decision accepts this version of this dossier, with every other axis green and a limit declared,
                 and the board's own definition reads `accepted` with it

The verdict is `passed` only while all five are green: there is no path to it over an open axis (EVD-08).
`board.sexp` states the board's status, and the platform export hands it to consumers. So a definition that reads `accepted`
while the verdict is not `passed` is refused here, and no report is written for it.

  scripts/gate_report.py <board> --gate BOARD [--stdout]     write the report, or print it
  scripts/board_gate.py --self-test                          the controls, each a damaged copy of what the axes read
"""
from __future__ import annotations

import copy
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import board_verdict as V  # noqa: E402
import effective_contract as E  # noqa: E402
import gate_report as G  # noqa: E402
import records_sexp as R  # noqa: E402
import sexp as S  # noqa: E402
import unit_documents as U  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
AXES = ("B-PROCESSOR", "B-DEVICES", "B-COMPOSITION", "B-FIRMWARE", "B-RELEASE")
REQUIRED = {
    "B-PROCESSOR": "The composed processor is the accepted one, by version and dossier digest",
    "B-DEVICES": "Each device's requirements are implemented and its declared checks realized by tests",
    "B-COMPOSITION": "Every assumption of the processor is answered once, and its laboratory programs run on the board",
    "B-FIRMWARE": "Small firmware probes reach every device and pass, and a fault is given to its owner",
    "B-RELEASE": "Explicit limits and a recorded decision over this version and dossier",
}
KINDS = {"B-COMPOSITION": ("laboratory-programs",), "B-FIRMWARE": ("probes-pass", "fault-ownership"), "B-RELEASE": ("decision",)}
NAMED = 4  # how many open records an axis names before it counts the rest


def named(ids: list[str]) -> str:
    shown = ", ".join(f"`{i}`" for i in ids[:NAMED])
    return shown + (f" and {len(ids) - NAMED} more" if len(ids) > NAMED else "")


def read(board: str) -> dict:
    """Everything the axes are judged on. The controls damage a copy of this and judge again."""
    d = ROOT / "profiles" / board
    tracked = G._tracked()
    definition = S.read_file(d / "board.sexp")[0]
    processor = S.children(definition, "processor")[0]
    unit = str(S.field(processor, "unit"))
    manifest = d / "board-gate.sexp"
    if manifest.relative_to(ROOT).as_posix() not in tracked:
        raise SystemExit(f"board_gate: {manifest.relative_to(ROOT)} is not tracked: the BOARD report reads it")
    gate = re.search(r"^\*\*Verdict: `(\w+)`", G.build_cpusystem(unit), re.M)
    try:
        verdict = V.verdict(d)
        composition = (len(verdict["satisfies"]), len(verdict["bindings"]), None)
    except V.VerdictRefused as refusal:
        composition = (0, 0, str(refusal).splitlines()[0])
    registries = {G._one(f, "unit"): G._one(f, "path") for f in G._forms(manifest, "registry")}
    devices = {}
    for form in S.children(definition, "device"):
        name = str(S.field(form, "unit"))
        path = registries.get(name)
        devices[str(S.field(form, "id"))] = {
            "unit": name,
            "requirements": {r["id"]: r["implementation_status"] for r in R.load(ROOT / "profiles" / name / "requirements.sexp")},
            "declared": [(o["id"], c) for o in R.load(ROOT / "profiles" / name / "contract-obligations.sexp") for c in o["required_checks"]],
            "registry": path,
            "realized": E._registry_pairs(ROOT / path) if path in tracked else set()}
    probes = {}
    for record in sorted((d / "probes").glob("*.probe.sexp")):
        form = S.read_file(record)[0]
        probes[record.name] = {"program": str(S.field(form, "program")),
                               "regions": {str(S.field(a, "region")) for a in S.children(form, "access")}}
    return {
        "board": board, "version": str(S.field(definition, "version")), "status": str(S.field(definition, "status")),
        "digest": G.dossier_digest(d),
        "processor": {"unit": unit, "pinned": (str(S.field(processor, "version")), str(S.field(processor, "dossier-sha256"))),
                      "here": (G.release_identity(ROOT / "profiles" / unit, unit)["version"], G.dossier_digest(ROOT / "profiles" / unit)),
                      "gate": gate[1] if gate else "unreadable"},
        "composition": composition, "devices": devices, "probes": probes,
        "programs": {p.name for p in (d / "probes").glob("*.s")}, "tracked": tracked,
        "evidence": [(G._one(f, "axis"), G._one(f, "kind"), f) for f in G._forms(manifest, "evidence")],
        "limits": [G._one(f, "statement") for f in G._forms(manifest, "limit")],
        "open": [(G._one(f, "axis"), G._one(f, "owner"), G._one(f, "statement")) for f in G._forms(manifest, "open")]}


def judge(x: dict) -> tuple[dict[str, tuple[str, bool]], list[tuple[str, str, str, str | None]]]:
    """(each axis: what was measured, whether it is green; the declared evidence, each with why it does not stand or None)."""
    axes: dict[str, tuple[str, bool]] = {}
    rows, stands = [], set()
    for axis, kind, form in x["evidence"]:
        if kind not in KINDS.get(axis, ()):
            raise SystemExit(f"board_gate: evidence kind `{kind}` is not one {axis} takes ({', '.join(KINDS.get(axis, ())) or 'none'})")
        if kind == "decision":
            continue
        label, why = G._verify_evidence(form, x["tracked"], set(), "board-gate.sexp")
        rows.append((axis, kind, label, why))
        if why is None:
            stands.add(kind)
    missing = lambda axis: [k for k in KINDS[axis] if k not in stands]  # noqa: E731
    lacks = lambda axis: "; no verified evidence for " + named(missing(axis)) if missing(axis) else ""  # noqa: E731

    p = x["processor"]
    same = p["pinned"] == p["here"]
    axes["B-PROCESSOR"] = (f"`{p['unit']}` version `{p['pinned'][0]}`, dossier `{p['pinned'][1][:12]}…`: "
                           + ("the one here" if same else f"not the one here (version `{p['here'][0]}`, `{p['here'][1][:12]}…`)")
                           + f"; its gate reads `{p['gate']}`", same and p["gate"] == "passed")

    said, green = [], bool(x["devices"])
    for name, device in x["devices"].items():
        undone = sorted(i for i, s in device["requirements"].items() if s not in ("implemented", "not-applicable"))
        unrealized = [c for c in device["declared"] if c not in device["realized"]]
        said.append(f"`{name}` (`{device['unit']}`): {len(device['requirements']) - len(undone)} of {len(device['requirements'])} "
                    "requirements done" + (f", open {named(undone)}" if undone else "")
                    + f"; {len(device['declared']) - len(unrealized)} of {len(device['declared'])} declared checks realized"
                    + ("" if device["registry"] else ", no registry named"))
        green = green and bool(device["requirements"]) and bool(device["declared"]) and not undone and not unrealized
    axes["B-DEVICES"] = ("; ".join(said) or "the board has no device", green)

    claimed, answered, refused = x["composition"]
    axes["B-COMPOSITION"] = ((f"rejected: {refused}" if refused else f"accepted: {claimed} assumptions of the processor each answered once, "
                              f"{answered} values the devices leave to the board decided") + lacks("B-COMPOSITION"),
                             refused is None and claimed > 0 and not missing("B-COMPOSITION"))

    programs = {probe["program"] for probe in x["probes"].values()}
    reached = set().union(*(probe["regions"] for probe in x["probes"].values()), set())
    unreached = [name for name in x["devices"] if name not in reached]
    unpaired = sorted(programs ^ x["programs"])
    axes["B-FIRMWARE"] = (f"{len(x['probes'])} probes" + (f"; a program or its record is missing: {named(unpaired)}" if unpaired else ", each a program and its record")
                          + (f"; no probe reaches {named(unreached)}" if unreached else "; every device reached") + lacks("B-FIRMWARE"),
                          bool(x["probes"]) and not unpaired and not unreached and not missing("B-FIRMWARE"))

    owned = {axis for axis, _, _ in x["open"]}
    if owned - set(AXES):
        raise SystemExit(f"board_gate: an open item names an unknown axis: {', '.join(sorted(owned - set(AXES)))}")
    for axis in owned & set(axes):
        axes[axis] = (axes[axis][0] + "; declared open", False)
    others = [axis for axis in axes if not axes[axis][1]]
    accepted = False
    for axis, kind, form in x["evidence"]:
        if kind != "decision":
            continue
        label, why = G._verify_evidence(form, x["tracked"], set(), "board-gate.sexp")
        if why is None and G._one(form, "record") is None:
            why = "a release decision is a record"
        if why is None:
            why, outcome = G._verify_decision(G._one(form, "record"), x["board"], x["version"], x["digest"], others, True, len(x["limits"]))
            accepted = accepted or (why is None and outcome == "accepted")
        rows.append((axis, kind, label, why))
    says_so = x["status"] == "accepted"
    axes["B-RELEASE"] = (("accepted" if accepted else "no decision accepts this version of this dossier")
                         + ("" if says_so or not accepted else f", and `board.sexp` still reads `{x['status']}`")
                         + f"; {len(x['limits'])} limits declared" + ("; declared open" if "B-RELEASE" in owned else ""),
                         accepted and says_so and not others and bool(x["limits"]) and "B-RELEASE" not in owned)
    return axes, rows


def render(x: dict) -> str:
    axes, rows = judge(x)
    incomplete = [axis for axis in AXES if not axes[axis][1]]
    if incomplete and x["status"] == "accepted":
        why = [w for _, kind, _, w in rows if kind == "decision" and w]
        raise SystemExit(f"board_gate: {x['board']}'s board.sexp reads `accepted`, and its gate does not: {', '.join(incomplete)} open"
                         + (f" ({why[0]})" if why else "") + ". Record a decision for this dossier, or let the board read `experimental`.")
    owners = {axis: [(owner, statement) for a, owner, statement in x["open"] if a == axis] for axis in AXES}
    L: list[str] = []
    A = L.append
    A(f"# Gate `BOARD` report — `{x['board']}`")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Written by `scripts/gate_report.py <board> --gate BOARD` in `make generated`; the")
    A("     `GATE-REPORT` doctrine fails the commit if this file and its inputs disagree. Edit the INPUTS. -->")
    A("")
    A(f"**Verdict: `{'incomplete' if incomplete else 'passed'}`.**"
      + (f" Open axes ({len(incomplete)} of {len(AXES)}): {', '.join(f'`{a}`' for a in incomplete)}." if incomplete else ""))
    A("")
    A("## The board gate, per axis")
    A("")
    A("| Axis | Required | Measured state | Verdict |")
    A("| --- | --- | --- | --- |")
    for axis in AXES:
        A(f"| `{axis}` | {REQUIRED[axis]} | {axes[axis][0]} | **{'green' if axes[axis][1] else 'incomplete'}** |")
    A("")
    A("## What stands open, and who owns it")
    A("")
    if incomplete:
        A("| Axis | Owner | Open item |")
        A("| --- | --- | --- |")
        for axis in incomplete:
            for owner, statement in owners[axis] or [("**unowned**", "no open item is declared for this axis")]:
                A(f"| `{axis}` | {owner if owner.startswith('*') else f'`{owner}`'} | {statement} |")
    else:
        A("Nothing.")
    A("")
    A("## The evidence the board declares (`board-gate.sexp`), verified against the tree")
    A("")
    A("| Axis | Kind | Evidence | Verified |")
    A("| --- | --- | --- | --- |")
    for axis, kinds in KINDS.items():
        for kind in kinds:
            found = [(label, why) for a, k, label, why in rows if (a, k) == (axis, kind)]
            for label, why in found:
                A(f"| `{axis}` | `{kind}` | {label} | {'yes' if why is None else f'**no** — {why}'} |")
            if not found:
                A(f"| `{axis}` | `{kind}` | — | **none declared** |")
    A("")
    A("A test function is verified to exist in a tracked file. This report does not run it: `cargo test` does, at every commit.")
    A("")
    A("## The versioned artifact")
    A("")
    A(f"- board `{x['board']}`, version `{x['version']}`, `{x['status']}` (`board.sexp`)")
    A(f"- the dossier's content digest, over every tracked file under `profiles/{x['board']}/`: `sha256 {x['digest']}`")
    A("")
    A("## What this report does not say")
    A("")
    A("- A compatible platform manifest does not prove that an operating system built for it is correct, nor that the manifest")
    A("  matches the implementation: its facts come from the same definition the board is built from.")
    A("- A green axis holds for the inputs it measured. Finite testing is not proof.")
    for limit in x["limits"]:
        A(f"- {limit}")
    return "\n".join(L) + "\n"


def self_test(board: str) -> int:
    base = read(board)
    ok = [0, 0]

    def arm(name: str, held: bool) -> None:
        ok[not held] += 1
        if not held:
            print(f"BOARD-GATE self-test MISS: {name}", file=sys.stderr)

    def state(change) -> dict[str, bool]:
        x = {k: (v if k in ("tracked", "evidence") else copy.deepcopy(v)) for k, v in base.items()}
        change(x)
        return {axis: green for axis, (_, green) in judge(x)[0].items()}

    def whole(x: dict) -> None:
        """The board with nothing left open and nothing decided, so each damage below is the only thing wrong."""
        x["open"], x["status"] = [], "experimental"
        x["processor"].update(here=x["processor"]["pinned"], gate="passed")
        x["composition"] = (1, 1, None)
        x["evidence"] = [e for e in x["evidence"] if e[1] != "decision"]
        for device in x["devices"].values():
            device["requirements"] = dict.fromkeys(device["requirements"], "implemented")
            device["realized"] = set(device["declared"])

    others = AXES[:-1]
    arm("a whole board is green on every axis but the decision", state(whole) == {**dict.fromkeys(others, True), "B-RELEASE": False})

    def damaged(name: str, axis: str, change) -> None:
        def both(x: dict) -> None:
            whole(x)
            change(x)
        got = state(both)
        arm(f"{name}: {axis} alone opens", [a for a in others if not got[a]] == [axis])

    first = next(iter(base["devices"]))
    damaged("another processor version", "B-PROCESSOR", lambda x: x["processor"].update(here=("0", x["processor"]["here"][1])))
    damaged("a moved processor dossier", "B-PROCESSOR", lambda x: x["processor"].update(here=(x["processor"]["here"][0], "0" * 64)))
    damaged("a processor whose gate is open", "B-PROCESSOR", lambda x: x["processor"].update(gate="incomplete"))
    damaged("a partial requirement", "B-DEVICES", lambda x: x["devices"][first]["requirements"].update({"REQ-X": "partial"}))
    damaged("a check no test realizes", "B-DEVICES", lambda x: x["devices"][first]["declared"].append(("OB-X", "CHK-X")))
    damaged("a device that declares nothing", "B-DEVICES", lambda x: x["devices"][first].update(declared=[]))
    damaged("a rejected composition", "B-COMPOSITION", lambda x: x.update(composition=(0, 0, "REJECTED")))
    damaged("a composition with no assumption", "B-COMPOSITION", lambda x: x.update(composition=(0, 0, None)))
    damaged("no test of the laboratory programs", "B-COMPOSITION", lambda x: x.update(evidence=[e for e in x["evidence"] if e[1] != "laboratory-programs"]))
    damaged("a test that is not tracked", "B-FIRMWARE", lambda x: x.update(evidence=[
        e if e[1] != "probes-pass" else (e[0], e[1], S.parse('(evidence (axis B-FIRMWARE) (kind probes-pass) (test (file "crates/none.rs") (fn "x")))')[0]) for e in x["evidence"]]))
    damaged("a test function that does not exist", "B-FIRMWARE", lambda x: x.update(evidence=[
        e if e[1] != "fault-ownership" else (e[0], e[1], S.parse('(evidence (axis B-FIRMWARE) (kind fault-ownership) (test (file "crates/semulith-board/src/lib.rs") (fn "no_such_test")))')[0]) for e in x["evidence"]]))
    damaged("a program with no record", "B-FIRMWARE", lambda x: x["programs"].add("extra.s"))
    damaged("a device no probe reaches", "B-FIRMWARE", lambda x: [probe["regions"].discard(first) for probe in x["probes"].values()])
    damaged("no probe", "B-FIRMWARE", lambda x: x.update(probes={}, programs=set()))
    for axis in others:
        damaged("an open item its author declares", axis, lambda x, axis=axis: x.update(open=[(axis, "P5-BOARD.7", "s")]))

    def decided(status: str, why: str | None, outcome: str | None, change=lambda x: None) -> tuple[str, str]:
        """(the verdict or `refused`, the text) of a whole board that declares a decision, whose record says `why` and `outcome`."""
        x = {k: (v if k in ("tracked", "evidence") else copy.deepcopy(v)) for k, v in base.items()}
        whole(x)
        form = S.parse('(evidence (axis B-RELEASE) (kind decision) (record "docs/decisions/none.md"))')[0]
        x["status"], x["evidence"] = status, [*x["evidence"], ("B-RELEASE", "decision", form)]
        change(x)
        kept = G._verify_evidence, G._verify_decision
        G._verify_evidence = lambda f, *rest: ("a record", None) if f is form else kept[0](f, *rest)
        G._verify_decision = lambda *_: (why, outcome)
        try:
            text = render(x)
        except SystemExit as refusal:
            return "refused", str(refusal)
        finally:
            G._verify_evidence, G._verify_decision = kept
        return re.search(r"Verdict: `(\w+)`", text)[1], text

    arm("an accepted board under a decision that stands passes", decided("accepted", None, "accepted")[0] == "passed")
    got = decided("experimental", None, "accepted")
    arm("a definition that was not moved with the decision stays incomplete", got[0] == "incomplete" and "still reads `experimental`" in got[1])
    arm("an experimental decision closes nothing", decided("experimental", None, "experimental")[0] == "incomplete")
    arm("a board that calls itself accepted under an experimental decision is refused", decided("accepted", None, "experimental")[0] == "refused")
    got = decided("accepted", "the decision is of another dossier", None)
    arm("a board that calls itself accepted after its dossier moved is refused, with the reason", got[0] == "refused" and "of another dossier" in got[1])
    arm("a board that calls itself accepted with no decision is refused",
        decided("accepted", None, None, lambda x: x.update(evidence=x["evidence"][:-1]))[0] == "refused")
    got = decided("accepted", None, "accepted", lambda x: x.update(open=[("B-DEVICES", "P5-BOARD.7", "s")]))
    arm("a board that calls itself accepted over an open axis is refused, with the axis", got[0] == "refused" and "B-DEVICES" in got[1])
    arm("an accepted board with no limit declared is refused", decided("accepted", None, "accepted", lambda x: x.update(limits=[]))[0] == "refused")
    arm("a verdict over an open axis is incomplete",
        "**Verdict: `incomplete`.**" in render({**base, "status": "experimental", "open": [("B-DEVICES", "P5-BOARD.7", "s")]}))
    print(f"BOARD-GATE --self-test: {ok[0]} pass / {ok[1]} fail")
    return int(ok[1] != 0)


if __name__ == "__main__":
    if sys.argv[1:] != ["--self-test"]:
        sys.exit(__doc__)
    sys.exit(self_test("netboard-lab-v0"))
