#!/usr/bin/env python3
"""Fetch, build and run a whole software system on a modelled board (systems/<id>/system.sexp, P6-LINUX.1).

  linux_system.py --fetch <id>    download what the document names into .app-data/systems/, checked by size and SHA-256 (needs the network)
  linux_system.py --build <id>    write generated/systems/<id>/: the device tree, the initial RAM disk, and one ELF that holds the whole system
  linux_system.py --run <id>      run the ELF with `semulith board run`, keep the console, and judge it by the document's `expect`
  linux_system.py --check         every document of systems/ fits its schema, and its device tree describes the board it names: regions, sizes and clock
  linux_system.py --self-test     the controls, offline, on synthetic archives

The same inputs give the same bytes: no clock, no host name and no file order of this computer reaches the image. Downloads are read as data only."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import io
from pathlib import Path
import re
import struct
import subprocess
import sys
import tarfile
import urllib.request

import check_sexp_schema as Schema
import sexp as S

ROOT = Path(__file__).resolve().parent.parent
BUILD = "generated/systems"
STORE = ".app-data/systems"
DOWNLOAD_BYTES = 512 * 1024 * 1024


class Refused(Exception):
    """An input, a document or a run that is not what it must be."""


def require(ok: bool, why: str) -> None:
    if not ok:
        raise Refused(why)


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


# --- the document -----------------------------------------------------------------------------------------------------------------------------------
def one(form, name: str, default=None):
    found = [f[1] for f in form if isinstance(f, list) and f and str(f[0]) == name]
    require(len(found) <= 1, f"{name}: stated {len(found)} times")
    require(found or default is not None, f"{name}: missing")
    return found[0] if found else default


def forms(form, name: str) -> list:
    return [f for f in form if isinstance(f, list) and f and str(f[0]) == name]


def read(system: str, root: Path = ROOT) -> dict:
    folder = root / "systems" / system
    tree = next(f for f in S.read_file(folder / "system.sexp") if isinstance(f, list) and str(f[0]) == "system")
    require(str(one(tree, "id")) == system, f"{system}: the document names {one(tree, 'id')}")
    downloads = {}
    for d in forms(tree, "download"):
        role = str(one(d, "role"))
        require(role not in downloads, f"two downloads for {role}")
        downloads[role] = dict(url=str(one(d, "url")), size=int(one(d, "byte_size")), sha256=str(one(d, "sha256")), member=str(one(d, "member", "")),
                               packing=str(one(d, "packing", "")), content=str(one(d, "content_sha256", "")))
    require(set(downloads) == {"firmware", "kernel", "root"}, f"a system needs a firmware, a kernel and a root, not {sorted(downloads)}")
    place, expect = forms(tree, "place")[0], forms(tree, "expect")[0]
    known = dict(id=system, folder=folder, board=str(one(tree, "board")), downloads=downloads, device_tree=folder / str(one(tree, "device_tree")),
                first=folder / str(one(tree, "first_program")), session=folder / said if (said := str(one(tree, "session", ""))) else None, arguments=str(one(tree, "boot_arguments")), image=str(one(tree, "image_sha256")),
                place={k: int(str(one(place, k)), 16) for k in ("kernel", "root", "start", "device_tree")},
                lines=[str(f[1]) for f in forms(expect, "line")], never=[str(f[1]) for f in forms(expect, "never")],
                status=int(one(expect, "exit_status")), bound=int(one(expect, "step_bound")), restarts=int(one(expect, "restarts", 0)), shared=int(one(expect, "shared_least", 0)))
    return known | {"findings": findings(known)}


def findings(system: dict) -> list[dict]:
    """What the boot said about the machine below it, from findings.sexp beside the document; empty where there is none."""
    path = system["folder"] / "findings.sexp"
    tree = next((f for f in S.read_file(path) if isinstance(f, list) and str(f[0]) == "findings"), []) if path.is_file() else []
    where = lambda form, name: [(str(one(f, "file")), f) for f in forms(form, name)]  # noqa: E731
    return [dict(id=str(one(f, "id")), lines=[str(line[1]) for line in forms(f, "line")], guard=[(file, str(one(g, "text"))) for file, g in where(f, "guard")],
                 amended=[file for file, _ in where(f, "amended")], right=str(one(f, "right", ""))) for f in forms(tree, "finding")]


def routed(system: dict, root: Path = ROOT) -> list[str]:
    """What is wrong with a system's findings: a failure has one end, a place that holds the fact, and is not repaired in the system that showed it."""
    path = system["folder"] / "findings.sexp"
    if not path.is_file():
        return []
    faults = [str(error) for error in Schema.validate_file(path, *Schema.load_schema(ROOT / "schema" / "findings.sexp"))]
    if faults:
        return faults
    told = findings(system)
    faults += [f"two findings are named {name}" for name in sorted({f["id"] for f in told}) if [f["id"] for f in told].count(name) > 1]
    for f in told:
        if bool(f["amended"]) == bool(f["right"]):
            faults.append(f"{f['id']}: a finding ends in a file that was amended or in a line that is right, and this has {'both' if f['right'] else 'neither'}")
        if f["right"] and not f["lines"]:
            faults.append(f"{f['id']}: it changes nothing and accounts for no line of the kernel")
        for file, text in f["guard"]:
            if not (root / file).is_file() or text not in (root / file).read_text():
                faults.append(f"{f['id']}: {file} does not hold {text!r}")
        for file in f["amended"]:
            if not (root / file).is_file():
                faults.append(f"{f['id']}: {file} is not there")
            if (root / file).resolve().is_relative_to((root / "systems").resolve()) and (root / file).parent != root / "systems":
                faults.append(f"{f['id']}: {file} belongs to the system that showed the failure; its owner is below it")
    return faults


