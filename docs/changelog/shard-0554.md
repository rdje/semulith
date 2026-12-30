# CHANGELOG shard — SEMULITH-RP-0037 … SEMULITH-RP-0037

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0037 (leaf MCU-RP2040.1 slice c) — The first Arm processor is a unit

`cortex-m0plus-lab-v0` is Arm's Cortex-M0+ as it stands in the RP2040. The engine was there; now it has a dossier and a book. 50 rules say what it does, and
where: 17 of them answer something that Arm's manuals leave open.

16 small programs hold it to that. What each of their 494 steps changes was worked out by hand from the manuals before the program ran, with every
register, flag, word of memory and cycle. At the first run four steps differed, and each time the record was wrong and not the engine.

Each rule names the step that shows it, and what a processor without the rule would have done there. 41 mistakes were planted in these tests, in
the gate and in the comparison with QEMU, and all were caught. Of 420 changes in the engine, the 16 programs alone noticed 310; the other tests of the crate notice the rest.

3,000 new random programs, 3,414,494 steps, do the same on QEMU. Two of them met something that QEMU has beyond this processor and that the
comparison did not know yet; it does now.

The book also says where the model is known to differ from the real processor: when a more urgent interrupt comes while another one begins, and when an
interrupt comes within a list of registers.

