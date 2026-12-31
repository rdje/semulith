#!/usr/bin/env python3
"""Derive what each guest of `e31-lab-v0` must do, step by step, from the specification (MCU-FE310.1).

This is a second reading of the pinned chapters for a 32-bit hart: RV32IMAC with Zicsr and Zifencei, machine and user mode,
eight protected regions, and the counters. It has its own decoder and its own rules. It reads nothing of the model: not the
encoding fragments, not their semantics, not the state document. What the chapters leave open it takes from the unit's
declared decisions (profiles/e31-lab-v0/profile.sexp), and says so at the step (EVD-05).

A guest is profiles/e31-lab-v0/guests/NAME.s. It starts at 0x8000_0000 in machine mode, in 64 KiB of memory, and ends when
it has executed a jump to itself or a legal wfi. For each step the record says which registers change, to what, and why.
The records are generated and not tracked: `make sources` writes them, and scripts/gen_guests.py lowers guests and records
into the fixture that the tests run. The assembler and this decoder must agree about every instruction, or the guest is
refused.

usage: derive_e31_expectations.py [--check] [--out-dir DIR]   (default: beside the guests)
       derive_e31_expectations.py --self-test                 answers worked out by hand, and what must be refused
exit:  0 written, or unchanged with --check; 1 a record differs from its derivation; 2 refused.
"""
from __future__ import annotations

import argparse
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from riscv_asm_zc import Assembler, AsmError                 # noqa: E402

UNIT = ROOT / "profiles/e31-lab-v0"
ENTRY, SIZE, LIMIT = 0x8000_0000, 0x1_0000, 20_000
MASK = 0xFFFF_FFFF
I, C, Z, P = "RVI-RV32I", "RVI-C", "RVI-ZICSR", "RVP-MACHINE"
CHIP, OLD = "SIFIVE-FE310-G002", "RVP-1-10"                  # the chip's manual, and the version of the privileged architecture that it names


class Refusal(Exception):
    """A guest that this author does not judge."""


class Trap(Exception):
    """An exception: its cause, the value for mtval, and the sentence that says so."""

    def __init__(self, cause: int, value: int, why: str, source: str):
        super().__init__(why)
        self.cause, self.value, self.why, self.source = cause, value & MASK, why, source


def signed(v: int, bits: int = 32) -> int:
    v &= (1 << bits) - 1
    return v - (1 << bits) if v >> (bits - 1) else v


def bits(word: int, hi: int, lo: int) -> int:
    return word >> lo & ((1 << hi - lo + 1) - 1)


def h(v: int) -> str:
    return f"{v & MASK:#010x}"


# ---- the control and status registers, by the chapters and the chip's manual ------------------------------------------
MSTATUS, MISA, MIE, MTVEC, MCOUNTEREN = 0x300, 0x301, 0x304, 0x305, 0x306
MSCRATCH, MEPC, MCAUSE, MTVAL, MIP = 0x340, 0x341, 0x342, 0x343, 0x344
PMPCFG, PMPADDR, MCYCLE, MINSTRET = 0x3A0, 0x3B0, 0xB00, 0xB02
WIDE = {MCYCLE: 64, MINSTRET: 64, 0xB03: 40, 0xB04: 40}       # the counters and how many bits each has
KEEPS = {MIE: 0x888, MCOUNTEREN: 0x1D, MSCRATCH: MASK, MEPC: 0xFFFF_FFFE, MCAUSE: 0x8000_03FF,
         MTVAL: MASK, 0x323: MASK, 0x324: MASK}               # the bits a write can change
CONSTANT = {MISA: 0x4010_1105, 0xF11: 0, 0xF12: 0, 0xF13: 0, 0xF14: 0, MIP: 0, 0x3A2: 0, 0x3A3: 0}
CONSTANT |= {a: 0 for first, last in ((0x3B8, 0x3BF), (0xB05, 0xB1F), (0xB85, 0xB9F), (0x325, 0x33F), (0xC05, 0xC1F), (0xC85, 0xC9F))
             for a in range(first, last + 1)}
USER = {0xC00: MCYCLE, 0xC02: MINSTRET, 0xC03: 0xB03, 0xC04: 0xB04}


