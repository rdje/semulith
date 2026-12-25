#!/usr/bin/env python3
"""Generate a board's maps, wiring and hardware description from its canonical definition.

`P5-BOARD.3` — OWN-05: a board definition composes exact processor/device versions and
GENERATES consistent maps and wiring; nothing downstream of `profiles/<board>/board.sexp`
is handwritten. Boards are discovered BY DECLARATION — any `profiles/*/board.sexp` — never
from a hardcoded id (the `unit_shape` idiom). Per board, from board.sexp alone, this
generator emits eight artifacts into the board's own directory:

  composition.sexp            the manifest — the part list derived from the processor +
                              device unit pins, never a handwritten duplicate of them
  requirements.sexp           \
  contract-obligations.sexp    |  the composed catalogues, materialized by
  sources.sexp                 |  compose_units.compose_resolved — the ONE code path the
  encoding.sexp               /   composition verdicts consume, imported, never re-implemented
  hardware.sexp               the hardware description (schema hardware.sexp): every region
                              resolved with its computed end; the wiring — device ↔ region ↔
                              access-widths ↔ interrupt-state ↔ backend; the console; the
                              reset; the declared absences with their satisfies edges; the
                              composition dispositions (board decisions carrying `answers`,
                              P5-BOARD.4) mirrored for the model route
  map.md                      the human-readable generated map (the DOSSIER links to it, the
                              unit book includes it — one owner, two readers)
  map.rs                      the same regions as Rust constants, which `crates/semulith-board`
                              decodes an address with (P5-BOARD.5 b)
  probes.rs                   the board's firmware probes, assembled, with what each must see
                              (`gen_probes.py`, P5-BOARD.5 d); only for a board with probes/

The generator REFUSES, by name, rather than emitting a map with a hole: an unreadable or
schema-invalid board.sexp, a duplicate region name, an overlap between regions, an mmio
region naming no device or an undeclared one, a device no region serves, a ram region
naming a device, an executable mmio region (the fetch discipline — OB-ENV-FETCH-SUPPLY),
a zero-sized region, a serial console that is not a wired device, a part unit id with no
unit directory, a composed catalogue its own schema refuses (`compose_units`, GEN-UNTRACK.6). Measured scope note (P5-BOARD.3): the design brief's register-surface
containment check is NOT implementable — the device dossiers carry register offsets in
prose with datasheet citations, not as machine-readable data — so the refusals are scoped
to what board.sexp itself proves; machine-readable offsets arrive with the device models.

`--check` re-derives every artifact in memory and refuses DRIFT, naming the artifact —
the freshness proof `compose_units.py` defers to the board. The BOARD-GEN doctrine
(`scripts/check_board_gen.sh`) runs it on every commit. The artifacts are untracked
(GEN-UNTRACK.6): `make sources` (`scripts/regenerate_sources.py`) writes them, each board's
directory being read in place and only its output directory moved into scratch.

usage: gen_board.py [--check] [--board-dir PATH] [--out-dir PATH]
  --board-dir   one board only (default: every profiles/*/board.sexp)
  --out-dir     artifact destination (default: the board dir itself; scratch use is for
                the doctrine's self-test)
"""

from __future__ import annotations

import argparse
import hashlib
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as K                      # noqa: E402
import compose_units as C                          # noqa: E402
import gen_probes as P                             # noqa: E402
import sexp as S                                   # noqa: E402
import unit_documents as U                         # noqa: E402

REPO = Path(__file__).resolve().parent.parent
BOARD_SCHEMA = REPO / "schema" / "board.sexp"
HARDWARE_SCHEMA = REPO / "schema" / "hardware.sexp"
COMPOSITION_SCHEMA = REPO / "schema" / "composition.sexp"
GENERATOR = Path(__file__).resolve()

COMPOSED = ("requirements.sexp", "contract-obligations.sexp", "sources.sexp",
            "encoding.sexp")
ARTIFACTS = ("composition.sexp",) + COMPOSED + ("hardware.sexp", "map.md", "map.rs")
PROBES = "probes.rs"          # for a board with a probes/ directory


