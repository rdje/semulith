#!/usr/bin/env python3
"""Fetch, build and run a whole software system on a modelled board (systems/<id>/system.sexp, P6-LINUX.1).

  linux_system.py --fetch <id>    download what the document names into .app-data/systems/, checked by size and SHA-256 (needs the network)
  linux_system.py --build <id>    write generated/systems/<id>/: the device tree, the initial RAM disk, and one ELF that holds the whole system
  linux_system.py --run <id>      run the ELF with `semulith board run`, keep the console, and judge it by the document's `expect`; with a disk, once for each `expect`, on the disk
                                  that the time before left, and then look at the disk here (scripts/linux_disk.py); with a network, another machine is at its other end
                                  (scripts/linux_network.py), and what passes between the two is recorded
  linux_system.py --record <id>   from a clean commit: fetch, build, run twice, and write systems/<id>/run.sexp if both runs pass and agree to the byte
  linux_system.py --check         every document of systems/ fits its schema, and its device tree describes the board it names: regions, sizes and clock;
                                  a recorded run is one of the document as it stands
  linux_system.py --self-test     the controls, offline, on synthetic archives

The same inputs give the same bytes: no clock, no host name and no file order of this computer reaches the image. Downloads are read as data only."""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import datetime
import gzip
import io
import platform
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import urllib.request

import check_sexp_schema as Schema
import linux_disk as D
import linux_network as N
import linux_work as W
import sexp as S

ROOT = Path(__file__).resolve().parent.parent
BUILD = "generated/systems"
STORE = ".app-data/systems"
DOWNLOAD_BYTES = 512 * 1024 * 1024


# An input, a document or a run that is not what it must be.
Refused, require, sha = D.Refused, D.require, D.sha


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
        role = f"package {1 + sum(known.startswith('package') for known in downloads)}" if role == "package" else role
        require(role not in downloads, f"two downloads for {role}")
        downloads[role] = dict(url=str(one(d, "url")), size=int(one(d, "byte_size")), sha256=str(one(d, "sha256")), member=str(one(d, "member", "")),
                               packing=str(one(d, "packing", "")), content=str(one(d, "content_sha256", "")))
    disk = disk_of(tree, folder)
    require({role for role in downloads if not role.startswith("package")} == {"firmware", "kernel", "root"} | ({"disk-tools"} if disk else set()),
            f"a system needs a firmware, a kernel and a root, and with a disk its tools, not {sorted(downloads)}")
    place, runs = forms(tree, "place")[0], [expected(form) for form in forms(tree, "expect")]
    require(len(runs) == 1 or disk is not None, "a system without a disk has nothing that a second run could find")
    work = [dict(id=str(one(f, "id")), kind=str(one(f, "kind")), file=folder / str(one(f, "file")), run=int(one(f, "run")), leaves=str(one(f, "leaves", "")), output=str(one(f, "output_sha256"))) for f in forms(tree, "work")]
    require(disk is not None or not (work or "package 1" in downloads), "a system without a disk has no place for a package or for work")
    network = network_of(tree)
    require(disk is not None or network is None, "a system without a disk has no place for the files of a network")
    known = dict(id=system, folder=folder, network=network, board=str(one(tree, "board")), downloads=downloads, device_tree=folder / str(one(tree, "device_tree")),
                first=folder / str(one(tree, "first_program")), session=folder / said if (said := str(one(tree, "session", ""))) else None, arguments=str(one(tree, "boot_arguments")), image=str(one(tree, "image_sha256")),
                place={k: int(str(one(place, k)), 16) for k in ("kernel", "root", "start", "device_tree")}, runs=runs, disk=disk, work=work,
                early={kind: [str(f[1]) for form in forms(tree, "first_stage") for f in forms(form, kind)] for kind in ("file", "driver")})
    require(bool(known["early"]["driver"]) == bool(disk), "a disk needs a first stage with its drivers, and nothing else needs one")
    return known | runs[0] | {"findings": findings(known)}


def expected(expect) -> dict:
    """What one run must show."""
    return dict(lines=[str(f[1]) for f in forms(expect, "line")], never=[str(f[1]) for f in forms(expect, "never")], read_only=str(one(expect, "disk_access", "")) == "read-only", cut=str(one(expect, "power", "")) == "cut", cold=str(one(expect, "cold", "")) == "same",
                status=int(one(expect, "exit_status")), bound=int(one(expect, "step_bound")), restarts=int(one(expect, "restarts", 0)), shared=int(one(expect, "shared_least", 0)))


def network_of(tree) -> dict | None:
    found = forms(tree, "network")
    require(len(found) <= 1, f"network: stated {len(found)} times")
    if not found:
        return None
    files = {way: [dict(name=str(one(f, "name")), path=str(one(f, "path")), lines=int(one(f, "lines")), sha256=str(one(f, "sha256")), loses=str(one(f, "loses", ""))) for f in forms(found[0], way)]
             for way in ("gives", "asks")}
    plan = dict(address=str(one(found[0], "address")), machine=str(one(found[0], "machine")), missing=str(one(found[0], "missing")), **files)
    names = [f["name"] for f in plan["gives"] + plan["asks"]] + [plan["missing"], "serving"]
    require(len(set(names)) == len(names), f"two files of the network have one name: {', '.join(sorted(names))}")
    for f in plan["asks"]:
        require(f["path"].rsplit("/", 1)[1] == f["name"], f"the other machine asks for {f['name']}, and the disk has that file as {f['path']}")
    return plan


def on_the_network(plan: dict) -> dict[str, bytes]:
    """The files that go over the network, by their place on this system's disk."""
    files = {}
    for f in plan["gives"] + plan["asks"]:
        files[f["path"]] = N.text(f["name"], f["lines"])
        require(sha(files[f["path"]]) == f["sha256"], f"the file {f['name']} has SHA-256 {sha(files[f['path']])} by its rule, and the document says {f['sha256']}")
    return files


