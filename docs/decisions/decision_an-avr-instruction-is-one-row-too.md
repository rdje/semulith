# An AVR instruction is one row too, with words of its own

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-AVR.1` slice a, the first processor of eight bits

## The question

Arm's instructions stand in one row each, and a generator makes a function of each row
([`decision_an-armv6m-instruction-is-one-row.md`](decision_an-armv6m-instruction-is-one-row.md)). Does an AVR use the same schema and the same generator?

## The decision

1. **The same shape.** `definitions/avr/avre-plus.sexp` has one row for each encoding: the manual's opcode, the effect, the flags and the cycles.
2. **A schema of its own**, `schema/instructions-avr.sexp`. An AVR has registers of eight bits and pairs of them, two memories, and flags that its manual
   defines bit by bit. These words mean nothing to an Arm row, so neither file may use the other's.
3. **One base for both generators**, `scripts/instruction_rows.py`: diagrams, names, `let`, `when`, rules, and what is refused. `scripts/gen_thumb.py` and
   `scripts/gen_avr.py` add what only their processor has. The Armv6-M module is byte for byte what it was before.
4. **The flags are the manual's formulas**, as they are printed. A shorter formula with the same value would be harder to lay beside the page.
5. **The manual's other names** for an instruction (`CLR Rd` for `EOR Rd,Rd`) are rows as well. The engine never sees them; an assembler and a book do.

## Why

The first decision said that a further architecture uses Arm's schema and adds operators to it. That would have made one list of words of which each
file may use half, and the schema could not have refused the wrong half. What the two really share is the way from a row to a function, and that is
in one place now.

## Rejected

- **A copy of the generator.** Two copies of the check for overlapping encodings would sooner or later differ.
- **Flags as shared functions written by hand.** The manual gives each instruction its formulas, and in some they differ from what one expects.

## How to apply

A further processor takes `instruction_rows.py`, a schema with its own words, and a generator that is a subclass of `Code`. A word that two processors
share with the same meaning belongs to the base.