class GenError(Exception):
    """A refusal: the board definition does not generate, by the fact named."""


def artifacts(board_dir: Path) -> tuple[str, ...]:
    """The names of the files this generator writes for one board."""
    return ARTIFACTS + ((PROBES,) if (board_dir / "probes").is_dir() else ())


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _validate(path: Path, schema: Path) -> None:
    try:
        constructs, operators = K.load_schema(schema)
        errors = K.validate_file(path, constructs, operators)
    except (K.SchemaError, S.SexpError) as exc:
        raise GenError(f"{path}: the schema layer itself cannot judge — {exc}")
    if errors:
        raise GenError(f"{path}: refused by {schema.name} — " + "; ".join(errors))


# --------------------------------------------------------------------------- the board, read

def parse_hex(text: str) -> int:
    return int(text.replace("_", ""), 16)


def fmt_hex(value: int) -> str:
    """The house hex style: 0x-prefixed, underscore-grouped nibble-quads, no padding."""
    digits = f"{value:x}"
    first = len(digits) % 4
    groups = [digits[:first]] if first else []
    groups += [digits[i:i + 4] for i in range(first, len(digits), 4)]
    return "0x" + "_".join(groups)


def _rel(path: Path) -> Path:
    """Repo-relative rendering for embedded fingerprints (DOCPATH: no absolute paths)."""
    try:
        return path.resolve().relative_to(REPO)
    except ValueError:
        return path


def _strings(form, name) -> list[str]:
    """Every value of every (name …) field on a form, in declaration order."""
    return [str(v) for child in S.children(form, name) for v in child[1:]]


def read_board(board_dir: Path) -> dict:
    path = board_dir / "board.sexp"
    if not path.is_file():
        raise GenError(f"{board_dir}: no board.sexp — a board is discovered by its "
                       f"declaration, and the declaration is missing")
    _validate(path, BOARD_SCHEMA)
    doc = S.read_file(path)[0]

    proc = S.children(doc, "processor")[0]
    devices = []
    for d in S.children(doc, "device"):
        backend = S.children(d, "backend")[0]
        devices.append({
            "id": str(S.field(d, "id")),
            "unit": str(S.field(d, "unit")),
            "kind": str(S.field(d, "kind")),
            # P5-BOARD.6: the datasheet pin — the platform manifest exports device
            # identity/revision (ARCHOGEN_INTEGRATION §3); gen_board's own renderers
            # do not consume them.
            "material": str(S.field(d, "material")),
            "revision": str(S.field(d, "revision")),
            "sha256": str(S.field(d, "sha256")),
            "access_widths": [int(w) for f in S.children(d, "access-widths")
                              for w in f[1:]],
            "interrupt": str(S.field(d, "interrupt")),
            "source": next((int(f[1]) for f in S.children(d, "interrupt-source")), None),
            "backend_rx": str(S.field(backend, "rx")),
            "backend_tx": str(S.field(backend, "tx")),
        })
    regions = []
    for r in S.children(S.children(doc, "memory-map")[0], "region"):
        device = S.children(r, "device")
        regions.append({
            "name": str(S.field(r, "name")),
            "base": parse_hex(str(S.field(r, "base"))),
            "size": parse_hex(str(S.field(r, "size"))),
            "kind": str(S.field(r, "kind")),
            "executable": str(S.field(r, "executable")) == "true",
            "device": str(device[0][1]) if device else None,
        })
    return {
        "dir": board_dir,
        "id": str(S.field(doc, "id")),
        "version": str(S.field(doc, "version")),
        "status": str(S.field(doc, "status")),
        "processor": {"unit": str(S.field(proc, "unit")),
                      "version": str(S.field(proc, "version")),
                      "dossier_sha256": str(S.field(proc, "dossier-sha256")),
                      "contract": str(S.field(proc, "contract")),
                      "contract_version": str(S.field(proc, "contract-version"))},
        "devices": devices,
        "regions": regions,
        "reset_kinds": _strings(S.children(doc, "reset")[0], "kinds"),
        "console": str(S.field(S.children(doc, "serial-console")[0], "device")),
        # P5-BOARD.15: the machine's clock, where a timer block has it
        "timers": read_timers(S.children(doc, "timers")[0]),
        # P7-COMPUTER.2: the block through which devices interrupt, where there is one
        "controller": read_controller(S.children(doc, "interrupt-controller")[0]),
        "absences": [
            {"element": name,
             "satisfies": _strings(S.children(doc, name)[0], "satisfies")}
            for name in ("timers", "interrupt-controller")
            if str(S.field(S.children(doc, name)[0], "present")) == "false"],
        # P5-BOARD.4: the composition dispositions — board decisions answering device
        # obligations the dossier deferred to the board (composition_disposition
        # "required"), mirrored into hardware.sexp so the model route reads them as data.
        "dispositions": [
            {"decision": str(S.field(d, "id")),
             "answers": _strings(d, "answers"),
             "statement": str(S.field(d, "statement"))}
            for d in S.children(doc, "decision")
            if S.children(d, "answers")],
        # P5-BOARD.6: the boot contract and the test-control surface — the platform
        # capability manifest (gen_platform.py) derives from them. gen_board's own
        # renderers do not consume them; they are read here so every consumer shares
        # the ONE board reader.
        "boot": {name: str(S.field(S.children(doc, "boot")[0], name))
                 for name in ("image-format", "load-region", "entry", "register-state",
                              "argument-convention", "firmware-services", "abi",
                              "hardware-description")},
        "test_control": {name: str(S.field(S.children(doc, "test-control")[0], name))
                         for name in ("console-capture", "completion", "reset",
                                      "input-injection", "execution-budget",
                                      "trace-selection", "snapshots")},
    }