def board(name: str, root: Path = ROOT) -> dict:
    """What a system needs to know of its board, from the board's own definition: each region (base, size), its RAM (start, end), and its clock's rate."""
    tree = next(f for f in S.read_file(root / "profiles" / name / "board.sexp") if isinstance(f, list) and str(f[0]) == "board")
    regions = [(int(str(one(r, "base")), 16), int(str(one(r, "size")), 16), str(one(r, "kind"))) for r in forms(forms(tree, "memory-map")[0], "region")]
    memory = [(base, base + size) for base, size, kind in regions if kind == "ram"]
    require(len(memory) == 1, f"{name}: a system is placed in one RAM region, and the board has {len(memory)}")
    return dict(regions={(base, size) for base, size, _ in regions}, ram=memory[0], hertz=int(one(forms(tree, "timers")[0], "frequency-hz", 0)))


MARKS = ("@BOOT_ARGUMENTS@", "@ROOT_START@", "@ROOT_END@")
NODE = re.compile(r"@([0-9a-f]+) \{[^{}]*?\breg = <0x0 0x([0-9a-f]+) 0x0 0x([0-9a-f]+)>")


def described(text: str, of: dict) -> list[str]:
    """Where a device tree and the board's definition differ: a kernel drives what the tree says, so a region too many or a wrong size is a fault of the system."""
    faults, nodes = [], [tuple(int(v, 16) for v in found) for found in NODE.findall(text)]
    faults += [f"the node @{unit:x} says that it starts at {base:#x}" for unit, base, _ in nodes if unit != base]
    said = {(base, size) for _, base, size in nodes}
    faults += [f"it has a region at {base:#x} of {size:#x} bytes, and the board has none such" for base, size in sorted(said - of["regions"])]
    faults += [f"it lacks the board's region at {base:#x} of {size:#x} bytes" for base, size in sorted(of["regions"] - said)]
    if f"timebase-frequency = <{of['hertz']}>;" not in text:
        faults.append(f"it does not give the clock's rate, {of['hertz']} Hz")
    return faults


def check(root: Path = ROOT) -> list[str]:
    """What is wrong with the documents of systems/, by name. Offline: a download's bytes are judged where they are used."""
    faults = []
    constructs, operators = Schema.load_schema(ROOT / "schema" / "system.sexp")
    folders = sorted(p for p in (root / "systems").iterdir() if p.is_dir())
    require(bool(folders), "systems/ holds no system")
    for folder in folders:
        try:
            refused = Schema.validate_file(folder / "system.sexp", constructs, operators)
            if refused:
                faults += [f"{folder.name}: {error}" for error in refused]
                continue
            system = read(folder.name, root)
        except (Refused, OSError, ValueError, S.SexpError) as error:
            faults.append(f"{folder.name}: {error}")
            continue
        of = None
        if (root / "profiles" / system["board"] / "board.sexp").is_file():
            of = board(system["board"], root)
        else:
            faults.append(f"{folder.name}: its board {system['board']} is not one of profiles/")
        for path in (system["device_tree"], system["first"], system["session"]):
            if path and not path.is_file():
                faults.append(f"{folder.name}: {path.name} is missing")
        if system["device_tree"].is_file():
            text = system["device_tree"].read_text()
            faults += [f"{folder.name}: {system['device_tree'].name} holds {mark} {text.count(mark)} times, not once" for mark in MARKS if text.count(mark) != 1]
            if f'model = "{system["board"]}"' not in text:
                faults.append(f"{folder.name}: {system['device_tree'].name} describes another board than {system['board']}")
            faults += [f"{folder.name}: {system['device_tree'].name}: {fault}" for fault in (described(text, of) if of else [])]
        faults += [f"{folder.name}: findings.sexp: {fault}" for fault in routed(system, root)]
        said = system["first"].read_text() if system["first"].is_file() else ""
        if not system["lines"] or not system["never"]:
            faults.append(f"{folder.name}: it expects nothing, so any run would pass")
        elif said and not any(line in said for line in system["lines"]):
            faults.append(f"{folder.name}: it expects no line that {system['first'].name} prints, so a kernel's banner would pass")
    return faults