def disk_of(tree, folder: Path) -> dict | None:
    found = forms(tree, "disk")
    require(len(found) <= 1, f"disk: stated {len(found)} times")
    if not found:
        return None
    return dict(mebibytes=int(one(found[0], "mebibytes")), uuid=str(one(found[0], "uuid")), time=int(one(found[0], "time")), image=str(one(found[0], "image_sha256")),
                archive=str(one(found[0], "archive", "")),
                add={str(one(f, "path")): (0o755 if str(one(f, "mode")) == "program" else 0o644, folder / str(one(f, "file"))) for f in forms(found[0], "add")},
                left=[dict(path=str(one(f, "path")), line=str(one(f, "line")), times=int(one(f, "times")), run=int(one(f, "run"))) for f in forms(found[0], "left")], gone=[str(f[1]) for f in forms(found[0], "gone")])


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
    disk = any(str(one(d, "kind", "")) == "virtio-blk" for d in forms(tree, "device"))
    network = any(str(one(d, "kind", "")) == "virtio-net" for d in forms(tree, "device"))
    return dict(regions={(base, size) for base, size, _ in regions}, ram=memory[0], disk=disk, network=network, hertz=int(one(forms(tree, "timers")[0], "frequency-hz", 0)))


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
        disk = system["disk"]
        for path in (system["device_tree"], system["first"], system["session"], *(path for _, path in (disk["add"].values() if disk else ())), *(w["file"] for w in system["work"])):
            if path and not path.is_file():
                faults.append(f"{folder.name}: {path.name} is missing")
        if system["device_tree"].is_file():
            text = system["device_tree"].read_text()
            faults += [f"{folder.name}: {system['device_tree'].name} holds {mark} {text.count(mark)} times, not once" for mark in MARKS if text.count(mark) != 1]
            if f'model = "{system["board"]}"' not in text:
                faults.append(f"{folder.name}: {system['device_tree'].name} describes another board than {system['board']}")
            faults += [f"{folder.name}: {system['device_tree'].name}: {fault}" for fault in (described(text, of) if of else [])]
        faults += [f"{folder.name}: findings.sexp: {fault}" for fault in routed(system, root)]
        faults += [f"{folder.name}: run.sexp: {fault}" for fault in recorded(system, root)]
        said = "".join(path.read_text() for path in (system["first"], *(path for _, path in (disk["add"].values() if disk else ()))) if path.is_file())
        for run in system["runs"]:
            if not run["lines"] or not run["never"]:
                faults.append(f"{folder.name}: it expects nothing, so any run would pass")
            elif said and not any(line in said for line in run["lines"]):
                faults.append(f"{folder.name}: it expects no line that {system['first'].name} prints, so a kernel's banner would pass")
        if disk:
            if of and not of["disk"]:
                faults.append(f"{folder.name}: it has a disk, and its board {system['board']} has none")
            if system["network"]:
                try:
                    on_the_network(system["network"])
                except Refused as error:
                    faults.append(f"{folder.name}: {error}")
                if of and not of["network"]:
                    faults.append(f"{folder.name}: it has a network, and its board {system['board']} has none")
                faults += [f"{folder.name}: no run has to show that {f['name']} came whole, with SHA-256 {f['sha256']}" for f in system["network"]["gives"]
                           if not any(f["sha256"] in line for run in system["runs"] for line in run["lines"])]
            for number, run in enumerate(system["runs"], 1):
                if run["cold"] and not run["restarts"]:
                    faults.append(f"{folder.name}: run {number} is to be compared with cold starts, and it never restarts")
                if run["cold"] and system["session"]:
                    faults.append(f"{folder.name}: run {number} is to be compared with cold starts, and what is typed belongs to all of its starts together")
            if len(system["runs"]) < 2 and not system["work"] and not system["network"]:
                faults.append(f"{folder.name}: it is switched on once, so nothing shows that its disk keeps a file")
            for number, run in enumerate(system["runs"][1:] if disk["left"] else [], 2):
                if not any(D.left_sum(disk, number - 1) in line for line in run["lines"]):
                    faults.append(f"{folder.name}: run {number} does not have to find the files left before it; the document's rule gives them the sum {D.left_sum(disk, number - 1)}")
        for w in system["work"]:
            if not 1 <= w["run"] <= len(system["runs"]):
                faults.append(f"{folder.name}: {w['id']} is the work of run {w['run']}, and the machine is switched on {len(system['runs'])} times")
            if w["file"] not in [path for _, path in disk["add"].values()]:
                faults.append(f"{folder.name}: {w['id']}: {w['file'].name} is not on the disk, so the machine and the host would not do the same work")
            if f"=== {w['id']} ===" not in said:
                faults.append(f"{folder.name}: {w['id']}: no program on the disk names it on the console")
            cuts = [run["cut"] for run in system["runs"]][w["run"] - 1:w["run"] + 1]
            if w["kind"] == "database" and cuts != [True, False]:
                faults.append(f"{folder.name}: {w['id']} needs a power failure in run {w['run']} and a whole run after it")
            if w["kind"] != "database" and cuts[:1] == [True]:
                faults.append(f"{folder.name}: {w['id']} cannot end in run {w['run']}, for the power fails there")
            if w["kind"] == "script" and not disk["archive"]:
                faults.append(f"{folder.name}: {w['id']} needs the archive, and the disk has none")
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


def whole(system: dict, role: str, root: Path = ROOT) -> bytes:
    """A download as it came, checked again at every use."""
    d, path = system["downloads"][role], stored(system, role, root)
    require(path.is_file(), f"{role}: {path.name} is absent here; `python3 scripts/linux_system.py --fetch {system['id']}` downloads it")
    data = path.read_bytes()
    require((len(data), sha(data)) == (d["size"], d["sha256"]), f"{role}: {path.name} is not the file the document names")
    return data


