# CHANGELOG shard — SEMULITH-XTASK-0118 … SEMULITH-XTASK-0118

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0118 (leaf XTASK.20) — A guard that no longer guards says so

Many of the project's checks are tested by planting a mistake in a copy and expecting a failure. If the mistake no longer fitted its place, the test could still report the failure we expect. Now that is an error of its own, in 13 more scripts, and a test reads every such script.

