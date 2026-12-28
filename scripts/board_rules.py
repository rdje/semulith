#!/usr/bin/env python3
"""The rules that every board keeps, and what refuses a board that breaks one (BOARD-COMPOSE.1).

  board_rules.py FILE...       judge a board's description, wherever it lies: every rule it breaks, by name and with its reason
  board_rules.py --list        the rules: what each says, where it comes from, who keeps it
  board_rules.py --check       the catalogue fits this program, and the project's own boards keep every rule
  board_rules.py --self-test   the controls: the frozen board broken in one point for each rule

`systems/board-rules-v0.sexp` is the catalogue. This program keeps the rules that a description alone can prove (`kept-by rules`), the
reader of `gen_board.py` two more, and other tools the rest. A rule that nothing keeps yet stands there as open, with the leaf that will
keep it. A board that keeps the rules can be put together; that it is right is for its gate `BOARD` to say.
"""
from __future__ import annotations

from collections import Counter
import itertools
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
CATALOGUE = "systems/board-rules-v0.sexp"
SCHEMA = "schema/board-rules.sexp"
SERIAL = ("sifive-uart", "tl16c550c")   # the kinds of device that are a serial port, a clock, an interrupt controller
LATEST = 63                             # the machine of semulith_board::assembled keeps the levels of so many steps
CLOCK, CONTROLLER = ("sifive-clint",), ("riscv-plic",)
SOURCES, CONTEXTS, PRIORITY = 1023, 15872, 32   # the most a RISC-V PLIC has (REQ-D-PLIC-SOURCES, -CONTEXTS, -MAP)
NUMBERS = ("register-spacing", "input-hz", "steps-between-looks", "starts-at-ns")   # what a part may leave to its board, but for an address
FACTS = {"tl16c550c": ("input_hz",), "virtio-blk": ("steps_between_looks",), "virtio-net": ("steps_between_looks", "ethernet_address"),
         "goldfish-rtc": ("starts_at_ns",)}
DATES = 1 << 64                         # a clock has as many nanoseconds
SPACED = ("tl16c550c",)                 # the kinds whose registers a board may put further apart
MEMORY = ("ram", "rom")
HARTS = 1                               # every contract of a processor here has one hart; MC-MULTICORE.1 changes that
GENERATORS = ("scripts/gen_board.py", "scripts/gen_platform.py")


def hexa(value: int) -> str:
    digits = f"{value:x}"
    return "0x" + "_".join([digits[:len(digits) % 4]] * bool(len(digits) % 4)
                           + [digits[i:i + 4] for i in range(len(digits) % 4, len(digits), 4)])


def twice(names) -> list[str]:
    return [name for name, count in Counter(names).items() if count > 1]


# ---------------------------------------------------------------------------- the registers of the parts

def read_registers(board: dict) -> dict:
    """For each device where its registers are (profiles/<unit>/registers.sexp), or None. A copied board's own parts come first."""
    found = {}
    for unit in {d["unit"] for d in board["devices"]}:
        paths = [folder / unit / "registers.sexp" for folder in (board["dir"].resolve().parent, ROOT / "profiles")]
        path = next((p for p in paths if p.is_file()), None)
        found[unit] = path and _registers(path)
    return {d["id"]: found[d["unit"]] for d in board["devices"]}


def _registers(path: Path) -> list[dict] | str:
    """The registers of one part, or what is wrong with their file. Whether two of them are at one place depends on the board (`crowded`)."""
    faults = Schema.validate_file(path, *Schema.load_schema(ROOT / "schema" / "registers.sexp"))
    if faults:
        return "; ".join(str(f) for f in faults)
    number = lambda form, name: int(S.field(form, name))
    registers = []
    for r in S.children(S.read_file(path)[0], "register"):
        when = S.children(r, "when")
        registers.append({
            "id": one(r, "id"), "at": number(r, "at"), "bits": number(r, "width_bits"), "access": one(r, "access"), "requirement": one(r, "requirement"),
            "widths": [int(w) for f in S.children(r, "access_bits") for w in f[1:]],
            "each": [{"of": one(e, "of"), "first": number(e, "first"), "apart": number(e, "apart"),
                      "count": int(one(e, "count")) if S.children(e, "count") else one(e, "count-of")} for e in S.children(r, "each")],
            "when": {"register": one(when[0], "register"), "bit": number(when[0], "bit"), "is": number(when[0], "is")} if when else None})
    bits = {r["id"]: r["bits"] for r in registers}
    said = [f"register '{n}' is declared twice" for n in twice(r["id"] for r in registers)]
    for r in registers:
        if r["at"] < 0 or r["bits"] < 8 or r["bits"] % 8:
            said.append(f"register '{r['id']}' has no whole bytes from its place on")
        said += [f"register '{r['id']}' takes accesses of {w} bits, which no processor makes" for w in r["widths"] if w not in (8, 16, 32, 64)]
        if (w := r["when"]) and not (0 <= w["bit"] < bits.get(w["register"], 0) and w["is"] in (0, 1)):
            said.append(f"register '{r['id']}' depends on bit {w['bit']} of '{w['register']}', which this part does not have")
    said += [f"register '{r['id']}' has an array without a room or a number" for r in registers for e in r["each"]
             if e["apart"] < 1 or (isinstance(e["count"], int) and e["count"] < 1)]
    return "; ".join(said) or registers


