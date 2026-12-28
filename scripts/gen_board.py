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
  map.rs                      the same regions and the devices' registers as Rust constants, which `crates/semulith-board`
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
import board_rules as R                            # noqa: E402
import check_sexp_schema as K                      # noqa: E402
import compose_units as C                          # noqa: E402
import gen_probes as P                             # noqa: E402
from riscv_asm import AsmError, Assembler          # noqa: E402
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
    """The board as its definition says, with the registers of its parts."""
    board = _read_definition(board_dir)
    return {**board, "registers": R.read_registers(board)}


def _read_definition(board_dir: Path) -> dict:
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
            # BOARD-COMPOSE.3: what the part leaves to the board; None where the board says nothing
            **{name.replace("-", "_"): next((int(f[1]) for f in S.children(d, name)), None) for name in R.NUMBERS},
            "ethernet_address": R.one(d, "ethernet-address"),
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
            "program": R.one(r, "program"),
            "after_reset": R.one(r, "after-reset") or "zero",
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


def _whole(form, names: tuple[str, ...], what: str, rule: str) -> tuple[bool, dict]:
    """Whether the element is present, and its fields: all of them, or none where it is absent."""
    given = {n: S.children(form, n) for n in names}
    present = str(S.field(form, "present")) == "true"
    wrong = [n for n, found in given.items() if bool(found) != present]
    if wrong:
        raise GenError(f"{rule}: {form[0]} present {str(present).lower()}, and {', '.join(wrong)} is "
                       f"{'missing' if present else 'declared'}: {what} is declared whole or not at all")
    return present, given


def read_controller(form) -> dict | None:
    """The interrupt controller a board names and its shape, or None where the board declares none."""
    present, given = _whole(form, ("device", "sources", "priority-bits", "context"), "a controller",
                            "BR-CONTROLLER-WHOLE")
    return {"device": str(given["device"][0][1]), "sources": int(given["sources"][0][1]),
            "priority_bits": int(given["priority-bits"][0][1]), "contexts": _strings(form, "context"),
            "request_delay": int(R.one(form, "request-delay-steps") or 0)} if present else None


def read_timers(form) -> dict | None:
    """The timer block a board names and the clock it holds, or None where the board declares no timer."""
    pace = "steps-per-tick" if S.children(form, "steps-per-tick") and not S.children(form, "ticks-per-step") else "ticks-per-step"
    present, given = _whole(form, ("device", "frequency-hz", pace), "a clock", "BR-CLOCK-WHOLE")
    if pace == "ticks-per-step" and S.children(form, "steps-per-tick"):
        raise GenError("BR-CLOCK-WHOLE: timers declares ticks-per-step and steps-per-tick: a clock has one pace")
    return {"device": str(given["device"][0][1]), "frequency_hz": int(given["frequency-hz"][0][1]),
            "pace": pace, "steps": int(given[pace][0][1]), "level_delay": int(R.one(form, "level-delay-steps") or 0)} if present else None


def check_consistency(board: dict) -> None:
    """Refuse a board that breaks a rule which its description alone proves (systems/board-rules-v0.sexp): every one it breaks,
    by name, never a generated map with a hole."""
    broken = R.refusals(board)
    if broken:
        raise GenError("; ".join(f"{rule}: {said}" for rule, said in broken))


def _interrupt(device: dict) -> str:
    """A device's `interrupt` field, with the source that it is."""
    source = "" if device["source"] is None else f' (interrupt-source {device["source"]})'
    return f'(interrupt {device["interrupt"]}){source}'


def _controller(control: dict) -> str:
    """What a controller is made of, as fields."""
    contexts = " ".join(f'(context "{c}")' for c in control["contexts"])
    delay = f' (request-delay-steps {control["request_delay"]})' if control["request_delay"] else ""
    return (f'(device "{control["device"]}") (sources {control["sources"]}) '
            f'(priority-bits {control["priority_bits"]}) {contexts}{delay}')