def _whole(form, names: tuple[str, ...], what: str) -> tuple[bool, dict]:
    """Whether the element is present, and its fields: all of them, or none where it is absent."""
    given = {n: S.children(form, n) for n in names}
    present = str(S.field(form, "present")) == "true"
    wrong = [n for n, found in given.items() if bool(found) != present]
    if wrong:
        raise GenError(f"{form[0]} present {str(present).lower()}, and {', '.join(wrong)} is "
                       f"{'missing' if present else 'declared'}: {what} is declared whole or not at all")
    return present, given


def read_controller(form) -> dict | None:
    """The interrupt controller a board names and its shape, or None where the board declares none."""
    present, given = _whole(form, ("device", "sources", "priority-bits", "context"), "a controller")
    return {"device": str(given["device"][0][1]), "sources": int(given["sources"][0][1]),
            "priority_bits": int(given["priority-bits"][0][1]),
            "contexts": _strings(form, "context")} if present else None


def read_timers(form) -> dict | None:
    """The timer block a board names and the clock it holds, or None where the board declares no timer."""
    present, given = _whole(form, ("device", "frequency-hz", "ticks-per-step"), "a clock")
    return {"device": str(given["device"][0][1]), "frequency_hz": int(given["frequency-hz"][0][1]),
            "ticks_per_step": int(given["ticks-per-step"][0][1])} if present else None


