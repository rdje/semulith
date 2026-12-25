#!/usr/bin/env python3
"""Does the firmware below Linux answer as its specification says? (systems/sbi-services-v0.sexp, P6-LINUX.2)

  linux_firmware.py --run <id>     put a small supervisor program where the system of systems/ has its kernel, let it make every call of the contract, and judge the answers
  linux_firmware.py --check        the contract fits its schema, and each call has its own name
  linux_firmware.py --self-test    the controls, offline, on answers made here: each wrong in one way

The program is made from the contract. For each call it writes down every register, the time and the pending interrupts; this script reads them from the RAM that
`semulith board run --save` keeps. It judges nothing itself."""
from __future__ import annotations

import argparse
from pathlib import Path
import shutil
import struct
import subprocess
import sys

import check_sexp_schema as Schema
import linux_entry as Entry
import linux_system as L
import sexp as S
from riscv_asm import Assembler

ROOT = L.ROOT
CONTRACT = "systems/sbi-services-v0.sexp"
FOLDER = "sbi-services"
TEXT, TYPED = b"typed to the firmware, please\n", b"semulith answers"
SOON = 20_000                                    # ticks: 2 ms of the machine's time
TIMER, SOFTWARE = 1 << 5, 1 << 1                 # the supervisor's bits in sip
# Where the program keeps things, from its first byte on.
CODE, WORDS, BUFFER, TRAP, RECORDS, SIZE, ROOM = 0x40, 0xA000, 0xB000, 0xB800, 0x1_0000, 0x200, 0x10_0000
# In a record: the time before the call, the time after it, sip after it, sip and the time after the wait, the time asked for, the bytes read, the calls made, and x0 to x31.
BEFORE, AFTER, SIP, LATER, THEN, ASKED, READ, CALLS, X = (8 * i for i in range(9))
TRIES = 2_000


# --- the contract -----------------------------------------------------------------------------------------------------------------------------------
def contract(root: Path = ROOT) -> list[dict]:
    tree = next(f for f in S.read_file(root / CONTRACT) if isinstance(f, list) and str(f[0]) == "services")
    number = lambda call, name: int(str(L.one(call, name)), 16) if L.forms(call, name) else None
    return [dict(id=str(L.one(c, "id")), service=str(L.one(c, "service")), extension=number(c, "extension"), function=int(L.one(c, "function")),
                 arguments=[str(a[1]) for a in L.forms(c, "argument")], error=int(L.one(c, "error")), value=number(c, "value"), least=number(c, "least"), below=number(c, "below"),
                 then=str(L.one(c, "then", ""))) for c in L.forms(tree, "call")]


def check(root: Path = ROOT) -> list[str]:
    faults = [str(error) for error in Schema.validate_file(root / CONTRACT, *Schema.load_schema(ROOT / "schema" / "services.sexp"))]
    if faults:
        return faults
    calls = contract(root)
    names = [call["id"] for call in calls]
    faults += [f"two calls are named {name}" for name in sorted(set(names)) if names.count(name) > 1]
    faults += [f"{call['id']}: a call has at most 6 arguments" for call in calls if len(call["arguments"]) > 6]
    if [call["id"] for call in calls if call["then"] == "run-ends"] != names[-1:]:
        faults.append("the last call, and no other, ends the run")
    return faults


# --- the program ------------------------------------------------------------------------------------------------------------------------------------
class Program:
    """Words of code with labels, assembled by the profile's own encoding."""

    def __init__(self, base: int) -> None:
        self.base, self.lines, self.labels = base, [], {}
        self.assembler = Assembler(ROOT / "profiles/rv64gc-lab-v0/encoding.sexp")

    def add(self, *lines) -> None:
        self.lines += lines

    def number(self, register: int, value: int) -> None:
        """Any 64-bit number, 11 bits at a time after the first 20."""
        value = value - (1 << 64) if value >> 63 else value
        steps = []
        while not -2048 <= value < 2048:
            steps.append(value & 0x7FF)
            value >>= 11
        self.add(f"addi x{register}, x0, {value}")
        for low in reversed(steps):
            self.add(f"slli x{register}, x{register}, 11", f"addi x{register}, x{register}, {low}")

    def label(self, name: str) -> None:
        self.labels[name] = len(self.lines)

    def words(self) -> bytes:
        out = b""
        for i, line in enumerate(self.lines):
            if "@" in line:
                head, name = line.split("@")
                line = f"{head}{4 * (self.labels[name] - i)}"
            word = bytes(self.assembler.assemble_image([line], self.base + 4 * i))
            L.require(len(word) == 4, f"{line}: not one word")
            out += word
        return out


