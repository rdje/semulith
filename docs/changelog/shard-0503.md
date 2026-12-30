# CHANGELOG shard — SEMULITH-P7-0006 … SEMULITH-P7-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0006 (leaf P7-COMPUTER.2 slice e) — When the disk writes a wrong byte, we know whose fault it is

The third board has its own small test programs: one drives the disk, one follows an interrupt from the serial port to the processor, and one asks for everything that must be refused. The disk writes memory by itself, so the judge now also checks each byte it writes, each interrupt line, and what is left on the disk when the power goes. If something is wrong, it names the board, the device or the processor.

