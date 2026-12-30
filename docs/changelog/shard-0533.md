# CHANGELOG shard — SEMULITH-FE-0011 … SEMULITH-FE-0010

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-FE-0011 (leaf MCU-FE310.4 slice a) — A program for a real microcontroller board runs

A program that was built for SiFive's HiFive1 Rev B runs with `semulith board run program.elf --board hifive1b-lab-v0`. The board starts it the way the
real one does, from its flash memory, and shows what it prints. The command also says what is hard to see on a real board, such as a serial port at a wrong
rate. 82 mistakes planted on purpose were all caught. The board's own dossier comes next.

## SEMULITH-FE-0010 (leaf MCU-FE310.3 slice b) — The first microcontroller

The FE310-G002, SiFive's 32-bit microcontroller, runs as a whole: processor, clocks, pins, timers, serial ports, serial interfaces, modulators and
its always-on domain, started the way the real one starts. A program can change its clock, let the chip sleep and be woken by an alarm. 129 mistakes
planted on purpose were all caught. The next slice puts it on its board.

