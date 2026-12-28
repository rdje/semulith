#!/usr/bin/env python3
"""The `BOARD` gate's report over one board (P5-BOARD.7), generated from pinned inputs.

ROADMAP.md, P5: "devices and composition pass their applicable gates; small firmware probes pass; no silently incompatible
CPU/environment assumption remains". Five axes, each measured from files and never asserted:

  B-PROCESSOR    the unit `board.sexp` pins (version, dossier digest) is the one here, and its own gate reads `passed`
  B-DEVICES      every requirement of every device unit is implemented or not applicable, and every check its obligations
                 declare is realized by the registry `board-gate.sexp` names for it
  B-COMPOSITION  `board_verdict.py` accepts the composition, and a test runs the laboratory's programs on the board
  B-FIRMWARE     each firmware probe has its program and its record, some probe reaches each device, a test runs them all
                 and a test gives planted faults to their owner. `probes-of` names another board whose probes run here too:
                 the judge has to take them, and they reach what is the same unit in the same region on both boards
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


def regions(definition) -> dict[str, tuple]:
    """Each device of a board: its unit, and where it stands."""
    units = {str(S.field(d, "id")): str(S.field(d, "unit")) for d in S.children(definition, "device")}
    space = S.children(definition, "memory-map")[0]
    return {str(S.field(r, "device")): (units[str(S.field(r, "device"))], str(S.field(r, "name")), *(int(str(S.field(r, k)), 0) for k in ("base", "size")))
            for r in S.children(space, "region") if S.children(r, "device")}


def records(d: Path) -> dict[str, dict]:
    """Each firmware probe that a board's dossier has: its program, and the regions that it uses."""
    forms = {record.name: S.read_file(record)[0] for record in sorted((d / "probes").glob("*.probe.sexp"))}
    return {name: {"program": str(S.field(form, "program")), "regions": {str(S.field(a, "region")) for a in S.children(form, "access")}} for name, form in forms.items()}


def same(used: set[str], here: dict[str, tuple], there: dict[str, tuple]) -> set[str]:
    """Of the devices that another board's probes use, those that are the same unit in the same region here."""
    return {name for name in used if name in here and here[name] == there.get(name)}


def takes(judge: str, other: str) -> bool:
    """Whether the text of a board's judge says that it runs the probes of `other`."""
    return f"shared: {other.replace('-', '_')}::SUBJECT.probes," in judge