def pattern(register: int) -> int:
    """What a register holds before a call, when no argument is in it."""
    return 0x400 + 0x11 * register


def arguments(call: dict, base: int) -> dict[int, int | None]:
    """The registers a call passes; None is a value that is known only when the program runs."""
    known = {"text": base + WORDS, "buffer": base + BUFFER, "length": len(TEXT), "soon": None}
    return {10 + i: known[a] if a in known else int(a, 16) for i, a in enumerate(call["arguments"])} | {16: call["function"], 17: call["extension"]}


def program(calls: list[dict], base: int) -> bytes:
    """A boot image: the header a kernel has, the code, and the text it writes."""
    p = Program(base + CODE)
    # An unexpected trap leaves its cause and stops. No interrupt is taken; the timer and the software interrupt wake a hart that waits.
    p.number(5, base + TRAP)
    p.add("csrrw x0, sscratch, x5", "jal x6, @start", "csrrw x5, sscratch, x5", "csrrs x6, scause, x0", "sd x6, 8, x5", "csrrs x6, sepc, x0", "sd x6, 16, x5", "addi x6, x0, 1",
          "sd x6, 0, x5", "jal x0, 0")
    p.label("start")
    p.add("csrrw x0, stvec, x6", "csrrci x0, sstatus, 2", f"addi x5, x0, {TIMER | SOFTWARE}", "csrrw x0, sie, x5")
    for n, call in enumerate(calls):
        record = base + RECORDS + n * SIZE
        p.label(f"call{n}")
        p.number(2, record)
        p.add("csrrw x0, sscratch, x2", "csrrs x31, time, x0", f"sd x31, {BEFORE}, x2")
        passed = arguments(call, base)
        for register, value in passed.items():
            if value is not None:
                p.number(register, value)
            else:
                p.number(5, SOON)
                p.add(f"add x{register}, x31, x5", f"sd x{register}, {ASKED}, x2")
        if call["then"] == "input-read":
            p.add(f"ld x5, x2, {READ}", "add x11, x11, x5")
        p.add(*(f"addi x{r}, x0, {pattern(r)}" for r in range(1, 32) if r not in passed), "ecall", "csrrw x2, sscratch, x2")
        p.add(*(f"sd x{r}, {X + 8 * r}, x2" for r in range(32) if r != 2))
        p.add("csrrs x5, sscratch, x0", f"sd x5, {X + 16}, x2", "csrrs x5, time, x0", f"sd x5, {AFTER}, x2", "csrrs x5, sip, x0", f"sd x5, {SIP}, x2",
              f"ld x5, x2, {CALLS}", "addi x5, x5, 1", f"sd x5, {CALLS}, x2")
        p.number(7, TRIES)
        if call["then"] == "input-read":
            # Count what came, and ask again until all is there or the tries are used up.
            p.add(f"ld x6, x2, {READ}", "add x6, x6, x11", f"sd x6, {READ}, x2", f"addi x8, x0, {len(TYPED)}", f"bgeu x6, x8, @done{n}", f"bgeu x5, x7, @done{n}", "addi x9, x0, 1000")
            p.label(f"rest{n}")
            p.add("addi x9, x9, -1", f"bne x9, x0, @rest{n}", f"jal x0, @call{n}")
            p.label(f"done{n}")
        elif call["then"] in ("timer-fires", "software-fires"):
            p.number(7, 4 * SOON)
            p.label(f"wait{n}")
            p.add("csrrs x5, sip, x0", f"andi x6, x5, {TIMER if call['then'] == 'timer-fires' else SOFTWARE}", f"bne x6, x0, @came{n}", "addi x7, x7, -1", f"bne x7, x0, @wait{n}")
            p.label(f"came{n}")
            p.add("csrrs x6, time, x0", f"sd x5, {LATER}, x2", f"sd x6, {THEN}, x2", f"csrrci x0, sip, {SOFTWARE}")
    p.add("jal x0, 0")
    code = p.words()
    L.require(CODE + len(code) <= WORDS and RECORDS + len(calls) * SIZE <= ROOM, "the program needs more room")
    head = bytes(p.assembler.assemble_image([f"jal x0, {CODE}"], base)).ljust(8, b"\0") + struct.pack("<3Q", base & 0x7FF_FFFF, ROOM, 0) + bytes(24) + b"RSC\x05" + bytes(4)
    return (head + code).ljust(WORDS, b"\0") + TEXT


