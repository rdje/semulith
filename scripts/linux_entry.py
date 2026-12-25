#!/usr/bin/env python3
"""Is a kernel entered in the state its own documentation asks for? (systems/linux-riscv-entry-v0.sexp, P6-LINUX.3)

  linux_entry.py --run <id>     run a built system of systems/ to the kernel's first instruction, save the machine there, and judge each requirement on it
  linux_entry.py --check        the contract fits its schema, each requirement has its source, and each check of this file is used once
  linux_entry.py --self-test    the controls, offline, on a small machine made here: each requirement broken by itself

It reads the processor and the RAM that `semulith board run --stop-at --save` wrote, never the kernel's console: a kernel can boot from a wrong state."""
from __future__ import annotations

import argparse
from pathlib import Path
import shutil
import struct
import subprocess
import sys

import check_sexp_schema as Schema
import linux_system as L
import sexp as S

ROOT = L.ROOT
CONTRACT = "systems/linux-riscv-entry-v0.sexp"
TWO_MIB = 0x20_0000


# --- the device tree as the kernel gets it ----------------------------------------------------------------------------------------------------------
class Node:
    def __init__(self, name: str) -> None:
        self.name, self.values, self.children = name, {}, []

    def child(self, name: str) -> "Node | None":
        return next((c for c in self.children if c.name == name or c.name.split("@")[0] == name), None)

    def number(self, name: str) -> int:
        L.require(len(self.values.get(name, b"")) in (4, 8), f"the device tree: {self.name or '/'} has no number {name}")
        return int.from_bytes(self.values[name], "big")

    def regions(self) -> list[tuple[int, int]]:
        """`reg` as (start, end), with two cells for each address and each size."""
        reg = self.values.get("reg", b"")
        L.require(bool(reg) and len(reg) % 16 == 0, f"the device tree: {self.name} has no region")
        return [(at, at + size) for at, size in struct.iter_unpack(">QQ", reg)]


def device_tree(blob: bytes) -> tuple[Node, int]:
    """A flattened device tree (its specification, chapter 5): the root, and the whole size."""
    L.require(blob[:4] == b"\xd0\x0d\xfe\xed" and len(blob) >= 40, "a1 does not lead to a device tree")
    size, at, strings = struct.unpack_from(">3I", blob, 4)
    L.require(max(at, strings) < size <= len(blob), "the device tree is cut short")
    blob, above, root = blob[:size], [], None
    while True:
        token, at = int.from_bytes(blob[at:at + 4], "big"), at + 4
        if token == 1:
            end = blob.index(0, at)
            node = Node(blob[at:end].decode())
            if above:
                above[-1].children.append(node)
            root, at = root or node, (end + 4) & ~3
            above.append(node)
        elif token == 2:
            L.require(bool(above), "the device tree closes a node it never opened")
            above.pop()
        elif token == 3:
            length, name = struct.unpack_from(">2I", blob, at)
            name = blob[strings + name:blob.index(0, strings + name)].decode()
            above[-1].values[name], at = blob[at + 8:at + 8 + length], (at + 8 + length + 3) & ~3
        elif token == 9:
            L.require(root is not None and not above, "the device tree ends inside a node")
            return root, size
        else:
            L.require(token == 4, f"the device tree has an unknown token {token}")


# --- the machine at the kernel's first instruction ---------------------------------------------------------------------------------------------------
def loaded(elf: bytes, base: int, size: int) -> tuple[bytes, list[tuple[int, int]]]:
    """The RAM as the ELF file fills it, before the first instruction, and where each part of the file lies."""
    ram, parts = bytearray(size), []
    offset, entry_size, count = struct.unpack_from("<Q", elf, 32)[0], *struct.unpack_from("<2H", elf, 54)
    for i in range(count):
        kind, _, at, _, address, held, needs, _ = struct.unpack_from("<2I6Q", elf, offset + i * entry_size)
        if kind == 1:
            ram[address - base:address - base + held] = elf[at:at + held]
            parts.append((address, address + needs))
    L.require(len(ram) == size, "the ELF file loads outside the RAM")
    return bytes(ram), parts