def crowded(registers: list[dict]) -> str | None:
    """Two registers that a program would reach at one place in one direction, both there at the same time. Every count is a number here."""
    for r in registers:
        for outer, inner in zip(r["each"], r["each"][1:]):
            if min(outer["count"], inner["count"]) > 0 and inner["count"] * inner["apart"] > outer["apart"]:
                return f"the {inner['of']}s of '{r['id']}' need {hexa(inner['count'] * inner['apart'])} bytes, and the next {outer['of']} begins after {hexa(outer['apart'])}"
    asked = sorted({(w["register"], w["bit"]) for r in registers if (w := r["when"])})
    for way in ("read", "write"):
        for bits in itertools.product((0, 1), repeat=len(asked)):
            now = dict(zip(asked, bits))
            there = [r for r in registers if way in r["access"] and (not (w := r["when"]) or now[w["register"], w["bit"]] == w["is"])]
            places = sorted((start, r["bits"] // 8, r["id"]) for r in there for start in _places(r))
            for (start, size, name), (following, _, other) in zip(places, places[1:]):
                if following < start + size:
                    return f"'{name}' and '{other}' are both at {hexa(following)} for a {way}"
    return None


def _places(register: dict) -> list[int]:
    """The first byte of each one of a register."""
    starts = [register["at"]]
    for e in register["each"]:
        starts = [start + n * e["apart"] for start in starts for n in range(e["count"])]
    return starts


def laid_out(board: dict, device: str) -> list[dict]:
    """A device's registers as this board has them: every count a number."""
    c = board["controller"]
    # of more than a controller can have (BR-CONTROLLER-SHAPE) the registers have no place
    there = counted(board["registers"][device], min(c["sources"], SOURCES) if c else 0, min(len(c["contexts"]), CONTEXTS) if c else 0)
    apart = next(d["register_spacing"] for d in board["devices"] if d["id"] == device) or 1
    return [{**r, "at": r["at"] * apart, "widths": [w for w in (8, 16, 32, 64) if w <= 8 * apart], "each": [{**e, "apart": e["apart"] * apart} for e in r["each"]]}
            for r in there] if apart > 1 else there


def counted(registers: list[dict], sources: int, contexts: int) -> list[dict]:
    has = {"harts": HARTS, "sources": sources, "source-words": sources // 32 + 1 if sources else 0, "contexts": contexts}
    return [{**r, "each": [{**e, "count": has.get(e["count"], e["count"])} for e in r["each"]]} for r in registers]


def reach(register: dict) -> int:
    """The bytes from the device's base to the end of the last one of a register, 0 if there is none."""
    counts = [e["count"] for e in register["each"]]
    return register["at"] + sum((e["count"] - 1) * e["apart"] for e in register["each"]) + register["bits"] // 8 if all(counts) else 0


# ---------------------------------------------------------------------------- the rules of a description
# Each takes the board as `gen_board.read_board` gives it and says what is wrong. A rule leaves alone what another one refuses, so a
# board with one mistake breaks one rule.

def region_name(b):
    return [f"region '{n}' is declared twice" for n in twice(r["name"] for r in b["regions"])]


def region_size(b):
    return [f"region '{r['name']}' has a zero size — a window that serves nothing" for r in b["regions"] if r["size"] <= 0]


def region_end(b):
    return [f"region '{r['name']}' runs past the end of the 64-bit address space — it would wrap (OB-ENV-ADDRESS-UNITS)"
            for r in b["regions"] if r["base"] + r["size"] > 1 << 64]


def region_apart(b):
    ordered = sorted(b["regions"], key=lambda r: r["base"])
    return [f"regions '{p['name']}' and '{n['name']}' overlap ({hexa(p['base'])}–{hexa(p['base'] + p['size'])} vs {hexa(n['base'])})"
            for p, n in zip(ordered, ordered[1:]) if n["base"] < p["base"] + p["size"]]


def ram_alone(b):
    return [f"{r['kind']} region '{r['name']}' names device '{r['device']}' — memory serves no device"
            for r in b["regions"] if r["kind"] in MEMORY and r["device"] is not None]


def window_device(b):
    known = {d["id"] for d in b["devices"]}
    windows = [r for r in b["regions"] if r["kind"] not in MEMORY]
    return ([f"mmio region '{r['name']}' names no device — an mmio window is a device's, never free-floating" for r in windows if r["device"] is None]
            + [f"mmio region '{r['name']}' names undeclared device '{r['device']}'" for r in windows if r["device"] is not None and r["device"] not in known])


def window_no_fetch(b):
    return [f"mmio region '{r['name']}' is executable — instruction fetch is served from RAM only (OB-ENV-FETCH-SUPPLY)"
            for r in b["regions"] if r["kind"] not in MEMORY and r["executable"]]


def device_name(b):
    return [f"device '{n}' is declared twice" for n in twice(d["id"] for d in b["devices"])]


def device_window(b):
    served = Counter(r["device"] for r in b["regions"] if r["kind"] not in MEMORY)
    ids = dict.fromkeys(d["id"] for d in b["devices"])
    return ([f"device '{i}' has no mmio region — a wired device the map does not reach" for i in ids if not served[i]]
            + [f"device '{i}' has {served[i]} mmio regions — its registers have one place" for i in ids if served[i] > 1])


def device_unit(b):
    return [f"device '{d['id']}' is a {d['kind']} and names the unit '{d['unit']}', which is another part"
            for d in b["devices"] if not d["unit"].startswith(f"{d['kind']}-lab-")]


def clock_owner(b):
    levels = [d["id"] for d in b["devices"] if d["interrupt"] == "machine-levels"]
    clock = [b["timers"]["device"]] if b["timers"] else []
    return [] if levels == clock else [
        f"timers names {clock or 'no device'}, and the devices that drive the hart's machine levels are {levels or 'none'}: they are the same one"]


def clock_kind(b):
    return _kind(b, b["timers"], CLOCK, "timers", "a timer block")


def clock_rate(b):
    clock = b["timers"]
    if clock and min(clock["frequency_hz"], clock["steps"]) < 1:
        return ["timers: a clock has a rate and a pace, each above zero"]
    return [f"timers: the levels reach the hart {clock['level_delay']} steps late, and the machine remembers {LATEST}"] if clock and not 0 <= clock["level_delay"] <= LATEST else []


def controller_owner(b):
    drivers = [d["id"] for d in b["devices"] if d["interrupt"] == "external-levels"]
    named = [b["controller"]["device"]] if b["controller"] else []
    return [] if drivers == named else [
        f"interrupt-controller names {named or 'no device'}, and the devices that drive the hart's external levels are {drivers or 'none'}: "
        "they are the same one"]


def controller_kind(b):
    return _kind(b, b["controller"], CONTROLLER, "interrupt-controller", "an interrupt controller")


def controller_shape(b):
    c = b["controller"]
    if not c:
        return []
    said = [] if c["sources"] >= 1 and c["priority_bits"] >= 0 else ["interrupt-controller: a controller has a source"]
    if not 0 <= c["request_delay"] < 1 << 32:
        said.append(f"interrupt-controller: no request comes {c['request_delay']} steps after a completion")
    for count, most, what in ((c["sources"], SOURCES, "sources"), (len(c["contexts"]), CONTEXTS, "contexts"), (c["priority_bits"], PRIORITY, "bits of priority")):
        said += [f"interrupt-controller: {count:,} {what}, and a PLIC has at most {most:,}"] if count > most else []
    return said


def source_number(b):
    return [f"device '{d['id']}' declares its interrupt {d['interrupt']} and {'no' if d['source'] is None else 'an'} interrupt-source: the two go together"
            for d in b["devices"] if (d["interrupt"] == "controller-source") != (d["source"] is not None)]


def source_there(b):
    c = b["controller"]
    if c and c["sources"] < 1:
        return []
    return [f"device '{d['id']}' is source {d['source']}, and the interrupt controller has {c['sources'] if c else 'none, for there is none'}"
            for d in b["devices"] if d["source"] is not None and not (c and 1 <= d["source"] <= c["sources"])]


def source_one(b):
    first, said = {}, []
    for d in b["devices"]:
        if d["source"] is not None and first.setdefault(d["source"], d["id"]) != d["id"]:
            said.append(f"devices '{first[d['source']]}' and '{d['id']}' are both source {d['source']}")
    return said


def console_wired(b):
    return [] if b["console"] in {d["id"] for d in b["devices"]} else [f"serial console names '{b['console']}', which is not a wired device"]


def console_serial(b):
    return _kind(b, {"device": b["console"]}, SERIAL, "serial console", "a serial port")


def rom_program(b):
    roms = [r for r in b["regions"] if r["kind"] == "rom"]
    said = [f"region '{r['name']}' is {r['kind']} and {'names no' if r['program'] is None else 'names a'} program: boot memory holds one, and nothing else does"
            for r in b["regions"] if (r["kind"] == "rom") != (r["program"] is not None)]
    said += [f"region '{r['name']}' is {r['kind']}, and only RAM has something else than zero after a reset" for r in b["regions"]
             if r["kind"] != "ram" and r["after_reset"] != "zero"]
    said += [f"region '{r['name']}' is not executable, and the hart begins in it" for r in roms if not r["executable"]]
    return said + ([f"the regions {', '.join(r['name'] for r in roms)} each hold a boot program, and the hart begins in one"] if len(roms) > 1 else [])


def part_facts(b):
    said = []
    for d in b["devices"]:
        given = {n for n in ("input_hz", "steps_between_looks", "starts_at_ns", "ethernet_address") if d[n] is not None}
        wanted = set(FACTS.get(d["kind"], ()))
        said += [f"device '{d['id']}' does not say its {n.replace('_', '-')}, which its part leaves to the board" for n in sorted(wanted - given)]
        said += [f"device '{d['id']}' says its {n.replace('_', '-')}, and a {d['kind']} has none" for n in sorted(given - wanted)]
        said += [f"device '{d['id']}' has a {n} of {d[n]}" for n in ("input_hz", "steps_between_looks") if d[n] is not None and d[n] < 1]
        date = d["starts_at_ns"]
        said += [f"device '{d['id']}' is switched on at {date} ns, and its time goes from 0 to 2^64 - 1"] if date is not None and not 0 <= date < DATES else []
        apart = d["register_spacing"]
        if apart is not None and (d["kind"] not in SPACED or apart not in (1, 2, 4, 8)):
            said.append(f"device '{d['id']}' has its registers {apart} bytes apart, which its part does not allow")
    return said


def part_registers(b):
    said = []
    for d in b["devices"]:
        r = b["registers"][d["id"]]
        wrong = crowded(laid_out(b, d["id"])) if isinstance(r, list) else r or f"the part '{d['unit']}' has no registers.sexp"
        said += [f"device '{d['id']}': {wrong}"] if wrong else []
    return said


def _placed(b):
    """Each device whose registers are known, with its one region. Another part's registers (BR-DEVICE-UNIT) say nothing about it."""
    windows = [r for r in b["regions"] if r["kind"] not in MEMORY]
    for d in b["devices"]:
        its = [r for r in windows if r["device"] == d["id"]]
        if isinstance(b["registers"][d["id"]], list) and len(its) == 1 and d["unit"].startswith(f"{d['kind']}-lab-"):
            yield d, its[0], laid_out(b, d["id"])


def part_window(b):
    said = []
    for d, window, registers in _placed(b):
        last = max(registers, key=reach)
        if 0 < window["size"] < reach(last):
            said.append(f"region '{window['name']}' has {hexa(window['size'])} bytes, and the registers of '{d['id']}' need {hexa(reach(last))}, "
                        f"up to {last['id']}")
    return said


def part_aligned(b):
    widest = {d["id"]: max(w for r in registers for w in r["widths"]) // 8 for d, _, registers in _placed(b)}
    return [f"region '{window['name']}' begins at {hexa(window['base'])}, which is no multiple of the {widest[d['id']]} bytes that '{d['id']}' "
            "is read by at once" for d, window, _ in _placed(b) if window["base"] % widest[d["id"]]]


def part_widths(b):
    said = []
    for d, _, registers in _placed(b):
        answers = set(d["access_widths"])
        said += [f"device '{d['id']}' answers accesses of {w} bits, and none of its registers takes one" for w in sorted(answers)
                 if not any(w in r["widths"] for r in registers)]
        lost = [r["id"] for r in registers if not answers & set(r["widths"])]
        said += [f"device '{d['id']}' answers accesses of {' and '.join(map(str, sorted(answers)))} bits, and none reaches {', '.join(lost)}"] if lost else []
    return said


def _kind(b, names, kinds, what, wanted):
    """The device that an element names is of a kind that can be that. A device that is not there is another rule's."""
    found = {d["id"]: d["kind"] for d in b["devices"]}.get(names["device"]) if names else None
    return [] if found is None or found in kinds else [f"{what} names '{names['device']}', a {found}, which is not {wanted}"]


RULES = {
    "BR-REGION-NAME": region_name, "BR-REGION-SIZE": region_size, "BR-REGION-END": region_end, "BR-REGION-APART": region_apart,
    "BR-RAM-ALONE": ram_alone, "BR-WINDOW-DEVICE": window_device, "BR-WINDOW-NO-FETCH": window_no_fetch,
    "BR-DEVICE-NAME": device_name, "BR-DEVICE-WINDOW": device_window, "BR-DEVICE-UNIT": device_unit,
    "BR-CLOCK-OWNER": clock_owner, "BR-CLOCK-KIND": clock_kind, "BR-CLOCK-RATE": clock_rate,
    "BR-CONTROLLER-OWNER": controller_owner, "BR-CONTROLLER-KIND": controller_kind, "BR-CONTROLLER-SHAPE": controller_shape,
    "BR-SOURCE-NUMBER": source_number, "BR-SOURCE-THERE": source_there, "BR-SOURCE-ONE": source_one,
    "BR-CONSOLE-WIRED": console_wired, "BR-CONSOLE-SERIAL": console_serial,
    "BR-ROM-PROGRAM": rom_program, "BR-PART-FACTS": part_facts, "BR-PART-REGISTERS": part_registers, "BR-PART-WINDOW": part_window, "BR-PART-ALIGNED": part_aligned, "BR-PART-WIDTHS": part_widths,
}


def refusals(board: dict) -> list[tuple[str, str]]:
    """Every rule that this board breaks, with what is wrong. `gen_board.check_consistency` refuses a board that has any."""
    return [(name, said) for name, rule in RULES.items() for said in rule(board)]


# ---------------------------------------------------------------------------- the catalogue

def one(form, name: str) -> str | None:
    found = S.children(form, name)
    return str(found[0][1]) if found else None


def read_catalogue(text: str | None = None) -> tuple[list, list, list[str]]:
    """The head, the rules and what is wrong with the form."""
    said = (ROOT / CATALOGUE).read_text() if text is None else text
    faults = [str(e) for e in Schema.validate_text(said, *Schema.load_schema(ROOT / SCHEMA), CATALOGUE)]
    forms = [] if faults else [f for f in S.parse(said, CATALOGUE) if isinstance(f, list) and f]
    heads = [f for f in forms if str(f[0]) == "board-rules"]
    if not faults and len(heads) != 1:
        faults = [f"{CATALOGUE}: {len(heads)} heads in one catalogue"]
    return heads[0] if heads else [], [f for f in forms if str(f[0]) == "rule"], faults


def judge_catalogue(text: str | None = None) -> list[str]:
    """What is wrong with the catalogue: its form, a rule without its proof, a rule and no program, a program and no rule."""
    _, rules, faults = read_catalogue(text)
    if faults:
        return faults
    ids = [one(r, "id") for r in rules]
    faults = [f"{i} stands twice" for i in twice(ids)]
    proof = {"rules": "control", "reader": "control", "tool": "controlled-in", "nothing": "open"}
    for rule in rules:
        name, by = one(rule, "id"), one(rule, "kept-by")
        has = [p for p in ("control", "controlled-in", "open") if S.children(rule, p)]
        if has != [proof[by]]:
            faults.append(f"{name} is kept by {by} and has {', '.join(has) or 'no proof'}: it needs ({proof[by]} …) and nothing else")
        if (by == "rules") != (name in RULES):
            faults.append(f"{name} is kept by {by}, and scripts/board_rules.py has {'a' if name in RULES else 'no'} rule of that name")
        for place in S.children(rule, "controlled-in"):
            file, control = one(place, "file"), one(place, "name")
            if not (ROOT / file).is_file() or control not in (ROOT / file).read_text():
                faults.append(f"{name}: {file} has no control \"{control}\"")
        for place in S.children(rule, "open"):
            tree, _, leaf = one(place, "owner").rpartition(".")
            path = ROOT / "docs" / "tasks" / f"{tree}.md"
            if not path.is_file() or f"- ID: `{tree}.{leaf}`" not in path.read_text():
                faults.append(f"{name}: there is no leaf {tree}.{leaf}")
    return faults + [f"scripts/board_rules.py keeps {name}, which the catalogue does not have" for name in RULES if name not in ids]


# ---------------------------------------------------------------------------- judging a board

def read(path: Path):
    """The board, or the reader's refusal as a rule's name and a text."""
    import gen_board as G   # it imports this module
    try:
        return G.read_board(path.parent), []
    except G.GenError as exc:
        name, _, said = str(exc).partition(": ")
        return None, [(name, said)] if name.startswith("BR-") else [("not a board", str(exc))]
    except S.SexpError as exc:
        return None, [("not a board", str(exc))]


def judge(path: Path) -> list[tuple[str, str]]:
    """What is wrong with one board: the reader's word, then the rules', then the generators', which need a board that keeps the rest."""
    path = path / "board.sexp" if path.is_dir() else path
    if not path.is_file():
        return [("not a board", f"{path} is not there")]
    with tempfile.TemporaryDirectory(dir=scratch()) as tmp:
        # the generators read a board from a folder of its own, and write beside it
        folder = Path(tmp) / path.resolve().parent.name
        folder.mkdir()
        shutil.copyfile(path, folder / "board.sexp")
        if (path.parent / "probes").is_dir():
            shutil.copytree(path.parent / "probes", folder / "probes")
        board, said = read(folder / "board.sexp")
        said = said or refusals(board)
        for tool in () if said else GENERATORS:
            run = subprocess.run([sys.executable, "-B", str(ROOT / tool), "--board-dir", str(folder)], cwd=ROOT, capture_output=True, text=True)
            if run.returncode:
                return [(tool, (run.stderr.strip() or run.stdout.strip() or "no word").splitlines()[-1].removeprefix("REFUSED: "))]
    return said


def scratch() -> Path:
    place = ROOT / "target" / "tmp"
    place.mkdir(parents=True, exist_ok=True)
    return place


def report(path: Path) -> int:
    reasons = {one(r, "id"): (one(r, "reason"), one(r, "source")) for r in read_catalogue()[1]}
    said = judge(path)
    for name, what in said:
        why, source = reasons.get(name, (None, None))
        print(f"{path}: {name}: {what}" + (f"\n    {why} ({source})" if why else ""))
    if not said:
        print(f"{path}: ok, it keeps the {len(RULES)} rules of a description, and both generators accept it")
    return int(bool(said))


def listed() -> int:
    for rule in read_catalogue()[1]:
        by = one(rule, "kept-by")
        where = S.children(rule, "open")
        print(f"{one(rule, 'id')} ({one(rule, 'of')}; {'open, ' + one(where[0], 'owner') if where else 'kept by ' + by}): {one(rule, 'statement')}")
    return 0


def judge_parts(units: Path) -> list[str]:
    """What is wrong with the parts' registers, on a board or not: the file, their places, and the requirements that they name."""
    faults = []
    for path in sorted(units.glob("*/registers.sexp")):
        registers = _registers(path)
        if isinstance(registers, str):
            faults.append(f"{path.parent.name}: {registers}")
            continue
        wrong = crowded(counted(registers, sources=40, contexts=2))
        faults += [f"{path.parent.name}: {wrong}"] if wrong else []
        records = path.parent / "requirements.sexp"
        known = set(re.findall(r'\(requirement \(id "([^"]+)"\)', records.read_text() if records.is_file() else ""))
        faults += [f"{path.parent.name}: register '{r['id']}' names {r['requirement']}, which is no requirement of that unit"
                   for r in registers if r["requirement"] not in known]
    return faults


def check() -> int:
    faults = judge_catalogue() + judge_parts(ROOT / "profiles")
    boards = sorted((ROOT / "profiles").glob("*/board.sexp"))
    for path in boards:
        board, said = read(path)
        faults += [f"{path.parent.name}: {name}: {what}" for name, what in said or refusals(board)]
    for fault in faults:
        print(f"board_rules: {fault}", file=sys.stderr)
    rules = read_catalogue()[1]
    waiting = sum(one(r, "kept-by") == "nothing" for r in rules)
    print(f"board_rules: {'FAIL' if faults else 'ok'}, {len(rules)} rules, {waiting} of them open; {len(boards)} boards")
    return int(bool(faults))


# ---------------------------------------------------------------------------- the controls

def self_test() -> int:
    import gen_board as G   # it imports this module
    head, rules, faults = read_catalogue()
    if faults:
        print("\n".join(faults), file=sys.stderr)
        return 1
    failed, passed = [], 0

    def arm(what: str, good: bool, saw="") -> None:
        nonlocal passed
        passed += good
        if not good:
            failed.append(f"  MISS {what}: {saw}")

    frozen = (ROOT / one(head, "board")).read_text()
    with tempfile.TemporaryDirectory(dir=scratch()) as tmp:
        shutil.copytree((ROOT / one(head, "board")).parent, tmp, dirs_exist_ok=True)
        place = Path(tmp) / "board" / "board.sexp"
        place.parent.mkdir()

        def broken(text: str) -> list[tuple[str, str]]:
            place.write_text(text)
            board, said = read(place)
            return said or refusals(board)

        arm("the frozen board keeps every rule", not (said := broken(frozen)), said)
        for rule in rules:
            name = one(rule, "id")
            for control in S.children(rule, "control"):
                text, lost = frozen, []
                for change in S.children(control, "change"):
                    old, new = one(change, "from"), one(change, "to")
                    lost += [old] if text.count(old) != 1 else []
                    text = text.replace(old, new)
                said = [] if lost else broken(text)
                arm(f"{name} alone refuses its broken board", {n for n, _ in said} == {name}, f"the text stands not once: {lost}" if lost else said)
        many = frozen.replace('(context "hart 0 in machine mode")', '(context "hart 0 in machine mode") ' * 15872)   # and the other one
        clint, serial = "sifive-clint-lab-v0", "tl16c550c-lab-v0"
        for what, unit, old, new, wanted in (
                ("a part without its registers", clint, "", None, "has no registers.sexp"),
                ("a part whose registers do not fit the schema", clint, "(access read-write)", "(access sometimes)", "registers.sexp"),
                ("a register twice", clint, '(id "mtime")', '(id "msip")', "is declared twice"),
                ("a register of twelve bits", clint, "(width_bits 32)", "(width_bits 12)", "no whole bytes"),
                ("an access of 24 bits", clint, "(access_bits 32)", "(access_bits 24)", "accesses of 24 bits"),
                ("a condition on a register that is not there", serial, '(register "lcr")', '(register "nobody")', "depends on bit 7 of 'nobody'"),
                ("a condition on a bit that is not there", serial, "(bit 7)", "(bit 8)", "depends on bit 8 of 'lcr'"),
                ("an array without room", clint, "(apart 0x4)", "(apart 0x0)", "without a room"),
                ("two registers at one place", clint, "(at 0xbff8)", "(at 0x4004)", "'mtimecmp' and 'mtime' are both at 0x4004 for a read"),
                ("two registers at one place for a write alone", serial, '(id "thr") (at 0x0)', '(id "thr") (at 0x3)', "are both at 0x3 for a write"),
                ("two registers at one place under one condition", serial, '(id "dll") (at 0x0) (width_bits 8) (access_bits 8) (access read-write) (when (register "lcr") (bit 7) (is 1))',
                 '(id "dll") (at 0x0) (width_bits 8) (access_bits 8) (access read-write) (when (register "lcr") (bit 7) (is 0))', "are both at 0x0 for a read"),
                ("a register at the place of an array's second one", "riscv-plic-lab-v0", '(id "pending") (at 0x1000)', '(id "pending") (at 0x8)', "are both at 0x8 for a read"),
                ("arrays that run into each other", "riscv-plic-lab-v0", '(of "context") (first 0) (apart 0x80)', '(of "context") (first 0) (apart 0x2)', "and the next context begins after 0x2")):
            file = place.parent.parent / unit / "registers.sexp"
            kept = file.read_text()
            file.unlink() if new is None else file.write_text(kept.replace(old, new, 1))
            # a part that is not beside the board is looked for among the project's, so this one gets a name that nobody has
            said = broken(frozen.replace(unit, unit.replace("-v0", "-v99")) if new is None else frozen)
            arm(what, old in kept and [n for n, _ in said] == ["BR-PART-REGISTERS"] and wanted in said[0][1], said)
            file.write_text(kept)
        folder = Path(tmp) / "units"
        shutil.copytree(place.parent.parent / clint, folder / clint)
        records = folder / clint / "requirements.sexp"
        for what, text, count in (("a part whose registers have their requirement", '(requirement (id "REQ-D-CLINT-MAP"))', 0), ("a part whose registers have none", "", 3)):
            records.write_text(text)
            arm(what, len(said := judge_parts(folder)) == count and all("REQ-D-CLINT-MAP" in f for f in said), said)
        file = folder / clint / "registers.sexp"
        file.write_text(file.read_text().replace('(id "mtime")', '(id "msip")'))
        arm("a wrong file of a part that no board has", len(said := judge_parts(folder)) == 1 and "is declared twice" in said[0], said)
        arm("one context too many", "BR-CONTROLLER-SHAPE" in [n for n, _ in broken(many)])
        broken(frozen.replace("(size \"0x100\")", "(size \"0x0\")"))
        try:
            G.check_consistency(G.read_board(place.parent))
            arm("the generator refuses a board that breaks a rule", False, "accepted")
        except G.GenError as exc:
            arm("the generator refuses a board that breaks a rule", str(exc).startswith("BR-REGION-SIZE: "), exc)
        broken(frozen)   # its processor is pinned by a digest that no dossier has
        arm("what a generator refuses is said", judge(place)[:1] and judge(place)[0][0] in GENERATORS)
    text = (ROOT / CATALOGUE).read_text()
    first = one(rules[0], "id")
    controlled = next(one(S.children(r, "controlled-in")[0], "name") for r in rules if S.children(r, "controlled-in"))
    owner = next(one(S.children(r, "open")[0], "owner") for r in rules if S.children(r, "open"))
    for what, old, new, wanted in (
            ("a rule that no program keeps", f'(id "{first}")', '(id "BR-NOBODY")', "no rule of that name"),
            ("a program's rule that is not in the catalogue", f'(id "{first}")', '(id "BR-NOBODY")', f"keeps {first}, which the catalogue does not have"),
            ("a rule twice", f'(id "{one(rules[1], "id")}")', f'(id "{first}")', "stands twice"),
            ("a rule called kept without its proof", "(kept-by nothing)", "(kept-by tool)", "needs (controlled-in …) and nothing else"),
            ("a control that its file does not have", controlled, "RED nobody wrote this", "has no control"),
            ("an open rule whose leaf is not there", f'(owner "{owner}")', f'(owner "{owner.rpartition(".")[0]}.99")', "there is no leaf"),
            ("a rule without a reason", "(reason ", "(comment ", "reason")):
        said = judge_catalogue(text.replace(old, new, 1))
        arm(what, old in text and any(wanted in s for s in said), said)
    arm("a file that is no board", judge(ROOT / SCHEMA)[0][0] == "not a board")
    arm("a file that is not there", "is not there" in judge(ROOT / "none")[0][1])
    print("\n".join(failed), file=sys.stderr) if failed else None
    print(f"BOARD-RULES --self-test: {passed} pass / {len(failed)} fail")
    return int(bool(failed))


def main(argv: list[str]) -> int:
    modes = {"--list": listed, "--check": check, "--self-test": self_test}
    if len(argv) == 1 and argv[0] in modes:
        return modes[argv[0]]()
    if not argv or any(a.startswith("-") for a in argv):
        print("usage: board_rules.py FILE... | --list | --check | --self-test", file=sys.stderr)
        return 2
    return max([report(Path(a)) for a in argv])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
