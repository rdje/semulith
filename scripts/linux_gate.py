#!/usr/bin/env python3
"""The `LINUX` gate's report over one software system (P6-LINUX.8), generated from pinned inputs.

ROADMAP.md, P6: "reproducible cold boot reaches userspace `init` and a console shell, runs a guest program, exercises timer-driven scheduling, and completes a
documented shutdown or reboot path. A kernel banner alone is insufficient." Eight axes, each measured from files and never asserted:

  L-PINNED      every download, the finished image and every authored file is named by SHA-256, and the document agrees with its board
  L-BOOT        a recorded run of this very system on this very machine, made by a commit of this history, started the same way every time and reached `init` and a shell
  L-PROGRAM     a program that is not part of the system was written and run in the shell
  L-SCHEDULING  the timer took the processor from a program and another one went on, as often as the document asks; the processor counted it, not the kernel
  L-END         the machine powered off, and started again where the document says so
  L-CONTRACTS   the kernel was entered as its documentation asks, and the firmware answered as its specification says
  L-FAILURES    each failure the boot showed has an owner outside the boot, and a place that holds the fact
  L-BOARD       the board below it passes its own gate

The verdict is `passed` only while all eight are green. The recorded run is stale as soon as the machine's code moves: then L-BOOT opens until the run is made again.

  scripts/gate_report.py <system> --gate LINUX [--stdout]     write the report, or print it
  scripts/linux_gate.py --self-test                           the controls, each a damaged copy of what the axes read
"""
from __future__ import annotations

import copy
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import linux_system as L  # noqa: E402
import sexp as S  # noqa: E402

ROOT = L.ROOT
REQUIRED = {
    "L-PINNED": "Firmware, kernel, hardware description, root archive and first program are pinned by hash",
    "L-BOOT": "A reproducible cold boot reaches `init` and a console shell",
    "L-PROGRAM": "It runs a guest program",
    "L-SCHEDULING": "It exercises timer-driven scheduling",
    "L-END": "It completes a documented shutdown or reboot path",
    "L-CONTRACTS": "The kernel's entry state and the firmware's services are as documented",
    "L-FAILURES": "Each failure found at the boot has an owner below it",
    "L-BOARD": "The board it runs on passes its own gate",
}
AXES = tuple(REQUIRED)
WAIT = ("L-PROGRAM", "L-SCHEDULING", "L-END", "L-CONTRACTS")  # what the recorded run shows, beside its own axis
STEPS = {"L-BOOT": ("init", "shell"), "L-PROGRAM": ("guest-program",), "L-SCHEDULING": ("scheduling",), "L-END": ("shutdown", "reboot")}


def read(name: str) -> dict:
    """Everything the axes are judged on. The controls damage a copy of this and judge again."""
    system = L.read(name)
    path = system["folder"] / "linux-gate.sexp"
    faults = [str(error) for error in Schema.validate_file(path, *Schema.load_schema(ROOT / "schema" / "linux-gate.sexp"))]
    if faults:
        raise SystemExit("linux_gate: " + "; ".join(faults))
    trees = [f for f in S.read_file(path) if isinstance(f, list) and f]
    named = lambda head: [f for f in trees if str(f[0]) == head]  # noqa: E731
    if str(L.one(named("linux-gate")[0], "system")) != name:
        raise SystemExit(f"linux_gate: {path.relative_to(ROOT)} speaks of another system")
    run = L.last_run(system) if (system["folder"] / "run.sexp").is_file() else None
    here = run is not None and subprocess.run(["git", "merge-base", "--is-ancestor", run["commit"], "HEAD"], cwd=ROOT, capture_output=True, check=False).returncode == 0
    import board_gate as B  # only here: it reads gate_report, which reads this module for this gate
    verdict = re.search(r"^\*\*Verdict: `(\w+)`", B.render(B.read(system["board"])), re.M)
    return dict(system=name, board=system["board"], title=[f"{d['url'].rsplit('/', 1)[1]}" for d in system["downloads"].values()],
                faults=[f for f in L.check() if f.startswith(f"{name}: ")], digests=[d["sha256"] for d in system["downloads"].values()] + [system["image"]],
                lines=system["lines"], restarts=system["restarts"], shared=system["shared"], status=system["status"],
                findings=[(f["id"], bool(f["amended"]), len(f["lines"])) for f in system["findings"]],
                run=run, landed=here, machine=L.machine(), board_verdict=verdict[1] if verdict else "unreadable",
                shown=[(str(L.one(f, "step")), str(L.one(f, "line")), str(L.one(f, "statement"))) for f in named("shown")],
                limits=[str(L.one(f, "statement")) for f in named("limit")],
                open=[(str(L.one(f, "axis")), str(L.one(f, "owner")), str(L.one(f, "statement"))) for f in named("open")])


