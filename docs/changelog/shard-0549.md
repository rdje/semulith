# CHANGELOG shard — SEMULITH-RP-0021 … SEMULITH-RP-0021

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0021 (leaf MCU-RP2040.3 slice a) — The Raspberry Pi Pico's chip runs programs

The RP2040 runs as a whole: two Arm processors, their shared block, clocks, resets, timer, watchdog, pins, serial ports, and the flash memory behind its
cache. It starts the way the real one does, from the supply over the ring oscillator to the first instruction. 49 tests run programs on it, and 170 mistakes
planted on purpose were all caught.

An access to a device that has no model yet is a fault and is counted. Two processors that want the same memory in the same cycle do not wait for each
other yet; the decision record names this and every other point that the data sheet leaves open.

