# CHANGELOG shard — SEMULITH-RP-0016 … SEMULITH-RP-0015

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0016 (leaf MCU-RP2040.2 slice o) — The supply of the RP2040, and why it was reset

The microcontroller of the Raspberry Pi Pico makes the voltage for its own core, and holds itself in reset until that voltage is good. This part has a model
now: the voltages a program can select, the detection of a supply that breaks down, the reset pin, and the register that says why the chip has started. The
contract has 40 rules, a book and a model, and 82 mistakes planted on purpose were all caught.

## SEMULITH-RP-0015 (leaf MCU-RP2040.2 slice n) — The sequence that wakes the RP2040

When the microcontroller of the Raspberry Pi Pico gets its power, its parts wake in a fixed order: first an oscillator, then the clocks, the memories, the
bus, and last both processors. This sequence has a model now. A program can hold a part in reset with it, as it does to start the second processor again,
and it chooses what the watchdog resets. The contract has 28 rules, a book and a model, and 51 mistakes planted on purpose were all caught.

