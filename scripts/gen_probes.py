"""The firmware probes of a board as a Rust table (P5-BOARD.5 d): the part of `scripts/gen_board.py` that writes
`probes.rs` for a board with a `probes/` directory.

A probe is two authored files: `probes/<name>.s`, a program, and `probes/<name>.probe.sexp`, every access it makes outside
RAM with the answer the datasheets and the board's decisions require (`schema/probe.sexp`). The program is assembled with
the board's own processor's encoding. A region name and an offset become an address through `board.sexp`, so the
expectations hold no address of their own.

Refused, by name: a program without its expectations or the reverse, a program that does not assemble or has not exactly
one jump to itself, a region the board does not have, an offset outside it, a value wider than its access, an access with
neither a value nor a refusal, a refused load that states a value, a register that is not x1 to x31, a level that is
neither 0 nor 1 or comes before the one listed above it, an interrupt line or a write of a region without a device, a
write that is not hexadecimal or leaves RAM, a sector that the disk does not have, that is listed twice, or that holds more than 512 bytes, a disk on a board without one, an access without its step on a board with a clock, a request to the machine whose last access is no store or that
gives a reset a code, and a frame whose check sequence is wrong (checked with zlib, which no model uses).
"""
from __future__ import annotations

import hashlib
import json
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as K                      # noqa: E402
import sexp as S                                   # noqa: E402
from riscv_asm import Assembler, AsmError          # noqa: E402

REPO = Path(__file__).resolve().parent.parent
SCHEMA = REPO / "schema" / "probe.sexp"
SUFFIX = ".probe.sexp"
ENTRY = 0x8000_0000           # where the reset vector of the processor's laboratory and the board's RAM both start
STAY = 0x0000_006F            # jal x0, 0: where a probe ends
WIDTHS = {"B": 1, "H": 2, "W": 4, "D": 8}
REFUSALS = {"access-fault": "Failure::AccessFault"}
LINES = {"machine-software": "Line::MachineSoftware", "machine-timer": "Line::MachineTimer",
         "machine-external": "Line::MachineExternal", "supervisor-external": "Line::SupervisorExternal"}
SECTOR = 512


class ProbeError(Exception):
    """A refusal: the probe named does not generate, by the fact named."""


def names(board_dir: Path) -> list[str]:
    """The probes of a board, sorted; each must have its program and its expectations."""
    folder = board_dir / "probes"
    programs = {p.stem for p in folder.glob("*.s")}
    documents = {p.name[:-len(SUFFIX)] for p in folder.glob(f"*{SUFFIX}")}
    for name in sorted(programs ^ documents):
        raise ProbeError(f"probe '{name}' has " + (f"no expectations, {name}{SUFFIX}" if name in programs else f"no program, {name}.s"))
    return sorted(programs)


def _optional(form, name: str) -> str | None:
    found = S.children(form, name)
    return str(found[0][1]) if found else None


def _number(text: str, what: str) -> int:
    try:
        return int(text.replace("_", ""), 16) if text.startswith("0x") else int(text)
    except ValueError:
        raise ProbeError(f"{what}: '{text}' is not a number") from None


def _frame(text: str, what: str) -> bytes:
    try:
        frame = bytes.fromhex(text)
    except ValueError:
        raise ProbeError(f"{what}: a frame is written in hexadecimal") from None
    if len(frame) < 18 or zlib.crc32(frame[:-4]).to_bytes(4, "little") != frame[-4:]:
        raise ProbeError(f"{what}: the frame does not end with its check sequence")
    return frame


