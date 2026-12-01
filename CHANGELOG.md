# CHANGELOG.md

## SEMULITH-GU-0039 (leaf GEN-UNTRACK.7, slice a brief) — the opcodes fetch from master fails 8 of its 23 pins; f5befa29 becomes the pin

Upstream changed eight pinned files on 2026-11-24 and 2026-11-25, so a fresh acquisition can no longer reproduce them. Six upstream commits hold all 23 byte for byte; `f5befa29`, the tip on the retrieval date, is the pin slice a1 fetches from.

## SEMULITH-GU-0038 (leaf GEN-UNTRACK.7, brief) — the ISA fragments and retained excerpts regenerate byte for byte, but their acquisitions must become immutable recipes first

The 10 fragments and 30 retained excerpts regenerate byte-identically under Python 3.11, 3.12 and 3.14 in under 2 s. Neither acquisition is yet something a fresh clone can rely on: the opcodes come from a moving `master` branch, two licence pages are in no ledger, and the excerpts read a page cache no tracked script writes. A new decision record says outputs of acquired inputs regenerate from a pinned, digest-checked acquisition that a fresh clone runs before `make sources`, as `make vendor` already does. Slice a makes the recipes immutable and complete while the outputs are still tracked.

## SEMULITH-GU-0037 (leaf GEN-UNTRACK.6 slice e2) — the board's eight generated files leave tracking, and a fresh clone builds, tests and passes the gate

`git rm --cached` takes the board's manifest, composed catalogues, hardware description, map and platform export out of the index; their bytes stay on disk, ignored, and the ledger loses eight rows (54 generated paths remain, in 8 rows). The xtask corpus tests now read the index plus the files `make sources` regenerates, so their corpus keeps all 714 files and the only documents of three schemas. Without those files, the tests fail by name, naming the step. The six doctrines that count from Git's index each drop by exactly the predicted files. A fresh clone of the staged tree fails the tests before the step; after it, the whole gate, 548 tests and the books pass.

## SEMULITH-GU-0036 (leaf GEN-UNTRACK.6 slice e1) — `make sources` writes each board's outputs, the platform export last, and the composer refuses a catalogue its schema refuses

`scripts/regenerate_sources.py` now runs in two stages. The first writes the crates' files and each board's seven artifacts, whole or not at all. The second writes each platform export, which reads the composed obligations the first installed. On the real tree a run writes nothing and keeps every modification time. In a scratch clone, missing and stale outputs come back byte-identical; a stale processor pin installs the first stage and names the missing export; a broken board definition installs nothing. `compose_units.compose_resolved` now holds each composed catalogue to its same-named schema. A broken part used to be generated silently; it is now refused by name, and BOARD-GEN's controls hold that refusal at every commit. The eight files are still tracked; e2 untracks them.

## SEMULITH-GU-0035 (leaf GEN-UNTRACK.6, brief) — the board and platform outputs stay where they are, ignored, and `make sources` regenerates them, platform last

The eight files come from two generators and regenerate byte-identically under Python 3.11, 3.12 and 3.14 in about 0.2 s. The platform export reads the board's composed obligations, so it runs after the board's seven are installed. A census of every index-scoped reader in the tools (58 lines, all classified) found nine that stop judging some of the eight once they leave tracking. Two losses are real: two composed catalogues lose their only schema check, and the xtask parity tests lose the only tracked document of three schemas. The plan closes both: the composer validates what it writes, and the tests count the regenerated outputs. The brief also owns a cosmetic defect in DOSSIER-SCHEMA's verdict line (`XTASK.25`) and notes for `.8` that untracking its files moves the processor digest the board pins.

## SEMULITH-GU-0034 (leaf GEN-UNTRACK.5 slice e2) — the nine generated sources leave tracking, and a fresh clone builds, tests and passes the gate

`git rm --cached` takes the six generated Rust modules and three data tables out of the index; their bytes stay on disk, ignored, and the ledger loses their nine rows (62 generated paths remain, in 16 rows). The gate reports judged a recorded run's `covers` rows only over tracked files, so untracking would have turned three green axes open; they now count the regenerated sources as held, and all five reports come out byte-identical. Every target that compiles or judges the crates now runs `make sources` first, and so does the commit chain's focused set, whose tests would otherwise compile a stale module that the book step regenerates before the drift checks could see it. On a fresh clone of the staged tree, a bare build stops at the build scripts naming the step; after `case_outcome.py --regenerate` and `make generated`, the nine come back byte-identical, the whole gate passes and 548 tests pass.

## SEMULITH-MCU-0003 (leaf MCU-DOCS.3) — every chip-documentation search starts at the chipdoc corpus's AGENTS.md

The director's instruction is now a decision record that every agent reads: for any CPU, DSP, MCU, board, GPU, NPU, ISA or SVD documentation, start at `$SEMULITH_CHIPDOC_ROOT/AGENTS.md`. The record gives the corpus's procedure (list the filter values first, so exit 2 means a bad filter and exit 1 an absence; `--retrieve`; prefer SVD data to PDFs; read the table of contents first; cite path, sha256 and pages; report an absence through the channel, never download) and cites the entry point rather than its changing counts. The request-channel card points to it. While here: the tree's root read `active` and named one of its children.

## SEMULITH-UT-0056 (leaf UPSTREAM-TRACK.5) — rustdoc's index growth is tracked as RUST-001, already fixed upstream, and the tracker takes a second vendor

Asked to report the rustdoc defect upstream, I first reproduced it on a standalone crate: re-documenting unchanged sources grows the search index on 1.95.0, 1.98.0, 1.99.1 and nightly 2026-09-12, and not on 1.90.0. Then I searched the tracker. It was already reported as rust-lang/rust#166236 and fixed by #166420 for 1.102.0, so I filed nothing. It is tracked as `RUST-001`, with its own reproduction, until our re-run at a pin carrying the fix. The tracker had a single-vendor assumption: the UPSTREAM-INDEX judge read only LinkedSpec's index, so a second vendor's issue was demanded there. It now judges each vendor's index against that vendor's own issues (three new arms, 24 pass), and the exposure command says "tracked since" instead of "reported".

## SEMULITH-GU-0033 (leaf GEN-UNTRACK.5 slice e1) — `make sources` writes the crates' generated files, and a build without them names it

`scripts/regenerate_sources.py` runs the eight generator invocations into scratch. It installs a file only when the file is missing or stale, and installs nothing unless every invocation succeeded, so a run that changes nothing leaves every modification time and cargo's cache alone. Each crate's build script refuses a missing generated file by naming the step; until now rustc suggested creating the file by hand. `rust.yml` and `portability.yml` run the step before compiling. It is a separate target for now: e2 untracks the nine files and makes `check`, `test`, the gate and `generated` run it first. This corrects the brief's count: eight invocations, not seven.

