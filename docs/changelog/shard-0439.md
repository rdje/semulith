# CHANGELOG shard — SEMULITH-AC-0109 … SEMULITH-LB-0007

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AC-0109 (leaf ARTIFACT-CLEANUP.52) — the recurring cleanup: 6 approved outputs removed, no orphan session

Run at 2026-12-09T22:05–22:14Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0109` (mode 700), 25.5 h after the last run because it waited for a slot on the shared host. The orphan act found no orphan session directory. The guarded core removed the 6 approved outputs (16,180,103 B), residue 0, and kept 217 unrecorded candidates (1,100,692,427 B): 141 of AC0108's 160 are gone, 19 remain, and the 198 new ones are the day's Cargo sessions under roots AC0108 already held. The scratch repositories under `target/` are the 4 known keepers. `.53` is next, due 24 h after this run.

## SEMULITH-LB-0007 (leaf LAB-BENCH.2 slice d) — the engine seen live: the bench's runtime view

`bench/runtime.html` steps an rv64gc program in the engine itself, in the page, and draws who talks to whom as it happens: the hart in its mode, each region of the platform's map, the traps and returns, the edges each step crosses lit with what crossed them, the counts, the newest events and the registers. A tracked guest, an ELF of one's own (a 16 MiB laboratory at `0x80000000`, up to 1,000,000 steps) or a stream recorded with `semulith run --events` replayed. `semulith-verify::session` is the stepping session behind it, plain Rust: stepped in any chunks it hands out exactly the lines one whole run writes, which the tests hold for the 210 guests and the CLI for the same ELF. The wasm exports reuse one reply buffer instead of leaking a string a step. Leaf `.2` done; `.3`, a device on the view, is proposed.