def _accesses(form, regions: dict[str, dict], clock: bool, what: str) -> list[dict]:
    """The accesses one `access` form stands for, as addresses and answers."""
    region, kind = str(S.field(form, "region")), str(S.field(form, "kind"))
    offset, width = _number(str(S.field(form, "offset")), what), _optional(form, "width") or "W"
    what = f"{what}: {kind} at {region} + {offset:#x}"
    if region != "none" and region not in regions:
        raise ProbeError(f"{what}: the board has no region '{region}'")
    if region != "none" and offset + WIDTHS[width] > regions[region]["size"]:
        raise ProbeError(f"{what}: outside the region")
    refused = _optional(form, "refused")
    values = [_number(str(v[1]), what) for v in S.children(form, "value")]
    if any(v >> (8 * WIDTHS[width]) for v in values):
        raise ProbeError(f"{what}: a value is wider than {8 * WIDTHS[width]} bits")
    if not values and (kind == "store" or not refused):
        raise ProbeError(f"{what}: neither a value nor a refusal says what happens")
    if values and refused and kind != "store":
        raise ProbeError(f"{what}: a refused load returns no value")
    step = _optional(form, "step")
    if clock and (step is None or len(values) > 1):
        raise ProbeError(f"{what}: the board has a clock, so each access states its one step")
    base = 0 if region == "none" else regions[region]["base"]
    return [{"place": region, "kind": kind, "width": width, "addr": base + offset, "value": v, "refused": refused,
             "step": step, "source": str(S.field(form, "source"))} for v in values or [None]]


def _hexadecimal(text: str, what: str) -> bytes:
    try:
        return bytes.fromhex(text)
    except ValueError:
        raise ProbeError(f"{what}: bytes are written in hexadecimal") from None


def _written(form, board: dict, regions: dict[str, dict], what: str) -> list[dict]:
    """What the devices write to RAM by themselves, in the order in which it happens."""
    pieces = []
    for f in S.children(form, "written"):
        region, addr = str(S.field(f, "region")), _number(str(S.field(f, "address")), what)
        data = _hexadecimal(str(S.field(f, "bytes")), what) + bytes(int(_optional(f, "zeros") or 0))
        if region not in regions:
            raise ProbeError(f"{what}: the board has no region '{region}' that could write")
        if not any(r["base"] <= addr and addr + len(data) <= r["base"] + r["size"] for r in board["regions"] if not r["device"]):
            raise ProbeError(f"{what}: {len(data)} bytes at {addr:#x} are not in RAM")
        pieces.append({"place": region, "after": int(S.field(f, "after")), "addr": addr, "bytes": data, "source": str(S.field(f, "source"))})
    if any(late["after"] > early["after"] for late, early in zip(pieces, pieces[1:])):
        raise ProbeError(f"{what}: what a device writes is listed below something later")
    return pieces


def _disk(form, board: dict, what: str) -> dict:
    """The disk: its size, and what each sector holds before the run and after it."""
    disk = {"count": 0, "before": [], "after": []}
    if not (found := S.children(form, "disk")):
        return disk
    if not any(d.get("kind") == "virtio-blk" for d in board["devices"]):
        raise ProbeError(f"{what}: the board has no disk")
    disk["count"], seen = int(S.field(found[0], "sectors")), set()
    for f in S.children(found[0], "sector"):
        number = int(S.field(f, "number"))
        if not 0 <= number < disk["count"] or number in seen:
            raise ProbeError(f"{what}: sector {number} is listed twice, or the disk ends before it")
        seen.add(number)
        for when in ("before", "after"):
            if len(data := _hexadecimal(_optional(f, when) or "", what)) > SECTOR:
                raise ProbeError(f"{what}: sector {number} holds {len(data)} bytes, more than {SECTOR}")
            if data:
                disk[when].append((number, data))
    return disk


def _passages(form, board: dict, what: str) -> dict:
    """The packets on the wire of a card that acts by itself, each way in the order in which they pass, each with its moment."""
    ways = {"arrives": [], "leaves": []}
    for f in S.children(form, "passage"):
        way, after, data = str(S.field(f, "way")), int(S.field(f, "after")), _hexadecimal(str(S.field(f, "bytes")), what)
        if not any(d.get("kind") == "virtio-net" for d in board["devices"]):
            raise ProbeError(f"{what}: the board has no such network")
        if not 14 <= len(data) <= 1514:
            raise ProbeError(f"{what}: a packet of {len(data)} bytes, not 14 to 1514")
        if after < (ways[way][-1][0] if ways[way] else 1):
            raise ProbeError(f"{what}: the packet after {after} steps is listed below a later one, or comes before the first step")
        ways[way].append((after, data))
    return ways


