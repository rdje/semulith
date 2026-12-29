# CHANGELOG shard — SEMULITH-P6-0002 … SEMULITH-P6-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P6-0002 (leaf P6-LINUX.4 slice a) — A shell on the modelled board answers

The Linux system on the second board now gives a shell on its serial port, and a small script can talk to it: it waits for a text on the console and then types. The recorded session writes a program, runs it, and stops another with Ctrl-C. The same script always gives the same run.