# --- the downloads ----------------------------------------------------------------------------------------------------------------------------------
def stored(system: dict, role: str, root: Path = ROOT) -> Path:
    d = system["downloads"][role]
    return root / STORE / (d["sha256"][:16] + "-" + d["url"].rsplit("/", 1)[1])


def fetch(system: dict, root: Path = ROOT, opener=urllib.request.urlopen) -> list[str]:
    said = []
    for role, d in system["downloads"].items():
        path = stored(system, role, root)
        if not path.is_file():
            with opener(d["url"]) as answer:
                data = answer.read(DOWNLOAD_BYTES + 1)
            require((len(data), sha(data)) == (d["size"], d["sha256"]), f"{d['url']}: {len(data)} bytes, SHA-256 {sha(data)}; the document names {d['size']} and {d['sha256']}")
            path.parent.mkdir(parents=True, exist_ok=True)
            part = path.with_name(path.name + ".part")
            part.write_bytes(data)
            part.rename(path)
        said.append(f"{role}: {path.name}")
        content(system, role, root)
    return said


def content(system: dict, role: str, root: Path = ROOT) -> bytes:
    """The bytes a role brings: the whole download, or the member taken out of it, checked again at every use."""
    d, path = system["downloads"][role], stored(system, role, root)
    require(path.is_file(), f"{role}: {path.name} is absent here; `python3 scripts/linux_system.py --fetch {system['id']}` downloads it")
    data = path.read_bytes()
    require((len(data), sha(data)) == (d["size"], d["sha256"]), f"{role}: {path.name} is not the file the document names")
    if d["member"]:
        with tarfile.open(fileobj=io.BytesIO(data)) as archive:
            found = [m for m in archive if m.name.removeprefix("./") == d["member"]]
            require(len(found) == 1 and found[0].isfile(), f"{role}: the archive holds {d['member']} {len(found)} times")
            data = archive.extractfile(found[0]).read()
    if d["packing"] == "gzip":
        data = gzip.decompress(data)
    if d["content"]:
        require(sha(data) == d["content"], f"{role}: the file taken out has SHA-256 {sha(data)}; the document names {d['content']}")
    return data


# --- the image --------------------------------------------------------------------------------------------------------------------------------------
def initial_ram_disk(archive: bytes, first: bytes) -> bytes:
    """The root archive as a `newc` cpio, with the first program as /init, /dev/console, and /sums: the SHA-256 of each file as computed here."""
    out, number, sums = bytearray(), 0, []

    def add(name: str, mode: int, data: bytes = b"", device: tuple[int, int] = (0, 0)) -> None:
        nonlocal number
        number += 1
        text = name.encode() + b"\0"
        fields = (number, mode, 0, 0, 1, 0, len(data), 0, 0, *device, len(text), 0)
        out.extend(("070701" + "".join(f"{v:08x}" for v in fields)).encode() + text)
        out.extend(bytes(-len(out) % 4))
        out.extend(data)
        out.extend(bytes(-len(out) % 4))

    with tarfile.open(fileobj=io.BytesIO(archive)) as tree:
        for m in tree:
            name = m.name.removeprefix("./").strip("/")
            if not name or name == "." or name in ("init", "sums"):
                continue
            require(".." not in name.split("/"), f"the root archive names {name}")
            if m.isdir():
                add(name, 0o040000 | m.mode)
            elif m.issym():
                add(name, 0o120777, m.linkname.encode())
            elif m.isfile() or m.islnk():
                data = tree.extractfile(m).read()
                add(name, 0o100000 | m.mode, data)
                sums.append(f"{sha(data)}  /{name}\n")
    add("sums", 0o100644, "".join(sums).encode())
    add("init", 0o100755, first)
    add("dev/console", 0o020600, b"", (5, 1))
    add("TRAILER!!!", 0)
    return bytes(out)