def machine(folder: Path, elf: bytes) -> dict:
    form = S.read_file(folder / "processor.sexp")[0]
    number = lambda text: int(str(text), 16)
    ram, base = (folder / "ram.bin").read_bytes(), number(L.one(form, "ram_base"))
    before, parts = loaded(elf, base, len(ram))
    return dict(pc=number(L.one(form, "pc")), mode=str(L.one(form, "mode")), x={int(f[1]): number(f[2]) for f in L.forms(form, "x")},
                csr={str(f[1]): number(f[2]) for f in L.forms(form, "csr")}, base=base, ram=ram, loaded=before, parts=parts)


def tree_of(m: dict) -> tuple[Node, tuple[int, int]]:
    at = m["x"][11]
    L.require(m["base"] <= at < m["base"] + len(m["ram"]), f"a1 is {at:#x}, outside the RAM")
    root, size = device_tree(m["ram"][at - m["base"]:])
    return root, (at, at + size)


def reserved(root: Node) -> list[tuple[int, int]]:
    held = root.child("reserved-memory")
    return sorted(region for node in (held.children if held else []) if "no-map" in node.values for region in node.regions())


def within(address: int, regions: list[tuple[int, int]]) -> bool:
    return any(start <= address < end for start, end in regions)


# Each check returns what holds, in words, or raises `Refused` with what does not.
def hart_id(m: dict) -> str:
    hart, cpus = m["x"][10], tree_of(m)[0].child("cpus")
    L.require(hart == m["csr"]["mhartid"], f"a0 is {hart:#x}, and the hart's id is {m['csr']['mhartid']:#x}")
    L.require(cpus is not None and hart in [cpu.number("reg") for cpu in cpus.children if cpu.name.startswith("cpu@")], f"the device tree has no processor {hart}")
    return f"a0 = {hart}, the hart's own id and a processor of the tree"


def whole_tree(m: dict) -> str:
    root, (at, end) = tree_of(m)
    memory = [region for node in root.children if node.name.split("@")[0] == "memory" for region in node.regions()]
    ram = (m["base"], m["base"] + len(m["ram"]))
    L.require(memory == [ram], f"the device tree's memory is {[tuple(map(hex, r)) for r in memory]}, and the RAM is {ram[0]:#x} to {ram[1]:#x}")
    return f"a1 = {at:#x}, a whole tree of {end - at} bytes with the board's RAM"


def no_translation(m: dict) -> str:
    L.require(m["csr"]["satp"] == 0, f"satp is {m['csr']['satp']:#x}")
    return "satp = 0"


def firmware_reserved(m: dict) -> str:
    root, tree = tree_of(m)
    held = reserved(root)
    handler, scratch = m["csr"]["mtvec"] & ~3, m["csr"]["mscratch"]
    for what, address in (("the firmware's trap handler", handler), ("its scratch space", scratch)):
        L.require(within(address, held), f"{what} is at {address:#x}, which no region with no-map holds")
    program = [part for part in m["parts"] if within(handler, [part])]
    L.require(len(program) == 1, f"no part of the image has the firmware's trap handler at {handler:#x}")
    start, end = program[0]
    for region in held:
        start = region[1] if region[0] <= start < region[1] else start
    L.require(start >= end, f"the firmware's program goes on at {start:#x}, which no region with no-map holds")
    left, base = bytearray(m["ram"]), m["base"]
    for start, end in [*held, tree]:
        left[start - base:end - base] = m["loaded"][start - base:end - base]
    if left != m["loaded"]:
        page = next(p for p in range(0, len(left), 4096) if left[p:p + 4096] != m["loaded"][p:p + 4096])
        at = next(i for i in range(page, page + 4096) if left[i] != m["loaded"][i])
        raise L.Refused(f"the byte at {base + at:#x} changed before the kernel ran, outside every reserved region")
    return f"{len(held)} region(s) with no-map, {sum(end - start for start, end in held):,} bytes, hold every byte the firmware changed"


