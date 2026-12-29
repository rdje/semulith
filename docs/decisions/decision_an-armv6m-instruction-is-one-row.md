# An Arm instruction is one row of data, and a function is made of it

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.1` slice a, the first Arm processor

## The question

How are the instructions of a second architecture written down, and does the evaluator of the RISC-V processors run them?

## The decision

1. **`definitions/arm/v6m.sexp` is the one place** where an Armv6-M instruction is defined. A row holds the manual's diagram of the encoding, the
   effect and the cycles, and the section of the manual. `schema/instructions.sexp` declares the forms.
2. **`scripts/gen_thumb.py` makes one Rust function of each row.** It refuses two rows with one encoding, a name that nothing binds, a field that nobody
   reads, and a register that changes before the last access to memory. `DEF-GEN` compares the generated file with the definition at every commit.
3. **The processor is a crate of its own, `semulith-armv6m`**, with its registers, exceptions and system registers written by hand. It asks for memory
   with the requests of `semulith-core`, so a board holds it as it holds a RISC-V hart.
4. **The architecture's choices are values** (`Options`): how many interrupts, whether there is a protection unit, how long a multiplication takes. One
   engine is therefore a Cortex-M0 or a Cortex-M0+ as it stands in a certain chip.

## Why

The RISC-V evaluator walks a tree for each instruction, because its rules came first and speed came later. Its trees know RISC-V's widths, its traps and
its x0. Teaching them Arm's flags, its list instructions and its special registers would have made both harder to read. A row that becomes a function
is checked by the Rust compiler, needs no table while a program runs, and is as fast as code written by hand.

The manual gives each instruction a diagram, an effect and a condition on its use in one place. A row keeps them together, so that a reader can lay the
row beside the page.

## Rejected

- **Rows in the form of the RISC-V fragments**, encoding and effect in two files. They are two because the RISC-V encodings come from a published
  table. Arm publishes none for this architecture that the project may use.
- **Functions written by hand.** Nothing could then count the encodings, compare them with each other, or make a book's table of them.
- **One crate for all processors.** `semulith-core` is compiled into every board, also into one without an Arm processor.

## How to apply

A further architecture whose manual gives diagram and effect together uses `schema/instructions.sexp`, and adds the operators that it needs. The larger
Arm profiles add rows; what they share with this one stays one row.
