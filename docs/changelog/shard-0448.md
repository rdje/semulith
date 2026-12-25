# CHANGELOG shard — SEMULITH-P5-0025 … SEMULITH-P5-0025

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0025 (leaf P5-BOARD.13 slice c2a) — the platform export can describe the accepted processor

The file that tells other tools what the board offers was written for the first processor: no clock, no interrupts, a run that stops when the guest asks. The accepted processor has its own clock and timer interrupt, handles its own traps, and runs until its step budget ends. The generator now reads these facts from either processor's contract and refuses a contract it was not taught. The board still uses the first processor, and its file says what it said before.

