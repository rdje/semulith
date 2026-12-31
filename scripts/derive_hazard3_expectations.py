#!/usr/bin/env python3
"""Derive what each guest of `hazard3-lab-v0` must do, step by step, from the specifications and the chip's data sheet (MCU-RP2350.1).

This is a second reading for the Hazard3 of the RP2350. It extends the one of the E31 (derive_e31_expectations.py), which has
the base, M, A, C and Zicsr, by what this core has beyond it: Zba, Zbb, Zbs, Zbkb, Zcb, Zcmp and the two instructions that cut
out a field. Its registers and its memory protection are read from the data sheet, §3.8. It reads nothing of the model: not the
encoding fragments, not their semantics, not the state document. What the sources leave open it takes from the unit's declared
decisions (profiles/hazard3-lab-v0/profile.sexp), and says so at the step (EVD-05).

A guest is profiles/hazard3-lab-v0/guests/NAME.s, and runs as one of the E31 does. The records are generated and not tracked.

usage: derive_hazard3_expectations.py [--check] [--out-dir DIR]   (default: beside the guests)
       derive_hazard3_expectations.py --self-test                 answers worked out by hand, and what must be refused
exit:  0 written, or unchanged with --check; 1 a record differs from its derivation; 2 refused.
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import derive_e31_expectations as E                          # noqa: E402
from derive_e31_expectations import MASK, MCYCLE, MEPC, MINSTRET, MSTATUS, MTVEC, PMPADDR, PMPCFG, Trap, bits, h, signed  # noqa: E402

CHIP, B, ZC, P = "RP2350-DS", "RVI-B", "RVI-ZC", "RVP-MACHINE"
INHIBIT, TW, MPRV = 0x320, 1 << 21, 1 << 17
X, W, R = 1, 2, 4                                            # the rights of a region as this chip has them, erratum RP2350-E6

# Registers that a write does not change, §3.8.9: what they hold.
FIXED = {0x301: 0x4090_1105, 0xF11: 0x493, 0xF12: 0x1B, 0xF13: 0x86FC_4E3F, 0xF14: 0, 0xF15: 0, 0x30A: 0, 0x310: 0, 0x31A: 0,
         E.MTVAL: 0, E.MIP: 0, 0x3A2: 0x001F_1F1F, 0x3A3: 0, 0x3B8: 0x01FF_FFFF, 0x3B9: 0x13FF_FFFF, 0x3BA: 0x35FF_FFFF}
FIXED |= {a: 0 for first, last in ((0x3BB, 0x3BF), (0xB03, 0xB1F), (0xB83, 0xB9F), (0x323, 0x33F)) for a in range(first, last + 1)}


def rotate(v: int, right: int) -> int:
    right &= 31
    return (v >> right | v << 32 - right) & MASK


def bytewise(v: int, rule) -> int:
    return sum(rule(v >> 8 * n & 0xFF) << 8 * n for n in range(4))


def mirrored(v: int, width: int) -> int:
    return sum((v >> n & 1) << width - 1 - n for n in range(width))


# The section of each instruction of B, RVI-B §29.1.9
SECTION = {"andn": 2, "bclr": 3, "bclri": 4, "bext": 5, "bexti": 6, "binv": 7, "binvi": 8, "bset": 9, "bseti": 10, "clz": 14, "cpop": 16,
           "ctz": 18, "max": 20, "maxu": 21, "min": 22, "minu": 23, "orc.b": 24, "orn": 25, "pack": 26, "packh": 27, "rev8": 29, "brev8": 30,
           "rol": 31, "ror": 33, "rori": 34, "sext.b": 37, "sext.h": 38, "sh1add": 39, "sh2add": 41, "sh3add": 43, "unzip": 46, "xnor": 47, "zip": 51}
# (funct3, funct7) in OP: the name, what it makes of rs1 and rs2, and that in words
TWO = {
    (2, 0x10): ("sh1add", lambda a, b: (a << 1) + b, "{} shifted left by 1, plus {}"),
    (4, 0x10): ("sh2add", lambda a, b: (a << 2) + b, "{} shifted left by 2, plus {}"),
    (6, 0x10): ("sh3add", lambda a, b: (a << 3) + b, "{} shifted left by 3, plus {}"),
    (7, 0x20): ("andn", lambda a, b: a & ~b, "{} and the complement of {}"),
    (6, 0x20): ("orn", lambda a, b: a | ~b, "{} or the complement of {}"),
    (4, 0x20): ("xnor", lambda a, b: ~(a ^ b), "the complement of {} xor {}"),
    (4, 5): ("min", lambda a, b: a if signed(a) < signed(b) else b, "the smaller of {} and {}, signed"),
    (5, 5): ("minu", min, "the smaller of {} and {}, unsigned"),
    (6, 5): ("max", lambda a, b: b if signed(a) < signed(b) else a, "the larger of {} and {}, signed"),
    (7, 5): ("maxu", max, "the larger of {} and {}, unsigned"),
    (1, 0x30): ("rol", lambda a, b: rotate(a, -b), "{} rotated left by the low five bits of {}"),
    (5, 0x30): ("ror", rotate, "{} rotated right by the low five bits of {}"),
    (1, 0x24): ("bclr", lambda a, b: a & ~(1 << (b & 31)), "{} with the bit cleared whose number is in the low five bits of {}"),
    (5, 0x24): ("bext", lambda a, b: a >> (b & 31) & 1, "the bit of {} whose number is in the low five bits of {}"),
    (1, 0x34): ("binv", lambda a, b: a ^ 1 << (b & 31), "{} with the bit turned over whose number is in the low five bits of {}"),
    (1, 0x14): ("bset", lambda a, b: a | 1 << (b & 31), "{} with the bit set whose number is in the low five bits of {}"),
    (4, 4): ("pack", lambda a, b: a & 0xFFFF | b << 16, "the low half of {}, and above it that of {}"),
    (7, 4): ("packh", lambda a, b: a & 0xFF | (b & 0xFF) << 8, "the low byte of {}, and above it that of {}"),
}
# (funct3, funct7) in OP-IMM where the last five bits are a bit's number: the same work as the row of TWO
NUMBERED = {(5, 0x30): ("rori", (5, 0x30)), (1, 0x24): ("bclri", (1, 0x24)), (5, 0x24): ("bexti", (5, 0x24)), (1, 0x34): ("binvi", (1, 0x34)),
            (1, 0x14): ("bseti", (1, 0x14))}
# (funct3, the upper twelve bits) in OP-IMM where they say everything
ONE = {
    (1, 0x600): ("clz", lambda a: 32 - a.bit_length(), "the zeros above the highest one of {}"),
    (1, 0x601): ("ctz", lambda a: (a & -a).bit_length() - 1 if a else 32, "the zeros below the lowest one of {}"),
    (1, 0x602): ("cpop", lambda a: a.bit_count(), "the ones of {}"),
    (1, 0x604): ("sext.b", lambda a: signed(a, 8), "the low byte of {} with its sign above"),
    (1, 0x605): ("sext.h", lambda a: signed(a, 16), "the low half of {} with its sign above"),
    (5, 0x287): ("orc.b", lambda a: bytewise(a, lambda v: 0xFF if v else 0), "all ones for each byte of {} that is not zero"),
    (5, 0x698): ("rev8", lambda a: int.from_bytes(a.to_bytes(4, "little"), "big"), "the bytes of {} in the other order"),
    (5, 0x687): ("brev8", lambda a: bytewise(a, lambda v: mirrored(v, 8)), "each byte of {} with its bits in the other order"),
    (1, 0x08F): ("zip", lambda a: sum((a >> n & 1) << 2 * n | (a >> n + 16 & 1) << 2 * n + 1 for n in range(16)),
                 "the low half of {} in the even bits and its high half in the odd ones"),
    (5, 0x08F): ("unzip", lambda a: sum((a >> 2 * n & 1) << n | (a >> 2 * n + 1 & 1) << n + 16 for n in range(16)),
                 "the even bits of {} in the low half and its odd ones in the high half"),
}
SAVED = [8, 9, *range(18, 28)]                               # s0 to s11


def short_form(c: int) -> tuple[str, int, str] | None:
    """The 16-bit instructions of Zcb and Zcmp, RVI-ZC §28.1.12 and §28.1.13. Those of Zcb are given as the 32-bit one that does the
    same; those of Zcmp stay as they are. None is an encoding of neither."""
    low, mid, f6 = 8 + bits(c, 4, 2), 8 + bits(c, 9, 7), c >> 10
    itype = lambda i, rs1, f, r, o: (i & 0xFFF) << 20 | rs1 << 15 | f << 12 | r << 7 | o
    byte, half = bits(c, 5, 5) << 1 | bits(c, 6, 6), bits(c, 5, 5) << 1
    if c & 3 == 0 and c >> 13 == 4:
        store = lambda f, offset: low << 20 | mid << 15 | f << 12 | offset << 7 | 0x23
        if f6 == 0b100000:
            return "c.lbu", itype(byte, mid, 4, low, 0x03), f"{ZC} §28.1.12.1"
        if f6 == 0b100001:
            return ("c.lh", itype(half, mid, 1, low, 0x03), f"{ZC} §28.1.12.3") if c >> 6 & 1 else ("c.lhu", itype(half, mid, 5, low, 0x03), f"{ZC} §28.1.12.2")
        if f6 == 0b100010:
            return "c.sb", store(0, byte), f"{ZC} §28.1.12.4"
        if f6 == 0b100011 and not c >> 6 & 1:
            return "c.sh", store(1, half), f"{ZC} §28.1.12.5"
    if c & 3 == 1 and f6 == 0b100111:
        if bits(c, 6, 5) == 2:
            return "c.mul", 1 << 25 | low << 20 | mid << 15 | mid << 7 | 0x33, f"{ZC} §28.1.12.12"
        if bits(c, 6, 5) == 3 and bits(c, 4, 2) < 6:
            name, word = (("c.zext.b", itype(0xFF, mid, 7, mid, 0x13)), ("c.sext.b", itype(0x604, mid, 1, mid, 0x13)),
                          ("c.zext.h", 4 << 25 | mid << 15 | 4 << 12 | mid << 7 | 0x33), ("c.sext.h", itype(0x605, mid, 1, mid, 0x13)),
                          None, ("c.not", itype(-1, mid, 4, mid, 0x13)))[bits(c, 4, 2)] or ("", 0)
            return (name, word, f"{ZC} §28.1.12.{6 + bits(c, 4, 2)}") if name else None
    if c & 3 == 2:
        if c >> 8 in (0b10111000, 0b10111010, 0b10111100, 0b10111110) and bits(c, 7, 4) >= 4:
            n = (0b10111000, 0b10111010, 0b10111100, 0b10111110).index(c >> 8)
            return ("cm.push", "cm.pop", "cm.popretz", "cm.popret")[n], c, f"{ZC} §28.1.13.{7 + n}"
        if f6 == 0b101011 and bits(c, 6, 5) in (1, 3):
            if bits(c, 6, 5) == 3:
                return "cm.mva01s", c, f"{ZC} §28.1.13.12"
            if bits(c, 9, 7) != bits(c, 4, 2):
                return "cm.mvsa01", c, f"{ZC} §28.1.13.11"
    return None


MEIEA, MEIPA, MEIFA, MEIPRA, MEINEXT, MEICONTEXT = range(0xBE0, 0xBE6)
PMPCFGM0, MSLEEP, EXTERNAL = 0xBD0, 0xBF0, 11
IRQ = f"{CHIP} §3.8.6.1"


class Line:
    """One of the 52 lines of the interrupt controller, §3.8.6.1.2. No guest has a device: only software makes one pending."""

    def __init__(self) -> None:
        self.enabled = self.forced = False
        self.priority = 0


class Hazard3(E.Hart):
    """The hart as the data sheet describes it."""

    UNIT_ID, AUTHOR = "hazard3-lab-v0", "derive_hazard3_expectations"
    WIDE = {MCYCLE: 64, MINSTRET: 64}
    # The bits a write can change. mepc keeps bit 1, for an instruction can stand at any even address (D-MEPC-BIT-1).
    KEEPS = {E.MIE: 0x888, E.MCOUNTEREN: 7, E.MSCRATCH: MASK, MEPC: 0xFFFF_FFFE, E.MCAUSE: 0x8000_000F, INHIBIT: 5, PMPCFGM0: 0xFFFF, MSLEEP: 7}
    CONSTANT = FIXED
    USER = {0xC00: MCYCLE, 0xC02: MINSTRET}
    ALIGNED = f"{CHIP} §3.8.9, MCAUSE"

    def __init__(self, image: bytes):
        super().__init__(image)
        self.csr = {**{a: 0 for a in self.KEEPS}, **{a: 0 for a in self.WIDE}, **{PMPADDR + n: 0 for n in range(8)}, PMPCFG: 0, PMPCFG + 1: 0,
                    MSTATUS: 0x1800, MTVEC: 0x7FFC, INHIBIT: 5}
        self.stopped = 5                                      # mcountinhibit as it is before the instruction
        self.lines = [Line() for _ in range(52)]
        self.context = {"mreteirq": 0, "irq": 0, "noirq": 1, "preempt": 0, "ppreempt": 0, "pppreempt": 0}

    # ---- the interrupt controller ------------------------------------------------------------------------------------
    def next_line(self, least: int) -> int | None:
        """The line to serve, §3.8.6.1.3: pending, enabled, of priority `least` or more; the highest, and of equals the lowest number."""
        ready = [(-line.priority, n) for n, line in enumerate(self.lines) if line.enabled and line.forced and line.priority >= least]
        return min(ready)[1] if ready else None

    def window(self, address: int, index: int) -> list[tuple[Line, str, int, int]]:
        """What stands in the upper half of an array's register: the line, its property, the lowest bit and the number of bits."""
        if address == MEIPRA:
            found = [(4 * index + n, "priority", 16 + 4 * n, 4) for n in range(4)]
        else:
            found = [(16 * index + n, "enabled" if address == MEIEA else "forced", 16 + n, 1) for n in range(16)]
        return [(self.lines[n], what, low, size) for n, what, low, size in found if n < len(self.lines)]

    CONTEXT = (("mreteirq", 0, 1), ("irq", 4, 9), ("noirq", 15, 1), ("preempt", 16, 5), ("ppreempt", 24, 4), ("pppreempt", 28, 4))

    def controller(self, address: int, kind: int, operand: int, writes: bool, reads: bool) -> tuple[int, str]:
        """One instruction on one of the six registers: what it reads, and what it did in words."""
        becomes = lambda old: operand if kind == 1 else old | operand if kind == 2 else old & ~operand
        if address == MEINEXT:
            n = self.next_line(self.context["ppreempt"])
            old = 1 << 31 if n is None else n << 2
            said = "no line is to be served" if n is None else f"line {n} is the next to serve"
            if writes and becomes(old) & 1:
                self.context |= {"noirq": int(n is None), "irq": n or 0, "preempt": 16 if n is None else self.lines[n].priority + 1}
                said += f", and preempt becomes {self.context['preempt']}"
            if reads and n is not None:
                self.lines[n].forced = False                  # "bits clear automatically when the corresponding interrupt is sampled"
            return old, said
        if address == MEICONTEXT:
            old = sum(self.context[name] << low for name, low, _ in self.CONTEXT)
            clears = writes and becomes(old) >> 1 & 1
            if clears:
                old |= (self.csr[E.MIE] >> 7 & 1) << 3 | (self.csr[E.MIE] >> 3 & 1) << 2
            if writes:
                new = becomes(old)
                self.context = {name: new >> low & (1 << size) - 1 for name, low, size in self.CONTEXT}
                self.csr[E.MIE] |= (new >> 3 & 1) << 7 | (new >> 2 & 1) << 3
            if clears:
                self.csr[E.MIE] &= ~0x88                      # clearing has the last word
            return old, "the context" + (", and the enables of timer and software go off" if clears else "")
        index = operand & 31 if writes else 0
        rows = self.window(address, index)
        old = sum(int(getattr(line, what)) << low for line, what, low, _ in rows)
        if writes and address != MEIPA:
            new = becomes(old)
            for line, what, low, size in rows:
                setattr(line, what, new >> low & (1 << size) - 1 if size > 1 else bool(new >> low & 1))
        return old, f"window {index} of the array"

    def arrives(self) -> tuple[str, str] | None:
        n = self.next_line(self.context["preempt"])
        if n is None or not self.csr[E.MIE] >> EXTERNAL & 1 or not self.csr[MSTATUS] >> 3 & 1:
            return None                                       # mstatus.MIE counts in user mode too, erratum RP2350-E7
        before = self.context
        E.Hart.trap(self, Trap(1 << 31 | EXTERNAL, 0, "", ""))
        if self.csr[MTVEC] & 1:
            self.pc += 4 * EXTERNAL
        self.context = {**before, "pppreempt": before["ppreempt"], "ppreempt": before["preempt"], "preempt": self.lines[n].priority + 1, "mreteirq": 1}
        self.replaced = set()
        self.count(False)
        return f"line {n} interrupts: to {h(self.pc)}, and from now on only priority {self.context['preempt']} or more does", f"{IRQ}.5; {P} §2.1.1.7"

    def trap(self, t: Trap) -> None:
        super().trap(t)
        self.context["mreteirq"] = 0                          # "Any trap entry not caused by MIP.MEIP clears MRETEIRQ"

    # ---- memory ------------------------------------------------------------------------------------------------------
    def region(self, n: int) -> tuple[int, int, int]:
        """The configuration of region n, and the span of its bytes: a power of two, of 32 bytes or more (§3.8.3.1)."""
        held = lambda a: self.csr[a] if a in self.csr else FIXED[a]
        config, own = held(PMPCFG + n // 4) >> 8 * (n % 4) & 0xFF, held(PMPADDR + n) | 3
        ones = len(bin(own)) - len(bin(own).rstrip("1"))
        return config, own >> ones + 1 << ones + 3, 8 << ones

    def allowed(self, address: int, size: int, need: int, machine: bool) -> tuple[bool, str]:
        """§3.8.3: the lowest-numbered region that matches any byte must match them all, and gives its rights to user mode."""
        right = {4: X, 1: R, 2: W, 3: R | W}[need]
        for n in range(11):
            config, low, length = self.region(n)
            if config >> 3 & 3 != 3 or low >= address + size or address >= low + length:
                continue
            if not (low <= address and address + size <= low + length):
                return False, f"the access lies in region {n} only in part"
            if machine and not config & 0x80 and not self.csr[PMPCFGM0] >> n & 1:
                return True, f"region {n} is unlocked and does not bind machine mode"
            return config & right == right, f"region {n} decides"
        return machine, "no region holds the address"

    def parcel(self, address: int) -> int:
        if address != self.pc:                                # the second half: the fetch of one instruction is one access (§3.8.3.3)
            good, why = self.allowed(self.pc, 4, 4, self.machine)
            if not good:
                raise Trap(1, self.pc, f"{why}: instruction access fault at {h(self.pc)}", f"{CHIP} §3.8.3.3")
        return super().parcel(address)

    # ---- registers ---------------------------------------------------------------------------------------------------
    def csr_read(self, a: int) -> int:
        if a == E.MIP:
            return int(self.next_line(self.context["preempt"]) is not None) << EXTERNAL
        v = super().csr_read(a)
        if PMPADDR <= a < PMPADDR + 8:                        # two ones while the region is on (§3.8.3.1), three zeros while it is off (§2.1.7.1.1)
            return v | 3 if self.region(a - PMPADDR)[0] >> 3 & 3 else v & ~7
        return v

    def csr_write(self, a: int, v: int) -> None:
        if a == MSTATUS:
            self.csr[a] = v & (0x88 | MPRV | TW) | (0x1800 if v >> 11 & 3 >= 2 else 0)    # the nearest of 0 and 3
        elif a == MTVEC:
            self.csr[a] = v & ~2 & MASK                       # the upper bit of the mode is fixed at zero
        elif a in (PMPCFG, PMPCFG + 1):
            for n in range(4):
                old, new = self.csr[a] >> 8 * n & 0xFF, v >> 8 * n & 0x9F
                if new >> 3 & 3 != 3:
                    new &= ~0x18                              # a mode that the chip does not have switches the region off (D-NO-NA4)
                if not old & 0x80:
                    self.csr[a] = self.csr[a] & ~(0xFF << 8 * n) | new << 8 * n
        elif PMPADDR <= a < PMPADDR + 8:
            if not self.region(a - PMPADDR)[0] & 0x80:
                self.csr[a] = v & 0x3FFF_FFFF
        else:
            super().csr_write(a, v)

    def count(self, retired: bool) -> None:
        for counter, bit, ticks in ((MCYCLE, 1, True), (MINSTRET, 4, retired)):
            if ticks and not self.stopped & bit and counter not in self.replaced:
                self.csr[counter] = self.csr[counter] + 1 & (1 << 64) - 1
        self.stopped = self.csr[INHIBIT]

    # ---- instructions ------------------------------------------------------------------------------------------------
    def expand(self, c: int) -> tuple[str, int | None, str]:
        return short_form(c) or super().expand(c)

    def execute(self, w: int, length: int) -> tuple[str, str, str, int]:
        if w & 3 != 3:
            return self.lists(w, self.pc + 2 & MASK)
        x, nxt = self.x, self.pc + length & MASK
        op, rd, f3, f7, a, b = w & 0x7F, bits(w, 11, 7), bits(w, 14, 12), w >> 25, x[bits(w, 19, 15)], x[bits(w, 24, 20)]

        def put(v: int) -> str:
            if rd:
                x[rd] = v & MASK
                return f"x{rd} = "
            return "discarded in x0: "

        if op == 0x33 and (f3, f7) in TWO:
            name, rule, words = TWO[f3, f7]
            return name, put(rule(a, b)) + words.format(h(a), h(b)), f"{B} §29.1.9.{SECTION[name]}", nxt
        if op == 0x13 and (f3, w >> 20) in ONE:
            name, rule, words = ONE[f3, w >> 20]
            return name, put(rule(a)) + words.format(h(a)), f"{B} §29.1.9.{SECTION[name]}", nxt
        if op == 0x13 and (f3, f7) in NUMBERED:
            name, row = NUMBERED[f3, f7]
            _, rule, words = TWO[row]
            n = bits(w, 24, 20)
            return name, put(rule(a, n)) + words.format(h(a), n), f"{B} §29.1.9.{SECTION[name]}", nxt
        if op == 0x0B and f3 in (0, 4) and not w >> 29 and not w >> 25 & 1:
            amount, size = b & 31 if f3 == 0 else bits(w, 24, 20), 1 + bits(w, 28, 26)
            v = a >> amount & (1 << size) - 1
            return ("h3.bextm", "h3.bextmi")[f3 >> 2], put(v) + f"{size} bit(s) of {h(a)} from bit {amount} on", f"{CHIP} §3.8.6.4.{1 + (f3 >> 2)}", nxt
        if op == 0x73 and f3 & 3 and MEIEA <= w >> 20 <= MEICONTEXT:
            if not self.machine:
                raise Trap(2, w, f"register {w >> 20:#x} is for machine mode: illegal instruction", "RVP-CSR §1.1.1")
            kind, number = f3 & 3, bits(w, 19, 15)
            old, did = self.controller(w >> 20, kind, number if f3 & 4 else a, kind == 1 or number != 0, kind != 1 or rd != 0)
            return ("csrrw", "csrrs", "csrrc")[kind - 1] + ("i" if f3 & 4 else ""), put(old) + did, f"{IRQ}; §3.8.9", nxt
        if w == 0x1050_0073:
            if self.csr[MSTATUS] & TW and not self.machine:
                raise Trap(2, w, "mstatus.TW keeps user mode from waiting: illegal instruction", f"{CHIP} §3.8.9, MSTATUS")
            return "wfi", "no interrupt is enabled: the hart waits", f"{P} §2.1.3.3; D-WFI", nxt
        if w == 0x0010_0073:
            raise Trap(3, 0, "a breakpoint", f"{P} §2.1.3.1")
        if w == 0x3020_0073 and self.machine:
            done = super().execute(w, length)
            if self.context["mreteirq"]:
                self.context |= {"preempt": self.context["ppreempt"], "ppreempt": self.context["pppreempt"], "pppreempt": 0, "mreteirq": 0}
            if not self.machine:
                self.csr[MSTATUS] &= ~MPRV
            return done[0], done[1], f"{P} §2.1.3.2, §2.1.1.6.1", done[3]
        return super().execute(w, length)

    def lists(self, c: int, nxt: int) -> tuple[str, str, str, int]:
        """Zcmp: several registers at once. Each is an access of its own, in the order of the chapter's sequence: from the highest
        register and address down (§28.1.13.7 and its like)."""
        x = self.x
        name, source = short_form(c)[0], "D-LISTS"
        if name.startswith("cm.mv"):
            first, second = SAVED[bits(c, 9, 7)], SAVED[bits(c, 4, 2)]
            to, out_of = ((first, second), (10, 11)) if name == "cm.mvsa01" else ((10, 11), (first, second))
            x[to[0]], x[to[1]] = x[out_of[0]], x[out_of[1]]
            return name, f"x{to[0]} = x{out_of[0]} and x{to[1]} = x{out_of[1]}", f"{ZC} §28.1.13", nxt
        number = bits(c, 7, 4)
        saved = 12 if number == 15 else number - 4
        registers = [1, *SAVED[:saved]]
        frame = -(-4 * len(registers) // 16) * 16 + 16 * bits(c, 3, 2)
        sp, listed = x[2], ", ".join(f"x{r}" for r in registers)
        if name == "cm.push":
            for n, r in enumerate(reversed(registers)):
                self.store(sp - 4 * (n + 1) & MASK, 4, x[r])
            x[2] = sp - frame & MASK
            return name, f"{listed} go below {h(sp)}, and the stack pointer goes down by {frame}", source, nxt
        top = sp + frame & MASK
        for n, r in enumerate(reversed(registers)):
            x[r] = self.load(top - 4 * (n + 1) & MASK, 4)
        x[2] = top
        if name == "cm.pop":
            return name, f"{listed} come from below {h(top)}, and the stack pointer goes up by {frame}", source, nxt
        if name == "cm.popretz":
            x[10] = 0
        return name, f"{listed} come from below {h(top)}, the stack pointer goes up by {frame}{', x10 = 0' if name == 'cm.popretz' else ''}; on to x1", source, x[1] & ~1


def self_test() -> int:
    """Answers that are plain, or that the chapters and the data sheet give themselves."""
    asm, score, end = E.Assembler(ROOT / "profiles/hazard3-lab-v0/encoding.sexp"), [0, 0], "done:\njal x0, done\n"

    def arm(label: str, ok: bool) -> None:
        score[not ok] += 1
        print(f"  {'pass' if ok else 'FAIL'}  {label}")

    def shows(text: str, *needles: str) -> bool:
        record = E.derive("t", asm, text + end, Hazard3)
        return all(n in record for n in needles)

    is_ = lambda register, v: f'(reg "x{register}") (value "{v:#018x}")'
    arm("0x00f00000 has 8 zeros above, 20 below and 4 ones",
        shows("lui x5, 0xf00\nclz x6, x5\nctz x7, x5\ncpop x8, x5\n", is_(6, 8), is_(7, 20), is_(8, 4)))
    arm("zero has 32 zeros on either side", shows("addi x6, x0, 1\naddi x7, x0, 1\nclz x6, x0\nctz x7, x0\n", is_(6, 32), is_(7, 32)))
    arm("7 as four bits from bit 1 is 3", shows("addi x5, x0, 7\nh3.bextmi x6, x5, 1, 3\n", is_(6, 3)))
    arm("a frame for two registers has 16 bytes", shows("auipc x2, 1\ncm.push 5, 0\n", is_(2, 0x8000_0FF0)))
    arm("one for all thirteen has 64", shows("auipc x2, 1\ncm.push 15, 0\n", is_(2, 0x8000_0FC0)))
    hart = Hazard3(b"")
    # The data sheet's own example, §3.8.3.1: 0x0800000f is the first 128 bytes of the SRAM; and the first fixed region, §3.8.8.1
    hart.csr[PMPADDR], hart.csr[PMPCFG] = 0x0800_000F, 0x1C
    arm("a region of 128 bytes, as in the data sheet", hart.region(0)[1:] == (0x2000_0000, 128))
    arm("its right is to read, the highest of the three bits here", hart.allowed(0x2000_007C, 4, 1, False)[0] and not hart.allowed(0x2000_007C, 4, 4, False)[0])
    arm("the first fixed region is the ROM's quarter gigabyte", hart.region(8)[1:] == (0, 0x1000_0000))
    print(f"derive_hazard3_expectations self-test: {score[0]} pass / {score[1]} fail")
    return 1 if score[1] else 0


if __name__ == "__main__":
    sys.exit(E.main(kind=Hazard3, says=__doc__, test=self_test))