def placement(m: dict) -> str:
    root, tree = tree_of(m)
    pc, base = m["pc"], m["base"]
    head = m["ram"][pc - base:pc - base + 64]
    L.require(len(head) == 64 and head[56:60] == b"RSC\x05", f"no kernel starts at {pc:#x}")
    offset, size, flags = struct.unpack_from("<3Q", head, 8)
    L.require(pc % TWO_MIB == 0, f"{pc:#x} is no 2 MiB boundary")
    L.require(pc == base + offset, f"the kernel is at {pc:#x}, and its header asks for {base + offset:#x}")
    L.require(flags & 1 == 0, "the kernel is a big-endian one")
    L.require(0 < size <= base + len(m["ram"]) - pc, f"the kernel needs {size:,} bytes, which end outside the RAM")
    chosen = root.child("chosen")
    L.require(chosen is not None, "the device tree has no /chosen")
    others = [("the device tree", tree), ("the RAM disk", (chosen.number("linux,initrd-start"), chosen.number("linux,initrd-end")))]
    for what, (start, end) in others + [("a reserved region", region) for region in reserved(root)]:
        L.require(end <= pc or pc + size <= start, f"{what}, {start:#x} to {end:#x}, lies in the kernel's memory")
    return f"entered at {pc:#x} as its header asks, with {size:,} bytes for itself"


def supervisor(m: dict) -> str:
    L.require(m["mode"] == "S", f"the kernel is entered in mode {m['mode']}")
    return "supervisor mode"


CHECKS = {"hart-id": hart_id, "device-tree": whole_tree, "no-translation": no_translation, "firmware-reserved": firmware_reserved, "placement": placement, "supervisor": supervisor}


def judge(m: dict, requirements: list[tuple[str, str]]) -> list[tuple[str, bool, str]]:
    said = []
    for name, check in requirements:
        try:
            said.append((name, True, CHECKS[check](m)))
        except (L.Refused, ValueError, IndexError, struct.error) as error:
            said.append((name, False, str(error)))
    return said


# --- the contract -----------------------------------------------------------------------------------------------------------------------------------
def contract(root: Path = ROOT) -> list[tuple[str, str]]:
    tree = next(f for f in S.read_file(root / CONTRACT) if isinstance(f, list) and str(f[0]) == "entry")
    return [(str(L.one(r, "id")), str(L.one(r, "check"))) for r in L.forms(tree, "requirement")]


def check(root: Path = ROOT) -> list[str]:
    faults = [str(error) for error in Schema.validate_file(root / CONTRACT, *Schema.load_schema(ROOT / "schema" / "entry.sexp"))]
    if faults:
        return faults
    tree = next(f for f in S.read_file(root / CONTRACT) if isinstance(f, list) and str(f[0]) == "entry")
    sources, used = {str(L.one(s, "id")) for s in L.forms(tree, "source")}, sorted(name for _, name in contract(root))
    for r in L.forms(tree, "requirement"):
        name, cited = str(L.one(r, "id")), (str(L.one(r, "source", "")), str(L.one(r, "at", "")))
        if str(L.one(r, "authority")) == "documentation":
            if cited[0] not in sources or not cited[1]:
                faults.append(f"{name}: it cites no heading of a source of this contract")
        elif any(cited):
            faults.append(f"{name}: it is the laboratory's, and cites a source")
    if used != sorted(CHECKS):
        faults.append(f"the requirements use {used}, and this script checks {sorted(CHECKS)}")
    return faults


def run(system: dict, tool: Path, root: Path = ROOT) -> list[tuple[str, bool, str]]:
    folder = root / L.BUILD / system["id"]
    image, kept, kernel = folder / "system.elf", folder / "entry", system["place"]["kernel"]
    L.require(image.is_file() and L.sha(image.read_bytes()) == system["image"], f"no image of this document here; `python3 scripts/linux_system.py --build {system['id']}` makes it")
    L.require(tool.is_file(), f"{tool} is absent; `cargo build --release -p semulith-cli` builds it")
    if kept.is_dir():
        shutil.rmtree(kept)
    done = subprocess.run([str(tool), "board", "run", str(image), "--board", system["board"], "--steps", str(system["bound"]), "--stop-at", f"{kernel:#x}", "--save", str(kept)],
                          stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, stdin=subprocess.DEVNULL, check=False, text=True)
    L.require(done.returncode == 0 and f"stopped at {kernel:#x}," in done.stderr, f"the run never came to {kernel:#x}: {done.stderr.strip()}")
    print(done.stderr.strip().splitlines()[0])
    return judge(machine(kept, image.read_bytes()), contract(root))