def check_consistency(board: dict) -> None:
    """Every refusal a board.sexp can prove, named — never a generated map with a hole."""
    regions, devices = board["regions"], board["devices"]
    seen: set[str] = set()
    for r in regions:
        if r["name"] in seen:
            raise GenError(f"region '{r['name']}' is declared twice")
        seen.add(r["name"])
        if r["size"] <= 0:
            raise GenError(f"region '{r['name']}' has a zero size — a window that "
                           f"serves nothing")
        if r["base"] + r["size"] > 1 << 64:
            raise GenError(f"region '{r['name']}' runs past the end of the 64-bit address "
                           f"space — it would wrap (OB-ENV-ADDRESS-UNITS)")
    ordered = sorted(regions, key=lambda r: r["base"])
    for prev, nxt in zip(ordered, ordered[1:]):
        if nxt["base"] < prev["base"] + prev["size"]:
            raise GenError(f"regions '{prev['name']}' and '{nxt['name']}' overlap "
                           f"({fmt_hex(prev['base'])}–{fmt_hex(prev['base'] + prev['size'])}"
                           f" vs {fmt_hex(nxt['base'])})")
    by_device = {d["id"]: d for d in devices}
    served: dict[str, str] = {}
    for r in regions:
        if r["kind"] == "ram":
            if r["device"] is not None:
                raise GenError(f"ram region '{r['name']}' names device "
                               f"'{r['device']}' — memory serves no device")
            continue
        if r["device"] is None:
            raise GenError(f"mmio region '{r['name']}' names no device — an mmio "
                           f"window is a device's, never free-floating")
        if r["device"] not in by_device:
            raise GenError(f"mmio region '{r['name']}' names undeclared device "
                           f"'{r['device']}'")
        if r["executable"]:
            raise GenError(f"mmio region '{r['name']}' is executable — instruction "
                           f"fetch is served from RAM only (OB-ENV-FETCH-SUPPLY)")
        served[r["device"]] = r["name"]
    for d in devices:
        if d["id"] not in served:
            raise GenError(f"device '{d['id']}' has no mmio region — a wired device "
                           f"the map does not reach")
    levels = [d["id"] for d in devices if d["interrupt"] == "machine-levels"]
    clock = [board["timers"]["device"]] if board["timers"] else []
    if levels != clock:
        raise GenError(f"timers names {clock or 'no device'}, and the devices that drive the hart's machine levels "
                       f"are {levels or 'none'}: they are the same one")
    if clock and min(board["timers"]["frequency_hz"], board["timers"]["ticks_per_step"]) < 1:
        raise GenError("timers: a clock has a rate and ticks at every step")
    check_interrupts(board)
    if board["console"] not in served:
        raise GenError(f"serial console names '{board['console']}', which is not a "
                       f"wired device")


def check_interrupts(board: dict) -> None:
    """The controller is the one device that drives the external levels, and each source is at most one device's."""
    control, devices = board["controller"], board["devices"]
    drivers = [d["id"] for d in devices if d["interrupt"] == "external-levels"]
    named = [control["device"]] if control else []
    if drivers != named:
        raise GenError(f"interrupt-controller names {named or 'no device'}, and the devices that drive the hart's "
                       f"external levels are {drivers or 'none'}: they are the same one")
    if control and (control["sources"] < 1 or control["priority_bits"] < 0):
        raise GenError("interrupt-controller: a controller has a source")
    taken: dict[int, str] = {}
    for d in devices:
        if (d["interrupt"] == "controller-source") != (d["source"] is not None):
            raise GenError(f"device '{d['id']}' declares its interrupt {d['interrupt']} and "
                           f"{'no' if d['source'] is None else 'an'} interrupt-source: the two go together")
        if d["source"] is None:
            continue
        if not control or not 1 <= d["source"] <= control["sources"]:
            raise GenError(f"device '{d['id']}' is source {d['source']}, and the interrupt controller has "
                           f"{control['sources'] if control else 'none, for there is none'}")
        if d["source"] in taken:
            raise GenError(f"devices '{taken[d['source']]}' and '{d['id']}' are both source {d['source']}")
        taken[d["source"]] = d["id"]


def _interrupt(device: dict) -> str:
    """A device's `interrupt` field, with the source that it is."""
    source = "" if device["source"] is None else f' (interrupt-source {device["source"]})'
    return f'(interrupt {device["interrupt"]}){source}'


def _controller(control: dict) -> str:
    """What a controller is made of, as fields."""
    contexts = " ".join(f'(context "{c}")' for c in control["contexts"])
    return (f'(device "{control["device"]}") (sources {control["sources"]}) '
            f'(priority-bits {control["priority_bits"]}) {contexts}')


