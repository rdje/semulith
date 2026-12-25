# CHANGELOG shard — SEMULITH-P5-0031 … SEMULITH-P5-0031

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0031 (leaf P5-BOARD.16) — any program runs on the board from the command line

One command now runs an assembly file or an ELF file on the network board and shows what the program printed. Text for the serial port and network frames can be given as recorded inputs, so every run can be repeated. The command says how the run ended. If the program crashed, it names the first fault and where it happened. The director's ideas are recorded for later: composing boards and processors of our own, and linters that check them against rules.

