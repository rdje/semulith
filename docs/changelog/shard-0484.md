# CHANGELOG shard — SEMULITH-P5-0050 … SEMULITH-P4-0455

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0050 (leaf P5-BOARD.15 slice i) — the second board tests its own devices

Five small programs now test the second board: its serial port, its timer, what it must refuse, and switching itself off. When one fails, the tool says which part is at fault: the processor, a device, or the way the board joins them. They found one fault in the board, which is repaired: after a reset the serial port reported a change on its lines that had not happened. `semulith board probe --board virtboard-lab-v0` runs them.

## SEMULITH-P4-0455 (leaf P4-SYSTEM.26 slice e) — the 42 comparisons count again

The 42 comparisons measured in the previous change now count: 46 of the processor's 48 requirements read `implemented` again, each backed by a recorded result. Before version 3 can be accepted, the long test
campaigns must run again on the new engine, and once on GitHub's machines.