# --- the controls -----------------------------------------------------------------------------------------------------------------------------------
def _tree(nodes: list, strings: dict) -> bytes:
    """A flattened tree from (name, {property: bytes}, [children]), the way `device_tree` reads it."""
    def text(value: bytes) -> bytes:
        return value + bytes(-len(value) % 4)

    def body(name: str, values: dict, children: list) -> bytes:
        out = struct.pack(">I", 1) + text(name.encode() + b"\0")
        for key, value in values.items():
            at = strings.setdefault(key, sum(len(k) + 1 for k in strings))
            out += struct.pack(">3I", 3, len(value), at) + text(value)
        return out + b"".join(body(*child) for child in children) + struct.pack(">I", 2)

    structure = body(*nodes) + struct.pack(">I", 9)
    names = b"".join(key.encode() + b"\0" for key in strings)
    head = struct.pack(">10I", 0xD00DFEED, 56 + len(structure) + len(names), 56, 56 + len(structure), 40, 17, 16, 0, len(names), len(structure))
    return head + bytes(16) + structure + names


def _machine(**change) -> dict:
    """A small machine at a kernel's first instruction: 6 MiB of RAM, the firmware in the first 64 KiB, the kernel at 2 MiB, a RAM disk and the tree above it."""
    base, size = 0x8000_0000, 6 << 20
    of = dict(hart=0, cpu=0, a1=0x8050_0000, satp=0, reserved=(base, 0x1_0000), no_map=True, memory=(base, size), pc=0x8020_0000, offset=TWO_MIB, image=0x10_0000, flags=0, mode="S",
              disk=(0x8040_0000, 0x8040_1000), mtvec=0x8000_0400, mscratch=0x8000_8000, program=(base, base + 0x8000), stray=None, magic=b"RSC\x05") | change
    region = lambda pair: struct.pack(">QQ", *pair)
    held = {"reg": region(of["reserved"])} | ({"no-map": b""} if of["no_map"] else {})
    tree = _tree(("", {}, [("chosen", {"linux,initrd-start": of["disk"][0].to_bytes(8, "big"), "linux,initrd-end": of["disk"][1].to_bytes(8, "big")}, []),
                           ("memory@80000000", {"device_type": b"memory\0", "reg": region(of["memory"])}, []),
                           ("cpus", {}, [(f"cpu@{of['cpu']:x}", {"reg": of["cpu"].to_bytes(4, "big")}, [])]),
                           ("reserved-memory", {}, [("resident@80000000", held, [])])]), {})
    ram = bytearray(size)
    kernel = bytes(8) + struct.pack("<3Q", of["offset"], of["image"], of["flags"]) + bytes(24) + of["magic"] + bytes(4)
    ram[of["pc"] - base:of["pc"] - base + 64] = kernel
    before = bytes(ram)
    ram[0x8000:0x8004] = b"used"
    ram[0x50_0000:0x50_0000 + len(tree)] = tree
    if of["stray"]:
        ram[of["stray"] - base] ^= 1
    return dict(pc=of["pc"], mode=of["mode"], x={10: of["hart"], 11: of["a1"]}, csr=dict(mhartid=0, satp=of["satp"], mtvec=of["mtvec"], mscratch=of["mscratch"]), base=base, ram=bytes(ram),
                loaded=before, parts=[of["program"], (of["pc"], of["pc"] + of["image"])])