## SEMULITH-GU-0032 (leaf GEN-UNTRACK.5, brief) — the generated Rust modules stay where they are, ignored, and one step regenerates them

The nine tracked files (six Rust modules and three data tables) come from seven invocations of five Python generators. Written into scratch outputs, each is byte-identical to the tracked file under Python 3.14, 3.12 and 3.11; the seven take 1.17 s together. Thirteen files and nine evidence pins in three records name the paths, so a build script writing into `OUT_DIR` would move all of them, and a Rust port of the generators is too large for this leaf. Slice e1 adds the step to the two CI workflows that compile without one, and a build script that names the step when a file is missing; e2 untracks the nine. The closed checklists of .1 to .4 move to archive part 1.

## SEMULITH-XTASK-0107 (leaf XTASK.24) — API-DOCS refuses a failed build that names no denied lint, rather than listing a defect

Every failed `cargo doc` used to be announced as a link or HTML defect. An unusable target directory therefore read as one, with an empty listing, rc=1. A failure now counts as a defect only when its output names one of the lints the check denies, read from the same constant the build passes; any other failure is refused, rc=2, with cargo's last 12 lines (`Not a directory (os error 20)` for the reproduction). Two new self-test arms hold this, and the two noisy arms now judge the verdict as well: 18 pass; with every failure read as a defect, both new arms miss by name.

## SEMULITH-XTASK-0106 (leaf XTASK.23) — every documentation starts from an empty output, so no rustdoc reads a grown index

API-DOCS and `make book` run `cargo clean --doc` before `cargo doc`. In the chain's order, three times at cargo's default parallelism, the search index stays at 1,260 KiB and no rustdoc exceeds 188 MiB. Before the change it grew to 2,124 KiB over three chains with no Rust change, and a grown index had cost 7,158 MiB per rustdoc. A sixteenth self-test arm plants a file in the previous output and requires it gone; with the reset removed it misses by name. An output that cannot be removed is refused, rc=2. The controls exposed XTASK.24, opened: a `cargo doc` failure the lints did not cause is reported as a link defect with an empty listing. Knowledge card: `a-reused-rustdoc-output-only-grows.md`.

## SEMULITH-XTASK-0105 (leaf XTASK.23, brief) — the rustdoc peak is the output's: every run merges an index that only grows

Measured with `/usr/bin/time -l` per rustdoc in disposable target directories: `xtask` documents in 0.85 s and 153 MiB into an empty output, and in 16.6 s and 7,158 MiB peak footprint into a copy of the real one, whose shared `search.index` had grown to 104 MB in 746 files; the whole workspace into an empty output takes 5 s, each rustdoc under 190 MiB. Every re-documentation leaves the replaced data behind (1,260 to 1,880 KiB over four), and the flags differ between API-DOCS and `make book`, so each chain re-documents twice even without a Rust change. The footprint exceeds RSS, refuting the earlier shared-pages caveat. The fix, next, starts each documentation from an empty output (`cargo clean --doc`). The real output was reset once by hand; two finished checklists moved to archive part 13.

## SEMULITH-AC-0104 (leaf ARTIFACT-CLEANUP.47) — the recurring cleanup, run late after a pause: 3 orphan sessions and 6 approved outputs removed

Run 5 d 18 h after the last, past its due time while the session was paused. The orphan act removed 3 incremental sessions under `target/debug/incremental` (120 files, 20,286,962 B), left by builds of RED measurements; the guarded core removed the 6 approved outputs (15,781,928 B); residue 0 for both. 43 unrecorded candidates (351,125,414 B) are kept, 42 of them new since AC0103, under the same roots the commit chains leave. The scratch repositories are the same 4 keepers. `.48` is next, due 24 h after this run.

## SEMULITH-CR-0001 (leaf CAPTURE-REPLAY.1, opened) — captures that hosted CI can replay get their own tree

The structural remedy `decision_captured-evidence-stays-local.md` names: today a fresh clone, hosted CI included, verifies the outcome records and declarations, not the captures, which came from a macOS simulator and are not byte-reproducible. The tree is proposed, with a brief first: which bytes a verdict rests on, whether the reference's traces repeat across runs and platforms, whether a pinned build exists for the CI platform, and what a case costs to replay. It opens in its own unit because TASK-ACCEPTANCE judges every staged tree beside a code change.

## SEMULITH-GU-0031 (leaf GEN-UNTRACK.3 slice e2) — the 951 capture files leave tracking, and a fresh clone's gate passes