def loaded(elf: bytes, ram: tuple[int, int]) -> tuple[int, list]:
    """The entry and the loaded parts (address, bytes, size in memory) of a 64-bit RISC-V ELF; one linked at 0 is position-independent and goes to RAM."""
    require(elf[:6] == b"\x7fELF\x02\x01" and struct.unpack_from("<H", elf, 18)[0] == 243, "the firmware is not a 64-bit RISC-V ELF")
    entry, headers = struct.unpack_from("<QQ", elf, 24)
    size, count = struct.unpack_from("<HH", elf, 54)
    parts = []
    for i in range(count):
        kind, _, offset, _, physical, in_file, in_memory, _ = struct.unpack_from("<IIQQQQQQ", elf, headers + i * size)
        if kind == 1 and in_memory:
            require(offset + in_file <= len(elf) and in_file <= in_memory, "a firmware part lies outside its file")
            parts.append((physical, elf[offset:offset + in_file], in_memory))
    if entry < ram[0]:
        entry, parts = entry + ram[0], [(at + ram[0], data, n) for at, data, n in parts]
    return entry, parts


def constant(register: int, value: int) -> list[int]:
    """Instructions that put an unsigned 32-bit value in a register: lui, addi, then two shifts that clear the sign's copies."""
    high = (value + 0x800) >> 12 & 0xFFFFF
    return [high << 12 | register << 7 | 0x37, (value & 0xFFF) << 20 | register << 15 | register << 7 | 0x13,
            32 << 20 | register << 15 | 1 << 12 | register << 7 | 0x13, 32 << 20 | register << 15 | 5 << 12 | register << 7 | 0x13]


def pack(firmware: bytes, tree: bytes, kernel: bytes, root: bytes, place: dict, ram: tuple[int, int]) -> tuple[bytes, list]:
    """One ELF: the firmware's parts, the kernel, the RAM disk, the device tree, and a start that hands them over as OpenSBI's `fw_dynamic` expects
    (a0 = hart 0, a1 = the device tree, a2 = struct fw_dynamic_info: magic, version 2, the next address, supervisor mode)."""
    entry, parts = loaded(firmware, ram)
    start = place["start"]
    code = constant(11, place["device_tree"]) + constant(5, entry) + constant(12, start + 0x100) + [0x00000513, 5 << 15 | 0x67]
    block = b"".join(struct.pack("<I", w) for w in code).ljust(0x100, b"\0") + struct.pack("<6Q", 0x4942534F, 2, place["kernel"], 1, 0, 0)
    parts += [(place["kernel"], kernel, len(kernel)), (place["root"], root, len(root)), (place["device_tree"], tree, len(tree)), (start, block, len(block))]
    parts.sort()
    for (at, _, n), (after, _, _) in zip(parts, parts[1:]):
        require(at + n <= after, f"the part at {at:#x} runs into the one at {after:#x}")
    require(ram[0] <= parts[0][0] and parts[-1][0] + parts[-1][2] <= ram[1], "a part lies outside the board's RAM")
    # the kernel's own header says how much memory it needs beyond its file (Documentation/arch/riscv/boot-image-header.rst: image_size at 16)
    require(kernel[0x38:0x3C] == b"RSC\x05", "the kernel has no RISC-V image header")
    needs = struct.unpack_from("<Q", kernel, 16)[0]
    require(place["kernel"] % 0x20_0000 == 0 and place["kernel"] + needs <= place["root"], f"the kernel needs {needs:#x} bytes from a 2 MiB boundary, and the RAM disk is in them")
    head, data = b"", b""
    first = 64 + 56 * len(parts)
    for at, payload, n in parts:
        head += struct.pack("<IIQQQQQQ", 1, 7, first + len(data), at, at, len(payload), n, 8)
        data += payload
    ident = b"\x7fELF\x02\x01\x01" + bytes(9)
    header = struct.pack("<HHIQQQIHHHHHH", 2, 243, 1, start, 64, first + len(data), 0, 64, 56, len(parts), 64, 2, 1)
    return ident + header + head + data + bytes(128), parts


