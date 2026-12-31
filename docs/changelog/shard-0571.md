# CHANGELOG shard — SEMULITH-AV-0018 … SEMULITH-AV-0018

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0018 (leaf MCU-AVR.3 slice a) — The Arduino UNO's chip runs programs

The ATmega328P runs as a whole: its processor, its ports, three timers, serial port, the three-wire and the two-wire interface, converter, comparator, watchdog, EEPROM and program memory. It starts as its fuses say, takes its 25
interrupts in the order of the data sheet, and sleeps and wakes in all six ways. 75 tests run programs on it.

685 changes to single lines of the chip were made on purpose. A test noticed each of them but one, and that one showed a value that nobody needs; it is gone. The first such run left 241 unnoticed, and most of the tests were written for those. On the way four real
mistakes came to light, among them a watchdog that kept a chip with the Arduino's fuses in an endless restart.

