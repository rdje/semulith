# CHANGELOG shard — SEMULITH-P7-0016 … SEMULITH-P7-0015

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0016 (leaf P7-COMPUTER.4 slice f) — Linux fetches and serves files over the network

Linux on our third machine now has a network. It gets an address, downloads a file, and serves files to several requests at once. We lose packets on purpose, and every file still arrives whole. You can open the recorded conversation in Wireshark.

## SEMULITH-P7-0015 (leaf P7-COMPUTER.4 slice e) — A small driver tries the network card

A new test program uses the network card the way a first driver would. Everything it should see, down to the moment each packet passes, was worked out on paper first. The very first run matched it.