class Hart:
    """The state of the hart and of its memory, and one method for each kind of step. The account of another hart extends it."""

    UNIT_ID, AUTHOR = "e31-lab-v0", "derive_e31_expectations"
    WIDE, KEEPS, CONSTANT, USER = WIDE, KEEPS, CONSTANT, USER
    ALIGNED = f"{CHIP} §3.4"                                  # where the core's own document asks for aligned accesses

    def __init__(self, image: bytes):
        self.x, self.pc, self.machine = [0] * 32, ENTRY, True
        self.memory = bytearray(image) + bytes(SIZE - len(image))
        self.csr = {MSTATUS: 0, MTVEC: 0, **{a: 0 for a in self.KEEPS}, **{a: 0 for a in self.WIDE}, **{PMPADDR + n: 0 for n in range(8)},
                    PMPCFG: 0, PMPCFG + 1: 0}
        self.reserved: tuple[int, int] | None = None
        self.replaced: set[int] = set()                       # the counters that this instruction has written
        self.fetches = 0

    # ---- memory ------------------------------------------------------------------------------------------------------
    def allowed(self, address: int, size: int, need: int, machine: bool) -> tuple[bool, str]:
        """Physical memory protection, §2.1.7.1: the first region that holds any byte of the access decides."""
        below = 0
        for n in range(8):
            config, own = self.csr[PMPCFG + n // 4] >> 8 * (n % 4) & 0xFF, self.csr[PMPADDR + n]
            mode, low, high = config >> 3 & 3, 0, 0
            if mode == 1:
                low, high = below << 2, own << 2
            elif mode == 2:
                low, high = own << 2, (own << 2) + 4
            elif mode == 3:
                ones = 0
                while own >> ones & 1:
                    ones += 1
                low = own >> ones + 1 << ones + 3
                high = low + (8 << ones)
            below = own
            if low < address + size and address < high:
                if not (low <= address and address + size <= high):
                    return False, f"the access lies in region {n} only in part"
                if machine and not config & 0x80:
                    return True, f"region {n} is unlocked and does not bind machine mode"
                return bool(config & need), f"region {n} decides"
        return machine, "no region holds the address"

    def reach(self, address: int, size: int, need: int, cause: int) -> int:
        """The offset in memory of an access that is allowed, or the access fault."""
        name = {1: "instruction", 5: "load", 7: "store or AMO"}[cause]
        status = self.csr[MSTATUS]
        machine = self.machine if need == 4 or not status >> 17 & 1 else status >> 11 & 3 == 3
        good, why = self.allowed(address, size, need, machine)
        if not good:
            raise Trap(cause, address, f"{why}: {name} access fault at {h(address)}", f"{P} §2.1.7.1.3")
        if not ENTRY <= address <= ENTRY + SIZE - size:
            raise Trap(cause, address, f"no memory answers there: {name} access fault at {h(address)}", f"{P} §2.1.1.15, D-PLATFORM")
        return address - ENTRY

    def parcel(self, address: int) -> int:
        self.fetches += self.allowed(address, 2, 4, self.machine)[0]    # a protected address is not asked for
        at = self.reach(address, 2, 4, 1)
        return int.from_bytes(self.memory[at:at + 2], "little")

    def load(self, address: int, size: int) -> int:
        if address % size:
            raise Trap(4, address, f"{h(address)} is no multiple of {size}, and the core has no misaligned access: load address misaligned",
                       f"{self.ALIGNED}; {P} §2.1.1.15")
        at = self.reach(address, size, 1, 5)
        return int.from_bytes(self.memory[at:at + size], "little")

    def store(self, address: int, size: int, value: int) -> None:
        if address % size:
            raise Trap(6, address, f"{h(address)} is no multiple of {size}, and the core has no misaligned access: store address misaligned",
                       f"{self.ALIGNED}; {P} §2.1.1.15")
        at = self.reach(address, size, 2, 7)
        self.memory[at:at + size] = (value & (1 << 8 * size) - 1).to_bytes(size, "little")

    # ---- registers ---------------------------------------------------------------------------------------------------
    def csr_read(self, a: int) -> int:
        if a in self.CONSTANT:
            return self.CONSTANT[a]
        if a & 0xC00 == 0xC00:
            return self.csr[self.USER[a & ~0x80]] >> (32 if a & 0x80 else 0) & MASK
        if a & ~0x80 in self.WIDE:
            return self.csr[a & ~0x80] >> (32 if a & 0x80 else 0) & MASK
        return self.csr[a]

    def csr_write(self, a: int, v: int) -> None:
        if a in self.CONSTANT:
            return                                            # a write is ignored: read-only by D-ISA, D-PMP, D-COUNTERS, D-IDENTITY-ZERO
        base = a & ~0x80
        if base in self.WIDE:
            old, high = self.csr[base], bool(a & 0x80)
            new = old & MASK | v << 32 if high else old >> 32 << 32 | v
            self.csr[base] = new & (1 << self.WIDE[base]) - 1
            self.replaced.add(base)
        elif a == MSTATUS:
            self.csr[a] = v & 0x2_0088 | (0x1800 if v >> 11 & 1 else 0)   # one bit is stored for MPP, the lower of the two (D-SETTLED)
        elif a == MTVEC:
            mode = v & 1                                      # the reserved modes 2 and 3 lose their upper bit (D-SETTLED)
            self.csr[a] = v & (0xFFFF_FFC0 if mode else 0xFFFF_FFFC) | mode   # 64 bytes with a table of handlers (D-TRAP-VECTOR)
        elif a in (PMPCFG, PMPCFG + 1):
            for n in range(4):
                old, new = self.csr[a] >> 8 * n & 0xFF, v >> 8 * n & 0x9F
                if old & 0x80:
                    continue                                  # locked until the hart is reset, §2.1.7.1.2
                if new & 3 == 2:
                    new &= ~2                                 # no region is written and not read (D-PMP)
                self.csr[a] = self.csr[a] & ~(0xFF << 8 * n) | new << 8 * n
        elif PMPADDR <= a < PMPADDR + 8:
            n = a - PMPADDR
            config = self.csr[PMPCFG] | self.csr[PMPCFG + 1] << 32
            own, above = config >> 8 * n & 0xFF, config >> 8 * (n + 1) & 0xFF
            if not own & 0x80 and not (above & 0x80 and above >> 3 & 3 == 1):
                self.csr[a] = v & 0x3FFF_FFFF                 # bits 33 to 32 of an address are always zero here (D-PMP)
        else:
            self.csr[a] = self.csr[a] & ~self.KEEPS[a] | v & self.KEEPS[a]

    def csr_legal(self, a: int, writes: bool, word: int) -> None:
        def refuse(why: str, source: str):
            raise Trap(2, word, f"{why}: illegal instruction", source)
        known = a in self.CONSTANT or a in self.csr or a & ~0x80 in self.WIDE or a & 0xC00 == 0xC00 and a & ~0x80 in self.USER
        if not known:
            refuse(f"the hart has no register {a:#x}", "RVP-CSR §1.1.1, D-PRIV-MODES, D-NO-TIME-CSR")
        if a >> 8 & 3 and not self.machine:
            refuse(f"register {a:#x} is for machine mode", "RVP-CSR §1.1.1")
        if writes and a >> 10 == 3:
            refuse(f"register {a:#x} is read-only", "RVP-CSR §1.1.1")
        if a >> 10 == 3 and a >> 8 & 3 == 0 and not self.machine and not self.csr[MCOUNTEREN] >> (a & 31) & 1:
            refuse(f"mcounteren keeps {a:#x} from user mode", f"{P} §2.1.1.11")

    def arrives(self) -> tuple[str, str] | None:
        """An interrupt that the hart takes instead of its next instruction. No guest of the E31 has one."""
        return None

    def expand(self, c: int) -> tuple[str, int | None, str]:
        return expand(c)

    def execute(self, w: int, length: int) -> tuple[str, str, str, int]:
        return execute(self, w, length)

    def count(self, retired: bool) -> None:
        """The two counters at the end of a step: each goes up by one, unless the instruction wrote it."""
        for counter, ticks in ((MCYCLE, True), (MINSTRET, retired)):
            if ticks and counter not in self.replaced:
                self.csr[counter] = self.csr[counter] + 1 & (1 << 64) - 1

    def trap(self, t: Trap) -> None:
        status = self.csr[MSTATUS]
        enabled = status >> 3 & 1
        self.csr[MSTATUS] = status & ~0x1888 | enabled << 7 | (3 if self.machine else 0) << 11
        self.csr[MEPC], self.csr[MCAUSE], self.csr[MTVAL] = self.pc, t.cause, t.value
        self.machine, self.pc = True, self.csr[MTVEC] & ~3


# ---- one step ---------------------------------------------------------------------------------------------------------
def alu(name: str, a: int, b: int) -> tuple[int, str]:
    """The arithmetic of the base and of M on two 32-bit values, with its reading in words."""
    amount = b & 31
    table = {
        "add": (a + b, "{} + {}, modulo 2^32"), "sub": (a - b, "{} - {}, modulo 2^32"),
        "sll": (a << amount, "{} shifted left by the low five bits of {}"), "srl": (a >> amount, "{} shifted right by the low five bits of {}, zeros in"),
        "sra": (signed(a) >> amount, "{} shifted right by the low five bits of {}, its sign in"),
        "slt": (signed(a) < signed(b), "whether {} is less than {}, both signed"), "sltu": (a < b, "whether {} is less than {}, both unsigned"),
        "xor": (a ^ b, "{} xor {}"), "or": (a | b, "{} or {}"), "and": (a & b, "{} and {}"),
        "mul": (a * b, "the low 32 bits of {} x {}"), "mulh": (signed(a) * signed(b) >> 32, "the high 32 bits of {} x {}, both signed"),
        "mulhsu": (signed(a) * b >> 32, "the high 32 bits of {} x {}, signed x unsigned"),
        "mulhu": (a * b >> 32, "the high 32 bits of {} x {}, both unsigned"),
    }
    if name in table:
        value, words = table[name]
        return int(value) & MASK, words.format(h(a), h(b))
    kind = "unsigned" if name.endswith("u") else "signed"
    if b == 0:
        return (MASK, f"{h(a)} divided by zero gives all ones") if name.startswith("div") else (a, f"the remainder of {h(a)} by zero is the dividend")
    p, q = (a, b) if kind == "unsigned" else (signed(a), signed(b))
    quotient = abs(p) // abs(q) * (1 if (p < 0) == (q < 0) else -1)
    if name.startswith("div"):
        return quotient & MASK, f"{h(a)} / {h(b)}, {kind}, rounded towards zero"
    return p - quotient * q & MASK, f"the remainder of {h(a)} / {h(b)}, {kind}"


REG = {(0, 0): "add", (0, 32): "sub", (1, 0): "sll", (2, 0): "slt", (3, 0): "sltu", (4, 0): "xor", (5, 0): "srl", (5, 32): "sra", (6, 0): "or", (7, 0): "and",
       **{(n, 1): name for n, name in enumerate("mul mulh mulhsu mulhu div divu rem remu".split())}}
IMMEDIATE = {0: "add", 2: "slt", 3: "sltu", 4: "xor", 6: "or", 7: "and"}
BRANCH = {0: ("beq", lambda a, b: a == b, "equal"), 1: ("bne", lambda a, b: a != b, "different"), 4: ("blt", lambda a, b: signed(a) < signed(b), "less, signed"),
          5: ("bge", lambda a, b: signed(a) >= signed(b), "greater or equal, signed"), 6: ("bltu", lambda a, b: a < b, "less, unsigned"),
          7: ("bgeu", lambda a, b: a >= b, "greater or equal, unsigned")}
AMO = {0: ("amoadd", lambda m, v: m + v), 1: ("amoswap", lambda m, v: v), 4: ("amoxor", lambda m, v: m ^ v), 8: ("amoor", lambda m, v: m | v),
       12: ("amoand", lambda m, v: m & v), 16: ("amomin", lambda m, v: m if signed(m) < signed(v) else v), 20: ("amomax", lambda m, v: m if signed(m) > signed(v) else v),
       24: ("amominu", min), 28: ("amomaxu", max)}


def expand(c: int) -> tuple[str, int | None, str]:
    """A 16-bit instruction: its name, the 32-bit instruction it stands for, and where the chapter says so (RVI-C §27.1).
    No word where it has a rule of its own or is reserved for RV32 without floating point."""
    op, f3, sign = c & 3, c >> 13, c >> 12 & 1
    rd, rs2 = bits(c, 11, 7), bits(c, 6, 2)
    low, mid = 8 + bits(c, 4, 2), 8 + bits(c, 9, 7)
    imm = signed(sign << 5 | rs2, 6)
    itype = lambda i, rs1, f, r, o: (i & 0xFFF) << 20 | rs1 << 15 | f << 12 | r << 7 | o
    if op == 0:
        if f3 == 0:
            n = bits(c, 12, 11) << 4 | bits(c, 10, 7) << 6 | bits(c, 6, 6) << 2 | bits(c, 5, 5) << 3
            return "c.addi4spn", itype(n, 2, 0, low, 0x13) if n else None, f"{C} §27.1.5.2"
        n = bits(c, 12, 10) << 3 | bits(c, 6, 6) << 2 | bits(c, 5, 5) << 6
        if f3 == 2:
            return "c.lw", itype(n, mid, 2, low, 0x03), f"{C} §27.1.3.2"
        if f3 == 6:
            return "c.sw", (n >> 5) << 25 | low << 20 | mid << 15 | 2 << 12 | (n & 31) << 7 | 0x23, f"{C} §27.1.3.2"
    elif op == 1:
        if f3 == 0:
            return "c.addi" if rd else "c.nop", itype(imm, rd, 0, rd, 0x13), f"{C} §27.1.5.2"
        if f3 in (1, 5):
            n = signed(sign << 11 | bits(c, 11, 11) << 4 | bits(c, 10, 9) << 8 | bits(c, 8, 8) << 10 | bits(c, 7, 7) << 6 | bits(c, 6, 6) << 7
                       | bits(c, 5, 3) << 1 | bits(c, 2, 2) << 5, 12)
            word = bits(n, 20, 20) << 31 | bits(n, 10, 1) << 21 | bits(n, 11, 11) << 20 | bits(n, 19, 12) << 12 | (1 if f3 == 1 else 0) << 7 | 0x6F
            return "c.jal" if f3 == 1 else "c.j", word, f"{C} §27.1.4"
        if f3 == 2:
            return "c.li", itype(imm, 0, 0, rd, 0x13), f"{C} §27.1.5.1"
        if f3 == 3 and rd == 2:
            n = signed(sign << 9 | bits(c, 6, 6) << 4 | bits(c, 5, 5) << 6 | bits(c, 4, 3) << 7 | bits(c, 2, 2) << 5, 10)
            return "c.addi16sp", itype(n, 2, 0, 2, 0x13) if n else None, f"{C} §27.1.5.2"
        if f3 == 3:
            return "c.lui", (imm & 0xF_FFFF) << 12 | rd << 7 | 0x37 if imm else None, f"{C} §27.1.5.1"
        if f3 == 4:
            kind = bits(c, 11, 10)
            if kind in (0, 1):
                return ("c.srli", "c.srai")[kind], itype(rs2 | kind << 10, mid, 5, mid, 0x13) if not sign else None, f"{C} §27.1.5.2"
            if kind == 2:
                return "c.andi", itype(imm, mid, 7, mid, 0x13), f"{C} §27.1.5.2"
            name, f, seven = (("c.sub", 0, 32), ("c.xor", 4, 0), ("c.or", 6, 0), ("c.and", 7, 0))[bits(c, 6, 5)]
            return name, seven << 25 | low << 20 | mid << 15 | f << 12 | mid << 7 | 0x33 if not sign else None, f"{C} §27.1.5.3"
        n = signed(sign << 8 | bits(c, 11, 10) << 3 | bits(c, 6, 5) << 6 | bits(c, 4, 3) << 1 | bits(c, 2, 2) << 5, 9)
        return ("c.beqz", "c.bnez")[f3 - 6], (bits(n, 12, 12) << 31 | bits(n, 10, 5) << 25 | mid << 15 | (f3 - 6) << 12 | bits(n, 4, 1) << 8
                                              | bits(n, 11, 11) << 7 | 0x63), f"{C} §27.1.4"
    elif op == 2:
        if f3 == 0:
            return "c.slli", itype(rs2, rd, 1, rd, 0x13) if not sign else None, f"{C} §27.1.5.2"
        if f3 == 2:
            return "c.lwsp", itype(sign << 5 | bits(c, 6, 4) << 2 | bits(c, 3, 2) << 6, 2, 2, rd, 0x03) if rd else None, f"{C} §27.1.3.1"
        if f3 == 6:
            n = bits(c, 12, 9) << 2 | bits(c, 8, 7) << 6
            return "c.swsp", (n >> 5) << 25 | rs2 << 20 | 2 << 15 | 2 << 12 | (n & 31) << 7 | 0x23, f"{C} §27.1.3.1"
        if f3 == 4:
            if rs2:
                return ("c.add", rs2 << 20 | rd << 15 | rd << 7 | 0x33, f"{C} §27.1.5.3") if sign else ("c.mv", rs2 << 20 | rd << 7 | 0x33, f"{C} §27.1.5.3")
            if not rd:
                return "c.ebreak", 0x0010_0073 if sign else None, f"{C} §27.1.5.6"
            return ("c.jalr" if sign else "c.jr"), itype(0, rd, 0, 1 if sign else 0, 0x67), f"{C} §27.1.4"
    return "", None, f"{C} §27.1.8"


def execute(hart: Hart, w: int, length: int) -> tuple[str, str, str, int]:
    """Carry out one instruction, given in its 32-bit form; `length` is what it takes in memory. Returns its name, what it did,
    the section, and the next address."""
    x, pc, nxt = hart.x, hart.pc, hart.pc + length & MASK
    op, rd, f3, rs1, rs2, f7 = w & 0x7F, bits(w, 11, 7), bits(w, 14, 12), bits(w, 19, 15), bits(w, 24, 20), w >> 25
    imm = signed(w >> 20, 12)
    a, b = x[rs1], x[rs2]

    def put(v: int) -> str:
        if rd:
            x[rd] = v & MASK
            return f"x{rd} = "
        return "discarded in x0: "

    if op == 0x37:
        return "lui", put(w & 0xFFFF_F000) + f"the upper immediate {h(w & 0xFFFF_F000)}", f"{I} §1.1.4.1", nxt
    if op == 0x17:
        return "auipc", put(pc + (w & 0xFFFF_F000)) + f"this instruction's address {h(pc)} + {h(w & 0xFFFF_F000)}", f"{I} §1.1.4.1", nxt
    if op == 0x13:
        if f3 in (1, 5):
            name = {(1, 0): "sll", (5, 0): "srl", (5, 32): "sra"}.get((f3, f7))
            if name:
                v, words = alu(name, a, rs2)
                return name + "i", put(v) + words, f"{I} §1.1.4.1", nxt
        else:
            v, words = alu(IMMEDIATE[f3], a, imm & MASK)
            return {"sltu": "sltiu"}.get(IMMEDIATE[f3], IMMEDIATE[f3] + "i"), put(v) + words, f"{I} §1.1.4.1", nxt
    if op == 0x33 and (f3, f7) in REG:
        name = REG[f3, f7]
        v, words = alu(name, a, b)
        return name, put(v) + words, f"RVI-M §{'11.1.1' if f3 < 4 else '11.1.2'}" if f7 == 1 else f"{I} §1.1.4.2", nxt
    if op == 0x6F:
        n = signed(w >> 31 << 20 | bits(w, 19, 12) << 12 | bits(w, 20, 20) << 11 | bits(w, 30, 21) << 1, 21)
        return "jal", put(nxt) + f"the next instruction's address; on to {h(pc + n)}", f"{I} §1.1.5.1", pc + n & MASK
    if op == 0x67 and f3 == 0:
        target = a + imm & MASK & ~1
        return "jalr", put(nxt) + f"the next instruction's address; on to {h(target)}, the lowest bit cleared", f"{I} §1.1.5.1", target
    if op == 0x63 and f3 in BRANCH:
        name, rule, words = BRANCH[f3]
        n = signed(w >> 31 << 12 | bits(w, 7, 7) << 11 | bits(w, 30, 25) << 5 | bits(w, 11, 8) << 1, 13)
        taken = rule(a, b)
        return name, f"{h(a)} and {h(b)}: {words}? {'yes, on to ' + h(pc + n) if taken else 'no'}", f"{I} §1.1.5.2", pc + n & MASK if taken else nxt
    if op == 0x03 and f3 in (0, 1, 2, 4, 5):
        size, address = 1 << (f3 & 3), a + imm & MASK
        v = hart.load(address, size)
        return ("lb", "lh", "lw", "", "lbu", "lhu")[f3], put(v if f3 & 4 else signed(v, 8 * size)) + f"{size} byte(s) at {h(address)}" + (
            "" if size == 4 else ", zeros above" if f3 & 4 else ", its sign above"), f"{I} §1.1.6", nxt
    if op == 0x23 and f3 in (0, 1, 2):
        size, address = 1 << f3, a + signed(f7 << 5 | rd, 12) & MASK
        hart.store(address, size, b)
        return ("sb", "sh", "sw")[f3], f"the low {size} byte(s) of {h(b)} go to {h(address)}", f"{I} §1.1.6", nxt
    if op == 0x0F and f3 == 0:
        return "fence", "one hart whose accesses are made in program order: nothing to wait for", f"{I} §1.1.7", nxt
    if op == 0x0F and f3 == 1:
        return "fence.i", "every fetch reads memory, so there is nothing to throw away", "RVI-ZIFENCEI §4.1", nxt
    if op == 0x2F and f3 == 2:
        kind = f7 >> 2
        if kind == 2 and rs2 == 0:
            if a % 4:
                raise Trap(4, a, f"{h(a)} is no multiple of 4: load address misaligned", "RVI-A §12.1.2; D-MISALIGNED-DATA")
            v = hart.load(a, 4)
            hart.reserved = (a, 4)
            return "lr.w", put(v) + f"the word at {h(a)}, and a reservation on it", "RVI-A §12.1.2", nxt
        if kind == 3:
            if a % 4:
                raise Trap(6, a, f"{h(a)} is no multiple of 4: store address misaligned", "RVI-A §12.1.2; D-MISALIGNED-DATA")
            held, hart.reserved = hart.reserved == (a, 4), None
            if held:
                hart.store(a, 4, b)
                return "sc.w", put(0) + f"success: {h(b)} goes to {h(a)}", "RVI-A §12.1.2; D-RESERVATION", nxt
            hart.reach(a, 4, 2, 7)
            return "sc.w", put(1) + "no reservation on this word: failure, and nothing is stored", "RVI-A §12.1.2; D-RESERVATION", nxt
        if kind in AMO:
            name, rule = AMO[kind]
            if a % 4:
                raise Trap(6, a, f"{h(a)} is no multiple of 4: store address misaligned", "RVI-A §12.1.4; D-MISALIGNED-DATA")
            hart.reach(a, 4, 2, 7)
            at = a - ENTRY
            old = int.from_bytes(hart.memory[at:at + 4], "little")
            new = rule(old, b) & MASK
            hart.memory[at:at + 4] = new.to_bytes(4, "little")
            return name + ".w", put(old) + f"the word at {h(a)}, which becomes {h(new)}", "RVI-A §12.1.4", nxt
    if op == 0x73 and f3 in (1, 2, 3, 5, 6, 7):
        address, kind = w >> 20, f3 & 3
        name = ("csrrw", "csrrs", "csrrc")[kind - 1] + ("i" if f3 & 4 else "")
        operand = rs1 if f3 & 4 else a
        writes = kind == 1 or rs1 != 0
        hart.csr_legal(address, writes, w)
        old = hart.csr_read(address)
        if writes:
            hart.csr_write(address, operand if kind == 1 else old | operand if kind == 2 else old & ~operand)
        what = {1: f"{h(operand)} is written", 2: f"the bits of {h(operand)} are set", 3: f"the bits of {h(operand)} are cleared"}[kind]
        return name, put(old) + f"register {address:#x} as it was; " + (what if writes else "nothing is written"), f"{Z} §5.1.1", nxt
    if w == 0x73:
        mode = "machine" if hart.machine else "user"
        raise Trap(11 if hart.machine else 8, 0, f"a call from {mode} mode", f"{P} §2.1.3.1")
    if w == 0x0010_0073:
        raise Trap(3, 0, "a breakpoint, for which mtval is zero", f"{P} §2.1.3.1; {OLD} §3.1.21")
    if w == 0x3020_0073 and hart.machine:
        status = hart.csr[MSTATUS]
        hart.machine = status >> 11 & 3 == 3
        hart.csr[MSTATUS] = status & ~0x1888 | (status >> 7 & 1) << 3 | 1 << 7
        return "mret", f"back to {h(hart.csr[MEPC])} in {'machine' if hart.machine else 'user'} mode", f"{P} §2.1.3.2, §2.1.1.6.1; D-PRIV-REVISION", hart.csr[MEPC]
    if w == 0x1050_0073 and hart.machine:
        return "wfi", "no interrupt is enabled: the hart waits", f"{CHIP} §7.2; {P} §2.1.3.3", nxt
    raise Trap(2, w, "no instruction that this mode has: illegal instruction", f"{P} §2.1.1.15, §2.1.1.16; D-TVAL")


def step(hart: Hart, said: str) -> tuple[str, str, bool]:
    """One step: what it did, where that is written, and whether the guest is over."""
    hart.replaced = set()
    before, retired, over = hart.pc, True, False
    raw = said.startswith((".", "("))                         # a word given as data, or one that the guest wrote itself
    try:
        first = hart.parcel(hart.pc)
        if first & 3 == 3:
            word, length, short = first | hart.parcel(hart.pc + 2 & MASK) << 16, 4, ""
            origin = ""
        else:
            short, full, origin = hart.expand(first)
            length = 2
            if full is None:
                raise Trap(2, first, f"{first:#06x} is reserved on this hart: illegal instruction", f"{origin}; D-TVAL")
            word = full
        try:
            name, did, source, hart.pc = hart.execute(word, length)
        except Trap as t:
            t.source = f"{origin}; {t.source}" if origin else t.source
            name = short or {0x73: "ecall", 0x0010_0073: "ebreak"}.get(word, "")
            if name and not raw and said.split()[0].lower() != name:
                raise Refusal(f"at {h(before)} the assembler wrote {said!r} and this decoder reads {name!r}") from None
            raise
        name = short or name
        written = said.split()[0].lower().removesuffix(".aq").removesuffix(".rl").removesuffix(".aqrl")
        if written != name and not raw:
            raise Refusal(f"at {h(before)} the assembler wrote {said!r} and this decoder reads {name!r}")
        over = hart.pc == before or name == "wfi"
        source = f"{origin}; {source}" if origin else source
    except Trap as t:
        retired, did, source = False, f"{t.why}; to the handler with mcause {t.cause}", t.source
        hart.trap(t)
        if hart.pc == before:
            raise Refusal(f"the instruction at {h(before)} traps to itself for ever ({did})") from None
    hart.count(retired)
    return did, source, over


def derive(name: str, asm: Assembler, source: str, kind: type[Hart] = Hart) -> str:
    """The record of one guest, as text."""
    try:
        units = asm.assemble_units(source.splitlines(), base=ENTRY)
    except AsmError as e:
        raise Refusal(f"{name}: does not assemble: {e}") from e
    texts = {u.pc: u.text for u in units}
    hart = kind(b"".join(u.value.to_bytes(u.length, "little") for u in units))
    rows, written = [], set()
    quote = lambda s: s.replace("\\", "\\\\").replace('"', '\\"')
    while True:
        if len(rows) == LIMIT:
            raise Refusal(f"{name}: not over after {LIMIT} steps")
        said = texts.get(hart.pc, "(no instruction of the guest)")
        before = list(hart.x)
        try:
            taken = hart.arrives()
            did, where, over = (*taken, False) if taken else step(hart, said)
            said = "(an interrupt)" if taken else said
        except Refusal as e:
            raise Refusal(f"{name}, step {len(rows)}: {e}") from None
        changed = [(r, hart.x[r]) for r in range(32) if hart.x[r] != before[r]]
        written |= {r for r, _ in changed}
        writes = "".join(f' (write (reg "x{r}") (value "{v:#018x}"))' for r, v in changed)
        rows.append(f'  (step (n {len(rows)}) (insn "{quote(said)}") (writes{writes})\n    (derivation "{quote(did)}.") (source "{where}"))')
        if over:
            break
    never = " ".join(f'(never_written "x{r}")' for r in range(32) if r not in written)
    return (f";; {name}.expected.sexp — GENERATED, do not edit: what `{name}.s` must do on `{kind.UNIT_ID}`, derived from the specification.\n"
            f";; Author: scripts/{kind.AUTHOR}.py. Validate with\n"
            f";;   python3 scripts/check_sexp_schema.py {name}.expected.sexp schema/expectations.sexp\n\n"
            f'(expectations (program "{name}.s") (entry "{ENTRY:#018x}") (instructions {len(rows)}) (fetches {hart.fetches})\n  {never}\n'
            + "\n".join(rows) + ")\n")


def self_test() -> int:
    """Small guests whose answers are plain, the rules of a region on its edges, and what must be refused."""
    import contextlib
    import io
    import tempfile
    global LIMIT
    asm, score = Assembler(UNIT / "encoding.sexp"), [0, 0]
    end = "done:\njal x0, done\n"

    def arm(label: str, ok: bool) -> None:
        score[not ok] += 1
        print(f"  {'pass' if ok else 'FAIL'}  {label}")

    def shows(text: str, *needles: str) -> bool:
        record = derive("t", asm, text + end)
        return all(n in record for n in needles)

    def refuses(needle: str, text: str, by: object = asm) -> bool:
        try:
            derive("t", by, text)
        except Refusal as why:
            return needle in str(why)
        return False

    class Swapped:
        """An assembler that writes a SUB where the guest says ADD."""

        def assemble_units(self, lines: list[str], base: int):
            units = asm.assemble_units(lines, base=base)
            return [type(u)(**{**vars(u), "value": u.value | 1 << 30}) if u.text.startswith("add ") else u for u in units]

    arm("7 shifted by 28 is 0x70000000, and by 30 it loses a bit",
        shows("addi x5, x0, 7\nslli x6, x5, 28\nslli x7, x5, 30\n", '(reg "x6") (value "0x0000000070000000")', '(reg "x7") (value "0x00000000c0000000")'))
    arm("-7 / 2 is -3 with -1 over", shows("addi x5, x0, -7\naddi x6, x0, 2\ndiv x7, x5, x6\nrem x8, x5, x6\n", '(value "0x00000000fffffffd")', '(value "0x00000000ffffffff")'))
    arm("a load at an odd address traps with cause 4", shows("auipc x5, 0\naddi x5, x5, 64\ncsrrw x0, mtvec, x5\nlw x6, x5, 1\n" + ".word 0\n" * 12, "to the handler with mcause 4"))
    hart = Hart(b"")
    hart.csr[PMPADDR], hart.csr[PMPCFG] = 0x2000_0001, 0x19   # one low one: 16 bytes at 0x8000_0000, read only
    arm("a region of 16 bytes holds its last word", hart.allowed(0x8000_000C, 4, 1, False)[0])
    arm("and not the word behind it", not hart.allowed(0x8000_0010, 4, 1, False)[0] and hart.allowed(0x8000_0010, 4, 1, True)[0])
    arm("an access over its end is refused, in machine mode too", not hart.allowed(0x8000_000E, 4, 1, False)[0] and not hart.allowed(0x8000_000E, 4, 1, True)[0])
    arm("and it gives no right to write", not hart.allowed(0x8000_0000, 4, 2, False)[0])
    keep, LIMIT = LIMIT, 50
    arm("RED a guest that never ends", refuses("not over after 50 steps", "loop:\naddi x5, x5, 1\njal x0, loop\n"))
    LIMIT = keep
    arm("RED a guest whose handler traps to itself", refuses("traps to itself for ever", "ecall\n" + end))
    arm("RED a guest that does not assemble", refuses("does not assemble", "addi x5, x0\n" + end))
    arm("RED an assembler that wrote another instruction", refuses("sub", "add x5, x6, x7\n" + end, Swapped()))
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as at, contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as said:
        wrote, same = main(["--out-dir", at]), main(["--check", "--out-dir", at])
        record = Path(at) / "profiles/e31-lab-v0/guests/base-alu.expected.sexp"
        record.write_text(record.read_text(encoding="utf-8").replace("(n 7)", "(n 8)", 1), encoding="utf-8")
        edited = main(["--check", "--out-dir", at])
    arm("records that were just written are in order", (wrote, same) == (0, 0))
    arm("RED a record that was edited, by its name", edited == 1 and "DRIFT — base-alu.expected.sexp" in said.getvalue())
    print(f"derive_e31_expectations self-test: {score[0]} pass / {score[1]} fail")
    return 1 if score[1] else 0


def main(argv: list[str] | None = None, kind: type[Hart] = Hart, says: str = __doc__, test: Callable[[], int] = self_test) -> int:
    unit = f"profiles/{kind.UNIT_ID}"
    ap = argparse.ArgumentParser(description=says, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--out-dir", type=Path, default=ROOT)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return test()
    where = args.out_dir / unit / "guests"
    try:
        asm = Assembler(ROOT / unit / "encoding.sexp")
        records = {g.stem: derive(g.stem, asm, g.read_text(encoding="utf-8"), kind) for g in sorted((ROOT / unit / "guests").glob("*.s"))}
        if not records:
            raise Refusal(f"{unit}/guests holds no guest")
    except (Refusal, AsmError) as e:
        print(f"{kind.AUTHOR}: REFUSED — {e}", file=sys.stderr)
        return 2
    stale = [n for n, text in records.items()
             if not (where / f"{n}.expected.sexp").is_file() or (where / f"{n}.expected.sexp").read_text(encoding="utf-8") != text]
    if args.check:
        for n in stale:
            print(f"{kind.AUTHOR}: DRIFT — {n}.expected.sexp is not what its guest derives to", file=sys.stderr)
        return 1 if stale else 0
    where.mkdir(parents=True, exist_ok=True)
    for n in stale:
        (where / f"{n}.expected.sexp").write_text(records[n], encoding="utf-8")
    print(f"{kind.AUTHOR}: {len(records)} record(s), {len(stale)} written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