def content(system: dict, role: str, root: Path = ROOT) -> bytes:
    """The bytes a role brings: the whole download, or the member taken out of it."""
    d, data = system["downloads"][role], whole(system, role, root)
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
def initial_ram_disk(archive: bytes, first: bytes, only: list[str] | None = None, drivers: list[tuple[str, bytes]] | None = None) -> bytes:
    """The root archive as a `newc` cpio, with the first program as /init, /dev/console, and /sums: the SHA-256 of each of the archive's files as computed here. A first stage
    has `only` those files of the archive, and its drivers in /modules, with /modules/order to name them in the order to load."""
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

    around = None if only is None else {"/".join(file.split("/")[:n]) for file in only for n in range(1, 1 + file.count("/"))}
    with tarfile.open(fileobj=io.BytesIO(archive)) as tree:
        for m in tree:
            name = m.name.removeprefix("./").strip("/")
            if not name or name == "." or name in ("init", "sums") or (only is not None and name not in around and name not in only):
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
    if only is not None:
        require(len(sums) == len(only), f"the root archive has {len(sums)} of the first stage's {len(only)} files")
        add("dev", 0o040755)  # the kernel makes no folder that the archive does not name
    if drivers:
        add("modules", 0o040755)
        for name, data in drivers:
            add(f"modules/{name}.ko", 0o100644, data)
        add("modules/order", 0o100644, "".join(f"{name}\n" for name, _ in drivers).encode())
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
    early = system["early"]
    disk = initial_ram_disk(archive, system["first"].read_bytes(), *((early["file"], D.drivers(whole(system, "kernel", root), early["driver"])) if early["driver"] else ()))
    image, parts = pack(content(system, "firmware", root), device_tree(system, len(disk)), content(system, "kernel", root), disk, system["place"],
                        board(system["board"], root)["ram"])
    folder = root / BUILD / system["id"]
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "system.elf").write_bytes(image)
    require(sha(image) == system["image"], f"the image built here has SHA-256 {sha(image)}; the document names {system['image']}")
    said = f"{(folder / 'system.elf').relative_to(root)}: {len(image)} bytes in {len(parts)} parts, the bytes the document names"
    if system["disk"]:
        made = folder / "disk.img"
        authored = {path: (mode, file.read_bytes()) for path, (mode, file) in system["disk"]["add"].items()} | ({system["disk"]["archive"]: (0o644, W.made())} if system["disk"]["archive"] else {})
        if system["network"]:
            files = on_the_network(system["network"])
            authored |= {f["path"]: (0o644, files[f["path"]]) for f in system["network"]["asks"]}
        files = D.image(system["disk"], archive, authored, disk_tools(system, root), made, tuple(whole(system, role, root) for role in system["downloads"] if role.startswith("package")))
        for w in system["work"]:
            by_host(w)
        for number, part in enumerate(system["runs"] if system["disk"]["left"] or system["network"] else [], 1):
            require(any(f"{files} of {files}" in line for line in part["lines"]), f"the disk holds {files} files, and run {number} does not have to find each with its bytes")
        found = sha(made.read_bytes())
        require(found == system["disk"]["image"], f"the disk built here has SHA-256 {found}; the document names {system['disk']['image']}")
        said += f"\n{made.relative_to(root)}: {system['disk']['mebibytes']} MiB, the bytes the document names"
    return said


def by_host(work: dict) -> tuple[bytes, int]:
    """What this host works out, which is what the document's author had written down before any run."""
    printed, status = W.host(work["kind"], work["file"])
    require(sha(printed) == work["output"], f"{work['id']}: this host prints other lines (SHA-256 {sha(printed)}) than the document names ({work['output']})")
    return printed, status


def disk_tools(system: dict, root: Path = ROOT) -> dict[str, Path]:
    return D.tools(whole(system, "disk-tools", root), root / STORE)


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
    if system.get("cut", False) != report.startswith("board run: still running after "):
        faults.append("the power should have failed at the document's step, and the run ended before it" if system.get("cut", False) else "the document's steps were spent before the run ended")
    owned = [line for f in system["findings"] for line in f["lines"]]
    faults += [f"the kernel complains, and no finding owns it: {said.strip()!r}" for said in dict.fromkeys(COMPLAINT.findall(console)) if not any(line in said for line in owned)]
    faults += [f"a finding accounts for {line!r}, and the kernel does not say it" for line in owned if line not in console]
    counted = SHARED.search(report)
    if (int(counted.group(2)) if counted else 0) < system["shared"]:
        faults.append(f"another program went on after the timer {counted.group(2) if counted else 'no'} times, and the document says at least {system['shared']}")
    return faults


def wired(system: dict, folder: Path, number: int, play: Path | None, root: Path) -> list[str]:
    """The options of the command for the other end of the network: the other machine and a recording of what passes, or the recording in the folder `play` and no other machine.
    The recording that an earlier run left is removed, for the command never writes over one."""
    if not system["network"]:
        return []
    if play:
        return ["--network-replay", str(recording(play, number))]
    words = [sys.executable, "-B", str(root / "scripts" / "linux_network.py"), "--system", system["id"]]
    require(not any(" " in word for word in words), f"the command names the other machine in words with spaces between them, and one of these has a space in it: {words}")
    recording(folder, number).unlink(missing_ok=True)
    return ["--other-machine", " ".join(words), "--network-record", str(recording(folder, number))]


def recording(folder: Path, number: int) -> Path:
    return folder / f"network{f'-{number}' if number > 1 else ''}.txt"


def switched_on(system: dict, part: dict, tool: Path, image: Path, disk: Path | None, folder: Path, number: int, play: Path | None, root: Path, restarts: int) -> tuple[bytes, str, int]:
    """One run of the command: its console, its last words and its exit status. The first two are kept in `folder`."""
    console_at, report_at = kept(folder, number)
    typed = ["--serial-script", str(system["session"])] if system["session"] else []
    stored_on = ["--disk-read-only" if part["read_only"] else "--disk", str(disk)] if disk else []
    with open(console_at, "wb") as console, open(report_at, "wb") as errors:
        done = subprocess.run([str(tool), "board", "run", str(image), "--board", system["board"], "--steps", str(part["bound"]), "--restarts", str(restarts), *typed, *stored_on, *wired(system, folder, number, play, root)],
                              stdout=console, stderr=errors, stdin=subprocess.DEVNULL, check=False)
    return console_at.read_bytes(), report_at.read_text(errors="replace").strip(), done.returncode


