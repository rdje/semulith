# CHANGELOG shard — SEMULITH-BC-0005 … SEMULITH-BC-0005

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-BC-0005 (leaf BOARD-COMPOSE.3 slice f) — A board says what it is

`semulith board hardware --board NAME` writes a board's hardware description, from the same definition as the machine, so another project can
check its own against it. `semulith version` names the build. **A run whose steps are spent has exit status 3 now, where it had 1.**