# --- the judgement ----------------------------------------------------------------------------------------------------------------------------------
def judge(calls: list[dict], ram: bytes, base: int, console: str, passed: bool) -> list[tuple[str, bool, str]]:
    """`ram` starts with the program's first byte, which was at `base`."""
    said, armed = [], None
    cell = lambda at: struct.unpack_from("<Q", ram, at)[0]
    trap = f"; the program itself trapped, cause {cell(TRAP + 8):#x} at {cell(TRAP + 16):#x}" if cell(TRAP) else ""
    for n, call in enumerate(calls):
        at = RECORDS + n * SIZE
        faults = []
        made, error, value = cell(at + CALLS), cell(at + X + 80), cell(at + X + 88)
        error -= (error >> 63) << 64
        if call["then"] == "run-ends":
            faults += [f"the call came back, with error {error}"] if made else []
            faults += [] if cell(at + BEFORE) else [f"the program never came to this call{trap}"]
            faults += [] if passed else ["the board did not end its run as passed"]
            said.append((call["id"], not faults, "; ".join(faults) or "no return, and the board ended its run as passed"))
            continue
        if not made:
            said.append((call["id"], False, f"no answer{trap}"))
            continue
        if error != call["error"]:
            faults.append(f"the error is {error}, not {call['error']}")
        if (call["value"] is not None and value != call["value"]) or (call["least"] is not None and value < call["least"]) or (call["below"] is not None and value >= call["below"]):
            faults.append(f"the value is {value:#x}")
        for register, passed_in in ({r: pattern(r) for r in range(1, 32)} | {r: v for r, v in arguments(call, base).items()}).items():
            if register not in (10, 11) and cell(at + X + 8 * register) != passed_in:
                faults.append(f"x{register} came back as {cell(at + X + 8 * register):#x}, not {passed_in:#x}")
        asked, pending, word = cell(at + ASKED), cell(at + SIP), f"error {error}, value {value:#x}"
        armed = asked or armed
        if call["then"] == "timer-fires":
            if cell(at + AFTER) < asked and pending & TIMER:
                faults.append("the interrupt was pending before its time")
            if not cell(at + LATER) & TIMER or cell(at + THEN) < asked:
                faults.append("the interrupt did not come at its time")
            word += f"; pending {cell(at + THEN) - asked} ticks after the time asked for"
        elif call["then"] == "timer-quiet" and pending & TIMER:
            faults.append("the timer interrupt is still pending")
        elif call["then"] == "software-fires" and not cell(at + LATER) & SOFTWARE:
            faults.append("no software interrupt came")
        elif call["then"] == "time-passed":
            if armed is None or cell(at + BEFORE) >= armed or cell(at + AFTER) < armed:
                faults.append("the hart did not sleep until its alarm")
            word += f"; asleep for {cell(at + AFTER) - cell(at + BEFORE)} ticks"
        elif call["then"] == "text-shown":
            # OpenSBI puts a carriage return before each line feed, for a terminal.
            if value > len(TEXT) or TEXT[:value].decode() not in console.replace("\r\n", "\n"):
                faults.append(f"the console does not show the {value} bytes that the call reports")
        elif call["then"] == "byte-shown" and chr(call_byte(call)) not in console.partition(TEXT.decode().strip())[2]:
            faults.append("the console does not show the byte")
        elif call["then"] == "input-read":
            got = ram[BUFFER:BUFFER + cell(at + READ)]
            if got != TYPED:
                faults.append(f"it read {got!r}, and {TYPED!r} was typed")
            word += f"; {len(got)} bytes read in all"
        said.append((call["id"], not faults, "; ".join(faults) or word))
    return said


def call_byte(call: dict) -> int:
    return int(call["arguments"][0], 16)


