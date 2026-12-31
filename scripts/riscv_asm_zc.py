#!/usr/bin/env python3
"""The project's assembler with the instruction forms that came after the application profile: Zcb, Zcmp and the Hazard3's own.

`Assembler` is `riscv_asm.Assembler` and adds four things: the layout of two short offsets, the fields that hold a list of
registers or a number of 16-byte units, the saved registers that Zcmp's moves name, and the predicate `bits` of a reserved form.
It is a module of its own because the credits of rv64gc-lab-v0 pin the bytes of `riscv_asm.py`: their images do not depend on
what stands here. For a unit without these forms both give the same words.
"""
from __future__ import annotations

import re
import sys
from dataclasses import replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import riscv_asm as R                           # noqa: E402
from riscv_asm import AsmError, AssembledUnit, Insn  # noqa: E402

# Two offsets of Zcb have no row in the pinned descriptor table. Their layout is from the chapter (RVI-ZC §28.1.12): the byte
# forms carry uimm[0|1], the lower bit on top, and the halfword forms uimm[1].
SHORT_OFFSETS = {"c_uimm2": [(0, 0), (1, 1)], "c_uimm1": [(1, 1)]}
# Fields that are written as the number they hold: the list of registers, the 16-byte units that a frame has more than the list
# needs, and the number of bits that h3.bextm takes.
NUMBERS = {"c_rlist", "c_spimm", "h3_size"}
# The eight registers that Zcmp's moves can name, in the order of the field (RVI-ZC §28.1.13.11).
SAVED = (8, 9, 18, 19, 20, 21, 22, 23)
# The names of Zcmp start with `cm.`. The assembler gives 16 bits to a name that starts with `c.`, so it reads these with one more `c.`.
LIST_FORM = re.compile(r"(?<![\w.])cm\.", re.IGNORECASE)


class Assembler(R.Assembler):
    """Encodes one instruction at a time. Refuses whatever it cannot derive."""

    def __init__(self, source: Path) -> None:
        super().__init__(source)
        self.imm_layout |= {field: layout for field, layout in SHORT_OFFSETS.items() if field in self.arg_lut}

    def encode(self, mnemonic: str, args: list[str]) -> int:
        name = mnemonic.lower()
        name = name.removeprefix("c.") if name.startswith("c.cm.") else name
        insn = self.insns.get(name)
        if insn is not None and any(field in NUMBERS or field.startswith("c_sreg") for field in insn.operands):
            return self._encode_fields(name, insn, args)
        return super().encode(name, args)

    def _encode_fields(self, name: str, insn: Insn, args: list[str]) -> int:
        """One argument for each field, in the order of the fields."""
        if len(args) != len(insn.operands):
            raise AsmError(f"{name} expects {len(insn.operands)} operand(s) in field order {insn.operands}, got {len(args)}")
        word = sum(R._place(hi, lo, value) for hi, lo, value in insn.fixed)
        for field, arg in zip(insn.operands, args):
            hi, lo = self.arg_lut[field]
            if field in R.REGISTER_FIELDS or field.startswith("c_sreg"):
                value = self._reg_of(name, field, arg)
                if field.startswith("c_sreg"):
                    if value not in SAVED:
                        raise AsmError(f"{name}: {arg} is none of x8, x9 and x18..x23")
                    value = SAVED.index(value)
            else:
                value = self._imm(arg)
                if not 0 <= value < 1 << hi - lo + 1:
                    raise AsmError(f"{name}: {field} {value} does not fit in {hi - lo + 1} bits")
            word |= R._place(hi, lo, value)
        if name in self.c_reserved and self._reserved_value(self.c_reserved[name], word):
            raise AsmError(f"{name}: reserved operands; use .half for the explicit code point")
        return word

    def _reserved_value(self, expr, word):
        if expr[0] == "bits":
            hi, lo = int(expr[1]), int(expr[2])
            return self._reserved_value(expr[3], word) >> lo & (1 << hi - lo + 1) - 1
        return super()._reserved_value(expr, word)

    def assemble_units(self, lines: list[str], base: int = 0) -> list[AssembledUnit]:
        units = super().assemble_units([LIST_FORM.sub("c.cm.", line) for line in lines], base)
        return [replace(unit, text=unit.text.replace("c.cm.", "cm.")) for unit in units]
