# CHANGELOG shard — SEMULITH-P7-0013 … SEMULITH-P7-0012

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0013 (leaf P7-COMPUTER.4 slice c) — Our third machine has a network card

The third machine can now send and receive packets. Who answers at the other end is decided outside the model, and every packet has an exact moment, so a run can be repeated to the last detail. Every fault that we planted in it was caught.

## SEMULITH-P7-0012 (leaf P7-COMPUTER.4 slice b) — A network card has a model

We modelled the kind of network card that Linux finds on most virtual machines. Its rules come from the published specification, each with a check that our model keeps it and a check that a wrong card would be caught. The next step puts it into our third machine.

