# CHANGELOG shard — SEMULITH-RP-0009 … SEMULITH-RP-0008

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0009 (leaf MCU-RP2040.2 slice h) — The pads of the RP2040

Between a pin's function and the wire outside stands a pad. A program sets there whether a button needs a resistor, and whether the chip drives
the wire at all. The pads of the chip in the Raspberry Pi Pico have a model now: 23 rules, a book, and 48 mistakes planted on purpose,
all of them caught. Every setting of a pad was tried with everything that can be connected to it.

The model also tells when a wire floats, or when two parts drive it against each other. No board uses it yet.

## SEMULITH-RP-0008 (leaf MCU-RP2040.2 slice g) — The functions of the pins of the RP2040

A device in the chip of the Raspberry Pi Pico has no pin of its own: a program gives it one. The block that does so has a model now. It knows
what each of the 30 pins can be, turns a signal round or forces it if a program asks, and interrupts a processor when a pin changes. The
contract has 30 rules, a book and a model, and 80 mistakes planted on purpose were all caught. No board uses it yet.

The maker's own register data names the same function in every cell of the data sheet's table, and 15 more where the table is empty.

