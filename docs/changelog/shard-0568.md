# CHANGELOG shard — SEMULITH-AV-0014 … SEMULITH-AV-0014

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0014 (leaf MCU-AVR.2 slice l) — The Arduino UNO speaks I2C

The two-wire interface of the ATmega328P has a model. Clocks, sensors, small displays and memories are connected this way: two wires for all of them, and each has an address. Arduino's library `Wire` uses it. The model sends and receives as a master and as a
slave, waits for a chip that holds the clock, and gives way when another master wins the bus.

The contract has 54 rules, and 14 of them are points that the data sheet leaves open. In the tests a program reads and writes a memory that knows nothing of the model, another master does the same with the model, and four chips on one bus send each other 240 messages, of
which every one arrives whole. Each of 235 changes to single lines of the model was noticed by a test.