# --- the run ----------------------------------------------------------------------------------------------------------------------------------------
def run(system: dict, tool: Path, root: Path = ROOT) -> list[tuple[str, bool, str]]:
    calls, base = contract(root), system["place"]["kernel"]
    disk, folder = bytes(4096), root / L.BUILD / FOLDER
    image, _ = L.pack(L.content(system, "firmware", root), L.device_tree(system, len(disk)), program(calls, base), disk, system["place"], L.board(system["board"], root)["ram"])
    if folder.is_dir():
        shutil.rmtree(folder)
    folder.mkdir(parents=True)
    (folder / "system.elf").write_bytes(image)
    (folder / "typed.script").write_text(f"wait {TEXT.decode().strip()}\nkeys {TYPED.hex(' ')}\n")
    L.require(tool.is_file(), f"{tool} is absent; `cargo build --release -p semulith-cli` builds it")
    done = subprocess.run([str(tool), "board", "run", str(folder / "system.elf"), "--board", system["board"], "--steps", "200000000", "--serial-script", str(folder / "typed.script"),
                           "--save", str(folder / "end")], capture_output=True, stdin=subprocess.DEVNULL, check=False)
    word = done.stderr.decode(errors="replace").strip()
    (folder / "console.txt").write_bytes(done.stdout)
    (folder / "stderr.txt").write_text(word + "\n")
    L.require((folder / "end" / "ram.bin").is_file(), f"the run left no RAM: {word}")
    print(word.splitlines()[0])
    m = Entry.machine(folder / "end", image)
    return judge(calls, m["ram"][base - m["base"]:][:ROOM], base, done.stdout.decode(errors="replace"), done.returncode == 0 and "passed, as the program says" in word)


# --- the controls -----------------------------------------------------------------------------------------------------------------------------------
BASE = 0x8020_0000


def _answers(calls: list[dict]) -> tuple[bytearray, str]:
    """What a firmware that meets the contract would leave."""
    ram, now = bytearray(ROOM), 1_000
    put = lambda at, value: struct.pack_into("<Q", ram, at, value & (1 << 64) - 1)
    armed = 0
    for n, call in enumerate(calls):
        at = RECORDS + n * SIZE
        put(at + BEFORE, now)
        if call["then"] == "run-ends":
            break
        for register, value in ({r: pattern(r) for r in range(1, 32)} | arguments(call, BASE)).items():
            put(at + X + 8 * register, value or 0)
        value = call["value"] if call["value"] is not None else call["least"] or 0
        put(at + X + 80, call["error"])
        put(at + X + 88, len(TEXT) if call["then"] == "text-shown" else value)
        put(at + CALLS, 1)
        if "soon" in call["arguments"]:
            armed = now + SOON
            put(at + ASKED, armed)
        put(at + AFTER, now + 100)
        if call["then"] == "timer-fires":
            now = armed
            put(at + LATER, TIMER)
            put(at + THEN, now + 3)
        elif call["then"] == "software-fires":
            put(at + LATER, SOFTWARE)
        elif call["then"] == "time-passed":
            now = armed
            put(at + AFTER, now + 9)
        elif call["then"] == "input-read":
            put(at + READ, len(TYPED))
            ram[BUFFER:BUFFER + len(TYPED)] = TYPED
        now += 200
    return ram, "OpenSBI\n" + TEXT.decode() + "!"