def _levels(form, head: str, name: str, what: str) -> list[dict]:
    """The levels of the processor's lines (`signal`) or of the devices' (`interrupt`), in the order in which they come."""
    signals = [{"line": str(S.field(f, name)), "level": int(S.field(f, "level")), "after": int(S.field(f, "after")),
                "source": str(S.field(f, "source"))} for f in S.children(form, head)]
    for before, signal in zip([{"after": 0}] + signals, signals):
        if signal["level"] not in (0, 1):
            raise ProbeError(f"{what}: a level is 0 or 1, not {signal['level']}")
        if signal["after"] < before["after"]:
            raise ProbeError(f"{what}: the level after {signal['after']} steps is listed below one after {before['after']}")
    return signals


def _asks(form, accesses: list[dict], what: str) -> str:
    """What the last access asks of the machine, in Rust."""
    if not (found := S.children(form, "asks")):
        return "None"
    status, code = str(S.field(found[0], "status")), _optional(found[0], "code")
    if accesses[-1]["kind"] != "store" or accesses[-1]["refused"]:
        raise ProbeError(f"{what}: the program asks something of the machine, and its last access is no store")
    if status == "reset":
        if code is not None:
            raise ProbeError(f"{what}: a reset has no code")
        return "Some(Ask::Reset)"
    if not 0 <= int(code or 0) <= 0xFFFF:
        raise ProbeError(f"{what}: the code {code} has more than 16 bits")
    return f"Some(Ask::{status.capitalize()}({int(code or 0)}))"


def read(board: dict, name: str, asm: Assembler) -> dict:
    """One probe: its image, where it ends, and what it must see and leave."""
    folder = board["dir"] / "probes"
    source, document = folder / f"{name}.s", folder / f"{name}{SUFFIX}"
    constructs, operators = K.load_schema(SCHEMA)
    if errors := K.validate_file(document, constructs, operators):
        raise ProbeError(f"{document.name}: refused by {SCHEMA.name} — " + "; ".join(errors))
    form = S.read_file(document)[0]
    if str(S.field(form, "program")) != source.name:
        raise ProbeError(f"{document.name}: states the program {S.field(form, 'program')}, not {source.name}")
    try:
        units = asm.assemble_units(source.read_text().splitlines(), ENTRY)
        image = asm.assemble_image(source.read_text().splitlines(), ENTRY)
    except AsmError as exc:
        raise ProbeError(f"{source.name}: does not assemble — {exc}") from None
    ends = [u.pc for u in units if u.value == STAY and u.length == 4]
    if len(ends) != 1:
        raise ProbeError(f"{source.name}: {len(ends)} jumps to themselves; a probe ends at exactly one")
    regions = {r["name"]: r for r in board["regions"] if r["device"]}
    registers = []
    for register in S.children(form, "register"):
        reg = str(S.field(register, "reg"))
        if not (reg[:1] == "x" and reg[1:].isdigit() and 1 <= int(reg[1:]) <= 31):
            raise ProbeError(f"{document.name}: '{reg}' is not a register x1 to x31")
        registers.append((int(reg[1:]), _number(str(S.field(register, "value")), document.name)))
    accesses = [a for f in S.children(form, "access") for a in _accesses(f, regions, bool(board.get("timers")), document.name)]
    made = [int(a["step"]) for a in accesses if a["step"] is not None]
    if any(late >= early for late, early in zip(made, made[1:])):
        raise ProbeError(f"{document.name}: the steps of its accesses do not rise")
    interrupts = _levels(form, "interrupt", "region", document.name)
    for line in interrupts:
        if line["line"] not in regions:
            raise ProbeError(f"{document.name}: the board has no region '{line['line']}' with an interrupt line")
    return {
        "name": name, "interrupts": interrupts, "written": _written(form, board, regions, document.name), "disk": _disk(form, board, document.name), "passages": _passages(form, board, document.name), "image": image, "end": ends[0], "steps": int(S.field(form, "steps")), "registers": registers,
        "accesses": accesses, "signals": _levels(form, "signal", "line", document.name), "asks": _asks(form, accesses, document.name),
        "serial_input": (_optional(form, "serial_input") or "").encode(), "console": (_optional(form, "console") or "").encode(),
        "arrives": [_frame(str(f[1]), document.name) for f in S.children(form, "arrives")],
        "sent": [_frame(str(f[1]), document.name) for f in S.children(form, "sent")],
        "inputs": (source, document)}


