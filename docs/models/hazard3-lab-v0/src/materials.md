# The materials bill

Everything `hazard3-lab-v0` is built from: the documents it follows, the tables its encodings come from, and its own definition.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The specifications

{{#include materials/pinned-specifications.md}}

### `RP2350-DS`

The data sheet of the chip. Chapter 3.8 is about this processor: its extensions, its own instructions, every control register, memory protection, interrupts and
debugging. An appendix has the known faults of the chip.

**Does not supply:** the behaviour of a standard instruction, for which it refers to the RISC-V specifications. In three places its tables and its text do not
agree. [The gaps](gaps.md) say what follows.

### `RVI-RV32I`, `RVI-M`, `RVI-A`, `RVI-C`

The base of 32 bits and three of its extensions, from the ratified publication of 2026-01-20. The definition of each instruction names the section that
it follows.

**Does not supply:** which of the permitted behaviours this core has, where there are several. A misaligned load may work or trap; the data sheet says it traps.

### `RVI-B`, `RVI-ZC`

Bit manipulation, and the short instructions that came later than C. The second has a sequence of simple instructions for each one that handles a list of
registers.

**Does not supply:** the order in which the accesses of a list are made, and what is left when one of them is refused. It leaves both open, and `D-LISTS` decides.

### `RVI-ZICSR`, `RVI-ZIFENCEI`, `RVI-ZICNTR`

The instructions on control registers, the fence for instruction fetches, and the counters.

**Does not supply:** a claim that this unit has Zicntr. That name covers three registers, and this core has no `time`.

### `RVP-CSR`, `RVP-MACHINE`, `RVP-INSNS`, `RVP-PREFACE`

The privileged architecture: how control registers behave, what a trap does, and the protected regions.

**Does not supply:** the version that the chip follows, which is 1.12. The pinned one is 1.13.

### `RVI-INTRO`

What a hart and a trap are, and what the specification means by *unspecified*.

**Does not supply:** a rule of any single instruction.

## The encodings

{{#include materials/encoding-tables.md}}

### `RISCV-OPCODES`

The upstream tables, pinned by commit. The tools import the bits and the fields of each instruction from them.

**Does not supply:** what an instruction does, and the core's own two. Their bits are in `definitions/hazard3/`, from the data sheet.

## The reference models

{{#include materials/reference-models.md}}

Where one of the two differs from the unit, the text of the documents decides. [The evidence](evidence.md) has the cases.

### `sail-riscv`

The formal model of the architecture. `reference/sail-settings.sexp` says where its settings must differ from its defaults, and why.

**Does not supply:** the instructions for lists of registers.

### `spike`

The simulator that the RISC-V project maintains. It has every standard instruction of this core.

**Does not supply:** the chip's own choices, such as fixed values in its registers or the changed order of the rights of a region.

## The internal contracts

{{#include materials/internal-contracts.md}}

### `state.sexp` and `csr-others.sexp`

The registers: what each holds after a reset, which bits a write can change, and which mode may read it. The second document has the registers that are the
upper half of a wider one, those that exist and are fixed, and those of the interrupt controller.

**Does not supply:** the effect of an instruction on them, which is in the definition.

### `profile.sexp`

What the unit is: its 147 instructions, its modes, and twenty-two decisions with their reasons.

**Does not supply:** the instructions themselves, which are in `definitions/riscv/` and `definitions/hazard3/`.

### `encoding.sexp`

The list of the encoding fragments that make up the 147 instructions.

**Does not supply:** a table of its own.

### `guests/`

44 test programs in assembly. What each must do is derived from the documents by `scripts/derive_hazard3_expectations.py`, and is not tracked.

**Does not supply:** the software and the timer interrupt, and a line that a device drives. A program alone cannot cause these; the engine's own tests do.

### `requirements.sexp`, `contract-obligations.sexp`, `interactions.sexp`

86 requirements, twenty-two of them the decisions of the profile, what the processor and its surroundings owe each other, and which guest exercises which pair of concerns.

**Does not supply:** a verdict. The checks at every commit give it.