def one_by_one(system: dict, part: dict, tool: Path, image: Path, disk: Path, folder: Path, number: int, root: Path, start=switched_on) -> list[str]:
    """The starts of the run `number` again, each from power-on with the disk that the one before left; `disk`: a copy of what the first found. Returns where they differ from the run that restarted."""
    if not ENDED.search(kept(folder, number)[1].read_text(errors="replace")):
        return ["the machine never ran, so there is nothing to compare its starts with"]
    said, passed, status = [], [], 0
    for life in range(1, 2 + part["restarts"]):
        alone = folder / f"cold-{life}"
        alone.mkdir(exist_ok=True)
        console, _, status = start(system, part, tool, image, disk, alone, number, None, root, 0)
        said.append(console)
        if system["network"]:
            passed.append(recording(alone, number).read_text().replace("start 1\n", f"start {life}\n", 1))
    faults, together = [], kept(folder, number)[0].read_bytes()
    if b"".join(said) != together:
        at = next((k for k, (a, b) in enumerate(zip(b"".join(said), together)) if a != b), min(len(together), sum(map(len, said))))
        line = together[together.rfind(b"\n", 0, at) + 1:].split(b"\n", 1)[0].decode(errors="replace")
        life = next((k for k in range(1, len(said) + 1) if sum(map(len, said[:k])) > at), len(said))
        faults.append(f"start {life} is another one than from power-on with the same disk; they part in the line {line!r}")
    if system["network"] and "".join(passed) != recording(folder, number).read_text():
        faults.append("the packets are not those of starts from power-on with the same disk")
    if status != part["status"]:
        faults.append(f"the last start from power-on ended with {status}, and the document says {part['status']}")
    if disk.read_bytes() != (folder / "disk-used.img").read_bytes():
        faults.append("the disk is not the one that starts from power-on leave")
    return faults


def run(system: dict, tool: Path, root: Path = ROOT, name: str = "", play: Path | None = None) -> tuple[list[str], str]:
    image = root / BUILD / system["id"] / "system.elf"
    folder = image.parent / name
    folder.mkdir(parents=True, exist_ok=True)
    require(image.is_file() and sha(image.read_bytes()) == system["image"], f"no image of this document here; `python3 scripts/linux_system.py --build {system['id']}` makes it")
    require(tool.is_file(), f"{tool} is absent; `cargo build --release -p semulith-cli` builds it")
    disk, used, faults, words, confirmed = system["disk"], folder / "disk-used.img", [], [], 0
    if disk:
        made = image.with_name("disk.img")
        require(made.is_file() and sha(made.read_bytes()) == disk["image"], f"no disk of this document here; `python3 scripts/linux_system.py --build {system['id']}` makes it")
        shutil.copyfile(made, used)
    for number, part in enumerate(system["runs"], 1):
        alone = folder / "disk-alone.img"
        if part["cold"]:
            shutil.copyfile(used, alone)
        said, report, status = switched_on(system, part, tool, image, used if disk else None, folder, number, play, root, part["restarts"])
        time = f"time {number}: " if len(system["runs"]) > 1 else ""
        faults += [time + fault for fault in judge(system | part, said.decode(errors="replace"), status, report)]
        if part["cold"]:
            faults += [time + fault for fault in one_by_one(system, part, tool, image, alone, folder, number, root)]
        for w in system["work"]:
            if w["kind"] == "database" and w["run"] == number:
                told, confirmed = W.cut_off(said.decode(errors="replace"), w)
                faults += [time + fault for fault in told]
            elif w["kind"] == "database" and w["run"] == number - 1:
                faults += [time + fault for fault in W.went_on(said.decode(errors="replace"), w, confirmed)]
            elif w["run"] == number:
                faults += [time + fault for fault in W.judge(said.decode(errors="replace"), w, *by_host(w))]
        words.append(f"{time}console {len(said)} bytes, SHA-256 {sha(said)}; {'; '.join(report.splitlines()) or 'no last word'}")
    if disk:
        faults += D.inspect(disk, used, disk_tools(system, root))
        faults += [f"{w['id']}: {fault}" for w in system["work"] if w["leaves"] for fault in (W.kept if w["kind"] == "database" else W.packed)(D.there(w["leaves"], used, disk_tools(system, root)))]
        words.append(f"the disk that it left: SHA-256 {sha(used.read_bytes())}")
    if system["network"]:
        files = on_the_network(system["network"])
        faults += [f"the file {f['path']} on the disk is not the one that the other machine sent" for f in system["network"]["gives"] if D.there(f["path"], used, disk_tools(system, root)) != files[f["path"]]]
        words += [f"the network of run {number}: SHA-256 {sha(recording(play or folder, number).read_bytes())}" for number in range(1, 1 + len(system["runs"]))]
    return faults, "\n  ".join(words)


def kept(folder: Path, number: int) -> tuple[Path, Path]:
    """Where the console and the command's last words of the run `number` are."""
    end = f"-{number}" if number > 1 else ""
    return folder / f"console{end}.txt", folder / f"stderr{end}.txt"


# --- the recorded run -------------------------------------------------------------------------------------------------------------------------------
# The code that is the machine: the processor, the board, the command that runs them, what is generated into them, and the compiler. The command's own tests are not in it.
MACHINE = ("crates/semulith-core", "crates/semulith-board", "crates/semulith-cli/src", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "definitions/riscv", "profiles/rv64gc-lab-v0/state.sexp",
           "profiles/rv64gc-lab-v0/encoding.sexp", "scripts/gen_definition.py", "scripts/gen_state.py")
ENDED = re.compile(r"^board run: (?:passed, as the program says,|still running) after (\d+) steps", re.MULTILINE)
STARTED = re.compile(r"^board run: the program asks for a reset after \d+ steps: restart \d+$", re.MULTILINE)


def git(*words: str, root: Path = ROOT) -> str:
    return subprocess.run(["git", *words], cwd=root, capture_output=True, text=True, check=True).stdout


def inputs(system: dict, root: Path = ROOT) -> dict[str, str]:
    """What a run depends on, by SHA-256. The image holds the downloads and the device tree's binary; the document names them."""
    files = {"document": system["folder"] / "system.sexp", "first-program": system["first"], "device-tree": system["device_tree"], "session": system["session"],
             "board": root / "profiles" / system["board"] / "board.sexp"}
    return ({name: sha(path.read_bytes()) for name, path in files.items() if path} | {"image": system["image"]} | ({"disk": system["disk"]["image"]} if system["disk"] else {})
            | ({"work": sha("\n".join(w["output"] for w in system["work"]).encode())} if system["work"] else {})
            | ({"network": sha((ROOT / "scripts" / "linux_network.py").read_bytes())} if system["network"] else {}))


def machine(root: Path = ROOT) -> str:
    """The code of the machine as git would commit it: each tracked file's mode, blob and path."""
    listed = git("ls-files", "-s", "--", *MACHINE, root=root)
    missing = [path for path in MACHINE if not re.search(rf"\t{re.escape(path)}(?:/|$)", listed, re.MULTILINE)]
    require(not missing, f"the machine's code is not all there: {', '.join(missing)}")
    return sha(listed.encode())