# --------------------------------------------------------------------------- the Rust table

def _hex(value: int) -> str:
    digits = f"{value:x}"
    head = len(digits) % 4
    return "0x" + "_".join(([digits[:head]] if head else []) + [digits[i:i + 4] for i in range(head, len(digits), 4)])


def _bytes(data: bytes) -> str:
    return "&[" + ", ".join(f"0x{b:02x}" for b in data) + "]"


def _place(region: str) -> str:
    return "Place::" + ("Nowhere" if region == "none" else region.capitalize())


def _access(a: dict) -> str:
    kind = {"load": "Load", "store": "Store", "atomic-load": "AtomicLoad"}[a["kind"]]
    data = f", data: {_hex(a['value'])}" if kind == "Store" else ""
    answer = (f"Err({REFUSALS[a['refused']]})" if a["refused"] else "Ok(Response::StoreDone)" if kind == "Store"
              else f"Ok(Response::Load({_hex(a['value'])}))")
    step = "None" if a["step"] is None else f"Some({a['step']})"
    return (f"            Access {{ place: {_place(a['place'])}, request: Request::{kind} {{ width: AccessWidth::{a['width']}, "
            f"addr: {_hex(a['addr'])}{data} }}, answer: {answer}, step: {step}, source: {json.dumps(a['source'], ensure_ascii=False)} }},")


def _signal(s: dict) -> str:
    return (f"            Signal {{ after: {s['after']}, line: {LINES[s['line']]}, high: {str(s['level'] == 1).lower()}, "
            f"source: {json.dumps(s['source'], ensure_ascii=False)} }},")


def _source(of: dict) -> str:
    return f"source: {json.dumps(of['source'], ensure_ascii=False)}"


def _level(s: dict) -> str:
    return f"            Level {{ after: {s['after']}, place: {_place(s['line'])}, high: {str(s['level'] == 1).lower()}, {_source(s)} }},"


def _piece(w: dict) -> str:
    return f"            Written {{ after: {w['after']}, place: {_place(w['place'])}, addr: {_hex(w['addr'])}, bytes: {_bytes(w['bytes'])}, {_source(w)} }},"


def _sectors(disk: dict, when: str) -> str:
    return f"Sectors {{ count: {disk['count']}, hold: &[{', '.join(f'({n}, {_bytes(data)})' for n, data in disk[when])}] }}"


def _wire(passages: list[tuple[int, bytes]]) -> str:
    return f"&[{', '.join(f'({after}, {_bytes(data)})' for after, data in passages)}]"


def render(board: dict, encoding: Path, rel) -> str:
    """`probes.rs`: who owns each part, and every probe. `rel` shortens a path for the header."""
    asm = Assembler(encoding)
    probes = [read(board, name, asm) for name in names(board["dir"])]
    inputs = [board["dir"] / "board.sexp"] + [path for p in probes for path in p["inputs"]]
    units = {d["id"]: d["unit"] for d in board["devices"]}
    out = ["// GENERATED by scripts/gen_board.py (scripts/gen_probes.py); do not edit (OWN-03). `make sources` writes it, and the",
           "// BOARD-GEN doctrine refuses drift. From:"]
    out += [f"//   {rel(path)} (sha256 {hashlib.sha256(path.read_bytes()).hexdigest()})" for path in inputs]
    for name, what, value in (("PROCESSOR", "The unit that owns the processor.", board["processor"]["unit"]),
                              ("CONTRACT", "The contract between the processor and the board.", board["processor"]["contract"]),
                              ("BOARD", "The board, which owns its composition.", board["id"])):
        out += ["", f"/// {what}", f'pub const {name}: &str = "{value}";']
    out += ["", "/// Each device region's place and the unit that owns the device.", "pub const DEVICES: &[(Place, Region, &str)] = &["]
    out += [f"    ({_place(r['name'])}, map::{r['name'].upper()}, \"{units[r['device']]}\")," for r in board["regions"] if r["device"]]
    out += ["];", "", "/// The probes, by name.", "#[rustfmt::skip]", "pub const PROBES: &[Probe] = &["]
    for p in probes:
        out += ["    Probe {", f'        name: "{p["name"]}",', f"        image: {_bytes(p['image'])},", f"        end: {_hex(p['end'])},",
                f"        steps: {p['steps']},", f"        serial_input: {_bytes(p['serial_input'])},",
                f"        arrives: &[{', '.join(_bytes(f) for f in p['arrives'])}],", "        accesses: &["]
        out += [_access(a) for a in p["accesses"]]
        out += ["        ],", "        signals: &["] + [_signal(s) for s in p["signals"]]
        out += ["        ],", "        levels: &["] + [_level(s) for s in p["interrupts"]] + ["        ],", "        written: &["] + [_piece(w) for w in p["written"]]
        out += ["        ],", f"        disk: [{_sectors(p['disk'], 'before')}, {_sectors(p['disk'], 'after')}],"]
        out += [f"        network: [{_wire(p['passages']['arrives'])}, {_wire(p['passages']['leaves'])}],"]
        out += [f"        asks: {p['asks']},", f"        registers: &[{', '.join(f'({r}, {_hex(v)})' for r, v in p['registers'])}],",
                f"        console: {_bytes(p['console'])},", f"        sent: &[{', '.join(_bytes(f) for f in p['sent'])}],", "    },"]
    return "\n".join(out + ["];"]) + "\n"


