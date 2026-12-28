# The materials bill

Everything `oddboard-lab-v0` is built from: the units it composes, and its own definition.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The composition pins

A board has no specification of its own. It composes pinned units, and these are the pins.

{{#include materials/pinned-specifications.md}}

### `rv64gc-lab-v0`

The processor, version 3, pinned by the digest of its dossier. Its contract, `rv64gc-lab-env-v7`, states ten assumptions about whatever
surrounds the processor, and the [verdict](the-verdict.md) matches each to a part of this board.

**Does not supply:** devices, addresses, or a rate for its clock. The digest pins the dossier as it is, not its future.

### `TI-TL16C550C`

TI's data sheet `SLLS177I`, the source of the serial port. The [port's own book](../../tl16c550c-lab-v0/src/materials.md) says what was read from it.

**Does not supply:** the distance between the registers in a memory map, or the rate of the part's input clock. The board decides both: 4 bytes, and
24 MHz.

### `SIFIVE-FU540-C000`

The FU540-C000 manual v1p5, the source of the [timer block](../../sifive-clint-lab-v0/src/materials.md).

**Does not supply:** how the clock relates to instructions, or how soon the processor sees a change of the timer's level. The board decides both
(`D-ODD-TIME`).

### `QEMU-SIFIVE-TEST-C`

The source file of QEMU's test device, from which the [unit](../../sifive-test-lab-v0/src/materials.md) is described.

**Does not supply:** the address, or when the machine stops.

### `RVI-PLIC`

RISC-V's specification of the platform-level interrupt controller, 1.0.0. The [unit's book](../../riscv-plic-lab-v0/src/materials.md) says
what was read from it.

**Does not supply:** how many sources and priorities there are, which mode has which context, or how soon a source may ask again. The board decides
them (`D-ODD-PLIC-SHAPE`, `D-ODD-PLIC-SILENCES`), each unlike the third board.

## Encodings and references

A board has neither. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `board.sexp`

The definition: the pins, the memory map with its gap, one cold reset, the clock, the interrupt controller with its one connected source, the serial
console, the boot memory, the ways a run ends, and 17 decisions with their reasons. `schema/board.sexp` gives its form.

**Does not supply:** the verdict. A definition declares, and `BOARD-VERDICT` decides whether the declarations suffice.

### `DOSSIER.md`

The board in prose, with a table for each thing that is unlike `virt`: the addresses, the start, the time, the interrupts and the serial port.

**Does not supply:** any fact that `board.sexp` or the boot program does not have.

### `rom/boot.s`

The program in the boot memory. The hart starts in it, and it goes on to the loaded program. What it leaves in the registers is part of the board.

**Does not supply:** a service. A program that wants firmware brings its own.