def device_tree(system: dict, root_bytes: int) -> bytes:
    """The board's description for the kernel, compiled by `dtc`: the document's boot arguments and where the RAM disk lies are filled in."""
    text = system["device_tree"].read_text()
    start = system["place"]["root"]
    for mark, value in zip(MARKS, (system["arguments"], f"0x{start:x}", f"0x{start + root_bytes:x}")):
        require(text.count(mark) == 1, f"{system['device_tree'].name} holds {mark} {text.count(mark)} times")
        text = text.replace(mark, value)
    try:
        done = subprocess.run(["dtc", "-q", "-I", "dts", "-O", "dtb"], input=text.encode(), capture_output=True, check=False)
    except FileNotFoundError:
        raise Refused("`dtc`, the device tree compiler, is not installed here") from None
    require(done.returncode == 0, f"dtc refuses the device tree: {done.stderr.decode(errors='replace').strip()[:300]}")
    return done.stdout


def build(system: dict, root: Path = ROOT) -> str:
    archive = content(system, "root", root)
    disk = initial_ram_disk(archive, system["first"].read_bytes())
    image, parts = pack(content(system, "firmware", root), device_tree(system, len(disk)), content(system, "kernel", root), disk, system["place"],
                        board(system["board"], root)["ram"])
    folder = root / BUILD / system["id"]
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "system.elf").write_bytes(image)
    require(sha(image) == system["image"], f"the image built here has SHA-256 {sha(image)}; the document names {system['image']}")
    return f"{(folder / 'system.elf').relative_to(root)}: {len(image)} bytes in {len(parts)} parts, the bytes the document names"


# --- the run ----------------------------------------------------------------------------------------------------------------------------------------
SHARED = re.compile(r"^the timer took the processor from a program (\d+) times, and another went on (\d+) times$", re.MULTILINE)


# A line of the kernel's own (they begin with its clock) that complains.
COMPLAINT = re.compile(r"^\[ *\d+\.\d+\] .*\b(?:error|fail|failed|failure|warning|bug|oops|panic|not found|not present|not supported|unable|cannot|illegal|unhandled|timed out|lockup|slow)\b.*",
                       re.IGNORECASE | re.MULTILINE)


def judge(system: dict, console: str, status: int, report: str = "") -> list[str]:
    """What the run lacks of the document's `expect` (the lines in their order, the texts that must be absent, the exit status), and what the kernel complains of that no finding owns."""
    faults, at = [], 0
    for line in system["lines"]:
        found = console.find(line, at)
        if found < 0:
            faults.append(f"the console never shows {line!r}" + (" after the line before it" if line in console else ""))
        else:
            at = found + len(line)
    faults += [f"the console shows {text!r}" for text in system["never"] if text in console]
    if status != system["status"]:
        faults.append(f"the command ended with {status}, and the document says {system['status']}")
    owned = [line for f in system["findings"] for line in f["lines"]]
    faults += [f"the kernel complains, and no finding owns it: {said.strip()!r}" for said in dict.fromkeys(COMPLAINT.findall(console)) if not any(line in said for line in owned)]
    faults += [f"a finding accounts for {line!r}, and the kernel does not say it" for line in owned if line not in console]
    counted = SHARED.search(report)
    if (int(counted.group(2)) if counted else 0) < system["shared"]:
        faults.append(f"another program went on after the timer {counted.group(2) if counted else 'no'} times, and the document says at least {system['shared']}")
    return faults


def run(system: dict, tool: Path, root: Path = ROOT) -> tuple[list[str], str]:
    folder = root / BUILD / system["id"]
    image = folder / "system.elf"
    require(image.is_file() and sha(image.read_bytes()) == system["image"], f"no image of this document here; `python3 scripts/linux_system.py --build {system['id']}` makes it")
    require(tool.is_file(), f"{tool} is absent; `cargo build --release -p semulith-cli` builds it")
    with open(folder / "console.txt", "wb") as console, open(folder / "stderr.txt", "wb") as errors:
        typed = ["--serial-script", str(system["session"])] if system["session"] else []
        done = subprocess.run([str(tool), "board", "run", str(image), "--board", system["board"], "--steps", str(system["bound"]), "--restarts", str(system["restarts"]), *typed],
                              stdout=console, stderr=errors, stdin=subprocess.DEVNULL, check=False)
    said = (folder / "console.txt").read_bytes()
    report = (folder / "stderr.txt").read_text(errors="replace").strip()
    return judge(system, said.decode(errors="replace"), done.returncode, report), f"console {len(said)} bytes, SHA-256 {sha(said)}; {'; '.join(report.splitlines()) or 'no last word'}"