def self_test() -> int:
    passed = failed = 0

    def arm(what: str, ok: bool, word: str) -> None:
        nonlocal passed, failed
        passed, failed = passed + ok, failed + (not ok)
        print(f"  {'pass' if ok else 'FAIL'}  {what}" + ("" if ok else f": {word}"))

    calls = [dict(id=name, service="base", extension=0x10, function=0, arguments=given, error=error, value=None, least=None, below=None, then=then) | more for name, given, error, then, more in (
        ("version", [], 0, "", dict(least=0x200_0000, below=0x8000_0000)), ("refused", ["0x1"], -3, "", {}), ("text", ["length", "text", "0x0"], 0, "text-shown", dict(least=1)),
        ("byte", ["0x21"], 0, "byte-shown", dict(value=0)), ("read", ["0x10", "buffer", "0x0"], 0, "input-read", dict(below=0x11)), ("timer", ["soon"], 0, "timer-fires", {}),
        ("quiet", ["0xFFFFFFFFFFFFFFFF"], 0, "timer-quiet", {}), ("signal", ["0x1", "0x0"], 0, "software-fires", {}), ("alarm", ["soon"], 0, "", {}),
        ("sleep", ["0x0", "0x0", "0x0"], 0, "time-passed", {}), ("end", ["0x0", "0x0"], 0, "run-ends", {}))]
    place = {call["id"]: RECORDS + n * SIZE for n, call in enumerate(calls)}
    good, shown = _answers(calls)
    said = judge(calls, bytes(good), BASE, shown, True)
    arm("GREEN a firmware that answers every call", all(ok for _, ok, _ in said), str(said))
    late = lambda name, cell: struct.unpack_from("<Q", good, place[name] + cell)[0]
    for what, name, word, cell, value in (
            ("a wrong error", "refused", "the error is 0, not -3", X + 80, 0),
            ("an error where none may be", "version", "the error is -1, not 0", X + 80, -1),
            ("a value below its bound", "version", "the value is 0x1ffffff", X + 88, 0x1FF_FFFF),
            ("a value at its upper bound", "version", "the value is 0x80000000", X + 88, 0x8000_0000),
            ("a value that is not the one", "byte", "the value is 0x1", X + 88, 1),
            ("a saved register that changed", "refused", "x8 came back as 0x7", X + 64, 7),
            ("the stack pointer that changed", "refused", "x2 came back as 0x7", X + 16, 7),
            ("an argument register that changed", "text", "x12 came back as 0x7", X + 96, 7),
            ("more bytes than the text has", "text", "does not show the 31 bytes", X + 88, len(TEXT) + 1),
            ("fewer bytes read than typed", "read", "it read b'semulith answer',", READ, len(TYPED) - 1),
            ("a timer that never fires", "timer", "did not come at its time", LATER, 0),
            ("a timer that fires before its time", "timer", "pending before its time", SIP, TIMER),
            ("a timer seen before its time", "timer", "did not come at its time", THEN, late("timer", ASKED) - 1),
            ("a timer interrupt that stays", "quiet", "still pending", SIP, TIMER),
            ("a software interrupt that never comes", "signal", "no software interrupt", LATER, TIMER),
            ("a sleep that ends too soon", "sleep", "did not sleep until its alarm", AFTER, late("alarm", ASKED) - 1),
            ("a call that never answers", "quiet", "no answer", CALLS, 0),
            ("a shutdown that comes back", "end", "the call came back", CALLS, 1),
            ("a program that never comes to the end", "end", "never came to this call", BEFORE, 0)):
        ram = bytearray(good)
        struct.pack_into("<Q", ram, place[name] + cell, value & (1 << 64) - 1)
        said = judge(calls, bytes(ram), BASE, shown, True)
        fell = {n: text for n, ok, text in said if not ok}
        arm(f"RED {what}", list(fell) == [name] and word in fell[name], str(fell))
    for what, name, word, console, ended in (("a text that the console lacks", "text", "does not show the 30 bytes", "OpenSBI\n!", True),
                                             ("a byte that the console lacks", "byte", "does not show the byte", shown[:-1], True),
                                             ("a run that does not end as passed", "end", "did not end its run as passed", shown, False)):
        fell = {n: text for n, ok, text in judge(calls, bytes(good), BASE, console, ended) if not ok}
        arm(f"RED {what}", word in fell.get(name, ""), str(fell))
    said = judge(calls, bytes(good), BASE, shown.replace("\n", "\r\n"), True)
    arm("GREEN a firmware that ends its lines for a terminal", all(ok for _, ok, _ in said), str(said))
    ram = bytearray(good)
    struct.pack_into("<3Q", ram, TRAP, 1, 2, BASE + 0x40)
    struct.pack_into("<Q", ram, place["refused"] + CALLS, 0)
    fell = {n: text for n, ok, text in judge(calls, bytes(ram), BASE, shown, True) if not ok}
    arm("RED a program that trapped says where", "trapped, cause 0x2 at 0x80200040" in fell.get("refused", ""), str(fell))
    for value in (0, 1, 2047, 2048, 0x7FFF_FFFF, 0x8020_A000, (1 << 63) - 1, 1 << 63, (1 << 64) - 1):
        p = Program(BASE)
        p.number(5, value)
        got = 0
        for line in p.lines:
            got = got << 11 if line.startswith("slli") else got + int(line.split(", ")[2])
        arm(f"GREEN the program makes the number {value:#x}", got % (1 << 64) == value, f"{got:#x}")
    print(f"LINUX-FIRMWARE --self-test: {passed} pass / {failed} fail")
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
            print("\n".join([f"  {fault}" for fault in faults] + [f"LINUX-FIRMWARE --check: {len(faults)} fault(s)"]))
            return 1 if faults else 0
        said = run(L.read(args.run), args.tool)
    except (L.Refused, OSError, S.SexpError) as error:
        print(f"LINUX-FIRMWARE: REFUSED — {error}", file=sys.stderr)
        return 2
    print("\n".join(f"  {'as said' if ok else 'NOT SO '}  {name}: {word}" for name, ok, word in said))
    wrong = sum(not ok for _, ok, _ in said)
    print(f"LINUX-FIRMWARE {args.run}: {len(said) - wrong} of {len(said)} calls answered as the specification says")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
