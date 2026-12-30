# CHANGELOG shard — SEMULITH-FE-0003 … SEMULITH-FE-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-FE-0003 (leaf MCU-FE310.2 slice c) — The part of the microcontroller that never sleeps

The third device of the FE310-G002 is the part that stays on when the rest is switched off: a watchdog, a counter for the time, sixteen words
of memory, and a small unit that puts the chip to sleep and wakes it. The contract has 48 rules. The manual disagrees with itself in five
places, and the contract names each. 96 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-FE-0002 (leaf MCU-FE310.2 slice b) — The pins of the microcontroller

The second device of the FE310-G002: 32 pins with which a program switches lights, reads buttons and is interrupted, and which it can give to
the chip's other devices. The contract has 25 rules, some of them read from the manual's drawing of the circuit. The model was compared
with a second account that has this circuit gate by gate, and 56 mistakes planted on purpose were all caught. No board uses it yet.