def part_dirs(board: dict) -> list[Path]:
    """The unit directories the board composes, processor first, devices in order.

    A board dir copied into scratch (the doctrine's self-test) still refers to the
    repo's units: prefer the board dir's own sibling units, fall back to the repo's
    profiles/ — and refuse by name when neither holds the unit."""
    units = [board["processor"]["unit"]] + [d["unit"] for d in board["devices"]]
    dirs = []
    for unit in units:
        for candidate in (board["dir"].parent / unit, REPO / "profiles" / unit):
            if candidate.is_dir():
                dirs.append(candidate)
                break
        else:
            raise GenError(f"unit '{unit}' has no unit directory — the board composes "
                           f"what exists")
    return dirs


# --------------------------------------------------------------------------- the renderings

def _fingerprint_sexp(board: dict) -> str:
    rel = _rel(board["dir"] / "board.sexp")
    return (f";; GENERATED — do not edit (OWN-03). Regenerate with "
            f"`python3 scripts/gen_board.py`; drift between this document and the\n"
            f";; canonical board definition is refused by the BOARD-GEN doctrine "
            f"(scripts/check_board_gen.sh).\n"
            f";; Canonical input: {rel} (sha256 {sha256(board['dir'] / 'board.sexp')})\n"
            f";; Generator: scripts/gen_board.py (sha256 {sha256(GENERATOR)})\n")


def render_manifest(board: dict) -> str:
    parts = [board["processor"]["unit"]] + [d["unit"] for d in board["devices"]]
    lines = _fingerprint_sexp(board)
    lines += (f'(composition (id "{board["id"]}")\n'
              + "".join(f'  (part "../{p}")\n' for p in parts) + ")\n")
    return lines


def render_hardware(board: dict) -> str:
    out = [_fingerprint_sexp(board)]
    p = board["processor"]
    out.append(f'(hardware\n  (board "{board["id"]}")\n  (version "{board["version"]}")\n'
               f'  (processor (unit "{p["unit"]}") (version "{p["version"]}") '
               f'(contract "{p["contract"]}") (contract-version "{p["contract_version"]}"))')
    region_of = {}
    for r in board["regions"]:
        line = (f'  (region (name "{r["name"]}") (base "{fmt_hex(r["base"])}") '
                f'(size "{fmt_hex(r["size"])}") (end "{fmt_hex(r["base"] + r["size"])}") '
                f'(kind {r["kind"]}) (executable {"true" if r["executable"] else "false"})')
        if r["device"] is not None:
            line += f' (device "{r["device"]}")'
            region_of[r["device"]] = r["name"]
        out.append(line + ")")
    for d in board["devices"]:
        widths = " ".join(f"(access-widths {w})" for w in d["access_widths"])
        out.append(f'  (wiring (device "{d["id"]}") (unit "{d["unit"]}") (kind {d["kind"]})'
                   f' (region "{region_of[d["id"]]}") {widths}'
                   f' {_interrupt(d)} (backend-rx {d["backend_rx"]})'
                   f' (backend-tx {d["backend_tx"]}))')
    out.append(f'  (serial-console (device "{board["console"]}"))')
    out.append("  (reset" + "".join(f" (kinds {k})" for k in board["reset_kinds"]) + ")")
    if board["timers"]:
        t = board["timers"]
        out.append(f'  (timers (device "{t["device"]}") (frequency-hz {t["frequency_hz"]}) '
                   f'(ticks-per-step {t["ticks_per_step"]}))')
    if board["controller"]:
        out.append(f'  (interrupt-controller {_controller(board["controller"])})')
    for a in board["absences"]:
        sat = " ".join(f'(satisfies "{s}")' for s in a["satisfies"])
        out.append(f'  (absence (element {a["element"]}) {sat})')
    for d in board["dispositions"]:
        ans = " ".join(f'(answers "{a}")' for a in d["answers"])
        out.append(f'  (disposition (decision "{d["decision"]}") {ans} '
                   f'(statement "{d["statement"]}"))')
    out.append(")")
    return "\n".join(out) + "\n"


def _human_size(size: int) -> str:
    for unit, step in (("GiB", 1 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10)):
        if size >= step and size % step == 0:
            return f"{size // step} {unit}"
    return f"{size} B"