# --- the controls -----------------------------------------------------------------------------------------------------------------------------------
# A small system on a small board, authored here: a damaged real document then fails `--check` by its own name, and not these controls (XTASK.13, ruling 5).
def _download(role: str) -> str:
    return f'(download (role {role}) (title "t") (licence "l") (url "https://host.invalid/{role}") (byte_size 1) (sha256 "{"1" * 64}"))'


CONTROL = {
    "systems/s0/system.sexp": '(system (id "s0") (board "b0") (purpose "p") ' + " ".join(_download(r) for r in ("firmware", "kernel", "root"))
    + ' (device_tree "board.dts") (first_program "init") (boot_arguments "a") (place (kernel "0x1000") (root "0x1040") (start "0x1080") (device_tree "0x10c0"))'
    + f' (image_sha256 "{"2" * 64}") (expect (line "banner") (line "hello") (never "panic") (exit_status 0) (step_bound 9)))\n',
    "systems/s0/board.dts": '/ { model = "b0"; chosen { a = "@BOOT_ARGUMENTS@"; b = <@ROOT_START@>; c = <@ROOT_END@>; }; memory@1000 { reg = <0x0 0x1000 0x0 0x100>; };\n'
    "cpus { timebase-frequency = <50>; cpu@0 { reg = <0>; }; }; uart@10 { reg = <0x0 0x10 0x0 0x8>; }; };\n",
    "systems/s0/init": "echo hello\n",
    "systems/s0/findings.sexp": '(findings (system "s0") (finding (id "BF-A") (owner device) (seen "s") (cause "c") (line "no clock") (guard (file "profiles/b0/board.sexp") (text "frequency-hz 50"))'
    ' (right "r")) (finding (id "BF-B") (owner cpu) (seen "s") (cause "c") (guard (file "profiles/b0/board.sexp") (text "ram")) (amended (file "profiles/b0/board.sexp") (unit "SEMULITH-X-0001") (evidence "e"))))\n',
    "profiles/b0/board.sexp": '(board (memory-map (region (name "ram") (base "0x1000") (size "0x100") (kind ram)) (region (name "uart") (base "0x10") (size "0x8") (kind mmio)))'
    " (timers (present true) (frequency-hz 50)))\n",
}


