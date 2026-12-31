# CHANGELOG shard — SEMULITH-NR-0011 … SEMULITH-NR-0011

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0011 (leaf MCU-NRF52833.2 slice k) — The micro:bit's slow clock keeps exact time

The chip of the micro:bit has two clocks, and the part that controls them has a model now. A program starts a crystal before it uses the radio, and the slow clock of 32,768 Hz before it counts
seconds. The model gives that clock edge by edge, without a rounding error. It also has the calibration of the oscillator inside the chip and the timer for the next one.
The contract has 61 rules, and each of 160 changes to single lines was noticed by a test.

