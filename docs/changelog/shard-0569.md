# CHANGELOG shard — SEMULITH-AV-0016 … SEMULITH-AV-0015

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0016 (leaf MCU-AVR.2 slice n) — The Arduino UNO measures a voltage

The converter of the ATmega328P has a model. It makes a number between 0 and 1023 of the voltage at one of eight pins, which is what Arduino's `analogRead` does. The model has the converter's clock with its seven rates, the times of the first and of every other
conversion, the three voltages that it can compare with, and the seven events that can start it.

The contract has 37 rules, and 10 of them are points that the data sheet leaves open. The tests found one mistake in the model, which is repaired: a second trigger would have been missed. Each of 164 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0015 (leaf MCU-AVR.2 slice m) — The Arduino UNO compares two voltages

The comparator of the ATmega328P has a model. It says at each moment which of two voltages is the higher one, which is how a program notices that a battery runs low, or takes the time of an edge with timer 1.

The contract has 20 rules, and 7 of them are points that the data sheet leaves open. Each of 59 changes to single lines of the model was noticed by a test.

