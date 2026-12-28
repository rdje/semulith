# The materials bill

Everything `clockboard-lab-v0` is built from: the units it composes, and its own definition.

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

**Does not supply:** the distance between the registers in a memory map, or the rate of the part's input clock. The board decides both: 1 byte, and
3,686,400 Hz, which QEMU's device tree gives.

### `SIFIVE-FU540-C000`

The FU540-C000 manual v1p5, the source of the [timer block](../../sifive-clint-lab-v0/src/materials.md).

**Does not supply:** how the clock relates to instructions, or how soon the processor sees a change of the timer's level. The board decides both
(`D-CLOCK-TIME`).

### `QEMU-SIFIVE-TEST-C`

The source file of QEMU's test device, from which the [unit](../../sifive-test-lab-v0/src/materials.md) is described.

**Does not supply:** the address, or when the machine stops.

### `RVI-PLIC`

RISC-V's specification of the platform-level interrupt controller, 1.0.0. The [unit's book](../../riscv-plic-lab-v0/src/materials.md) says
what was read from it.

**Does not supply:** how many sources and priorities there are, which mode has which context, or how soon a source may ask again. The board decides
them (`D-CLOCK-PLIC-SHAPE`, `D-CLOCK-PLIC-SILENCES`), as the third board does.

### `QEMU-GOLDFISH-RTC-C`

The source file of QEMU's real-time clock, from which the [unit](../../goldfish-rtc-lab-v0/src/materials.md) is described.

**Does not supply:** the date, how fine the time is, or how soon an alarm rings. The board decides them (`D-CLOCK-DATE`).

## Encodings and references

A board has neither. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `board.sexp`

The definition: the pins, the memory map, one cold reset, the timers, the interrupt controller with its two connected sources, the date at which the clock is
switched on, the serial console, the ways a run ends, and 16 decisions with their reasons. `schema/board.sexp` gives its form.

**Does not supply:** the verdict. A definition declares, and `BOARD-VERDICT` decides whether the declarations suffice.

### `DOSSIER.md`

The board in prose: the addresses, the time, the clock's registers, how many steps an interrupt takes, and what a reset leaves.

**Does not supply:** any fact that `board.sexp` or the clock's own dossier does not have.
