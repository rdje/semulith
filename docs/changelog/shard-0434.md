# CHANGELOG shard — SEMULITH-GU-0030 … SEMULITH-GU-0024

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-GU-0030 (leaf GEN-UNTRACK.3 slice e1) — on a clone without the captures one pin failed, and it now states both readings

Measured on a scratch clone with the 951 capture paths untracked and the regeneration step run: every check of the gate but API-DOCS and PORT-WEB (which build only the crates) passed except PROFILE-CONSISTENCY, whose self-test missed one pin in both Python modes, `1576 pass / 2 fail`. CONFIG-EFFECT's `declared-ignored` counts seven real arms, which skip without the bytes. The pin now states both readings, `10 failures` with the captures present and `3 failures … 12 skipped (absent here)` with them absent, and the probe's skip count selects one; a partial store matches neither. On the clone: `1578 pass / 0 fail`. Three unit tests hold the choice. Slice e2, the untracking itself, is next.

## SEMULITH-XTASK-0104 (leaf XTASK.23, opened) — the gate's API-DOCS rustdoc peaks near 6 GiB, twice a chain

Sampled through GU-0029's chain: two bursts of up to five `rustdoc` processes, the largest at 5.92 GiB and 5.68 GiB, one from the focused set and one from the gate; a peer's RAM guard had paused at 86% beside the previous chain's. Opened pending, brief first, after `GEN-UNTRACK.3` e; until it is bounded, a whole chain is announced to peers as heavy.

## SEMULITH-GU-0029 (leaf GEN-UNTRACK.4 slice e3) — the shard manifest leaves tracking, and GEN-UNTRACK.4 closes

Nothing read the manifest after e2; the sharder stops writing it and says it is derived (`scripts/shard_manifest.py --tree .` prints it). The command reproduced the tracked copy byte for byte before it was deleted. The ledger loses its row: 1,022 generated paths still tracked, in 28 rows. On a scratch clone with no manifest anywhere, a shard event was committed and the freeze held (431 rows), and an edit to that shard was refused. All 33 of the leaf's generated files are now untracked.

## SEMULITH-XTASK-0103 (leaf XTASK.22) — the CSR author-engine probe runs a private engine, so its own invocations no longer race

The gate's prefetch pool runs the probe's three invocations at once, and a `cargo build` with nothing to compile still replaces `target/debug/semulith`, so one invocation could find it absent: the refusal that stopped GU-0028's first chain. Each invocation now builds and copies the engine under a shared lock and runs only its copy. Three at once: 1 of 15 off their pins over 5 rounds before, 0 of 30 over 10 after; the pins and XTASK.21's named refusals hold. The closed checklists of XTASK.19 and XTASK.21 move to archive part 12.

## SEMULITH-GU-0028 (leaf GEN-UNTRACK.4 slice e2) — SHARD-FREEZE derives both manifests, and nothing reads the tracked one

`scripts/shard_manifest.py` prints the derived manifest of a revision or of the shards on disk and refuses a failed read. The driver hands HEAD's and the disk's to the unchanged partition checker; with the tracked file moved aside, the old call refused with 124 findings and this one reads `ok (430 …)`, while an edited committed shard still refuses as `MODIFIED ROW`. Arms: 14 become 11 (five retired by name, two added: a published revision's derivation equals the manifest recorded in it, and an unreadable revision refuses); each new arm fired RED by mutation. The arm total re-derives to 1791.

## SEMULITH-GU-0027 (leaf GEN-UNTRACK.4 slice e1) — the shard manifest is derived from the shards, and the history guard stops reading it

One derivation, `history_archive.live_manifest`, builds the manifest from shard bytes taken from a working tree, the index or a revision; the sharder writes through it, and here it equals the tracked file byte for byte. `history_predecessor.py`, a reader the brief's census missed, read the staged manifest; it now derives each snapshot's own, so a staged edit to a committed shard refuses as `MODIFIED ROW` against HEAD's blob. With the manifest out of the index, the old guard refused every commit (61 findings); this one accepts. Probe: 38 tests, one retired and one added; omissions lose 16/1/2/2/1.

## SEMULITH-GU-0026 (leaf GEN-UNTRACK.3, decision) — the two legacy cases retire with the next re-capture, and no outcome record is rewritten to keep them

Settled under the director's delegation: the regeneration step does not learn a transform only the two legacy cases need, since that would rewrite two written-once outcome records and let evidence move with tooling. Their 30 arms keep skipping by name on a fresh clone. They retire with `P4-SYSTEM.23` b, whose window re-declares the 42 credited cases anyway, so moving `matched_gpr_property.py`'s defaults off them costs no further credit; the skips then end at their root. `decision_legacy-cases-retire-with-the-next-recapture.md`; the obligation sits in `.23`'s leaf.

## SEMULITH-GU-0025 (leaf GEN-UNTRACK.4 slice e brief) — the shard freeze can rest on Git's blobs with its partition checker unchanged

Measured: the partition checker takes both manifests as file paths from its driver, which reads the tracked `SHARDS.sha256` and its committed copy. Design: one function derives a manifest from the shard files, or from a revision's tree; the driver passes both derivations, so a committed shard whose bytes moved still reads `MODIFIED ROW`, anchored on HEAD's immutable blobs. About ten of the driver's 45 arms judge the manifest's own form and are re-aimed or retired by name; the sharder and two archive readers derive instead of reading. Sub-slices e1 to e3.

## SEMULITH-AC-0103 (leaf ARTIFACT-CLEANUP.46) — the recurring cleanup removes 6 captured outputs; the day's build sessions are kept as unrecorded

Run at 24 h 21 min in a fresh work directory: the orphan act found no orphan directory; the strict selection approved 6 captured Cargo incremental outputs (15,781,926 B), which the guarded core removed under a fresh host census, residue 0, and kept 55 unrecorded candidates (368,749,891 B), 54 of them new since AC0102: the incremental sessions of the day's sixteen commit chains. The record is overwritten; `.47` is due 24 h on.

## SEMULITH-GU-0024 (leaf GEN-UNTRACK.4 slice d) — the knowledge map leaves tracking; the pre-commit hook regenerates it and stages nothing

`KNOWLEDGE_MAP.md` is untracked (−1; 1023 generated paths remain, 29 ledger rows). The pre-commit hook keeps regenerating it before the enforcer, so local readers and KNOWLEDGE-MAP see a current map, but no longer runs `git add` on it. Untracking changes none of the map's bytes. On a scratch clone with the slice applied, the map check refuses before `make generated`, naming it, and passes after, with the map equal to this host's.