# --------------------------------------------------------------------------- the controls

GOOD_PROGRAM = """      lui  x5, 0x10010
      lw   x6, x5, 0x18
done: jal  x0, done
"""
GOOD = """(probe (program "p.s") (steps 9)
  (arrives "FRAME")
  (access (region "uart0") (kind load) (offset "0x18") (value "0x121") (derivation "d") (source "s"))
  (register (reg "x6") (value "0x121") (derivation "d")))
"""
SIGNAL = '(signal (line machine-timer) (level 1) (after 4) (derivation "d") (source "s"))'
ASKS = '(asks (status pass) (code 7) (derivation "d") (source "s"))'
LINE = '(interrupt (region "uart0") (level 1) (after 4) (derivation "d") (source "s"))'
WRITTEN = '(written (region "uart0") (after 5) (address "0x80000ff0") (bytes "0a0b") (zeros 14) (derivation "d") (source "s"))'
DISK = '(disk (sectors 2) (sector (number 1) (before "0c") (after "0d0e") (derivation "d")))'
PASSAGE = f'(passage (way arrives) (after 5) (bytes "{"0a" * 14}") (derivation "d") (source "s"))'
STORE = '(access (region "uart0") (kind store) (offset "0x18") (value "0x1") (derivation "d") (source "s"))'


