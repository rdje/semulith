# The materials bill

Everything `e31-lab-v0` is built from: the documents it follows, the tables its encodings come from, and its own definition.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

The manual of the chip, version v19p07. Chapter 3 is about the core: its instruction set, its modes, its protection and its counters. Chapter 8 has the
registers for traps and interrupts.

**Does not supply:** the behaviour of an instruction, for which it refers to the RISC-V specifications. It does not mention `mtval`, gives no numbers for the
maker and the core, and does not say whether user mode has `wfi`. [The gaps](gaps.md) say what follows.

### `RVI-RV32I`, `RVI-M`, `RVI-A`, `RVI-C`

The base of 32 bits and three of its extensions, from the ratified publication of 2026-01-20. The definition of each instruction names the section that
it follows.

**Does not supply:** which of the permitted behaviours the E31 has, where there are several. A misaligned load may work or trap; the chip's manual says it traps.

### `RVI-ZICSR`, `RVI-ZIFENCEI`, `RVI-ZICNTR`

The instructions on control registers, the fence for instruction fetches, and the counters. When the chip's manual was written they were part of the base.

**Does not supply:** a claim that this unit has Zicntr. That name covers three registers, and the E31 has no `time`.

### `RVP-CSR`, `RVP-MACHINE`, `RVP-INSNS`, `RVP-PREFACE`

The privileged architecture: how control registers behave, what a trap does, and the protected regions.

**Does not supply:** the version that the chip follows. The pinned one is 1.13 and the chip's is 1.10.

### `RVP-1-10`

The privileged architecture as it was in 2017, the version that both of SiFive's manuals name. Where it differs from the pinned one in what a program can see, it
decides.

**Does not supply:** which legal value a field takes after an illegal one, or whether a region can be written and not read.

### `SIFIVE-E31-V2P0`

SiFive's manual of the same core, for customers who put it in chips of their own. It agrees with the chip's manual on what this unit models, and says more
plainly where a handler may stand.

**Does not supply:** the chip's choices, such as the alignment of a table of handlers. It asks for 128 bytes there and the chip's manual for 64.

### `RVI-INTRO`

What a hart and a trap are, and what the specification means by *unspecified*.

**Does not supply:** a rule of any single instruction.

## The encodings

{{#include materials/encoding-tables.md}}

The same tables serve the 64-bit processor. What differs most in the 32-bit rows is the shifts: their amount has five bits.

### `RISCV-OPCODES`

The upstream tables, pinned by commit. The tools import the bits and the fields of each instruction from them.

**Does not supply:** what an instruction does.

## The reference models

{{#include materials/reference-models.md}}

Where one of the two differs from the unit, the text of the specification decides. [The evidence](evidence.md) has the cases.

### `sail-riscv`

The formal model of the architecture. `reference/sail-settings.sexp` says in twenty rows where its settings must differ from its defaults, and why.

**Does not supply:** the version 1.10 of the privileged architecture. Its nearest is 1.11.

### `spike`

The simulator that the RISC-V project maintains.

**Does not supply:** the chip's own choices, such as event counters of 40 bits or a table of handlers at a multiple of 64.

## The internal contracts

{{#include materials/internal-contracts.md}}

### `state.sexp` and `csr-others.sexp`

The registers: what each holds after a reset, which bits a write can change, and which mode may read it. The second document has the registers that are the
upper half of a wider one, and those that exist and are always zero.

**Does not supply:** the effect of an instruction on them, which is in the definition.

### `profile.sexp`

What the unit is: its 95 instructions, its modes, and sixteen decisions with their reasons.

**Does not supply:** the instructions themselves, which are in `definitions/riscv/`.

### `encoding.sexp`

The list of the encoding fragments that make up the 95 instructions. The fragments are generated from the upstream tables.

**Does not supply:** a table of its own.

### `guests/`

30 test programs in assembly. What each must do is derived from the specification by `scripts/derive_e31_expectations.py`, and is not tracked.

**Does not supply:** interrupts. A program alone cannot cause one here; the engine's own tests do.

### `requirements.sexp`, `contract-obligations.sexp`, `interactions.sexp`

56 requirements, sixteen of them the decisions of the profile, what the processor and its surroundings owe each other, and which guest exercises which pair of concerns.

**Does not supply:** a verdict. The checks at every commit give it.