def self_test() -> int:
    passed = failed = 0

    def arm(what: str, ok: bool, word: str) -> None:
        nonlocal passed, failed
        passed, failed = passed + ok, failed + (not ok)
        print(f"  {'pass' if ok else 'FAIL'}  {what}" + ("" if ok else f": {word}"))

    every = [(name, name) for name in CHECKS]
    said = judge(_machine(), every)
    arm("GREEN a machine that meets every requirement", all(ok for _, ok, _ in said), str(said))
    said = judge(_machine(image=0x20_0000, disk=(0x8040_0000, 0x8040_0000)), every)
    arm("GREEN a RAM disk that starts where the kernel's memory ends", all(ok for _, ok, _ in said), str(said))
    for what, broken, word, change in (
            ("another number in a0", "hart-id", "a0 is 0x1", dict(hart=1)),
            ("a tree without this processor", "hart-id", "no processor 0", dict(cpu=1)),
            ("an a1 that leads to no tree", "device-tree", "does not lead to a device tree", dict(a1=0x8050_0004)),
            ("an a1 outside the RAM", "device-tree", "outside the RAM", dict(a1=0x1000)),
            ("a tree with another memory", "device-tree", "the device tree's memory is", dict(memory=(0x8000_0000, 8 << 20))),
            ("an address translation", "no-translation", "satp is", dict(satp=0x8000_0000_0008_0000)),
            ("a firmware that is not reserved", "firmware-reserved", "the firmware's trap handler is at 0x80000400", dict(reserved=(0x8001_0000, 0x1_0000))),
            ("a reserved region without no-map", "firmware-reserved", "the firmware's trap handler is at 0x80000400", dict(no_map=False)),
            ("a trap handler outside the region", "firmware-reserved", "trap handler is at 0x80010000", dict(mtvec=0x8001_0001)),
            ("a firmware whose end is not reserved", "firmware-reserved", "goes on at 0x80010000", dict(program=(0x8000_0000, 0x8001_0001))),
            ("a trap handler that no part of the image has", "firmware-reserved", "no part of the image", dict(program=(0x8000_0000, 0x8000_0400))),
            ("a scratch space outside the region", "firmware-reserved", "its scratch space is at", dict(mscratch=0x8001_0000)),
            ("a byte changed one past the region", "firmware-reserved", "the byte at 0x80010000 changed", dict(stray=0x8001_0000)),
            ("a byte of the kernel changed", "firmware-reserved", "the byte at 0x80200100 changed", dict(stray=0x8020_0100)),
            ("no kernel at the entry", "placement", "no kernel starts at", dict(magic=b"RSC\x04")),
            ("a kernel off the boundary", "placement", "no 2 MiB boundary", dict(pc=0x8020_1000, offset=0x20_1000)),
            ("a kernel off its load offset", "placement", "its header asks for", dict(offset=0x40_0000)),
            ("a big-endian kernel", "placement", "big-endian", dict(flags=1)),
            ("a kernel larger than the RAM", "placement", "end outside the RAM", dict(image=0x40_0001, disk=(0x8001_0000, 0x8001_0001))),
            ("a RAM disk in the kernel's memory", "placement", "the RAM disk", dict(disk=(0x802F_FFFF, 0x8040_0000))),
            ("a device tree in the kernel's memory", "placement", "the device tree, 0x80500000", dict(image=0x30_0001, disk=(0x8001_0000, 0x8001_0001))),
            ("a reserved region in the kernel's memory", "placement", "a reserved region", dict(reserved=(0x8000_0000, 0x20_0001))),
            ("a kernel in machine mode", "supervisor", "mode M", dict(mode="M"))):
        said = judge(_machine(**change), every)
        found = [text for name, ok, text in said if name == broken and not ok]
        arm(f"RED {what}", bool(found) and word in found[0], str(said))
        if change.keys() & {"satp", "hart", "mode", "stray", "flags", "mtvec", "mscratch", "program"}:
            others = [name for name, ok, _ in said if not ok and name != broken]
            arm(f"GREEN no other requirement falls with {what}", not others, str(others))
    print(f"LINUX-ENTRY --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--run", metavar="ID")
    action.add_argument("--check", action="store_true")
    action.add_argument("--self-test", action="store_true")
    parser.add_argument("--tool", type=Path, default=ROOT / "target" / "release" / "semulith")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        if args.check:
            faults = check()
            print("\n".join([f"  {fault}" for fault in faults] + [f"LINUX-ENTRY --check: {len(faults)} fault(s)"]))
            return 1 if faults else 0
        said = run(L.read(args.run), args.tool)
    except (L.Refused, OSError, S.SexpError) as error:
        print(f"LINUX-ENTRY: REFUSED — {error}", file=sys.stderr)
        return 2
    print("\n".join(f"  {'met    ' if ok else 'NOT MET'}  {name}: {word}" for name, ok, word in said))
    wrong = sum(not ok for _, ok, _ in said)
    print(f"LINUX-ENTRY {args.run}: {len(said) - wrong} of {len(said)} requirements met")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
