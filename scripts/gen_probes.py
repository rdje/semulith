"""The firmware probes of a board as a Rust table (P5-BOARD.5 d): the part of `scripts/gen_board.py` that writes
`probes.rs` for a board with a `probes/` directory.

A probe is two authored files: `probes/<name>.s`, a program, and `probes/<name>.probe.sexp`, every access it makes outside
RAM with the answer the datasheets and the board's decisions require (`schema/probe.sexp`). The program is assembled with
the board's own processor's encoding. A region name and an offset become an address through `board.sexp`, so the
expectations hold no address of their own.

Refused, by name: a program without its expectations or the reverse, a program that does not assemble or has not exactly
one jump to itself, a region the board does not have, an offset outside it, a value wider than its access, an access with
neither a value nor a refusal, a refused load that states a value, a register that is not x1 to x31, and a frame whose
check sequence is wrong (checked with zlib, which no model uses).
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


def _accesses(form, regions: dict[str, dict], what: str) -> list[dict]:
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
    base = 0 if region == "none" else regions[region]["base"]
    return [{"place": region, "kind": kind, "width": width, "addr": base + offset, "value": v, "refused": refused,
             "source": str(S.field(form, "source"))} for v in values or [None]]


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
    return {
        "name": name, "image": image, "end": ends[0], "steps": int(S.field(form, "steps")), "registers": registers,
        "accesses": [a for f in S.children(form, "access") for a in _accesses(f, regions, document.name)],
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
    return (f"            Access {{ place: {_place(a['place'])}, request: Request::{kind} {{ width: AccessWidth::{a['width']}, "
            f"addr: {_hex(a['addr'])}{data} }}, answer: {answer}, source: {json.dumps(a['source'], ensure_ascii=False)} }},")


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
        out += ["        ],", f"        registers: &[{', '.join(f'({r}, {_hex(v)})' for r, v in p['registers'])}],",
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


def _selftest() -> int:
    import tempfile
    frame = bytes(range(60))
    good = GOOD.replace("FRAME", (frame + zlib.crc32(frame).to_bytes(4, "little")).hex())
    board = {"id": "b", "processor": {"unit": "p", "contract": "c"}, "devices": [{"id": "uart0", "unit": "u"}], "regions": [
        {"name": "ram0", "base": ENTRY, "size": 0x1000, "device": None}, {"name": "uart0", "base": 0x1001_0000, "size": 0x1000, "device": "uart0"}]}
    value = '(value "0x121") (derivation'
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
                text = render({**board, "dir": Path(tmp)}, REPO / "profiles/rv64gc-lab-v0/encoding.sexp", lambda path: path.name)
                said = None if 'name: "p"' in text and "addr: 0x1001_0018" in text and "end: 0x8000_0008" in text else "a wrong table"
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
