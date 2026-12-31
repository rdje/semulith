# CHANGELOG shard — SEMULITH-ARM-0005 … SEMULITH-ARM-0005

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-ARM-0005 (leaf ARM-ALL.2 slice d) — Programs for the Cortex-M4 as text

The crate `semulith-armv7m` has an assembler, and its inverse. Both read the instruction table from which the engine is made, so they know what the processor
knows. It has labels, values, pools and IT blocks, and takes the short form of an instruction where there is one.

LLVM's assembler made the same instruction of 175,735 texts, and none is different. 877 changes were made to the assembler one at a time, and the tests noticed
all that change what it does. The other two assemblers use the same base, and their comparisons gave what they gave before. The unit of the Cortex-M4 comes next.

