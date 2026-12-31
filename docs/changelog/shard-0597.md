# CHANGELOG shard — SEMULITH-NR-0020 … SEMULITH-NR-0019

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0020 (leaf MCU-NRF52833.4 slice b) — A program for the micro:bit V2 runs

A program that was built for the micro:bit V2 runs with `semulith board run program.hex --board microbit-v2-lab-v0`. At the end the command shows the 25 lights, and what the program printed came over
a serial line that a terminal reads level by level.

The book's page "Boards with a microcontroller" has a first program in C that draws a heart, and shows its run. Three programs that others built with Zephyr run too, one of them with a command line that answers.
182 changes to single lines and 50 mistakes planted on purpose were all caught.

MakeCode and MicroPython programs have not been tried. The loudspeaker, the microphone and the radio have no model yet, and an access to one of these devices is a fault that the command names.

## SEMULITH-NR-0019 (leaf MCU-NRF52833.3 slice a) — The micro:bit's chip runs programs

The nRF52833 runs as a whole: an Arm Cortex-M4 with its floating-point unit, the flash with its cache, timers, counters, the watchdog, both kinds of serial port, the master of two wires, and the pins. Its
devices work together without the processor, through an interconnect that lets the event of one start a task of another. 71 tests run programs on it, and each of 537 changes to single
lines was noticed by one of them.

An access to a device that has no model yet is a fault and is counted. The decision record names every point that the product specification leaves open.

