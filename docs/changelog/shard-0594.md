# CHANGELOG shard — SEMULITH-NR-0016 … SEMULITH-NR-0016

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0016 (leaf MCU-NRF52833.2 slice p) — The serial port that most programs for the micro:bit print through

The micro:bit's chip has two serial ports at one address. The newer one takes its bytes from the memory. The older one takes them from the program, one at a time, and a great many
programs use it for their messages. It has a model now too: a byte is sent when the program writes it, an event says when the next one can follow, and up to six bytes wait until the
program reads them. The contract has 73 rules, and each of 177 changes to single lines was noticed by a test.