`git rm --cached` takes the captures out of the index; all 951 stay on disk, byte for byte by digest, as ignored storage. The ledger loses its three rows: 71 generated paths still tracked, in 25 rows. Git now tracks 89 files under `evidence/` (each case's declaration and outcome record, and the index), and the routes row bounds that part (95 files, 6 MiB), while the input probe keeps the local store's (1101 files, 660 MiB). On a fresh clone of the staged tree, after the regeneration step: the whole gate green, API-DOCS and PORT-WEB included (985 s), and `cargo test --all` 548 passed. The README's claim scope now says where the profile was verified. `GEN-UNTRACK.3` closes; captures CI can replay get their own tree next.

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

## SEMULITH-XTASK-0102 (leaf XTASK.21) — a probe whose engine build fails says how it failed

`probe_csr_author_engine.py` printed only the build's stderr when `cargo build` failed, so a build killed by a signal refused PROFILE-CONSISTENCY's self-test with an empty reason (the first chain of `SEMULITH-GU-0023`; both arms passed on rerun). The refusal now names the signal, the exit code, or the absent binary, before any stderr; three controls drive each shape through the real `main()`, and the gate's pins hold. Maintenance: it counts as neither a feature nor an XTASK turn.

## SEMULITH-GU-0023 (leaf GEN-UNTRACK.4 slice c) — the five gate reports leave tracking, and the cross-architecture report attributes the declared reports

The four profile gate reports and BREADTH are untracked (−5; 1024 generated paths remain, 30 ledger rows). Measured first: untracked, BREADTH would have claimed that neither RISC-V unit has a gate report, since its axis 3 read reports from the tracked files only; it now reads the reports the generation step declares too. The runtime-root probe copies the new import. Here and on a scratch clone with the slice applied, all five regenerate byte-identical to the tracked versions.

## SEMULITH-GU-0022 (leaf GEN-UNTRACK.4 slice b) — the book index and the 25 materials pages leave tracking; CI writes them before the gate

The 26 generated pages are untracked (their working copies stay, ignored) and their two ledger rows go: 1029 generated paths remain tracked, owned by 32 rows. The doctrines workflow runs `case_outcome.py --regenerate` and `make generated` before `make gate`, since a fresh checkout holds none of them. On a scratch clone with the slice applied, the two steps restore all 26 pages, `git status` stays empty, every check's generator core agrees, and all seven books build.

## SEMULITH-GU-0021 (leaf GEN-UNTRACK.4 slice a3) — the materials, index and knowledge-map checks name an absent page as absent, and name the generation step

`gen_model_book.py --check` reports absent fragments apart from stale ones, and MATERIALS-BILL files them as `ABSENT`, not `DRIFT`; `gen_book_index.py --check` reports an absent index as `ABSENT`, which BOOK-INDEX reads as a defect naming `make generated` (it would have read an unknown line as unjudgeable); KNOWLEDGE-MAP names the step. Each was exercised here with its page deleted, then restored by `make generated`. The 25 materials fragments re-pin the generator's digest. Slice a closes: on a host without the generated pages, every check now refuses by name.

## SEMULITH-GU-0020 (leaf GEN-UNTRACK.4 slice a2) — GATE-REPORT judges the reports the generation step declares, so an absent one refuses instead of passing as `ok (0 …)`

`xtask/src/check_gate_report.rs` reads the declared reports from `scripts/regenerate_pages.py --reports` (profile, gate, path) instead of the `G?-REPORT.md` files present: a declared report absent here refuses, naming `make generated`, and a present report nothing declares refuses, since a fresh clone would never have it. The self-test generates each declared report from its generator and gains two presence controls. On this host the check reads `ok (5 …)` as before; with one report deleted it now refuses `ABSENT`, where it would have read `ok (4 …)`.

## SEMULITH-GU-0019 (leaf GEN-UNTRACK.4 slice a1) — `make generated` writes every generated page, and the books refuse a missing page instead of rendering it empty

`scripts/regenerate_pages.py` (`make generated`, which `make book` now runs first) runs each generated page's own generator in the order the pages read one another: the book index, the six units' materials pages, the four profile gate reports, then the cross-architecture report that reads one of them, then the knowledge map. On this host it rewrites every tracked page byte for byte. The seven `book.toml` set `create-missing = false`. On a scratch clone with the pages deleted, the main book now refuses to build, and the step restores all 32 pages identical to HEAD. Found on the way: the index generator refused to write its own absent index, so a fresh clone could never generate it; fixed.

## SEMULITH-GU-0018 (leaf GEN-UNTRACK.4 brief) — untracking the generated book and report pages exposes two silent passes; one generation step, absence-aware checks, the shard freeze on Git

Measured on a scratch clone with the 33 generated pages untracked: four checks refuse loudly, the materials check calls absence drift, and two pass silently. GATE-REPORT reads `ok (0 generated report(s) …)`, and `mdbook build` writes an empty `index.md`, since no `book.toml` sets `create-missing`. Design: `make generated` before the book and the gate, `create-missing = false`, checks that judge declared pages and name the step, the hook stops staging the knowledge map, and SHARD-FREEZE re-anchors on each shard's Git blob so the manifest can leave tracking; sub-slices a to e.

## SEMULITH-GU-0017 (leaf GEN-UNTRACK.3 slice d) — the CLI tests write the guest they run from the image the verify crate embeds, so `cargo test` reads no capture

The two `semulith-cli` tests that ran the binary on `evidence/rv64gc-svade-v2/guest.elf` now write that guest themselves, from the `svade-forms` image `semulith_verify::guests_rv64gc` embeds (equal to the ELF's payload, 510 B at `0x80000000`), as an ELF the loader reads, under Cargo's integration-test scratch directory. A fresh clone runs `cargo test` without the regeneration step. Slices a to d of `GEN-UNTRACK.3` are done; e follows `.4`.

## SEMULITH-GU-0016 (leaf GEN-UNTRACK.3 slice c6) — the method probe counts its runtime by declaration, and slice c closes with all nine probes green on a fresh clone

`probe_div_method.py` counts its runtime population by each member present or listed by the case's outcome record, since the capture's outputs it never copies are absent on a fresh clone; its real-tree arm predicts the method review's `unavailable` reading, exit 2, at a case's absent measured record where the record lists it. On a scratch clone with the captures untracked: 24 tests, 0 failures, and every RED tuple at its count, where it stopped in `setUpClass`; on this host its line and seams are unchanged. On that clone the nine probes the c brief measured now all exit 0, each naming its skips.

## SEMULITH-GU-0015 (leaf GEN-UNTRACK.3 slice c5) — the command probe builds the legacy configuration in scratch, checked against its pin, so its controls run on a fresh clone

`probe_div_command.py` copies the tools' default case, a legacy case whose `reference-config.json` no step rebuilds. Where that file is absent, the copy builds it from tracked sources (today's render without the key P4-SYSTEM.20 slice d added) and uses it only when it equals the case's pin; any other absence refuses by name. The transform moves to `prepare_div_inputs.py`, its one owner. The two arms whose subject is that case's own retained declarations and receipt skip by name. On a scratch clone with the captures untracked: 20 tests, 0 failures, 2 skipped, every RED tuple at its count, where it read 20 errors; on this host both probes' lines and seams are unchanged.

## SEMULITH-GU-0014 (leaf GEN-UNTRACK.3 slice c4) — the capture-inputs probe skips the two legacy classes by name and judges every other case on a fresh clone

`probe_div_capture_inputs.py`: a case class whose prepared input is absent here and recorded as not rebuildable offline (the two legacy cases' `reference-config.json`) skips every arm by name; an absent offline input, or one no record lists, refuses naming the step. The arms that copy every case copy the inputs present; the family-refusal arm moves to two regenerable cases, gains a control and names each refusal's own exception and reason; the census asserts every declared slot present or vouched absent. On a scratch clone with the captures untracked: 80 tests, 0 failures, 30 skipped, where it read 1 failure and 39 errors; on this host its line and seam are unchanged. Found on the way: the missing-case variant always refused through `FileNotFoundError`, which the old assertion accepted along with any other refusal.

## SEMULITH-GU-0013 (leaf GEN-UNTRACK.3 slice c3) — the dossier probe's mirror builds its own capture, so the qualification controls run where no capture exists

`probe_dossier_qualification.py`'s mirror no longer copies the legacy case's captured files: it builds a complete synthetic capture from tracked sources (the case's declaration, the frozen record's binding) and re-pins the frozen record `CR-GC-M-1`'s pins to it, as it re-pinned the policy pin since a49-1; the fixture file is untouched. Its real-tree arm skips, by name, a measured record absent here that its outcome record lists. On a scratch clone with the captures untracked: 6 tests, 0 failures, 44 skipped, and its three seams RED, where it read 6 errors; on this host its line and seams are unchanged. Recorded as an addendum to `decision_captured-evidence-stays-local.md`.

## SEMULITH-GU-0012 (leaf GEN-UNTRACK.3 slice c2b) — the status tool reads a captured case with no receipt here as `unavailable`, bound by what it declares, never `declared`

`requirement_status.py` reads a case whose receipt is absent here and whose outcome record lists it as captured: `unavailable`, bound by its planned record or, where that is absent too, by its declaration (`case.sexp`, whose binding equals the planned record's for all 44 cases), and counted as captured with no receipt here. On a scratch clone with the captures untracked the status line reads `44 case(s), 42 credited, 0 declared, 44 captured with no receipt here`, where it read `42 case(s) … 42 declared`, and the two legacy cases stay named. Its probe's real-tree arm predicts from presence; two tests and two RED seams, the gate's GREEN pin at 29 tests. This host's line is unchanged.

## SEMULITH-GU-0011 (leaf GEN-UNTRACK.3 slice c2a) — the policy and case-declaration probes predict an absent capture from its outcome record

`probe_div_policy.py`'s real-tree arm predicts a case whose results are absent here from its tracked outcome record: `unavailable`, with the five legs that read the capture unavailable, and `risk-method` too where the case declares a second method and an adversarial case, the record's words quoted and its credit unavailable here; never `satisfied`. `probe_matched_gpr_case.py` skips a legacy planned record absent here, naming it, and fails an absent one that regenerates offline. On a scratch clone with the captures untracked both probes read 0 failures (they read 43 and 1); on this host their lines and 62 RED tuples are unchanged. Found on the way: on that clone `requirement_status.py` reads 42 captured cases as `declared` and drops the two legacy cases unnamed; c2b owns it.

## SEMULITH-GU-0010 (leaf GEN-UNTRACK.3 slice c1) — the configuration-effect probe renders its stand-in trace from the prepared expectation, and names each absent effect it skips

`probe_config_effect.py`'s stand-in reference writes a trace rendered from the case's prepared baseline expectation, never a captured trace; its retained-effects arm skips an effect whose bytes are absent here and vouched for by an outcome record, naming each file, fails one no record lists, and counts the skips in its summary line. On a scratch clone with the captures untracked it reads 14 tests, 0 failures, 12 skipped (absent here), where it read 7 failures and 1 error; on this host its GREEN line and 12 RED tuples are unchanged. Found on the way: the oversized-trace arm wrote a 906 MB file each run; it now stops just past the 4 MiB bound (peak 939 MB to 37 MB).

## SEMULITH-GU-0009 (leaf GEN-UNTRACK.3 slice c brief) — on a fresh clone eight of the nine evidence probes fail, for four reasons; each arm will build its inputs or name its skip

Measured on a scratch clone with the captures untracked and regenerated: a stand-in that replays a captured trace, real-tree predictions of `satisfied`, the two legacy cases' unreproducible files used as subjects, and runtimes that copy and count a case's files. Design: build from tracked sources, skip by name where captured or legacy bytes are absent (this host's summary lines unchanged), predict `unavailable` from presence, and move a probe off a legacy case it uses only as a subject; six sub-slices.

## SEMULITH-GU-0008 (leaf GEN-UNTRACK.3 slice b3) — the GS report and the model book read a credit whose capture is absent here as credited, and say so

`gate_report.py` counts a case whose credit is `unavailable` with its sources checked as G-TRACE evidence, labelled `(unavailable here: its outcome record vouches)`; `gen_model_book.py` reads it `credited, … (unavailable here)` and takes a case with an outcome record as captured. On a scratch clone without the captures the GS verdict now reads this host's (3 open axes, G-TRACE green) and the cases page no longer reads every case `declared`; on this host both outputs are unchanged, and the 25 materials fragments re-pin the generator's digest.

## SEMULITH-GU-0007 (leaf GEN-UNTRACK.3 slice b2) — the policy review reads a vouched absent capture as `unavailable`, and never hides a failure behind it

`review_div_policy.py` reads a case whose receipt and measured record are absent, listed by its outcome record and where the finite method stopped, as `unavailable`: each leg that needs the capture quotes the record, the others are measured on the files present, a failing present part stays `pending`, and an absent offline file refuses naming `--regenerate`. On a scratch clone with the captures untracked, PROFILE-CONSISTENCY's `--every-retained` run reads 42 `unavailable`, 0 findings, rc=0; this host reads as before. The method review names a missing prepared input's path. Found on the way: two policy seams read RED through an assert, not their test (`XTASK.20` owns the 12 other probes).

## SEMULITH-GU-0006 (leaf GEN-UNTRACK.3 slice b1) — one step rebuilds what tracked sources can, and an absent capture reads `unavailable`, never `lapsed`

`case_outcome.py --regenerate` rebuilds each absent offline file through its own tool and writes it only when it equals its record. A case credit whose results are absent and vouched for by its outcome record reads `unavailable`, and credits a requirement only when its declarations were checked here; otherwise it is a finding naming the step. A simulated fresh clone: 42 drift before the step, none after; this host is unchanged.

## SEMULITH-GU-0005 (leaf GEN-UNTRACK.3 slice b brief) — on a fresh clone 42 credits lapse; an `unavailable` credit will credit only with its sources checked

Measured on a scratch clone with the captures untracked: 42 of 46 credits lapse, 42 statuses drift, the policy and method reviews exit 2, the model book and the GS report drift. Regenerating the offline cases' inputs and declarations leaves each credit missing only its results. Design: `case_outcome.py --regenerate`, a third credit disposition `unavailable`, which credits a requirement only when its declarations were checked here; sub-slices b1 to b3.

## SEMULITH-GU-0004 (leaf GEN-UNTRACK.3 slice a) — each captured case keeps a tracked outcome record, and a recorded case is never captured again

`schema/case-outcome.sexp` and `scripts/case_outcome.py`: 44 records hold each run's verdict, the re-derived effect and walk outcomes, and every one of 951 files' size, digest and measured replay (300 offline, 615 reference-binary, 36 unavailable); `--check` re-derives them at every commit through PROFILE-CONSISTENCY, and absence reads `unavailable`. The four capture tools refuse a recorded case; the input census declares the 23rd slot, so the family cap now holds 47 cases until slice e.

## SEMULITH-GU-0003 (leaf GEN-UNTRACK.3 brief) — captured evidence stays local; the record holds a concise outcome per case

Read-only census: 951 capture files, read at every commit by PROFILE-CONSISTENCY (three tools, nine probes), GATE-REPORT and MATERIALS-BILL, and by two CLI tests; the 42 case credits pin results that only a pinned macOS Sail binary produced and that do not regenerate byte for byte. Design: bytes stay in place, ignored; a tracked `outcome.sexp` per case; absent reads `unavailable`; slices a to e, `.4` before e.

## SEMULITH-GU-0002 (leaf GEN-UNTRACK.2) — `GENERATED-UNTRACKED`: a forced addition of a generated path is refused by name, at commit and in CI

The 44th project doctrine judges the index against the repository's own ignore rules: every tracked generated path falls under a repair-ledger row whose count is exactly what git decides, and the ledger never grows across its history; fourteen self-test arms; fired RED on a copy of the real index.

## SEMULITH-GU-0001 (leaf GEN-UNTRACK.1) — generated artifacts leave Git: the rule adopted, 1,055 tracked outputs declared and owned

The director's rule of 2026-11-18 adopted in `CLAUDE.md`, `COMMIT.md`, a decision and a book page; census 1,188 generated of 3,312 tracked files; 34 ignore rules declare 1,055 of them, each rule a row of the shrink-only `doctrine/generated_repair_ledger.tsv` owned by `.3` to `.8`.

## SEMULITH-AC-0102 (leaf ARTIFACT-CLEANUP.45) — the recurring cleanup

At 7 d 13 h, on a clean tree with `handoff: OK`: the orphan act removed 5 incremental directories (387,729,055 B), the guarded core the 6 approved files (15,781,925 B), residue 0; 13 unrecorded kept; scratch repositories the 4 known keepers; `.46` opened.

## SEMULITH-P4-0436 (leaf P4-SYSTEM.23 slice a) — the report holds the CSR set open, and growing it lapses 42 of the 46 credits

The manifest opens G-OBLIGATIONS, owned by `.23`, so CPU-SYSTEM reads 3 of 10 axes open; `.22`'s stale G-REGRESSION statement says what the record lacks. Measured: OB-CSR-SET is pinned in frozen contract v0 (the set needs a contract v5), every credited case pins `state.sexp`, and a dry run changing it lapses 42 of 46 credits, so `.23` is a re-capture window like version 1's.

## SEMULITH-P4-0435 (leaf P4-SYSTEM.22 slice f2) — the runner compares every trap, absorbed ones included, with Sail's

Each ACT4 experiment compares semulith's stores to the framework's `rvtest_trap_count` with Sail's, so a trap the M handler absorbs outside the signature still has to agree; under the f brief's candidate config `I-add-00` now fails by name (35 stores against 34, the `senvcfg` trap), and under the tracked config one file of each of the 11 suites agrees; the closed `.22` c to e records moved to archive part 43.

## SEMULITH-P4-0434 (leaf P4-SYSTEM.22 slice f1) — the runner and the report read privileged files, and the runner runs only the files that apply

A file's suite is its stem up to the first `-` or `_`; privileged suites live under `tests/priv/`, `${XLEN}` in MARCH resolves to the unit's XLEN, and `--all`/`--record` take each suite's applicable files from the slice-b judge (`--list` prints them): the 11 unprivileged suites list their old globs, the privileged ones the judge's 55, all of which build; `gate_report.py` reads a privileged row's suite by the same rule.

## SEMULITH-P4-0433 (leaf P4-SYSTEM.22 f brief) — the privileged boot passes three-way and hides a trap, and the CSR set is below its pinned minimum

A candidate privileged config passes three files three-way, but the engine traps the boot's `senvcfg` write where Sail does not, and the framework absorbs that outside the signature. Measuring each access found five required registers and `menvcfg.FIOM` missing from `D-CSR-SET`; new leaf `.23` owns the fix (`decision_the-csr-set-meets-its-pinned-minimum.md`), a fall-through artifact in the 2026-11-14 record is corrected, f splits into f1 to f4, and the closed `.22` records moved to archive part 42.

## SEMULITH-XTASK-0101 (leaf XTASK.13 slice n) — the capture-retention probe builds its runtime from a frozen copy

`probe_div_capture_retention.py` read 50 live files into its controls' runtimes; that data is now a frozen copy (515,872 B from 40518d3b, each file named `.frozen` so no tree-wide scanner judges it) beside the live tool, live reads 50 → 25, the rest traced to `probe_div_command.py`'s helper, the next slice.

## SEMULITH-P4-0432 (leaf P4-SYSTEM.22 slice e) — Zicntr runs three-way and agrees, under its own reference configuration

Neither reference implemented Zicntr as invoked (Sail trap loop at the first `cycle` read, spike faulting); the Zicntr suite now carries its own reference configuration, the counters case's Sail overlay (its pinned config, byte for byte) and spike `rv64gc_zicntr`, and both files pass three-way; every other suite unchanged; a workload-runner regression caught and fixed before commit.

## SEMULITH-P4-0431 (leaf P4-SYSTEM.22 slice d) — Zicsr runs three-way and agrees, on fflags

The runner's `SUITES` gains Zicsr; all 6 files pass on sail, spike and semulith with every signature agreeing, on `fflags`, the test CSR the framework picks under `F_SUPPORTED` (223 `fsflags`, 111 `frflags` in one ELF).

## SEMULITH-P4-0430 (leaf P4-SYSTEM.22 slice c) — Zcd and Zifencei run three-way and agree, with no macro of their own

The runner's `SUITES` gains Zcd (at `TEST_FLEN` 64) and Zifencei; all 5 files pass on sail, spike and semulith with every signature agreeing, under the unchanged M-mode config; the closed `.21` and `.20` h records moved to archive part 41.

## SEMULITH-P4-0429 (leaf P4-SYSTEM.22 slice b) — by header, 386 of the 530 arch-test files apply to rv64gc, 55 of them privileged

`scripts/probe_act4_applicability.py` judges each test file's own test-config header against the unit's tracked facts (profile, satp's MODE set, the reference override), refusing any name, param or line it cannot judge; rv64gc 386 of 530, rv64i 51, both rows' declarations confirmed; `--self-test` 22 arms, three mutants caught; toolbox rows for it and `fetch_act4.sh`.

## SEMULITH-LC-0058 (leaf LIVE-CONTAINMENT.5) — toolbox rows state the question and the invocation, and no count

Every row of `docs/toolbox/` lost the counts its tool prints and its port history (81,628 → 79,605 B); the family's bounds were re-derived from the measured rows (aggregate ceiling 80 → 128 KiB, health 40 → 96 KiB, per-part 16 KiB kept), with ten extra p90 rows passing under the new bounds and refused under the old.

## SEMULITH-AC-0101 (leaf ARTIFACT-CLEANUP.44) — the recurring cleanup

At 24 h, on a clean tree with `handoff: OK`: the orphan act removed 68 incremental directories (1,244,604,284 B), the guarded core the 6 approved files (15,781,929 B), residue 0; 43 unrecorded kept; scratch repositories the 4 known keepers; `.45` opened.

## SEMULITH-P4-0428 (leaf P4-SYSTEM.22 slice a) — the ACT4 clone holds exactly its declared suites, each counted, and nothing can push from it

`fetch_act4.sh` declares 26 suites with their counts at the pin (adding Zcd, Zicsr, Zicntr, Zifencei, MisalignD, MisalignF and the 11 privileged directories, and the two Misalign directories the clone held undeclared), refuses any other sparse path, and guards push with an unresolvable push URL and `pushInsteadOf` on every network prefix, proved offline on each run; `--self-test` 14 arms, three mutants caught.

## SEMULITH-P4-0427 (leaf P4-SYSTEM.22 brief) — 57 of the 179 privileged files can apply, and the privileged config boots every test in U-mode

Read-only, before the fetch: 122 of the 179 privileged arch-test files test Sv32, Sv48 or Sv57, which the profile does not have; each file's header is its contract; declaring S and U moves every test to U-mode, so the version-2 record re-runs every suite under one config; slices a to h planned.

## SEMULITH-P4-0426 (leaf P4-SYSTEM.22, decision) — a dependency clone the project's own script creates is project data

The ACT4 sparse clone under `target/refs` is a cache this project created, so its own fetch script may extend it, only at the pin, never pushing, never committing; `.22`'s fetch slice makes the no-push bound mechanical.

## SEMULITH-P4-0425 (leaf P4-SYSTEM.22, open question) — extending the ACT4 clone is the director's call

Running the four missing arch-test suites means extending the project's sparse clone under `target/refs/`, itself a git repository; the question is recorded on `.22`, and its brief measures read-only until it is ruled.

## SEMULITH-XTASK-0100 (leaf XTASK.13 slice m) — the policy review's blocked finding names the method's reason

A blocked policy measurement now carries the finite method's own reason, so PROFILE-CONSISTENCY's failure names the input whose pin refuses in one command; the probe gains a seam that restores the old line, and the driver runs it.

## SEMULITH-P4-0424 (leaf P4-SYSTEM.21 slice b) — an ACT4 row states the suites it requires, and the report holds the record to them

A gate manifest's external row now lists the campaign suites its unit requires and each exclusion with its reason, and a recorded campaign missing a required suite is no evidence. rv64gc's row requires eleven suites, so it reads that the record holds no Zcd until version 2 runs the four; rv64i's requires I, and the netboard's pin follows its dossier.

## SEMULITH-P4-0423 (leaf P4-SYSTEM.21 slice a) — an owned open item opens its axis, and the report reads version 2's window

The CPU-SYSTEM report no longer reads an axis green beside the manifest's own open item on it. The manifest opens G-REGRESSION, for the 13 unrun arch-test files, and G-RELEASE, for version 2's decision, both owned by `.22`; the report reads `incomplete`, 2 of 10 open, and version 1 stays accepted at `88a438c7`, qualified.

## SEMULITH-P4-0422 (leaf P4-SYSTEM.21 brief) — thirteen arch-test files the profile decodes are not run, and the report cannot see it

The pinned arch-test commit holds Zcd, Zicsr, Zicntr and Zifencei suites, 13 files the profile decodes, which the campaign never ran; the report judges G-REGRESSION by kinds, and an owned open item does not open its axis. Version 1's acceptance does not stand on these facts: the next slice reopens the gate for version 2, and `.22` runs the suites.

## SEMULITH-P4-0421 (leaf P4-SYSTEM.20 slice h) — rv64gc-lab-v0 version 1 is accepted, and CPU-SYSTEM reads passed again

Version 1's release decision pins the dossier's digest, and the report verifies it: 10 of 10 axes. The limits now name device regions held by a fixture and the missing interrupt sources; version 0's decision stays the record of version 0 at 194437d6, and the board's re-base onto the accepted processor is unblocked.

## SEMULITH-P4-0420 (leaf P4-SYSTEM.21 opened) — an ACT4 record is held to its own counts, not to the suites its unit requires

The slice g brief showed that a well-formed external-suite record covering one suite of seven passes every check while the gate's statement claims all seven. The re-run instruction no longer leads there, but nothing yet holds a record to the suites its unit requires; the leaf owns that, after the release decision.

## SEMULITH-P5-0021 (leaf P5-BOARD.14) — the platform generator takes a relative board directory

Run by hand with a relative board directory, the platform generator crashed with a traceback while checking the processor pin. It now resolves its directories first, as the board generator does; the relative and absolute runs write the same manifest, and the tracked one was regenerated because it names its generator's digest.

## SEMULITH-P4-0419 (leaf P4-SYSTEM.20 slice g2) — both units' recorded runs held to the version-1 engine; only the release decision stays open

The external suites, the workloads, the local portability legs and the hosted run were measured again on the version-1 engine for both units, and every one gave the result it gave before. Their evidence rows now name the new engine, so the system gate holds a single open axis: version 1's release decision, the next slice. The unit books say what the new runs showed.

## SEMULITH-P4-0418 (leaf P4-SYSTEM.20 slice g1) — the ACT4 record's re-run line runs what it holds, and the report reads an empty composition

Following the external-suite record's own re-run instruction would have measured one suite of seven for the larger unit; the record now writes the full command. The gate report tool crashed on the scalar unit's empty extension list, which its schema allows, and now reads it as none. Both fixes come with controls that fail on the old behaviour, and every tracked report is unchanged.

## SEMULITH-P4-0417 (leaf P4-SYSTEM.20, slice g brief) — the recorded runs re-measured on a clone: nothing moved but the engine's digest

Every lapsed record of both units was measured again on a throwaway copy: the external suites, the workloads, the local portability legs and the hosted run of the director's push all give the same results as before, and with the new engine's digest in their rows only the release decision stays open. Two tools need fixing first: the suite campaign's own re-run line leaves out the suites, and the report tool crashes on a gate a unit does not carry.

## SEMULITH-XTASK-0099 (leaf XTASK.19 closed) — hosted CI green again, on the pinned Rust

After the director's one push, all three hosted workflows passed on the pushed commit: the Rust checks, the doctrine gate, and the portability matrix with both native hosts agreeing and Miri. The runners built with exactly the Rust release this host uses. The leaf is closed; later pushes wait for the regular cadence.

## SEMULITH-AC-0100 (leaf ARTIFACT-CLEANUP.42) — the recurring cleanup, and this session's own scratch removed

The daily cleanup ran through the supported acts: three orphan cache directories and six captured cache files went, nothing else. The cache population it leaves alone grew with the day's rebuilds, measured and explained, and two pieces of this session's own scratch, a throwaway crate's build and thirty small fixture repositories, were removed by hand. The next cleanup is due a day from now.

## SEMULITH-XTASK-0098 (leaf XTASK.19 slice b) — the Rust toolchain is pinned to 1.95.0, locally and in every workflow

Hosted CI no longer installs whatever Rust released that day: the toolchain file and all three workflows name 1.95.0, the exact build every local check already used, and a new check, `TOOLCHAIN-PIN`, refuses a commit that floats again or lets a workflow name another release. Moving to a newer Rust is now a unit of its own. The push that turns hosted CI green is next.

## SEMULITH-LC-0057 (leaf LIVE-CONTAINMENT.6) — the decisions index continues in parts, and every record is listed exactly once

The decisions index had 23 bytes left, so the next record could not be listed. It now continues in parts under `docs/decisions/index/`, which `INDEX.md` names; the second part holds the later half of the rows and every new one, with room for about seventy. The memory check reads every part and now also fails a record listed twice or a part nobody is sent to. The changelog was sharded to make room for this entry.

## SEMULITH-XTASK-0097 (leaf XTASK.19 slice a2) — the CLI's tests run the binary Cargo names for them

The hosted portability run failed too: Rust 1.100.0's cargo moved test executables, and ten CLI tests looked for the binary two directories above their own. They now run the path Cargo gives them, so all 539 tests pass on 1.100.0, as before on this host's 1.95.0. Closed checklists moved to an archive part to make room.

## SEMULITH-XTASK-0096 (leaf XTASK.19 slice a) — the four loops Rust 1.100.0's clippy flags iterate their arrays

The DSP crate's three register loops and one test loop now iterate what they index, so the newest clippy passes over the whole workspace, and the same check on the old files still fails with exactly the four errors. Nothing moved: this host's tests pass and the DSP runner prints byte-identical dumps on all six guests. Pinning the toolchain is the next slice.

## SEMULITH-XTASK-0095 (leaf XTASK.19) — the director's grant of the one push that turns hosted CI green, recorded

The director granted one push, after the toolchain fix lands, to turn hosted CI green, and cautioned that exceptional pushes must stay truly exceptional and never stand in for the 300-commit cadence. Both are recorded in the leaf in their words, so the push carries exactly that reason and nothing else.

## SEMULITH-XTASK-0094 (leaf XTASK.19 opened) — the toolchain floats, so a Rust release turned hosted CI red

The approved push went out, and the hosted Rust check failed though the full local suite had passed twice: every workflow installs that day's stable Rust, and 1.100.0, released five days ago, flags four loops in the DSP crate that this host's 1.95.0 accepts. Reproduced exactly here, on an on-volume toolchain. The leaf fixes the loops and pins one toolchain for local and hosted builds; the push that turns CI green is the director's.

## SEMULITH-XTASK-0093 (leaf XTASK.13 slice l) — the retained Sail identity probe judges a frozen copy

The probe that checks the published Sail descriptor now reads a frozen copy of the descriptor, its parent dossier and their schema, so damage to a live file no longer breaks the probe; the live files stay held by the real check, where the method review refuses a damaged descriptor and the policy review fails on every case. Measuring that showed the policy line does not say which file, which the next slice fixes.

## SEMULITH-P4-0416 (leaf P4-SYSTEM.20 slice f3) — the 42 credits re-issued, and the last two predecessors leave

Version 1's 42 case-backed credits are back, each against its case captured again under a new id, so every requirement but the two not applicable reads implemented and the live report leaves only the recorded runs and version 1's own decision open. The last two predecessors left the tree, listed. The book's examples were run again on the new cases, and two counts it had stated wrong since version 0 now read what the tools print.

## SEMULITH-P4-0415 (leaf P4-SYSTEM.20 slice f2) — the 42 captured exactly once each, and no behaviour moved

Each of the 42 re-declared cases was captured once through the capture guard: every trace, output, guest and expectation is byte-identical to its predecessor's, and so are the twelve configuration effects and the page-table comparison measured again under the new names. Nothing is credited yet; the next unit re-issues the credits. The task file's closed records for slices a to d moved to an archive part.

## SEMULITH-P4-0414 (leaf P4-SYSTEM.20 slice f1) — the 42 declared under new ids, and 40 predecessors leave in the same commit

The 42 cases version 1's window lapsed are declared again under new ids and contract version 4, and 40 of their predecessors leave the tree in the same commit, each listed on the retired-cases page and read back from history on every run. Two stay until their successors are captured, because a tool reads what they captured. A rehearsal captured all 42 with every trace, output, guest and expectation byte-identical to its predecessor's. The walk tool now says why a process failed, and four book pages that showed version 0's numbers as current say so.

## SEMULITH-P4-0413 (leaf P4-SYSTEM.20, slice f brief) — one batch, and each predecessor leaves in the unit that declares its successor

Rehearsed on two throwaway clones: the 42 cases re-declared under new ids and contract version 4, each captured once, and every trace, output, guest and expectation byte-identical to its predecessor's; with the credits re-issued, the report leaves only slices g and h open. Keeping the old cases until the new credits are current would hold 86 cases and break two bounds; retiring each in the commit that declares its successor holds 45. Slice f runs as three units.

## SEMULITH-P4-0412 (leaf P4-SYSTEM.20 slice e) — the atomic read crosses as its own kind, and contract version 4 admits device regions

LR and the AMOs now read through a boundary request of their own, answered exactly as a load is, so every guest observes what it did before. Contract version 4 lets a board declare device regions: a region answers loads and stores of its declared widths and refuses atomic reads, SC's permission check, fetches and page-table walks without side effect, and a new CPU guarantee says the hart reads at most once per explicit read. A census over every step of the 210 guests realizes it, and a device fixture shows each refusal becoming the right access fault.

## SEMULITH-P4-0411 (leaf P4-SYSTEM.20 slice e brief, correction) — AtomicLoad and contract version 4 land as one unit

The event-delivery rule lists the boundary's request kinds and the atomics checks assert load sequences, so the new kind could not enter without contract version 4 in the same commit; the brief's two-step split was withdrawn before the work began.

## SEMULITH-P4-0410 (leaf P4-SYSTEM.20, slice e brief) — the hart reads once, and an atomic read needs its own boundary kind

Measured over every step of the 210 guests: the hart issues a data read only for an explicit read instruction, at most once, and never for SC. But LR and AMOs read with an ordinary load request, so a device could not refuse an atomic access before its side-effecting read. The boundary gains an atomic read kind (e1), and contract version 4 admits device regions with the read-once guarantee (e2).

## SEMULITH-P4-0409 (leaf P4-SYSTEM.20 slice d) — the profile override selects the misaligned AMO for every case

The profile judges a misaligned AMO before translation, under the access fault; two cases selected that in overlays of their own, and every other case ran on the reference's default. The override now selects it, the two overlays are gone, and over the 44 cases the two configurations are byte-identical while the other 42 change by that one setting. No credit lapses; ten retained configuration effects that compared against the old override are now predicted stale until their cases are captured again.

## SEMULITH-XTASK-0092 (leaf XTASK.13 slice k) — the experiment-graph probe judges a frozen copy, not the live dossier

The first of PROFILE-CONSISTENCY's fragile probes: its three scope arms read a 8.4 KB frozen subset of the rv64gc dossier instead of the live one, so a damaged dossier no longer breaks the doctrine's self-test. Measured in copies: before, a deleted or garbled dossier file failed the probe; after, it reads 74/0 in every state, with the same counts and mutations. The XTASK turn after five feature units.

## SEMULITH-P4-0408 (leaf P4-SYSTEM.20 slice c) — the state table's medeleg narrows to 0xb3ff, and the engine moves

`medeleg` keeps a delegation bit only for causes the hart can deliver, as every retained configuration already said; the engine's state and definition mirrors regenerate, its tests pass, and the author and the engine still agree on every CSR. The recorded test runs that cover the engine now cover another, in both units, so `G-REGRESSION` and `G-PORTABILITY` read open until slice g runs them again. The report's own self-test no longer depends on the real unit's runs being current.

## SEMULITH-P4-0407 (leaf P4-SYSTEM.20 slice b2) — the author derives the reserved trap for what the profile leaves out

A CSR the state table does not declare, and a SYSTEM word the encoding does not decode, are reserved, and the laboratory traps a reserved instruction; the author now derives that trap instead of refusing, while still refusing what the profile has and it cannot derive. The probe compares 146 such accesses on both producers, none differing, with a control that restores the refusal. No guest's observations moved.

## SEMULITH-P4-0406 (leaf P4-SYSTEM.20, slice b2 brief) — what the author derives outside the profile, and what it keeps refusing

Measured: for 12 CSRs outside the state table and 8 SYSTEM words outside the encoding, the engine and the reference both trap, and the author refused all 20. The chapter calls such an access reserved, and the laboratory's `D-RESERVED-DECODE` makes a reserved instruction trap; so the author will derive that trap, while still refusing what the profile has and it cannot derive.

## SEMULITH-P4-0405 (leaf P4-SYSTEM.20 slice b1) — the expectations author writes medeleg, mtvec and stvec by the state table, and a probe holds it to the engine

The author stored `medeleg` whole and took the trap-vector MODE from bit 0 of any value. It now writes the three by the state table's fields with the engine's own rule. A new probe writes every CSR the author handles with chosen patterns on both the author and the engine: 9 of 100 cases differed before, none after, and `PROFILE-CONSISTENCY` runs it with a control that restores the old rule. No guest's observations moved.

## SEMULITH-P4-0404 (leaf P4-SYSTEM.20 slice a2) — a board's processor version is held to the unit's identity

The processor pin is unit, version and dossier digest, and the platform generator checked the unit and the digest but never the version. It now holds the version to the unit's `identity.sexp` and refuses a unit with none; two RED arms prove both. The closed `.15` to `.19` records and rows moved verbatim to archive part 38, which takes the P4 tree from 128,577 to 96,808 B.

## SEMULITH-P4-0403 (leaf P4-SYSTEM.20 slice a) — the version label leaves the pinned file, and the 42 credits it lapses are retired

`identity.sexp` in every profile now holds the version and status, which no case pins; `profile.sexp` and its schema lose them, and the report reads the identity. rv64gc is version 1, in development. The 42 case credits the move lapsed are retired (recoverable at a88b01a0) and their requirements read `planned`, so `CPU-SYSTEM` reads `incomplete` with four owned open axes until slice f; version 0 stays verifiable at `194437d6`. The report's decision controls no longer depend on the real unit's credits.

## SEMULITH-P4-0402 (leaf P4-SYSTEM.20, slice a brief) — a lapsed credit is a gate finding, so the slice that lapses one retires it

Measured on a clone: one comment line in `profile.sexp` makes the requirement-status derivation refuse, 42 drift and 42 findings, on every commit. The window's slices a to f therefore retire what they lapse, as a49-1 did, and slice f re-issues the 46 credits that stand at `194437d6`. The release identity becomes `identity.sexp` in every profile, since three have no `gate.sexp`.

## SEMULITH-AC-0099 (leaf ARTIFACT-CLEANUP.43) — the cleanup tools' usage text, which the book shows, says what is true today

Four usage blocks the book includes said that work finished on 2026-10-20 was pending and copied self-test counts the driver no longer held (100 outcomes where it measures 168); the toolbox and the doctrine row had the same drift. They now state the present and name the driver for the counts. Measured: editing a pinned source leaves selection approving 0 until the next capture, then 6 again.

## SEMULITH-AC-0098 (leaf ARTIFACT-CLEANUP.38) — the cleanup tree's completed checklists retire into a third ledger generation

The live narrative stood at 14,616 B, 129 B under the point where ordinary growth stops. Generation 3 retains df8f4043's live tree whole and its exact 15,120 B suffix, the chain re-derives generation 2's descriptor, and the live narrative is 2,814 B. The probe's latest-predecessor leaf count is re-pinned from 23 to 42, as `.23` re-pinned it from 19.

## SEMULITH-AC-0097 (leaf ARTIFACT-CLEANUP.41) — the fourteenth recurring cleanup

At 93 h, on a clean tree: the orphan act removed 21 directories (496,149,522 B), then 67 candidates planned and 6 captured Cargo incremental outputs (15,766,338 B) removed, residue 0. The 4 scratch repositories under `target/` are all known keepers: no landed unit left a clone.

## SEMULITH-XTASK-0091 (leaf XTASK.18) — the chain accepts a colon after the work-unit number, and says what it wants

`cargo xtask commit-unit` refused `SEMULITH-LC-0056: …`, which the commit-msg hook accepts, and its refusal gave no reason. It now accepts a space or a colon after the number, and a refusal prints the shape it wants and the first line it got. The XTASK turn after five feature units.

## SEMULITH-P4-0401 (leaf P4-SYSTEM.20) — the next pinned window is version 1: what each item lapses, and the label that should not

Measured on a throwaway clone: the expectations author, the state table and `profile.sexp` each lapse 42 of 46 credits; the override and the contract lapse none; the state table also moves the engine. The version label sits in a file every case pins, so the window first moves it out. Eight slices; version 1's hosted run needs a push. A stale goal clause I had written is corrected.

## SEMULITH-P5-0020 (leaf P5-BOARD.13) — a board on the accepted processor needs a processor contract that admits devices

Measured before composing: `rv64gc-lab-v0`'s effective contract has 10 environment assumptions, and `OB-GC-ENV-DATA-ACCESS` admits only main memory, with no MMIO. No board with a device composes version 0. The call: the device-region supersession rides in the next pinned window (`P4-SYSTEM.20`), and the netboard re-bases onto that version rather than a second board. `.13` is blocked on it.

