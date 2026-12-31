# CHANGELOG shard — SEMULITH-ARM-0006 … SEMULITH-ARM-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-ARM-0006 (leaf ARM-ALL.2 slice e) — The Cortex-M4 of the micro:bit V2 is a unit

`cortex-m4-lab-v0` is Arm's Cortex-M4 as it stands in the nRF52833, the chip of the micro:bit V2. The engine was there; now it has a dossier and a book. 82 rules say what it does,
and where: 21 of them answer something that Arm's manuals leave open.

27 small programs hold it to that. What each of their 1,272 steps changes was worked out by hand before the program ran, with every register, flag, word of memory and
cycle. Where engine and record differed, the record was wrong. All 385 encodings run, and all 293 names of instructions.

39 mistakes were planted in these tests, and all are caught; three were not at first, and the tests became stricter. Of 2,311 changes in the engine, the 27 programs alone
noticed 1,477; the other tests of the crate notice all of them. 2,000 new random programs, 10,197,745 steps, do the same on QEMU. The devices of the chip come next.

