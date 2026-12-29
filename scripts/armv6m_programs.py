"""Random Armv6-M programs for `scripts/compare_armv6m.py` (`MCU-RP2040.1`): the instructions of the definition with random fields, and the
exceptions, priorities, stacks, levels of privilege and protection regions of the system side.

A program is text for clang's assembler and begins at address 0 with its table of exceptions. Every fault has a program that goes on behind the
instruction, so that one mistake of chance does not end the run. The same seed gives the same program."""
from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_thumb as G  # noqa: E402
import sexp as S  # noqa: E402

RAM = 0x20000000
SYSTEM = 0xE000E000
SPECIAL = {0, 1, 2, 3, 5, 6, 7, 8, 9, 16, 20}  # the numbers of MRS and MSR that name a register (table B4-1)
# Where a program's process stack lies: QEMU's micro:bit has 16 KiB, its mps2-an385 has 4 MiB.
PROCESS_STACK = {"m0": 0x2400, "m3": 0x5000}
SHOW = ("msp", "psp", "ipsr", "xpsr", "primask", "control", "apsr")


class Definition:
    """The rows of `definitions/arm/v6m.sexp`, to make instructions and to say what an encoding is."""

    def __init__(self) -> None:
        self.rows = G.load(G.SOURCE.read_text(encoding="utf-8"), str(G.SOURCE)).rows
        self.by_name = {row.name: row for row in self.rows}

    def holds(self, form, fields: dict[str, tuple[int, int]]) -> bool | int:
        """A condition of `unpredictable`, on the fields of one encoding."""
        if isinstance(form, int):
            return form
        if isinstance(form, S.Symbol):
            return fields[str(form)][0]
        op, args = str(form[0]), form[1:]
        if op == "concat":
            value = 0
            for a in args:
                v, width = fields[str(a)]
                value = value << width | v
            return value
        if op == "not-special":
            return self.holds(args[0], fields) not in SPECIAL
        v = [self.holds(a, fields) for a in args]
        return {"eq": lambda: v[0] == v[1], "ltu": lambda: v[0] < v[1], "and": lambda: all(v), "or": lambda: any(v)}[op]()

    def another(self, row, op: int) -> bool:
        """Whether a narrower row owns this encoding."""
        return any(op & self.by_name[s].mask == self.by_name[s].value for s in row.see)

    def is_open(self, row, op: int) -> bool:
        """Whether the manual calls it UNPREDICTABLE."""
        fields = {n: (op >> lo & (1 << w) - 1, w) for n, (lo, w) in row.fields.items()}
        return op & row.should_mask != row.should_value or row.unpredictable is not None and bool(self.holds(row.unpredictable, fields))

    def meaning(self, both: int) -> str:
        """`none`, `open`, or the name of the row; `both` holds two halfwords, the first one above."""
        wide = both >> 27 in (0b11101, 0b11110, 0b11111)
        op = both if wide else both >> 16
        for row in self.rows:
            if (row.length == 32) == wide and op & row.mask == row.value and not self.another(row, op):
                return "open" if self.is_open(row, op) else row.name
        return "none"