def outcome(console: bytes, report: str) -> dict[str, int | str]:
    ended, counted = ENDED.search(report), SHARED.search(report)
    require(ended is not None and counted is not None, "the command does not say how many steps the run took, or how the processor was shared")
    return dict(console_bytes=len(console), console_sha256=sha(console), steps=int(ended[1]), starts=1 + len(STARTED.findall(report)), taken=int(counted[1]), shared=int(counted[2]))


def agreed(outcomes: list[dict]) -> dict:
    """The one outcome of several runs."""
    require(len(outcomes) >= 2, "one run cannot show that a system starts the same way again")
    for name in outcomes[0]:
        found = [o[name] for o in outcomes]
        require(len(set(found)) == 1, f"the runs differ in {name}: {', '.join(map(str, found))}")
    return outcomes[0]


# What else is judged on a system before its kernel runs: the contract, the script that judges it, and the script's last word.
JUDGES = {"systems/linux-riscv-entry-v0.sexp": "scripts/linux_entry.py", "systems/sbi-services-v0.sexp": "scripts/linux_firmware.py"}
COUNTED = re.compile(r"^LINUX-[A-Z]+ \S+: (\d+) of (\d+) ", re.MULTILINE)


def judged(contract: str, script: str, system: dict, root: Path) -> dict:
    said = subprocess.run([sys.executable, "-B", script, "--run", system["id"]], cwd=root, capture_output=True, text=True, check=False)
    count = COUNTED.search(said.stdout)
    require(count is not None, f"{script} gives no count: {(said.stdout + said.stderr).strip()[-300:]}")
    require(said.returncode == 0 and count[1] == count[2], f"{script}: {count[1]} of {count[2]} statements of {contract} hold")
    return dict(contract=contract, sha256=sha((root / contract).read_bytes()), statements=int(count[2]), hold=int(count[1]))


def written(system: str, date: str, commit: str, host: str, compiler: str, of: dict[str, str], runs: int, results: list[dict], told: list[dict]) -> str:
    fields = lambda d: " ".join(f'({k} "{v}")' if isinstance(v, str) else f"({k} {v})" for k, v in d.items())  # noqa: E731
    return (";; run.sexp — WRITTEN by `python3 scripts/linux_system.py --record " + system + "`; do not edit (schema/run.sexp). The same command makes it again.\n\n"
            f'(run (system "{system}") (date "{date}") (commit "{commit}")\n  (host "{host}") (compiler "{compiler}")\n'
            + "".join(f'  (input (name {name}) (sha256 "{value}"))\n' for name, value in of.items())
            + "".join(f"  (judged {fields(d)})\n" for d in told) + "\n".join(f"  (outcome (runs {runs}) {fields(result)})" for result in results) + ")\n")


def record(name: str, runs: int = 2, root: Path = ROOT) -> list[str]:
    system = read(name, root)
    require(not git("status", "--porcelain", root=root).strip(), "the tree has uncommitted changes, and a record names the commit it ran")
    commit = git("rev-parse", "HEAD", root=root).strip()
    fetch(system, root)
    build(system, root)
    subprocess.run(["make", "-s", "sources"], cwd=root, check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["cargo", "build", "--release", "--offline", "-q", "-p", "semulith-cli"], cwd=root, check=True)
    tool = root / "target" / "release" / "semulith"
    if system["network"]:                                       # the first is with the other machine, and the others play what it said
        results = [run(system, tool, root, "run-1")]
        results += [run(system, tool, root, f"run-{k + 1}", root / BUILD / name / "run-1") for k in range(1, runs)]
    else:
        with ThreadPoolExecutor(runs) as pool:
            results = list(pool.map(lambda k: run(system, tool, root, f"run-{k + 1}"), range(runs)))
    faults = [f"run {k + 1}: {fault}" for k, (wrong, _) in enumerate(results) for fault in wrong]
    if faults:
        return faults
    folders = [root / BUILD / name / f"run-{k + 1}" for k in range(runs)]
    told = [judged(contract, script, system, root) for contract, script in JUDGES.items()]
    results = [agreed([outcome(console.read_bytes(), report.read_text(errors="replace")) for console, report in (kept(f, number) for f in folders)]) for number in range(1, 1 + len(system["runs"]))]
    if system["disk"]:
        results[-1] |= agreed([dict(disk_sha256=sha((f / "disk-used.img").read_bytes())) for f in folders])
    if system["network"]:
        for number, result in enumerate(results, 1):
            result["network_sha256"] = sha(recording(folders[0], number).read_bytes())
    compiler = subprocess.run(["rustc", "--version"], cwd=root, capture_output=True, text=True, check=True).stdout.strip()
    (system["folder"] / "run.sexp").write_text(written(name, datetime.date.today().isoformat(), commit, f"{platform.machine()} {platform.system()}", compiler,
                                                       inputs(system, root) | {"machine": machine(root)}, runs, results, told))
    return []


def recorded(system: dict, root: Path = ROOT) -> list[str]:
    """What is wrong with a system's recorded run. That the machine's code has moved on since is not wrong; the gate's report says it."""
    path = system["folder"] / "run.sexp"
    if not path.is_file():
        return []
    faults = [str(error) for error in Schema.validate_file(path, *Schema.load_schema(ROOT / "schema" / "run.sexp"))]
    if faults:
        return faults
    told = last_run(system)
    if told["system"] != system["id"]:
        faults.append(f"it is a run of {told['system']}")
    now = inputs(system, root)
    if set(told["inputs"]) != set(now) | {"machine"}:
        faults.append(f"it names the inputs {', '.join(sorted(told['inputs']))}, and this system has {', '.join(sorted(set(now) | {'machine'}))}")
    faults += [f"it ran another {name} than the one here; record a run again, or remove this one" for name, value in now.items() if told["inputs"].get(name, value) != value]
    if [d["contract"] for d in told["judged"]] != list(JUDGES):
        faults.append(f"it was judged by {len(told['judged'])} contracts, and there are {', '.join(JUDGES)}")
    for d in told["judged"]:
        if not (root / d["contract"]).is_file() or sha((root / d["contract"]).read_bytes()) != d["sha256"]:
            faults.append(f"it was judged by another {d['contract']} than the one here")
        if d["hold"] != d["statements"]:
            faults.append(f"{d['hold']} of {d['statements']} statements of {d['contract']} hold")
    if len(told["outcomes"]) != len(system["runs"]):
        faults.append(f"the machine was switched on {len(told['outcomes'])} times, and the document says {len(system['runs'])}")
    for result, part in zip(told["outcomes"], system["runs"]):
        if result["runs"] < 2:
            faults.append("one run cannot show that a system starts the same way again")
        if result["starts"] != 1 + part["restarts"]:
            faults.append(f"the machine started {result['starts']} times, and the document asks for {1 + part['restarts']}")
        if result["shared"] < part["shared"]:
            faults.append(f"another program went on {result['shared']} times, and the document says at least {part['shared']}")
    return faults