def _selftest() -> int:
    import tempfile
    frame = bytes(range(60))
    good = GOOD.replace("FRAME", (frame + zlib.crc32(frame).to_bytes(4, "little")).hex())
    board = {"id": "b", "processor": {"unit": "p", "contract": "c"}, "devices": [{"id": "uart0", "unit": "u", "kind": "virtio-blk"}, {"id": "net0", "unit": "n", "kind": "virtio-net"}], "regions": [
        {"name": "ram0", "base": ENTRY, "size": 0x1000, "device": None}, {"name": "uart0", "base": 0x1001_0000, "size": 0x1000, "device": "uart0"}]}
    value = '(value "0x121") (derivation'

    def at(first: str, second: str, clock: bool = False) -> str:
        text = also(STORE.replace("(deriv", second + " (deriv")).replace(value, '(value "0x121") ' + first + " (derivation", 1)
        return text + (";; clock\n" if clock else "")

    def also(*forms: str) -> str:
        return good.replace("  (register", "  " + " ".join(forms) + "\n  (register")

    arms = [   # what is wrong, the program, the document, and the refusal's words
        ("nothing", GOOD_PROGRAM, good, None),
        ("no expectations", GOOD_PROGRAM, None, "has no expectations"),
        ("no program", None, good, "has no program"),
        ("another program", GOOD_PROGRAM, good.replace('"p.s"', '"q.s"'), "states the program q.s"),
        ("a program that does not assemble", GOOD_PROGRAM.replace("lw ", "lx "), good, "does not assemble"),
        ("no end", GOOD_PROGRAM.replace("done: jal  x0, done", ""), good, "0 jumps to themselves"),
        ("two ends", GOOD_PROGRAM + "also: jal x0, also\n", good, "2 jumps to themselves"),
        ("an unknown region", GOOD_PROGRAM, good.replace('"uart0"', '"uart9"'), "no region 'uart9'"),
        ("RAM named as a region", GOOD_PROGRAM, good.replace('"uart0"', '"ram0"'), "no region 'ram0'"),
        ("an offset past the region", GOOD_PROGRAM, good.replace('"0x18"', '"0xffe"'), "outside the region"),
        ("a value that is too wide", GOOD_PROGRAM, good.replace('"0x121") (der', '"0x100000000") (der', 1), "wider than 32 bits"),
        ("no value", GOOD_PROGRAM, good.replace(value, "(derivation", 1), "neither a value nor a refusal"),
        ("a store without its data", GOOD_PROGRAM, good.replace("(kind load)", "(kind store)").replace(value, "(refused access-fault) (derivation", 1),
         "neither a value nor a refusal"),
        ("a refused load with a value", GOOD_PROGRAM, good.replace(value, '(value "0x1") (refused access-fault) (derivation', 1), "returns no value"),
        ("a register that does not exist", GOOD_PROGRAM, good.replace('"x6"', '"x32"'), "not a register"),
        ("a register that cannot change", GOOD_PROGRAM, good.replace('"x6"', '"x0"'), "not a register"),
        ("a frame with a wrong check sequence", GOOD_PROGRAM, good.replace('(arrives "00', '(arrives "01'), "check sequence"),
        ("steps that rise", GOOD_PROGRAM, at("(step 1)", "(step 2)"), None),
        ("steps that do not rise", GOOD_PROGRAM, at("(step 2)", "(step 2)"), "do not rise"),
        ("no step on a board with a clock", GOOD_PROGRAM, at("", "", clock=True), "states its one step"),
        ("two values in one step", GOOD_PROGRAM, at("(step 1)", '(step 2) (value "0x2")', clock=True), "states its one step"),
        ("levels in order and a request", GOOD_PROGRAM, also(STORE, SIGNAL, SIGNAL.replace("level 1", "level 0"), ASKS), None),
        ("a level that is neither 0 nor 1", GOOD_PROGRAM, also(SIGNAL.replace("level 1", "level 2")), "a level is 0 or 1"),
        ("levels out of order", GOOD_PROGRAM, also(SIGNAL, SIGNAL.replace("after 4", "after 3")), "after 3 steps is listed below one after 4"),
        ("a request without a store", GOOD_PROGRAM, also(ASKS), "its last access is no store"),
        ("a request by a refused store", GOOD_PROGRAM, also(STORE.replace("(deriv", "(refused access-fault) (deriv"), ASKS), "its last access is no store"),
        ("a reset with a code", GOOD_PROGRAM, also(STORE, ASKS.replace("pass", "reset")), "a reset has no code"),
        ("a code that is too wide", GOOD_PROGRAM, also(STORE, ASKS.replace("code 7", "code 65536")), "more than 16 bits"),
        ("a line, a write and a disk", GOOD_PROGRAM, also(LINE, LINE.replace("level 1", "level 0"), WRITTEN, DISK), None),
        ("a line of no region", GOOD_PROGRAM, also(LINE.replace("uart0", "uart9")), "with an interrupt line"),
        ("a line that is neither 0 nor 1", GOOD_PROGRAM, also(LINE.replace("level 1", "level 2")), "a level is 0 or 1"),
        ("a write of no region", GOOD_PROGRAM, also(WRITTEN.replace("uart0", "ram0")), "that could write"),
        ("a write past the end of RAM", GOOD_PROGRAM, also(WRITTEN.replace("zeros 14", "zeros 15")), "are not in RAM"),
        ("a write that is no hexadecimal", GOOD_PROGRAM, also(WRITTEN.replace("0a0b", "0a0")), "in hexadecimal"),
        ("writes out of order", GOOD_PROGRAM, also(WRITTEN, WRITTEN.replace("after 5", "after 4")), "listed below something later"),
        ("a sector past the end", GOOD_PROGRAM, also(DISK.replace("number 1", "number 2")), "the disk ends before it"),
        ("a sector listed twice", GOOD_PROGRAM, also(DISK[:-1] + DISK[18:]), "listed twice"),
        ("a sector that is too long", GOOD_PROGRAM, also(DISK.replace("0d0e", "0d" * 513)), "513 bytes, more than 512"),
        ("a disk on a board without one", GOOD_PROGRAM, also(DISK) + ";; no devices\n", "the board has no disk"),
        ("packets each way", GOOD_PROGRAM, also(PASSAGE, PASSAGE.replace("arrives", "leaves").replace("after 5", "after 1")), None),
        ("packets out of order", GOOD_PROGRAM, also(PASSAGE, PASSAGE.replace("after 5", "after 4")), "listed below a later one"),
        ("a packet before the first step", GOOD_PROGRAM, also(PASSAGE.replace("after 5", "after 0")), "before the first step"),
        ("a packet that is too short", GOOD_PROGRAM, also(PASSAGE.replace("0a" * 14, "0a" * 13)), "a packet of 13 bytes"),
        ("a packet that is too long", GOOD_PROGRAM, also(PASSAGE.replace("0a" * 14, "0a" * 1515)), "a packet of 1515 bytes"),
        ("a packet on a board without that network", GOOD_PROGRAM, also(PASSAGE) + ";; no devices\n", "no such network"),
        ("a document the schema refuses", GOOD_PROGRAM, good.replace("(steps 9)", ""), "refused by probe.sexp")]
    failed = []
    (REPO / "target").mkdir(exist_ok=True)
    for what, program, document, words in arms:
        with tempfile.TemporaryDirectory(dir=REPO / "target") as tmp:
            folder = Path(tmp) / "probes"
            folder.mkdir()
            (Path(tmp) / "board.sexp").write_text("")
            if program is not None:
                (folder / "p.s").write_text(program)
            if document is not None:
                (folder / f"p{SUFFIX}").write_text(document)
            try:
                timers = {"device": "uart0"} if ";; clock" in (document or "") else None
                devices = [{**board["devices"][0], "kind": "uart"}] if ";; no devices" in (document or "") else board["devices"]
                text = render({**board, "devices": devices, "timers": timers, "dir": Path(tmp)}, REPO / "profiles/rv64gc-lab-v0/encoding.sexp", lambda path: path.name)
                parts = ['name: "p"', "addr: 0x1001_0018", "end: 0x8000_0008"]
                parts += ["Signal { after: 4, line: Line::MachineTimer, high: true"] if SIGNAL in (document or "") else ["signals: &[\n        ]"]
                parts += ["Level { after: 4, place: Place::Uart0, high: false", "addr: 0x8000_0ff0, bytes: &[0x0a, 0x0b, 0x00,",
                          "disk: [Sectors { count: 2, hold: &[(1, &[0x0c])] }, Sectors { count: 2, hold: &[(1, &[0x0d, 0x0e])] }]"] if DISK in (document or "") else ["count: 0, hold: &[]"]
                packet = "&[" + ", ".join(["0x0a"] * 14) + "]"
                parts += [f"network: [&[(5, {packet})], &[(1, {packet})]]" if PASSAGE in (document or "") else "network: [&[], &[]]"]
                parts += ["asks: Some(Ask::Pass(7))"] if ASKS in (document or "") else ["asks: None"]
                said = None if all(part in text for part in parts) else "a wrong table"
            except ProbeError as exc:
                said = str(exc)
        if (said is None) != (words is None) or (words and words not in said):
            failed.append(f"{what}: expected {words!r}, got {said!r}")
    for line in failed:
        print(f"gen_probes --self-test: MISS {line}")
    print(f"gen_probes --self-test: {len(arms) - len(failed)} pass / {len(failed)} fail")
    return 1 if failed else 0


if __name__ == "__main__":
    if sys.argv[1:] != ["--self-test"]:
        sys.exit("usage: gen_probes.py --self-test   (scripts/gen_board.py writes probes.rs)")
    sys.exit(_selftest())