class Programs:
    """The programs of one seed after another."""

    def __init__(self, definition: Definition) -> None:
        self.definition = definition
        self.r = random.Random()

    # ---- instructions and numbers --------------------------------------------------------------------------------------------

    def instruction(self, calm: bool = False) -> str:
        """One that has a meaning. No WFI, WFE or BKPT; no write of the stack pointers or of CONTROL, which have programs of their own.
        `calm`: the program of an exception, which keeps its stack, calls nobody and returns once."""
        while True:
            row = self.r.choice(self.definition.rows)
            if row.name in ("wfi", "wfe", "bkpt", "hint"):
                continue
            op, fields = row.value | row.should_value, {}
            for name, (lo, width) in row.fields.items():
                fields[name] = self.r.getrandbits(width)
                op |= fields[name] << lo
            if self.definition.another(row, op) or self.definition.is_open(row, op):
                continue
            target = {"mov-register-1": ("D", "Rd"), "add-register-2": ("DN", "Rdn"), "add-sp-register-1": ("DM", "Rdm")}.get(row.name)
            if target and fields[target[0]] << 3 | fields[target[1]] == 13 or row.name == "add-sp-register-2":
                continue
            if row.name == "msr" and fields["SYSm"] in (8, 9, 20):
                continue
            first = op >> 16 if row.length == 32 else op
            if calm and (first & 0xF600 == 0xB400 or first & 0xFF00 in (0xB000, 0xDF00, 0xDE00, 0x4700) or first >> 4 == 0xF7F):
                continue
            return f" .hword {first:#x}, {op & 0xFFFF:#x}" if row.length == 32 else f" .hword {op:#x}"

    def number(self) -> int:
        """Mostly addresses of memory, some special values, some that are nowhere."""
        k = self.r.random()
        if k < .45:
            return RAM + 0x1000 + self.r.randrange(0, 0x1000, 4)
        if k < .55:
            return RAM + 0x1000 + self.r.randrange(0x1000)
        if k < .75:
            return self.r.choice((0, 1, 2, 4, 31, 32, 33, 0xFF, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF))
        v = self.r.getrandbits(32)
        return v if v >> 28 in (3, 6, 7, 8, 9, 10, 11, 12, 13, 15) else v & 0x0FFFFFFF | 0x30000000

    # ---- the system side -------------------------------------------------------------------------------------------------------

    def put(self, register: int, value: int) -> list[str]:
        a, b = self.r.sample(range(8), 2)
        return [f" ldr r{a}, ={SYSTEM + register:#x}", f" ldr r{b}, ={value & 0xFFFFFFFF:#x}", f" str r{b}, [r{a}]"]

    def show(self) -> list[str]:
        return [f" mrs r{self.r.randrange(8)}, {self.r.choice(SHOW)}"]

    def region(self) -> list[str]:
        r = self.r
        bits = r.choice((8, 8, 9, 10, 11, 12, 14, 18, 22, 29, 30, 32))
        near = r.choice((0x100 + r.randrange(0x6000), RAM + r.randrange(0x6000), RAM + 0x1000 + r.randrange(0x1000),
                         RAM + 0x3000 + r.randrange(0x3000), r.getrandbits(32)))
        base, number = near >> bits << bits, r.randrange(8)
        attributes = int(r.random() < .2) << 28 | r.choice((0, 1, 1, 2, 2, 3, 3, 3, 3, 5, 6, 7)) << 24 | (bits - 1) << 1 | int(r.random() < .85)
        if r.random() < .3:
            attributes |= r.getrandbits(8) << 8
        if r.random() < .5:
            return self.put(0xD9C, base | 16 | number) + self.put(0xDA0, attributes)
        return self.put(0xD98, number) + self.put(0xD9C, base) + self.put(0xDA0, attributes)

    def action(self, machine: str, inside: bool) -> list[str]:
        """Something that only the system side has; `inside` an exception's program."""
        r, k = self.r, self.r.randrange(24)
        if k < 5:  # ICSR: the NMI, PendSV and SysTick, set and cleared
            return self.put(0xD04, r.choice((1 << 28, 1 << 28, 1 << 27, 1 << 26, 1 << 26, 1 << 25, 1 << 31, 1 << 28 | 1 << 26, 1 << 31 | 1 << 28)))
        if k < 9:
            return self.put(0x200, r.getrandbits(32) & r.getrandbits(32) & r.getrandbits(32))
        if k < 12:  # on, off, no longer pending
            return self.put(*((0x100, r.getrandbits(32) | r.getrandbits(32)), (0x180, r.getrandbits(32) & r.getrandbits(32)), (0x280, r.getrandbits(32)))[k - 9])
        if k < 14:
            return self.put(0x400 + 4 * r.randrange(8), r.getrandbits(32) & 0xC0C0C0C0)
        if k == 14:
            return self.put(0xD1C, r.getrandbits(2) << 30) if r.random() < .5 else self.put(0xD20, r.getrandbits(2) << 30 | r.getrandbits(2) << 22)
        if k == 15:
            return [r.choice((" cpsid i", " cpsid i", " cpsie i"))]
        if k == 16:
            own = (0xD04,) if machine == "m0" else (0xD90, 0xD94, 0xD98, 0xD9C, 0xDA0)
            shared = (0x100, 0x180, 0x200, 0x280, 0x400 + 4 * r.randrange(8), 0xD1C, 0xD20, 0xD08, 0xD0C, 0xD10, 0xD14, 0xD00)
            return [f" ldr r{(a := r.randrange(8))}, ={SYSTEM + r.choice(shared + own):#x}", f" ldr r{r.randrange(8)}, [r{a}]"]
        if k == 17:
            return [f" ldr r{(a := r.randrange(8))}, ={r.randrange(4)}", f" msr control, r{a}", " isb"]
        if k == 18:
            return [f" ldr r{(a := r.randrange(8))}, ={RAM + PROCESS_STACK[machine] + 4 * r.randrange(256):#x}", f" msr psp, r{a}"]
        if k == 19:
            return self.show() if inside else [f" svc #{r.randrange(256)}"]
        if machine == "m0":
            return self.show()
        if k < 22:
            return self.region()
        return self.put(0xD94, r.choice((1, 5, 5, 5, 5, 5, 4, 0, 7))) if k == 22 else self.put(0xD08, r.choice((0, 0x200)))

    def exception(self, machine: str, name: str) -> list[str]:
        out = [f"{name}:", " push {r4-r7, lr}"]
        for _ in range(self.r.randrange(1, 4)):
            out += self.action(machine, True) if self.r.random() < .5 else [self.instruction(True) for _ in range(self.r.randrange(1, 5))]
        return out + [" pop {r4-r7, pc}", " .ltorg"]

    # ---- whole programs ----------------------------------------------------------------------------------------------------------

    def block(self, name: str, following: str, machine: str, system: bool) -> list[str]:
        """All registers and flags get values, then come some instructions."""
        r, out = self.r, [f"{name}:"]
        for i in range(8, 13):
            out += [f" ldr r0, ={self.number():#x}", f" mov r{i}, r0"]
        out += [f" ldr r0, ={self.number() | 1:#x}", " mov lr, r0"]
        if not system or r.random() < .6:
            low = 0x3000 if not system or r.random() < .5 else PROCESS_STACK[machine]
            out += [f" ldr r0, ={RAM + low + 4 * r.randrange(0x40, 0x100):#x}", " mov sp, r0"]
        out += [f" ldr r0, ={r.getrandbits(4) << 28:#x}", " msr apsr_nzcvq, r0"] + [f" ldr r{i}, ={self.number():#x}" for i in range(8)]
        if system:
            for _ in range(r.randrange(2, 7)):
                out += self.action(machine, False) if r.random() < .6 else [self.instruction() for _ in range(r.randrange(1, 5))]
        else:
            out += [self.instruction() for _ in range(r.randrange(4, 14))]
        return out + [f" b {following}", " .ltorg", " .balign 4"]

    def program(self, seed: int, blocks: int, machine: str, system: bool) -> str:
        """`machine`: `m0`, QEMU's micro:bit, or `m3`, its mps2-an385."""
        self.r.seed(seed)
        r, names, bodies = self.r, {}, []
        if system:
            for n in (2, 11, 14, 15):
                names[n] = f"h{n}"
                bodies += self.exception(machine, f"h{n}")
            for k in range(6):
                bodies += self.exception(machine, f"i{k}")
            names.update({n: f"i{(n * 5 + 1) % 6}" for n in range(16, 48)})

        def table(shift: int) -> list[str]:
            entries = [names.get(n if n < 16 else 16 + (n + shift) % 32, "fault") for n in range(2, 48)]
            return [f" .word {RAM + 0x4000:#x}, start + 1"] + [f" .word {e} + 1" for e in entries]

        out = [".syntax unified", ".thumb", ".org 0", *table(0), ".org 0x200", *table(3), ".org 0x300", "start:"]
        if system:  # a process stack, no access that is not aligned, all interrupts but four
            out += [f" ldr r0, ={RAM + PROCESS_STACK[machine] + 0x400:#x}", " msr psp, r0"]
            for register, value in ((0xD14, 0x208), (0x100, 0xFFFF0FFF)):
                out += [f" ldr r0, ={SYSTEM + register:#x}", f" ldr r1, ={value:#x}", " str r1, [r0]"]
        out += [" b b0", " .ltorg", " .balign 4"]
        for b in range(blocks):
            out += self.block(f"b{b}", f"b{b + 1}", machine, system)
        out += [f"b{blocks}:", " b .", " .balign 4", *bodies, *FAULT.format(ram=RAM, control=SYSTEM + 0xD94).splitlines()]
        return "\n".join(out + [f" .word b{r.randrange(blocks)}" for _ in range(128)] + ["code_end:"]) + "\n"


# A fault: go on behind the instruction; outside of the program at another block; each fourth time with privilege and without protection.
FAULT = """fault:
 movs r0, #4
 mov r1, lr
 tst r0, r1
 beq 1f
 mrs r0, psp
 b 2f
1: mrs r0, msp
2: ldr r1, [r0, #28]
 movs r2, #1
 lsls r2, r2, #24
 orrs r1, r2
 str r1, [r0, #28]
 ldr r3, ={ram}
 ldr r1, [r3]
 adds r1, #1
 str r1, [r3]
 movs r2, #3
 tst r1, r2
 bne 4f
 movs r2, #0
 msr control, r2
 isb
 ldr r3, ={control}
 str r2, [r3]
4: ldr r2, [r0, #24]
 adds r2, #2
 ldr r3, =code_end
 cmp r2, r3
 blo 3f
 ldr r3, =blocks
 movs r2, #0x7f
 ands r1, r2
 lsls r1, r1, #2
 ldr r2, [r3, r1]
3: str r2, [r0, #24]
 bx lr
 .ltorg
 .balign 4
blocks:
"""