def clock(timers: dict) -> str:
    """How the clock goes, as fields."""
    delay = f' (level-delay-steps {timers["level_delay"]})' if timers["level_delay"] else ""
    return f'(frequency-hz {timers["frequency_hz"]}) ({timers["pace"]} {timers["steps"]}){delay}'


def _left_to_the_board(device: dict) -> str:
    """What a part leaves to its board, as fields."""
    said = "".join(f" ({name} {value})" for name in R.NUMBERS if (value := device[name.replace("-", "_")]) is not None)
    return said + (f' (ethernet-address "{device["ethernet_address"]}")' if device["ethernet_address"] else "")


def pace(timers: dict) -> str:
    """How the clock goes, in words."""
    return f"{timers['steps']} tick at each step of the hart" if timers["pace"] == "ticks-per-step" else f"one tick for every {timers['steps']:,} steps of the hart"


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
        if r["after_reset"] != "zero":
            line += f' (after-reset {r["after_reset"]})'
        out.append(line + ")")
    for d in board["devices"]:
        widths = " ".join(f"(access-widths {w})" for w in d["access_widths"])
        out.append(f'  (wiring (device "{d["id"]}") (unit "{d["unit"]}") (kind {d["kind"]})'
                   f' (region "{region_of[d["id"]]}") {widths}'
                   f' {_interrupt(d)}{_left_to_the_board(d)} (backend-rx {d["backend_rx"]})'
                   f' (backend-tx {d["backend_tx"]}))')
    out.append(f'  (serial-console (device "{board["console"]}"))')
    out.append("  (reset" + "".join(f" (kinds {k})" for k in board["reset_kinds"]) + ")")
    if board["timers"]:
        t = board["timers"]
        out.append(f'  (timers (device "{t["device"]}") {clock(t)})')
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
    late = f" Its levels reach the hart {t['level_delay']} steps late." if t and t["level_delay"] else ""
    clock = (f" Clock: `{t['device']}`, {t['frequency_hz']:,} Hz, {pace(t)}.{late}"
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
    return "\n".join(out + _rust_devices(board) + _rust_plan(board)) + "\n"


def _rust_devices(board: dict) -> list[str]:
    """Each device with its region and the registers of its part, as many of each as this board has (BOARD-COMPOSE.2)."""
    out = ["", "/// The devices with their regions and registers, in the order of the board's definition.", "pub const DEVICES: &[Device] = &["]
    for d in board["devices"]:
        region = next(r["name"] for r in board["regions"] if r["device"] == d["id"])
        out += ["    Device {", f'        name: "{d["id"]}",', f"        region: {region.upper()},", "        registers: &["]
        for r in R.laid_out(board, d["id"]):
            each = ", ".join(f'Each {{ apart: {fmt_hex(e["apart"])}, count: {e["count"]} }}' for e in r["each"])
            widths = ", ".join(str(w) for w in r["widths"] if w in d["access_widths"])
            access = "".join(word.capitalize() for word in r["access"].split("-"))
            out.append(f'            Register {{ name: "{r["id"]}", at: {fmt_hex(r["at"])}, bytes: {r["bits"] // 8}, widths: &[{widths}], '
                       f"access: Access::{access}, each: &[{each}] }},")
        out += ["        ],", "    },"]
    return out + ["];"]


def _boot_program(board: dict, region: dict) -> list[int]:
    """The words of the program that a boot memory holds, assembled for its place."""
    source = board["dir"] / region["program"]
    try:
        image = Assembler(part_dirs(board)[0] / "encoding.sexp").assemble_image(source.read_text().splitlines(), region["base"])
    except (OSError, AsmError) as exc:
        raise GenError(f"BR-ROM-PROGRAM: region '{region['name']}': its program {region['program']} — {exc}") from None
    if len(image) + 8 > region["size"]:
        raise GenError(f"BR-ROM-PROGRAM: region '{region['name']}': its program has {len(image)} bytes, and the last 8 of "
                       f"{fmt_hex(region['size'])} hold the loaded program's first address")
    image += bytes(-len(image) % 4)
    return [int.from_bytes(image[at:at + 4], "little") for at in range(0, len(image), 4)]


def _part(board: dict, region: dict) -> str:
    """What stands in a region, as `semulith_board::assembled::Part` says it."""
    if region["kind"] == "ram":
        return f"Part::Ram {{ complemented: {str(region['after_reset'] == 'complemented-addresses').lower()} }}"
    if region["kind"] == "rom":
        return f"Part::BootRom {{ words: {region['name'].upper()}_PROGRAM }}"
    d = next(d for d in board["devices"] if d["id"] == region["device"])
    if d["kind"] == "tl16c550c":
        source = "None" if d["source"] is None else f"Some({d['source']})"
        return f"Part::Serial {{ apart: {d['register_spacing'] or 1}, input_hz: {d['input_hz']}, source: {source} }}"
    if d["kind"] == "riscv-plic":
        modes = [c.split(" in ")[1] for c in board["controller"]["contexts"]]
        contexts = ", ".join(str(modes.index(f"{mode} mode")) for mode in ("machine", "supervisor"))
        return f"Part::Controller {{ shape: {d['id'].upper()}_SHAPE, contexts: [{contexts}], rest: {board['controller']['request_delay']} }}"
    if d["kind"] == "virtio-blk":
        return f"Part::Disk {{ every: {d['steps_between_looks']}, source: {d['source']} }}"
    if d["kind"] == "virtio-net":
        address = ", ".join(f"0x{byte}" for byte in d["ethernet_address"].split(":"))
        return f"Part::Network {{ every: {d['steps_between_looks']}, source: {d['source']}, address: [{address}] }}"
    if d["kind"] == "goldfish-rtc":
        source = "None" if d["source"] is None else f"Some({d['source']})"
        return f"Part::Clock {{ starts_at: {d['starts_at_ns']}, source: {source} }}"
    return {"sifive-clint": "Part::Timer", "sifive-test": "Part::Finisher"}[d["kind"]]


ASSEMBLED = ("tl16c550c", "riscv-plic", "virtio-blk", "virtio-net", "goldfish-rtc", "sifive-clint", "sifive-test")   # the kinds that _part knows


def _rust_plan(board: dict) -> list[str]:
    """The board as the machine that is put together from its description needs it (BOARD-COMPOSE.3)."""
    out = []
    unknown = [d["id"] for d in board["devices"] if d["kind"] not in ASSEMBLED]
    t = board["timers"]
    if unknown or not t or t["pace"] == "ticks-per-step" and t["steps"] != 1:
        why = f"cannot have {' or '.join(unknown)} yet" if unknown else "needs a clock of one tick for each step or fewer"
        return ["", f"// There is no `PLAN`: a machine that is put together from its description {why}."]
    for r in board["regions"]:
        if r["kind"] == "rom":
            words = _boot_program(board, r)
            out += ["", f"/// `{r['name']}`: the words of {r['program']}.", f"pub const {r['name'].upper()}_PROGRAM: &[u32] = &[",
                    *("    " + " ".join(f"0x{w:08x}," for w in words[at:at + 8]) for at in range(0, len(words), 8)), "];"]
    slow = t["steps"] if t["pace"] == "steps-per-tick" else 1
    out += ["", "/// The board, for the machine that is put together from its description.", "pub static PLAN: Plan = Plan {",
            f'    board: "{board["id"]}",', f"    steps_hz: {t['frequency_hz'] * slow},", f"    steps_per_tick: {slow},",
            f"    level_delay: {t['level_delay']},", "    places: &["]
    devices = [d["id"] for d in board["devices"]]

    def place(r: dict) -> tuple:
        """Boot memory, then RAM with the region that programs are loaded into first, then the devices as they are declared."""
        return {"rom": (0, 0), "ram": (1, r["name"] != board["boot"]["load-region"])}.get(r["kind"]) or (2, devices.index(r["device"]))

    out += [f'        Place {{ name: "{r["name"]}", region: {r["name"].upper()}, part: {_part(board, r)} }},'
            for r in sorted(board["regions"], key=place)]
    return out + ["    ],", "};"]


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
