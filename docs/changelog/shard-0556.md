# CHANGELOG shard — SEMULITH-AV-0002 … SEMULITH-AV-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0002 (leaf MCU-AVR.1 slice b) — Programs for the AVR as text, and one base for both assemblers

The crate `semulith-avr` has an assembler, and its inverse. Both read the instruction table from which the engine is made. What it has in common with the
assembler for Arm is a crate of its own now, `semulith-asm`: labels, values, directives and pools. A further processor adds only its instructions.

The text of each instruction was given to LLVM's assembler. For the AVR 67,034 are the same and none is different, and for Arm 112,593, as many as before
the move. 649 changes were made to the three assemblers one at a time, and the tests noticed all that change what they do.