def self_test() -> int:
    passed, missed = 0, []

    def arm(label: str, wanted: str | None, act) -> None:
        nonlocal passed
        try:
            act()
            got = None
        except Refused as refused:
            got = str(refused)
        if (wanted is None and got is None) or (wanted is not None and got is not None and wanted in got):
            passed += 1
        else:
            missed.append(f"{label}: wanted {wanted!r}, got {got!r}")

    def archive(names: dict[str, bytes]) -> bytes:
        out = io.BytesIO()
        with tarfile.open(fileobj=out, mode="w") as t:
            for name, data in names.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))
        return out.getvalue()

    kernel = bytearray(0x1000)
    kernel[0x38:0x3C] = b"RSC\x05"
    struct.pack_into("<Q", kernel, 16, 0x2000)
    head = b"\x7fELF\x02\x01\x01" + bytes(9) + struct.pack("<HHIQQQIHHHHHH", 2, 243, 1, 0, 64, 0, 0, 64, 56, 1, 64, 0, 0)
    firmware = head + struct.pack("<IIQQQQQQ", 1, 7, 120, 0, 0, 16, 0x100, 8) + bytes(16)
    place = dict(kernel=0x8020_0000, root=0x8500_0000, start=0x87E0_0000, device_tree=0x87E1_0000)
    disk = initial_ram_disk(archive({"./etc/a": b"one"}), b"#!/bin/sh\n")

    def packed(fw=firmware, k=bytes(kernel), **moved):
        return pack(fw, b"\xd0\x0d\xfe\xed", k, disk, {**place, **moved}, (0x8000_0000, 0x8800_0000))

    def same() -> None:
        require(packed()[0] == packed()[0] and b"etc/a\0" in disk and f"{sha(b'one')}  /etc/a\n".encode() in disk, "two builds differ, or the disk lacks its file")
    arm("GREEN the same inputs give the same image, and the disk lists its file's sum", None, same)
    arm("RED a kernel placed off its 2 MiB boundary", "2 MiB boundary", lambda: packed(kernel=0x8021_0000))
    arm("RED a RAM disk inside the memory the kernel asks for", "the RAM disk is in them", lambda: packed(root=0x8020_1000))
    arm("RED two parts on one address", "runs into", lambda: packed(device_tree=0x87E0_0010))
    arm("RED a part past the end of RAM", "outside the board's RAM", lambda: packed(device_tree=0x8800_0000))
    arm("RED a kernel with no RISC-V header", "no RISC-V image header", lambda: packed(k=bytes(0x1000)))
    arm("RED a firmware for another processor", "not a 64-bit RISC-V ELF", lambda: packed(fw=firmware[:18] + b"\x3e\x00" + firmware[20:]))
    arm("RED a root archive that climbs out of its tree", "the root archive names", lambda: initial_ram_disk(archive({"../x": b"x"}), b""))

    import tempfile
    (ROOT / "target" / "tmp").mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / "target" / "tmp") as scratch:
        base = Path(scratch)
        data = archive({"boot/image": gzip.compress(b"kernel", mtime=0)})
        role = dict(url="https://host.invalid/a.tar", size=len(data), sha256=sha(data), member="boot/image", packing="gzip", content=sha(b"kernel"))
        one_role = lambda **c: dict(id="x", downloads={"kernel": {**role, **c}})  # noqa: E731
        opener = lambda url: io.BytesIO(data)  # noqa: E731
        arm("RED a download that is absent names the step that brings it", "--fetch x", lambda: content(one_role(), "kernel", base))
        arm("RED a download of other bytes is not kept", "the document names", lambda: fetch(one_role(sha256="0" * 64), base, opener))
        arm("GREEN a download is kept, and its member taken out", None, lambda: fetch(one_role(), base, opener))
        arm("RED a member of other bytes", "the file taken out has SHA-256", lambda: content(one_role(content="0" * 64), "kernel", base))
        arm("RED a member that is not there", "0 times", lambda: content(one_role(member="boot/other"), "kernel", base))

        def spoiled() -> None:
            path = stored(one_role(), "kernel", base)
            path.write_bytes(data[:-1] + b"\x01")
            content(one_role(), "kernel", base)
        arm("RED a kept download that changed on disk", "is not the file the document names", spoiled)

        def documents(**edits) -> None:
            home = base / "tree"
            for name, text in CONTROL.items():
                old, new = edits.get(name.rsplit("/", 1)[1].replace(".", "_"), ("", ""))
                require(old in text, f"the control's text is not in {name}")
                (home / name).parent.mkdir(parents=True, exist_ok=True)
                (home / name).write_text(text.replace(old, new, 1) if old else text)
            faults = check(home)
            require(not faults, "; ".join(faults))
        arm("GREEN a document whose device tree describes its board", None, documents)
        arm("RED a document its schema refuses", "sha256", lambda: documents(system_sexp=(f'(sha256 "{"1" * 64}")', '(sha256 "ZZ")')))
        arm("RED a board that does not exist", "is not one of profiles/", lambda: documents(system_sexp=('(board "b0")', '(board "b1")')))
        arm("RED a document that names another system", "the document names s1", lambda: documents(system_sexp=('(id "s0")', '(id "s1")')))
        arm("RED a system that expects a kernel's banner alone", "a kernel's banner would pass", lambda: documents(system_sexp=('(line "hello")', "")))
        arm("RED a device tree with no place for the RAM disk", "@ROOT_START@ 0 times", lambda: documents(board_dts=("@ROOT_START@", "0x0")))
        arm("RED a device tree of another board", "describes another board", lambda: documents(board_dts=('model = "b0"', 'model = "b1"')))
        arm("RED a device tree with a region the board lacks", "the board has none such", lambda: documents(board_dts=("uart@10 { reg = <0x0 0x10 0x0 0x8>; };", "uart@10 { reg = <0x0 0x10 0x0 0x8>; }; rtc@20 { reg = <0x0 0x20 0x0 0x8>; };")))
        arm("RED a device tree with more memory than the board", "it lacks the board's region at 0x1000 of 0x100 bytes", lambda: documents(board_dts=("0x0 0x100>", "0x0 0x200>")))
        arm("RED a node named by another address", "says that it starts at 0x18", lambda: documents(board_dts=("reg = <0x0 0x10 ", "reg = <0x0 0x18 ")))
        arm("RED a clock of another rate", "the clock's rate, 50 Hz", lambda: documents(board_dts=("<50>", "<60>")))
        arm("RED a board that moved", "it lacks the board's region at 0x40", lambda: documents(board_sexp=('(base "0x10")', '(base "0x40")')))

        arm("RED a finding with two ends", "and this has both", lambda: documents(findings_sexp=('(right "r")', '(amended (file "profiles/b0/board.sexp") (unit "SEMULITH-X-0002") (evidence "e")) (right "r")')))
        arm("RED a finding with no end", "and this has neither", lambda: documents(findings_sexp=(' (right "r")', "")))
        arm("RED a finding whose place no longer holds the fact", "does not hold 'frequency-hz 50'", lambda: documents(findings_sexp=("frequency-hz 50", "frequency-hz 50"), board_sexp=("(frequency-hz 50)", "(frequency-hz  50)")))
        arm("RED a failure repaired in the system that showed it", "its owner is below it", lambda: documents(findings_sexp=('(amended (file "profiles/b0/board.sexp")', '(amended (file "systems/s0/init")')))
        arm("RED an amended file that is gone", "is not there", lambda: documents(findings_sexp=('(amended (file "profiles/b0/board.sexp")', '(amended (file "profiles/b0/gone.sexp")')))
        arm("RED a finding that changes nothing and explains nothing", "accounts for no line", lambda: documents(findings_sexp=(' (line "no clock")', "")))
        arm("RED two findings of one name", "two findings are named BF-A", lambda: documents(findings_sexp=("BF-B", "BF-A")))
        arm("RED an owner that is the boot itself", "owner", lambda: documents(findings_sexp=("(owner device)", "(owner boot)")))

    system = dict(lines=["Linux version", "userspace", "bye"], never=["Oops"], status=0, shared=0, findings=[])
    good = "Linux version 7\nuserspace\nbye\n"

    def verdict(console: str, status: int = 0, shared: int = 0, report: str = "") -> None:
        faults = judge(system | {"shared": shared}, console, status, report)
        require(not faults, "; ".join(faults))
    arm("GREEN a console with every line in order", None, lambda: verdict(good))
    arm("RED a banner alone", "never shows 'userspace'", lambda: verdict("Linux version 7\n"))
    arm("RED the lines in another order", "after the line before it", lambda: verdict("userspace\nLinux version 7\nbye\n"))
    arm("RED a text that must be absent", "shows 'Oops'", lambda: verdict(good + "Oops\n"))
    system["findings"] = [dict(id="BF-A", lines=["uart: IRQ not found"])]
    arm("GREEN a complaint that a finding owns, in each of two boots", None, lambda: verdict(good + "[    1.500000] uart: IRQ not found\n" * 2))
    arm("RED a complaint that no finding owns", "no finding owns it: '[   12.000000] disk: cannot read'", lambda: verdict(good + "[    1.500000] uart: IRQ not found\n[   12.000000] disk: cannot read\n"))
    arm("RED a finding that the kernel no longer bears out", "and the kernel does not say it", lambda: verdict(good))
    system["findings"] = []
    arm("RED another exit status", "ended with 1", lambda: verdict(good, 1))
    count = "board run: passed\nthe timer took the processor from a program 9 times, and another went on 4 times\nmore"
    arm("GREEN programs that shared the processor as often as they must", None, lambda: verdict(good, 0, 4, count))
    arm("RED programs that shared the processor once too few", "went on after the timer 4 times, and the document says at least 5", lambda: verdict(good, 0, 5, count))
    arm("RED a run that says nothing of sharing", "went on after the timer no times", lambda: verdict(good, 0, 1, "board run: passed"))
    for line in missed:
        print(f"LINUX-SYSTEM self-test MISS: {line}")
    print(f"LINUX-SYSTEM --self-test: {passed} pass / {len(missed)} fail")
    return 1 if missed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("--fetch", "--build", "--run"):
        action.add_argument(name, metavar="ID")
    action.add_argument("--check", action="store_true")
    action.add_argument("--self-test", action="store_true")
    parser.add_argument("--tool", type=Path, default=ROOT / "target" / "release" / "semulith")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        if args.check:
            faults = check()
            print("\n".join([f"  {fault}" for fault in faults] + [f"LINUX-SYSTEM --check: {len(faults)} fault(s)"]))
            return 1 if faults else 0
        if args.fetch:
            print("\n".join(fetch(read(args.fetch))))
        elif args.build:
            print(build(read(args.build)))
        else:
            system = read(args.run)
            faults, word = run(system, args.tool)
            print(f"LINUX-SYSTEM {system['id']}: {'ok' if not faults else 'REFUSED'} — {word}")
            for fault in faults:
                print(f"  {fault}")
            return 1 if faults else 0
    except (Refused, OSError, S.SexpError) as error:
        print(f"LINUX-SYSTEM: REFUSED — {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
