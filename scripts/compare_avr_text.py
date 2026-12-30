#!/usr/bin/env python3
"""The AVR assembler of Semulith against LLVM's: every instruction, and whole programs (`MCU-AVR.1`).

    python3 scripts/compare_avr_text.py [FILE ...]
    python3 scripts/compare_avr_text.py --self-test

`scripts/compare_text.py` says what is compared. Here it is each word that is an instruction, those of two words with several second ones, and a
sample program with labels, tables and data, which LLVM's linker puts together. It is no part of `make check`."""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_text  # noqa: E402

SAMPLE = """
        .equ  LED, 5
        .equ  PORTB, 0x05
start:  ldi   r16, hi8(0x08ff)
        out   0x3e, r16          ; the stack
        sbi   PORTB-1, LED
again:  sbi   PORTB, LED
        rcall wait
        cbi   PORTB, LED
        call  wait
        rjmp  again
wait:   ldi   zl, lo8(table)
        ldi   zh, hi8(table)
        ldi   xl, lo8(0x100) $ ldi xh, hi8(0x100)
next:   lpm   r17, Z+
        st    X+, r17
        cpi   r17, 0
        brne  next
        ldi   r24, pm_lo8(done)
        ldi   r25, pm_hi8(done)
        push  r24 $ push r25
        movw  r30, r24
        ijmp
done:   pop   r25
        pop   r24
        sbiw  r24, 1
        brsh  far
        ldd   r2, Y+LED
        std   Z+63, r2
        lds   r3, 0x0123
        sts   0x0123+1, r3
        cbr   r18, 0x0f
far:    jmp   back
table:  .byte 1, 2, 'a'+1, -1
        .asciz "text; with $ signs"
        .balign 2, 0
        .word start, table, 0xfffe, done - start
        .long 0x12345678
back:   sei
        ret
"""


def relative(text: str) -> str:
    """The target of a branch as the distance from the next word, which LLVM's assembler takes without a relocation."""
    word, _, rest = text.partition(" ")
    match = re.fullmatch(r"(?:(\d), )?0x([0-9a-f]+)", rest)
    if match and (word in ("rjmp", "rcall") or word.startswith("br")):
        distance = (int(match[2], 16) - 2 + (1 << 16)) % (1 << 17) - (1 << 16)
        return f"{word} {match[1] + ', ' if match[1] else ''}.{distance:+d}"
    return text


def reason(op: str, text: str, other: str) -> str | None:
    return None


AVR = compare_text.Language(
    name="AVR-TEXT", crate="semulith-avr", example="avr_text", target=("--triple=avr", "--mcpu=atmega328p"), before="", relative=relative, reason=reason, sample=SAMPLE,
    self_test=(
        ("a right pair", "0c12", "add r1, r2", True), ("a wrong register", "0c13", "add r1, r2", False),
        ("a branch to the right place", "f409", "brne 0x4", True), ("a branch two bytes off", "f411", "brne 0x4", False),
        ("a branch back over the beginning", "cffe", "rjmp 0x1fffe", True), ("a text that is none", "0000", "nope", False),
        ("two words", "90501234", "lds r5, 0x1234", True), ("a wrong second word", "90501235", "lds r5, 0x1234", False),
    ), at_least=50_000)

if __name__ == "__main__":
    sys.exit(compare_text.main(AVR, __doc__))
