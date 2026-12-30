# CHANGELOG shard — SEMULITH-AV-0009 … SEMULITH-AV-0009

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0009 (leaf MCU-AVR.2 slice g) — The Arduino UNO can speak

The serial port of the ATmega328P has a model. It is the way on which an Arduino UNO writes its messages to a computer and gets its programs from it. It sends and receives characters of 5 to 9 bits, finds the bits in a noisy line by a vote of three samples, and
says when a character was lost because nobody read it. It can share a clock with the other side, or lead an SPI bus.

The contract has 48 rules, and 11 of them are points that the data sheet leaves open. One test plays lines to the receiver that are as slow and as fast as the tables of the data sheet allow, at each moment within a sample, and others that are beyond.
Two ports with a common clock talk to each other, and a slave that the test writes itself listens in all four SPI modes. Each of 375 changes to single lines of the model was noticed by a test.

