# CHANGELOG shard — SEMULITH-XTASK-0111 … SEMULITH-XTASK-0111

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0111 (leaf XTASK.26) — a busy host no longer decides the gate's own probes

The approved push of 2026-12-23 was refused: on a machine at load 150, macOS briefly refused a clean-up call in the capture collector, and three of the gate's 1,637 control runs failed. GU-0067 had repaired the same thing for four probes; three more run the collector in a child program, where that repair did not reach and its check did not look. `scripts/settle_killpg.py` now covers a probe and every Python it starts. With the refusal imitated across all processes, the seven probes that run the collector pass, and a test holds the behaviour.