def judge(x: dict) -> dict[str, tuple[str, bool]]:
    """Each axis: what was measured, and whether it is green."""
    unheld = [line for _, line, _ in x["shown"] if line not in x["lines"]]
    if unheld:
        raise SystemExit(f"linux_gate: {x['system']}: the document does not expect {unheld[0]!r}, so no run is held to it")
    if {axis for axis, _, _ in x["open"]} - set(AXES):
        raise SystemExit("linux_gate: an open item names an unknown axis")
    shown = {step for step, _, _ in x["shown"]}
    lacks = lambda axis: [step for step in STEPS[axis] if step not in shown]  # noqa: E731
    more = lambda axis: "" if not lacks(axis) else f"; no line shows {' or '.join(lacks(axis))}"  # noqa: E731
    run, axes = x["run"], {}
    ran = run["outcome"] if run else None

    pinned = [d for d in x["digests"] if re.fullmatch(r"[0-9a-f]{64}", d)]
    axes["L-PINNED"] = (f"{len(pinned) - 1} downloads and the image by SHA-256, the authored files by the recorded run" if not x["faults"] else "; ".join(x["faults"]),
                        not x["faults"] and len(pinned) == len(x["digests"]) == 4)

    same = run is not None and run["inputs"].get("machine") == x["machine"]
    axes["L-BOOT"] = ("no recorded run" if not run else
                      f"{ran['runs']} runs by commit `{run['commit'][:8]}` on {run['date']}, the same console ({ran['console_bytes']:,} bytes, SHA-256 `{ran['console_sha256'][:16]}…`) after the same "
                      f"{ran['steps']:,} steps" + ("" if x["landed"] else "; the commit is not in this history") + ("" if same else "; the machine's code has moved since, so the run must be made again")
                      + more("L-BOOT"),
                      bool(run) and ran["runs"] >= 2 and x["landed"] and same and not lacks("L-BOOT"))
    green = axes["L-BOOT"][1]
    shows = lambda axis: "; ".join(f"`{line}`" for step, line, _ in x["shown"] if step in STEPS[axis]) or "nothing"  # noqa: E731
    without = "" if green else "; no run that stands"
    axes["L-PROGRAM"] = (f"the console shows {shows('L-PROGRAM')}" + without, green and not lacks("L-PROGRAM"))
    axes["L-SCHEDULING"] = ((f"the timer took the processor from a program {ran['taken']:,} times, and another went on {ran['shared']:,} times; the document asks for {x['shared']:,}" if run else "not counted")
                            + more("L-SCHEDULING") + without, green and ran["shared"] >= x["shared"] > 0 and not lacks("L-SCHEDULING"))
    axes["L-END"] = ((f"the machine started {ran['starts']} times and ended with status {x['status']}" if run else "no end recorded") + f"; the console shows {shows('L-END')}" + more("L-END") + without,
                     green and ran["starts"] == 1 + x["restarts"] and x["status"] == 0 and not lacks("L-END"))
    held = run["judged"] if run else []
    axes["L-CONTRACTS"] = ("; ".join(f"`{d['contract']}`: {d['hold']} of {d['statements']}" for d in held) + without if held else "not judged",
                           green and [d["contract"] for d in held] == list(L.JUDGES) and all(d["hold"] == d["statements"] > 0 for d in held))
    amended = sum(a for _, a, _ in x["findings"])
    axes["L-FAILURES"] = (f"{len(x['findings'])} findings, each with one owner: {amended} changed a file below the system, {len(x['findings']) - amended} are right about this machine; "
                          f"they account for {sum(n for _, _, n in x['findings'])} lines of the kernel, and a run with another complaint is refused", bool(x["findings"]) and not x["faults"])
    axes["L-BOARD"] = (f"`{x['board']}`'s gate reads `{x['board_verdict']}`", x["board_verdict"] == "passed")
    for axis, _, _ in x["open"]:
        axes[axis] = (axes[axis][0] + "; declared open", False)
    return axes


