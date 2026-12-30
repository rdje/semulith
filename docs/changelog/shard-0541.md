# CHANGELOG shard — SEMULITH-RP-0012 … SEMULITH-RP-0011

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0012 (leaf MCU-RP2040.2 slice k) — The serial port of the RP2040

The Raspberry Pi Pico says its first word through a serial port, and that port has a model now. It works bit by bit: it puts each level on the
wire at the right moment, and reads each bit that comes in from three samples, as the chip does. So it also hears a character that is sent a
little too fast, sees a wrong parity bit, and knows a break. The contract has 79 rules, a book and a model, and 206 mistakes planted on
purpose were all caught. No board uses it yet.

Many chips have this port, for it is Arm's. Its original manual is a source of the project from now on.

## SEMULITH-RP-0011 (leaf MCU-RP2040.2 slice j) — The watchdog of the RP2040

The watchdog of the Raspberry Pi Pico restarts the chip when a program hangs. The same block makes the microsecond that the timer counts. It
has a model now: 32 rules, a book, and 56 mistakes planted on purpose, all of them caught. No board uses it yet.

The chip counts two instead of one, which is a known error in it. The model does the same, because programs are written for it.