def last_run(system: dict) -> dict:
    tree = next(f for f in S.read_file(system["folder"] / "run.sexp") if isinstance(f, list) and str(f[0]) == "run")
    outcomes = [{k: int(one(form, k)) for k in ("runs", "console_bytes", "steps", "starts", "taken", "shared")} | {"console_sha256": str(one(form, "console_sha256"))} for form in forms(tree, "outcome")]
    return dict(system=str(one(tree, "system")), date=str(one(tree, "date")), commit=str(one(tree, "commit")), host=str(one(tree, "host")), compiler=str(one(tree, "compiler")),
                inputs={str(one(f, "name")): str(one(f, "sha256")) for f in forms(tree, "input")},
                judged=[dict(contract=str(one(f, "contract")), sha256=str(one(f, "sha256")), statements=int(one(f, "statements")), hold=int(one(f, "hold"))) for f in forms(tree, "judged")],
                outcome=outcomes[0], outcomes=outcomes)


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
    "systems/s0/init": "echo hello; echo '=== W-A ==='\n",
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

        def with_disk(old: str = "", new: str = "", kind: str = "virtio-blk", twice: bool = True, shows: str = "") -> None:
            home, rule = base / "disk", dict(left=[dict(path="/k/a", line="x", times=2, run=1)])
            disk = ('(first_stage (file "bin/sh") (driver "fs/a/a")) (disk (mebibytes 8) (uuid "00000000-0000-0000-0000-000000000001") (time 1) (add (file "init") (path "/check") (mode program))'
                    f' (left (path "/k/a") (line "x") (times 2) (run 1)) (gone "/k/b") (image_sha256 "{"3" * 64}"))')
            second = f'(expect (line "hello") (line "{D.left_sum(rule)}") ' + (f'(line "{shows}") ' if shows else "") + f'(never "panic") (exit_status 0) (step_bound 9))'
            for name, text in CONTROL.items():
                if name.endswith("system.sexp"):
                    text = text.replace("(device_tree ", f"{_download('disk-tools')} {disk} (device_tree ", 1).rstrip()[:-1] + (second if twice else "") + ")\n"
                    require(old in text, f"the control's document has no {old!r}")
                    text = text.replace(old, new, 1) if old else text
                if name.endswith("board.sexp"):
                    text = text.replace("(board ", f"(board (device (kind {kind})) " + ("(device (kind virtio-blk)) " if kind == "virtio-net" else ""), 1)
                (home / name).parent.mkdir(parents=True, exist_ok=True)
                (home / name).write_text(text)
            faults = check(home)
            require(not faults, "; ".join(faults))
        found = D.left_sum(dict(left=[dict(path="/k/a", line="x", times=2, run=1)]))
        arm("GREEN a system with a disk that is switched on twice", None, with_disk)
        arm("RED a disk on a board that has none", "it has a disk, and its board b0 has none", lambda: with_disk(kind="tl16c550c"))
        arm("RED a second run that need not find the files", f"run 2 does not have to find the files left before it; the document's rule gives them the sum {found}", lambda: with_disk(found, "x"))
        arm("RED a file of another rule than the run finds", "run 2 does not have to find", lambda: with_disk("(times 2)", "(times 3)"))
        arm("RED a disk that one run alone sees", "nothing shows that its disk keeps a file", lambda: with_disk(twice=False))
        arm("RED a disk with no tools to make it", "with a disk its tools", lambda: with_disk(_download("disk-tools"), ""))
        arm("RED a disk with no drivers", "a disk needs a first stage", lambda: with_disk('(first_stage (file "bin/sh") (driver "fs/a/a"))', ""))
        arm("RED an authored file that is not there", "gone is missing", lambda: with_disk('(add (file "init")', '(add (file "gone")'))
        def with_work(old: str = "", new: str = "", twice: bool = True) -> None:
            stated = f'(work (id "W-A") (kind program) (file "init") (run 1) (output_sha256 "{"4" * 64}")) (place (kernel '
            require(old in stated, f"the control's work has no {old!r}")
            with_disk("(place (kernel ", stated.replace(old, new, 1) if old else stated, twice=twice)
        arm("GREEN work that the host does too", None, with_work)
        arm("GREEN one run is enough for work", None, lambda: with_work(twice=False))
        arm("RED work of a run that there is not", "W-A is the work of run 3, and the machine is switched on 2 times", lambda: with_work("(run 1)", "(run 3)"))
        arm("RED work that is not on the disk", "board.dts is not on the disk", lambda: with_work('(file "init")', '(file "board.dts")'))
        arm("RED work whose file is missing", "gone is missing", lambda: with_work('(file "init")', '(file "gone")'))
        arm("RED work that the console does not name", "no program on the disk names it", lambda: with_work('"W-A"', '"W-B"'))
        arm("RED a script without its archive", "W-A needs the archive", lambda: with_work("(kind program)", "(kind script)"))
        arm("RED a database whose power never fails", "W-A needs a power failure in run 1", lambda: with_work("(kind program)", "(kind database)"))
        arm("RED a database that nobody starts again", "and a whole run after it", lambda: with_work("(kind program) (file \"init\") (run 1)", "(kind database) (file \"init\") (run 2)"))
        def with_cut(kind: str, twice: bool = True) -> None:
            whole = CONTROL["systems/s0/system.sexp"]
            old = whole[whole.index("(place "):whole.index("(step_bound")]
            with_disk(old, f'(work (id "W-A") (kind {kind}) (file "init") (run 1) (output_sha256 "{"4" * 64}")) ' + old.replace("(exit_status 0)", "(exit_status 1) (power cut)"), twice=twice)
        arm("GREEN a database whose power fails, and a whole run after it", None, lambda: with_cut("database"))
        arm("RED a database whose power failure is the last thing", "and a whole run after it", lambda: with_cut("database", twice=False))
        arm("RED other work in a run that is cut off", "W-A cannot end in run 1, for the power fails there", lambda: with_cut("program"))
        arm("RED a package without a disk", "no place for a package", lambda: documents(system_sexp=("(device_tree ", _download("package") + " (device_tree ")))
        def with_network(old: str = "", new: str = "", kind: str = "virtio-net") -> None:
            of = {name: sha(N.text(name, 3)) for name in ("big", "one")}
            stated = (f'(network (address "10.0.0.1") (machine "10.0.0.2") (gives (name "big") (path "/k/big") (lines 3) (loses middle) (sha256 "{of["big"]}")) '
                      f'(asks (name "one") (path "/srv/one") (lines 3) (sha256 "{of["one"]}")) (missing "two")) (place (kernel ')
            require(old in stated, f"the control's network has no {old!r}")
            with_disk("(place (kernel ", stated.replace(old, new, 1) if old else stated, kind=kind, shows=of["big"])
        arm("GREEN a system with another machine on its network", None, with_network)
        arm("RED a network on a board that has none", "it has a network, and its board b0 has none", lambda: with_network(kind="virtio-blk"))
        arm("RED a file of another rule than the document's hash", "the file big has SHA-256", lambda: with_network('(path "/k/big") (lines 3)', '(path "/k/big") (lines 4)'))
        arm("RED two files of one name", "two files of the network have one name", lambda: with_network('(missing "two")', '(missing "one")'))
        arm("RED a file that the disk has under another name", "and the disk has that file as /srv/three", lambda: with_network("/srv/one", "/srv/three"))
        arm("RED a file that no run has to show", "no run has to show that one came whole", lambda: with_network('(asks (name "one") (path "/srv/one")', f'(gives (name "one") (path "/srv/one") (lines 3) (sha256 "{sha(N.text("one", 3))}")) (asks (name "three") (path "/srv/three")'))
        arm("RED a network without a disk", "no place for the files of a network", lambda: documents(system_sexp=("(place ", '(network (address "10.0.0.1") (machine "10.0.0.2") (gives (name "big") (path "/k/big") (lines 3) (sha256 "'
                                                                                                                  + "5" * 64 + '")) (asks (name "one") (path "/srv/one") (lines 3) (sha256 "' + "5" * 64 + '")) (missing "two")) (place ')))
        ends = dict(id="s", network=dict())
        arm("GREEN a system without a network gets no option", None, lambda: require(wired(ends, base, 1, None, base) == [], "an option"))
        ends["network"] = dict(address="10.0.0.1")
        arm("GREEN the other machine is started, and recorded", None, lambda: require(wired(ends, base, 2, None, Path("/r"))[:1] + wired(ends, base, 2, None, Path("/r"))[2:] == ["--other-machine", "--network-record", str(base / "network-2.txt")]
                                                                                  and wired(ends, base, 2, None, Path("/r"))[1].endswith(" -B /r/scripts/linux_network.py --system s"), "other options"))
        arm("GREEN a recording is played instead", None, lambda: require(wired(ends, base, 1, Path("/r"), base) == ["--network-replay", "/r/network.txt"], "other options"))

        def second_time(play: bool) -> bool:
            old = recording(base, 1)
            old.write_text("start 1\n")
            wired(ends, base, 1, base if play else None, base)
            there = old.exists()
            old.unlink(missing_ok=True)
            return there
        arm("GREEN a second run makes room for its recording, and a replay keeps the one it plays", None, lambda: require([second_time(False), second_time(True)] == [False, True], "the wrong recording is gone"))
        arm("RED a checkout whose path has a space", "one of these has a space in it", lambda: wired(ends, base, 1, None, Path("/a b")))
        def with_restarts(old: str = "", new: str = "") -> None:
            with_disk('(exit_status 0) (step_bound 9)', "(exit_status 0) (restarts 2) (cold same) (step_bound 9)".replace(old, new, 1))
        arm("GREEN a run that restarts and is compared with cold starts", None, with_restarts)
        arm("RED a comparison with cold starts that has no restart", "run 1 is to be compared with cold starts, and it never restarts", lambda: with_restarts("(restarts 2) ", ""))

        def lives(printed: bytes, packets: str, kept_disk: bytes, wanted_status: int = 0, report: str = "board run: passed, as the program says, after 9 steps") -> None:
            """Two starts from power-on, `ab` and `c`, against a run that restarted once."""
            folder = base / "lives"
            folder.mkdir(exist_ok=True)
            kept(folder, 1)[0].write_bytes(printed)
            kept(folder, 1)[1].write_text(report)
            recording(folder, 1).write_text(packets)
            (folder / "disk-used.img").write_bytes(kept_disk)
            (folder / "alone").write_bytes(b"0")

            def start(system, part, tool, image, disk, alone, number, play, root, restarts):
                require(restarts == 0 and play is None, "a start from power-on that restarts")
                life = disk.read_bytes()
                disk.write_bytes(str(int(life) + 1).encode())
                recording(alone, number).write_text(f"start 1\nsent {int(life)} ab\n")
                return [b"a\nb\n", b"c\n"][int(life)], "", 1 - int(life)
            faults = one_by_one(dict(network=dict(x=1)), dict(restarts=1, status=wanted_status), base, base, folder / "alone", folder, 1, base, start)
            require(not faults, "; ".join(faults))
        alike = (b"a\nb\nc\n", "start 1\nsent 0 ab\nstart 2\nsent 1 ab\n", b"2")
        arm("GREEN a restart that leaves nothing but the disk", None, lambda: lives(*alike))
        arm("RED a second life that says something else", "start 2 is another one than from power-on with the same disk; they part in the line 'd'", lambda: lives(b"a\nb\nd\n", *alike[1:]))
        arm("RED a first life that says something else", "start 1 is another one than from power-on with the same disk; they part in the line 'x'", lambda: lives(b"a\nx\nc\n", *alike[1:]))
        arm("RED a run that goes on longer", "start 2 is another one", lambda: lives(alike[0] + b"d\n", *alike[1:]))
        arm("RED other packets after a restart", "the packets are not those of starts from power-on", lambda: lives(alike[0], alike[1].replace("sent 1", "sent 2"), alike[2]))
        arm("RED another disk after a restart", "the disk is not the one that starts from power-on leave", lambda: lives(*alike[:2], b"3"))
        arm("RED another end", "the last start from power-on ended with 0", lambda: lives(*alike, 5))
        arm("RED a command that never ran the machine", "the machine never ran", lambda: lives(*alike, report="board run: network.txt: File exists (os error 17)"))
        program = base / "a.c"
        program.write_text('#include <stdio.h>\nint main(void) { puts("one"); return 7; }\n')
        arm("GREEN the host prints what the document names", None, lambda: require(by_host(dict(id="W-A", kind="program", file=program, output=sha(b"one\n"))) == (b"one\n", 7), "misread"))
        arm("RED the host prints something else", "W-A: this host prints other lines", lambda: by_host(dict(id="W-A", kind="program", file=program, output="0" * 64)))
        arm("RED a system without a disk that is switched on twice", "nothing that a second run could find",
            lambda: documents(system_sexp=("(expect ", '(expect (line "hello") (never "panic") (exit_status 0) (step_bound 9)) (expect ')))

        # A recorded run of the control system, written by the code that writes a real one.
        good_run = dict(console_bytes=9, console_sha256="3" * 64, steps=7, starts=1, taken=5, shared=4)

        def record_of(runs: int = 2, old: str = "", new: str = "", moved: str = "", times: int = 1, **result) -> None:
            home = base / "recorded"
            for name, text in CONTROL.items():
                (home / name).parent.mkdir(parents=True, exist_ok=True)
                (home / name).write_text(text)
            of = read("s0", home)
            for contract in JUDGES:
                (home / contract).write_text("(entry)\n")
            told = [dict(contract=contract, sha256=sha(b"(entry)\n"), statements=6, hold=6) for contract in JUDGES]
            text = written("s0", "2026-12-24", "a" * 40, "arm64 X", "rustc 1", inputs(of, home) | {"machine": "4" * 64}, runs, [good_run | result] * times, told)
            require(old in text, f"the control's record has no {old!r}")
            (home / "systems" / "s0" / "run.sexp").write_text(text.replace(old, new, 1) if old else text)
            if moved:
                (home / moved).write_text((home / moved).read_text() + "\n")
            faults = check(home)
            require(not faults, "; ".join(faults))
        arm("GREEN a recorded run of this document", None, record_of)
        arm("RED a record that its schema refuses", "commit", lambda: record_of(old=f'(commit "{"a" * 40}")', new='(commit "a1")'))
        arm("RED a first program edited after the run", "it ran another first-program than the one here", lambda: record_of(moved="systems/s0/init"))
        arm("RED a board edited after the run", "it ran another board than the one here", lambda: record_of(moved="profiles/b0/board.sexp"))
        arm("RED a record that leaves out what it ran", "it names the inputs", lambda: record_of(old=f'  (input (name machine) (sha256 "{"4" * 64}"))\n', new=""))
        arm("RED a record of another system", "it is a run of s1", lambda: record_of(old='(system "s0")', new='(system "s1")'))
        arm("RED an entry contract edited after the run", "judged by another systems/linux-riscv-entry-v0.sexp", lambda: record_of(moved="systems/linux-riscv-entry-v0.sexp"))
        arm("RED a record of a requirement that failed", "5 of 6 statements of systems/linux-riscv-entry-v0.sexp hold", lambda: record_of(old="(hold 6)", new="(hold 5)"))
        arm("RED a record that no contract judged", "it was judged by 1 contracts", lambda: record_of(old=f'  (judged (contract "systems/sbi-services-v0.sexp") (sha256 "{sha(b"(entry)" + bytes([10]))}") (statements 6) (hold 6))\n', new=""))
        arm("RED a record of one run", "one run cannot show", lambda: record_of(runs=1))
        arm("RED a record of a machine that was switched on once more", "switched on 2 times, and the document says 1", lambda: record_of(times=2))
        arm("RED a record of a machine that started once more", "started 2 times, and the document asks for 1", lambda: record_of(starts=2))

    ends = "board run: the program asks for a reset after 3 steps: restart 1\nboard run: passed, as the program says, after 7 steps; pc = 0x0, x10 = 0x0\n"
    counts = "the timer took the processor from a program 5 times, and another went on 4 times\n"
    first = outcome(b"hello", ends + counts)
    arm("GREEN two runs that agree", None, lambda: require(agreed([first, dict(first)]) == dict(console_bytes=5, console_sha256=sha(b"hello"), steps=7, starts=2, taken=5, shared=4), "misread"))
    arm("RED two runs whose consoles differ", "the runs differ in console_sha256", lambda: agreed([first, outcome(b"hallo", ends + counts)]))
    arm("RED two runs of different length", "the runs differ in steps: 7, 8", lambda: agreed([first, outcome(b"hello", ends.replace("after 7", "after 8") + counts)]))
    arm("RED a run on its own", "one run cannot show", lambda: agreed([first]))
    arm("GREEN a run in which the power failed has its steps counted too", None, lambda: require(outcome(b"", "board run: still running after 9 steps; pc = 0x0\n" + counts)["steps"] == 9, "misread"))
    arm("RED a command that does not say how long the run took", "does not say how many steps", lambda: outcome(b"hello", counts))
    arm("RED machine code that is not there", "the machine's code is not all there: crates/semulith-core", lambda: machine(ROOT / "docs"))

    system = dict(lines=["Linux version", "userspace", "bye"], never=["Oops"], status=0, shared=0, findings=[])
    good = "Linux version 7\nuserspace\nbye\n"

    def ended(cut: bool, report: str) -> None:
        faults = [fault for fault in judge(system | {"cut": cut}, "", 0, report) if "power should" in fault or "were spent" in fault]
        require(not faults, "; ".join(faults))
    arm("GREEN the power fails where the document says", None, lambda: ended(True, "board run: still running after 9 steps; pc = 0x0"))
    arm("RED the run ends before its power fails", "the run ended before it", lambda: ended(True, "board run: passed, as the program says, after 9 steps; pc = 0x0"))
    arm("RED the steps are spent before the run ends", "the document's steps were spent", lambda: ended(False, "board run: still running after 9 steps; pc = 0x0"))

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
    for name in ("--fetch", "--build", "--run", "--record"):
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
        elif args.record:
            faults = record(args.record)
            print("\n".join([f"  {fault}" for fault in faults] + [f"LINUX-SYSTEM {args.record}: " + ("NOT RECORDED" if faults else f"systems/{args.record}/run.sexp written")]))
            return 1 if faults else 0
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
