# CHANGELOG shard — SEMULITH-P5-0030 … SEMULITH-P5-0030

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0030 (leaf P5-BOARD.5 slice d) — small programs try the whole board, and a failure has an owner

Three small programs now find the board's devices and use them: one prints on the serial port, one answers a network frame, and one checks what the board must refuse. Each has a list of required answers, written from the datasheets before it ran. When something is wrong, the first wrong answer decides whose fault it is: the processor, the contract, a device or the way the board joins them. We planted a fault at every access and wrote fourteen defects into the real code, and all went to the right owner. This closes the firmware probes; a command that runs any program on the board is next.

