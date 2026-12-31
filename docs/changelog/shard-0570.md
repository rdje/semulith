# CHANGELOG shard — SEMULITH-AV-0017 … SEMULITH-AV-0017

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0017 (leaf MCU-AVR.2 slice o) — The Arduino UNO can write its own program

The program memory of the ATmega328P has a model. A program at its end, the boot loader, can erase and write it page by page, which is how an Arduino gets a new sketch over its USB cable. The model has the buffer for a page, the four cycles in which the instruction
has to follow its command, the time that a page takes, the section that cannot be read meanwhile, the lock bits, the fuses and the signature.

The contract has 40 rules, and 11 of them are points that the data sheet leaves open. The tests run random boot loaders beside a separate list of all words. Each of 228 changes to single lines of the model was noticed by a test. All devices of the chip have a
model now. Next they are put together with the processor.