def owned(x: dict, axis: str, booted: bool) -> list[tuple[str, str]]:
    """Who owns an open axis. What is read from the run waits for the run, and for whoever owns that."""
    items = [(owner, statement) for a, owner, statement in x["open"] if a == axis]
    if not items and not booted and axis in WAIT:
        items = [(owner, "It is read from the run, and waits for `L-BOOT`.") for a, owner, _ in x["open"] if a == "L-BOOT"]
    return items or [("**unowned**", "no open item is declared for this axis")]


def render(x: dict) -> str:
    axes = judge(x)
    incomplete = [axis for axis in AXES if not axes[axis][1]]
    out: list[str] = []
    A = out.append
    A(f"# Gate `LINUX` report — `{x['system']}` on `{x['board']}`")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Written by `scripts/gate_report.py <system> --gate LINUX` in `make generated`; the")
    A("     `GATE-REPORT` doctrine fails the commit if this file and its inputs disagree. Edit the INPUTS. -->")
    A("")
    A(f"**Verdict: `{'incomplete' if incomplete else 'passed'}`.**" + (f" Open axes ({len(incomplete)} of {len(AXES)}): {', '.join(f'`{a}`' for a in incomplete)}." if incomplete else ""))
    A("")
    A("**This report does not prove the processor.** Linux is a demanding program that works here. It shows that the parts fit and that work gets done; it says nothing of an")
    A("instruction or a state that the boot never reached. The processor's claims rest on its own gate, before and after this one.")
    A("")
    A("## The gate, per axis")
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
            for owner, statement in owned(x, axis, axes["L-BOOT"][1]):
                A(f"| `{axis}` | {owner if owner.startswith('*') else f'`{owner}`'} | {statement} |")
    else:
        A("Nothing.")
    A("")
    A("## What the console shows of each step")
    A("")
    A("| Step | Line | What it shows |")
    A("| --- | --- | --- |")
    for step, line, statement in x["shown"]:
        A(f"| {step} | `{line}` | {statement} |")
    A("")
    A("## What was run")
    A("")
    A(f"- the downloads: {', '.join(f'`{t}`' for t in x['title'])} (`systems/{x['system']}/system.sexp` has their addresses, licences and hashes)")
    if x["run"]:
        A(f"- the machine that ran it: {x['run']['host']}, {x['run']['compiler']}")
    A(f"- `python3 scripts/linux_system.py --record {x['system']}` makes the recorded run again, from a commit with nothing changed")
    A("")
    A("## What this report does not say")
    A("")
    for limit in x["limits"]:
        A(f"- {limit}")
    return "\n".join(out) + "\n"