def render_map(board: dict) -> str:
    rel = _rel(board["dir"] / "board.sexp")
    out = ["<!-- GENERATED — do not edit (OWN-03). Regenerate with\n"
           "     `python3 scripts/gen_board.py`; drift between this map and the canonical\n"
           "     board definition is refused by the BOARD-GEN doctrine\n"
           "     (`scripts/check_board_gen.sh`). -->\n"
           f"<!-- Canonical input: `{rel}` "
           f"(sha256 `{sha256(board['dir'] / 'board.sexp')}`)\n"
           f"     Generator: `scripts/gen_board.py` (sha256 `{sha256(GENERATOR)}`) -->\n",
           f"# The generated map — `{board['id']}` v{board['version']}\n",
           "Derived from the canonical board definition; the DOSSIER narrates it. "
           "Region ends are exclusive (base + size).\n",
           "## Address map\n",
           "| Region | Base | End | Size | Kind | Executable | Device |",
           "| --- | --- | --- | --- | --- | --- | --- |"]
    region_of = {}
    for r in board["regions"]:
        device = f"`{r['device']}`" if r["device"] else "—"
        if r["device"]:
            region_of[r["device"]] = r["name"]
        out.append(f"| `{r['name']}` | `{fmt_hex(r['base'])}` | "
                   f"`{fmt_hex(r['base'] + r['size'])}` | {_human_size(r['size'])} "
                   f"(`{fmt_hex(r['size'])}`) | {r['kind'].upper()} | "
                   f"{'yes' if r['executable'] else 'no'} | {device} |")
    out += ["", "## Wiring\n",
            "| Device | Unit | Kind | Region | Access widths | Interrupt | RX backend | TX backend |",
            "| --- | --- | --- | --- | --- | --- | --- | --- |"]
    for d in board["devices"]:
        widths = "/".join(str(w) for w in d["access_widths"])
        out.append(f"| `{d['id']}` | `{d['unit']}` | {d['kind']} | `{region_of[d['id']]}` "
                   f"| {widths}-bit | {d['interrupt']}{'' if d['source'] is None else ' ' + str(d['source'])} "
                   f"| {d['backend_rx']} | {d['backend_tx']} |")
    t = board["timers"]
    clock = (f" Clock: `{t['device']}`, {t['frequency_hz']:,} Hz, {t['ticks_per_step']} tick at each step of the hart."
             if t else "")
    out += ["", f"Serial console: `{board['console']}`. Reset: "
            + ", ".join(board["reset_kinds"]) + f" only.{clock}\n"]
    if control := board["controller"]:
        out += [f"Interrupt controller: `{control['device']}`, {control['sources']} sources, {control['priority_bits']} bits of "
                "priority. Its contexts: "
                + "; ".join(f"{n}, {c}" for n, c in enumerate(control["contexts"])) + ".\n"]
    if board["absences"]:
        out += ["## Declared absences\n", "| Element | Present | Satisfies |", "| --- | --- | --- |"]
    for a in board["absences"]:
        out.append(f"| {a['element'].replace('-', ' ')} | no | "
                   + ", ".join(f"`{s}`" for s in a["satisfies"]) + " |")
    return "\n".join(out).rstrip("\n") + "\n"


def render_rust_map(board: dict) -> str:
    """The regions as the constants `crates/semulith-board` decodes an address with (P5-BOARD.5 b)."""
    rel = _rel(board["dir"] / "board.sexp")
    out = [f"// GENERATED from {rel} (sha256 {sha256(board['dir'] / 'board.sexp')}) by scripts/gen_board.py; do not edit",
           "// (OWN-03). `make sources` writes it, and the BOARD-GEN doctrine refuses drift."]
    for r in board["regions"]:
        what = f"the device `{r['device']}`" if r["device"] else r["kind"].upper()
        out += ["", f"/// `{r['name']}`: {what}, `{fmt_hex(r['base'])}` up to `{fmt_hex(r['base'] + r['size'])}`.",
                f"pub const {r['name'].upper()}: Region = Region {{", f"    base: {fmt_hex(r['base'])},",
                f"    size: {fmt_hex(r['size'])},", "};"]
    if control := board["controller"]:
        out += ["", f"/// `{control['device']}`: its sources, its contexts and the bits of its priorities.",
                f"pub const {control['device'].upper()}_SHAPE: Shape = Shape {{", f"    sources: {control['sources']},",
                f"    contexts: {len(control['contexts'])},", f"    priority_bits: {control['priority_bits']},", "};"]
        for d in board["devices"]:
            if d["source"] is not None:
                out += ["", f"/// `{d['id']}` is this source of `{control['device']}`.",
                        f"pub const {d['id'].upper()}_SOURCE: usize = {d['source']};"]
    return "\n".join(out) + "\n"