def taken(board: str, manifest: Path, tracked: set[str], definition) -> dict[str, dict]:
    """The boards whose probes run here too: how many they are, whether the judge takes them, and which devices they reach that are the same here."""
    found, here = {}, regions(definition)
    for other in (G._one(f, "board") for f in G._forms(manifest, "probes-of")):
        d = ROOT / "profiles" / other
        judge = f"crates/semulith-board/src/probe/{board.replace('-', '_')}.rs"
        there = regions(S.read_file(d / "board.sexp")[0])
        used = set().union(*(probe["regions"] for probe in records(d).values()), set())
        found[other] = {"probes": len(records(d)), "judged": judge in tracked and takes((ROOT / judge).read_text(), other),
                        "reached": same(used, here, there)}
    return found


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
    return {
        "board": board, "version": str(S.field(definition, "version")), "status": str(S.field(definition, "status")),
        "digest": G.dossier_digest(d),
        "processor": {"unit": unit, "pinned": (str(S.field(processor, "version")), str(S.field(processor, "dossier-sha256"))),
                      "here": (G.release_identity(ROOT / "profiles" / unit, unit)["version"], G.dossier_digest(ROOT / "profiles" / unit)),
                      "gate": gate[1] if gate else "unreadable"},
        "composition": composition, "devices": devices, "probes": records(d), "taken": taken(board, manifest, tracked, definition),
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
    reached = set().union(*(probe["regions"] for probe in x["probes"].values()), *(other["reached"] for other in x["taken"].values() if other["judged"]))
    also = "".join(f"; and the {other['probes']} of `{name}`" + ("" if other["judged"] else ", which this board's judge does not take") for name, other in x["taken"].items())
    unreached = [name for name in x["devices"] if name not in reached]
    unpaired = sorted(programs ^ x["programs"])
    axes["B-FIRMWARE"] = (f"{len(x['probes'])} probes" + (f"; a program or its record is missing: {named(unpaired)}" if unpaired else ", each a program and its record") + also
                          + (f"; no probe reaches {named(unreached)}" if unreached else "; every device reached") + lacks("B-FIRMWARE"),
                          bool(x["probes"]) and not unpaired and not unreached and not missing("B-FIRMWARE") and all(other["judged"] for other in x["taken"].values()))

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
        x["evidence"], x["taken"] = [e for e in x["evidence"] if e[1] != "decision"], {}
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

    def with_others(judged: bool, reached: set[str]):
        """The first device is left to another board's probes."""
        def change(x: dict) -> None:
            for probe in x["probes"].values():
                probe["regions"].discard(first)
            x["taken"] = {"b1": {"probes": 2, "judged": judged, "reached": reached}}
        return change

    got = state(lambda x: [whole(x), with_others(True, {first})(x)])
    arm("a device that another board's probe reaches", all(got[a] for a in others))
    damaged("another board's probes that the judge does not take", "B-FIRMWARE", with_others(False, {first}))
    damaged("another board's probes that reach a device which is not the same here", "B-FIRMWARE", with_others(True, set()))

    def firmware(judged: bool, left: bool) -> tuple[str, bool]:
        """The axis when another board's probes reach the first device, and this board's own do too unless it is `left` to them."""
        x = copy.deepcopy({k: v for k, v in base.items() if k not in ("tracked", "evidence")}) | {k: base[k] for k in ("tracked", "evidence")}
        whole(x)
        if left:
            with_others(judged, {first})(x)
        else:
            x["taken"] = {"b1": {"probes": 2, "judged": judged, "reached": {first}}}
        return judge(x)[0]["B-FIRMWARE"]

    arm("probes that the judge does not take leave the axis open, though they are not needed", firmware(True, False)[1] and not firmware(False, False)[1])
    arm("and the report says that it does not take them", "does not take" in firmware(False, False)[0] and "does not take" not in firmware(True, False)[0])
    arm("a device that only such probes reach is named", f"`{first}`" in firmware(False, True)[0] and f"`{first}`" not in firmware(True, True)[0])
    one, two = ("u", "r", 0, 16), ("u", "r", 16, 16)
    arm("a device counts if a probe uses it and it is the same on both boards", same({"a", "b", "d"}, {"a": one, "b": one, "c": one}, {"a": one, "b": two, "c": one, "d": one}) == {"a"})
    said = "    shared: virtboard_lab_v0::SUBJECT.probes,"
    arm("a judge says whose probes it takes", takes(said, "virtboard-lab-v0") and not takes(said, "netboard-lab-v0") and not takes("    probes: &PROBES,", "virtboard-lab-v0"))
    here = regions(S.read_file(ROOT / "profiles" / "computer-lab-v0" / "board.sexp")[0])
    tracked = G._tracked()

    def of(definition: str) -> dict:
        return taken("computer-lab-v0", ROOT / "profiles/computer-lab-v0/board-gate.sexp", tracked, S.parse(definition)[0])["virtboard-lab-v0"]

    text = (ROOT / "profiles" / "computer-lab-v0" / "board.sexp").read_text()
    shared = of(text)
    arm("the third board takes the second board's five probes", shared == {"probes": 5, "judged": True, "reached": {"uart0", "clint0", "test0"}} and set(here) > shared["reached"])
    moved = re.sub(r'(\(name "clint0"\)\s+\(base )"[^"]+"', r'\1"0x300_0000"', text)
    arm("a device at another address is not reached by them", moved != text and of(moved)["reached"] == {"uart0", "test0"})
    other = text.replace('(unit "sifive-test-lab-v0")', '(unit "sifive-test-lab-v1")')
    arm("nor is another unit at the same address", other != text and of(other)["reached"] == {"uart0", "clint0"})
    arm("a judge that is there and does not say so takes nothing", not taken("virtboard-lab-v0", ROOT / "profiles/computer-lab-v0/board-gate.sexp", tracked, S.parse(text)[0])["virtboard-lab-v0"]["judged"])
    arm("a judge that is not there takes nothing", not taken("computer-lab-v0", ROOT / "profiles/computer-lab-v0/board-gate.sexp", set(), S.parse(text)[0])["virtboard-lab-v0"]["judged"])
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