def self_test() -> int:
    passed, missed = 0, []

    def arm(name: str, ok: bool) -> None:
        nonlocal passed
        passed += ok
        if not ok:
            missed.append(name)

    machine = "a" * 64
    whole = dict(system="s0", board="b0", title=["a", "b", "c"], faults=[], digests=["1" * 64, "2" * 64, "3" * 64, "4" * 64], lines=["init runs", "shell runs", "it ran", "both ran", "off", "again"],
                 restarts=1, shared=10, status=0, findings=[("BF-A", False, 2), ("BF-B", True, 0)], landed=True, machine=machine, board_verdict="passed", limits=["l"], open=[],
                 shown=[("init", "init runs", "s"), ("shell", "shell runs", "s"), ("guest-program", "it ran", "s"), ("scheduling", "both ran", "s"), ("shutdown", "off", "s"), ("reboot", "again", "s")],
                 run=dict(system="s0", date="2026-12-24", commit="b" * 40, host="h", compiler="c", inputs={"machine": machine},
                          judged=[dict(contract=c, sha256="5" * 64, statements=6, hold=6) for c in L.JUDGES],
                          outcome=dict(runs=2, console_bytes=9, console_sha256="6" * 64, steps=7, starts=2, taken=30, shared=20)))
    needs_a_run = ["L-BOOT", *WAIT]

    def opens(name: str, axes: list[str], change) -> None:
        x = copy.deepcopy(whole)
        change(x)
        got = [axis for axis, (_, green) in judge(x).items() if not green]
        arm(f"{name}: wanted {', '.join(axes) or 'none'} open, got {', '.join(got) or 'none'}", got == axes and ("**Verdict: `passed`.**" in render(x)) == (not axes))

    opens("a whole system", [], lambda x: None)
    opens("a document with a fault", ["L-PINNED", "L-FAILURES"], lambda x: x.update(faults=["s0: f"]))
    opens("a download without its hash", ["L-PINNED"], lambda x: x["digests"].__setitem__(0, ""))
    opens("no recorded run", needs_a_run, lambda x: x.update(run=None))
    opens("a single run", needs_a_run, lambda x: x["run"]["outcome"].update(runs=1))
    opens("a run by a commit that never landed", needs_a_run, lambda x: x.update(landed=False))
    opens("a machine whose code moved after the run", needs_a_run, lambda x: x.update(machine="f" * 64))
    opens("no line that shows a shell", needs_a_run, lambda x: x["shown"].pop(1))
    opens("no guest program", ["L-PROGRAM"], lambda x: x["shown"].pop(2))
    opens("a processor shared too seldom", ["L-SCHEDULING"], lambda x: x["run"]["outcome"].update(shared=9))
    opens("a document that asks for no sharing", ["L-SCHEDULING"], lambda x: x.update(shared=0))
    opens("no line of two programs", ["L-SCHEDULING"], lambda x: x["shown"].pop(3))
    opens("a machine that did not start again", ["L-END"], lambda x: x["run"]["outcome"].update(starts=1))
    opens("no line of a power off", ["L-END"], lambda x: x["shown"].pop(4))
    opens("an entry requirement that failed", ["L-CONTRACTS"], lambda x: x["run"]["judged"][0].update(hold=5))
    opens("a firmware nobody judged", ["L-CONTRACTS"], lambda x: x["run"]["judged"].pop())
    opens("a boot whose failures nobody wrote down", ["L-FAILURES"], lambda x: x.update(findings=[]))
    opens("a board whose gate is open", ["L-BOARD"], lambda x: x.update(board_verdict="incomplete"))
    for axis in AXES:
        opens(f"an open item for {axis}", [axis], lambda x, axis=axis: x.update(open=[(axis, "P6-LINUX.1", "s")]))

    x = copy.deepcopy(whole)
    x["shown"].append(("init", "a line nobody expects", "s"))
    try:
        judge(x)
        arm("a line that the document does not expect is refused", False)
    except SystemExit as refused:
        arm("a line that the document does not expect is refused", "no run is held to it" in str(refused))
    arm("the report says that it does not prove the processor, passed or not", all("does not prove the processor" in render({**whole, "run": r}) for r in (whole["run"], None)))
    arm("an open axis names its owner", "| `L-BOARD` | `P5-BOARD.20` | later |" in render({**whole, "open": [("L-BOARD", "P5-BOARD.20", "later")]}))
    waits = render({**whole, "run": None, "open": [("L-BOOT", "P6-LINUX.1", "next")]})
    arm("what waits for the run names the run's owner", waits.count("| `P6-LINUX.1` | It is read from the run") == len(WAIT) and "**unowned**" not in waits)
    arm("an open axis without an owner says so", "| `L-BOARD` | **unowned** |" in render({**whole, "board_verdict": "incomplete"}))
    for name in missed:
        print(f"LINUX-GATE self-test MISS: {name}")
    print(f"LINUX-GATE --self-test: {passed} pass / {len(missed)} fail")
    return 1 if missed else 0


if __name__ == "__main__":
    if sys.argv[1:] != ["--self-test"]:
        raise SystemExit("usage: linux_gate.py --self-test; scripts/gate_report.py <system> --gate LINUX writes the report")
    sys.exit(self_test())