# --------------------------------------------------------------------------- the derivation

def derive(board_dir: Path, scratch: Path) -> dict[str, bytes]:
    """Derive every artifact for one board into `scratch`; return name -> bytes."""
    board = read_board(board_dir)
    check_consistency(board)

    manifest = render_manifest(board)
    mpath = scratch / "composition.sexp"
    mpath.write_text(manifest)
    _validate(mpath, COMPOSITION_SCHEMA)

    census = C.compose_resolved(board["id"], part_dirs(board), scratch)
    if census["id"] != board["id"]:
        raise GenError(f"composition id '{census['id']}' disagrees with the board id "
                       f"'{board['id']}'")

    hardware = render_hardware(board)
    hpath = scratch / "hardware.sexp"
    hpath.write_text(hardware)
    _validate(hpath, HARDWARE_SCHEMA)

    (scratch / "map.md").write_text(render_map(board))
    (scratch / "map.rs").write_text(render_rust_map(board))
    if PROBES in artifacts(board_dir):
        (scratch / PROBES).write_text(P.render(board, part_dirs(board)[0] / "encoding.sexp", _rel))
    return {name: (scratch / name).read_bytes() for name in artifacts(board_dir)}


def run(board_dirs: list[Path], out_dir: Path | None, check: bool) -> int:
    drift: list[str] = []
    checked = 0
    for board_dir in board_dirs:
        dest = out_dir if out_dir is not None else U.home(board_dir)
        (REPO / "target").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=REPO / "target") as tmp:
            derived = derive(board_dir, Path(tmp))
        checked += len(derived)
        if check:
            for name, want in derived.items():
                got = dest / name
                if not got.is_file():
                    drift.append(f"{dest / name}: missing (never generated)")
                elif got.read_bytes() != want:
                    drift.append(f"{dest / name}: DRIFT — not what board.sexp derives")
        else:
            dest.mkdir(parents=True, exist_ok=True)
            for name, content in derived.items():
                (dest / name).write_bytes(content)
            print(f"{dest}: {len(derived)} artifact(s) generated from "
                  f"{board_dir / 'board.sexp'}")
    if drift:
        for line in drift:
            print(line, file=sys.stderr)
        print("Regenerate — never edit: python3 scripts/gen_board.py", file=sys.stderr)
        return 1
    if check:
        print(f"gen_board --check: ok ({len(board_dirs)} board(s), "
              f"{checked} artifact(s), byte-exact)")
    return 0


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true",
                    help="re-derive and byte-compare; refuse drift, naming the artifact")
    ap.add_argument("--board-dir", type=Path,
                    help="one board directory (default: every profiles/*/board.sexp)")
    ap.add_argument("--out-dir", type=Path,
                    help="artifact destination (default: generated/profiles/<board>, or the board dir itself outside "
                         "profiles/)")
    args = ap.parse_args(argv[1:])

    if args.board_dir is not None:
        board_dirs = [args.board_dir]
    else:
        board_dirs = sorted(p.parent for p in (REPO / "profiles").glob("*/board.sexp"))
        if not board_dirs:
            print("gen_board: no board declares itself (profiles/*/board.sexp) — "
                  "nothing to generate", file=sys.stderr)
            return 2
    try:
        return run(board_dirs, args.out_dir, args.check)
    except (GenError, C.ComposeError, P.ProbeError, S.SexpError) as exc:
        print(f"REFUSED: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
