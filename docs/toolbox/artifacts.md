# Artifact maintenance tools

Bounded cleanup planning and historical procedure review. Part of the routed
`docs/toolbox/` family; `TOOLBOX.md` is its index. All controls use newly owned
on-volume fixtures. Historical receipts retain their original scope.

| Tool | Question | Invocation |
| --- | --- | --- |
| `scripts/artifact_task_history.py` · `scripts/artifact_task_history_preservation.py` · `scripts/probe_artifact_task_history.py` | are the cleanup predecessor/ledger directly readable, exact and safely published? | `python3 scripts/artifact_task_history.py [--read ledger \| --read predecessor] [--generation N]`; publishing accepts one generation per owned rollover and preserves both views and live history; tests normal/O in TASK-HISTORY; `python3 scripts/probe_artifact_task_history.py --list-mutations` lists the omission controls; see `docs/artifact-cleanup-history/README.md` |
| `scripts/artifact_cleanup.py` | cache cohort? | `--help`; book task-trees |
| `scripts/probe_legacy_artifact_cleanup.py` | do the original helper bytes and observed debug/release behavior survive? | `python3 -B scripts/probe_legacy_artifact_cleanup.py`; tests normal/O; the source-pin omission loses an assertion. Reader limited to 8 KiB, no symlink/foreign-volume/nested-Git walk; only fresh owned fixture caches removed. Passive fixture SHA authenticated before replay. |
| `scripts/check_artifact_cleanup.sh` | do planning and historical-source controls still discriminate? | `bash scripts/check_artifact_cleanup.sh --self-test`: every cleanup probe suite, normal/O, held to its exact count, and every guard omission caught; the driver `xtask/src/check_artifact_cleanup.rs` owns the counts and prints the total. Default also requires tracked producers and passive fixture; no actual host census or project cleanup in CI. |
| `scripts/artifact_cleanup_journal.py` · `scripts/probe_artifact_cleanup_journal.py` | what observations survive an incomplete attempt? | `python3 -B scripts/artifact_cleanup_journal.py --workdir target/artifact-cleanup/NEW`; readonly inspection, no Git or cache unlink; tests normal/O plus individually failing omissions; a version-2 begin binds the selection digest and approved indices; see shared usage below. |
| `scripts/artifact_output_provenance.py` · `scripts/probe_artifact_output_provenance.py` | which recorded outputs still match their bound producers and supplied current facts? | `python3 -B scripts/probe_artifact_output_provenance.py`; tests normal/O plus individually failing omissions. Optional `--cargo-contract` reproduces the public dry-run container/input distinction without deletion. Versioned codec preserves v1 bytes; strict v2 matching binds runner/census sources. Census/observe/merge/publish record one bound build's new or changed-digest outputs and replace the ledger atomically under a non-blocking lock, previous ledger preserved on failure; matching tolerates ctime-only drift (rustc hard-link seeding) and nothing else. `--support-contract`/`--publication-contract` [`--revision REV`] report the interfaces and the current ledger. |
| `scripts/artifact_cargo.py` · `scripts/probe_artifact_cargo.py` | do the actual C producers bind public Cargo outputs and join their children? | `python3 -B scripts/probe_artifact_cargo.py`; normal/O with guard omissions; actual cold copied Cargo build publishes v2 records and preserves a seeded unchanged input. Exact old output roots, bounded pipes/deadline and post-build source/manifest checks; `capture` surrounds the build with the output census and publishes through the recorder; a failed build records nothing and only retires rows whose files it removed; `run` stays bare. |
| `scripts/artifact_cleanup_selection.py` · `scripts/probe_artifact_cleanup_selection.py` | which planned candidates does the published ledger actually own? | `python3 -B scripts/artifact_cleanup_selection.py --select \| --inspect --workdir target/artifact-cleanup/NEW`; tests normal/O and guard omissions per mode. Re-censuses the plan, intersects its candidates with strict captured authority and exclusively publishes `selection.json` beside the plan; cache-named inputs stay unrecorded. Grants no deletion by itself. |
| `scripts/artifact_cleanup_guarded.py` · `scripts/probe_artifact_cleanup_guarded.py` | can the approved files be unlinked exactly, with a durable intent and a verified after-state? | `python3 -B scripts/artifact_cleanup_guarded.py --dry-run --workdir target/artifact-cleanup/NEW`; tests normal/O and guard omissions per mode. `remove()` re-decides the strict selection, opens a selection-bound journal, revalidates parent/identity/digest/tracked state immediately before each unlink through the parent descriptor, requires absence, then a census equal to the plan minus the approved files. The CLI has no delete option; the operator act binds the host census around it. |
| `scripts/artifact_cleanup_orphans.py` · `scripts/probe_artifact_cleanup_orphans.py` | which whole incremental directories can no build ever collect, and can they go? | `python3 -B scripts/artifact_cleanup_orphans.py --plan \| --delete \| --inspect --workdir target/artifact-cleanup/NEW`, redirected and never piped: a `tee` holding a repository file makes the host census refuse; tests and guard omissions per mode; class C of `decision_orphan-incremental-sessions.md` |
| `scripts/artifact_cleanup_operator.py` · `scripts/probe_artifact_cleanup_operator.py` | is the tree quiescent right now, and what exactly did the act do? | `python3 -B scripts/artifact_cleanup_operator.py --delete \| --inspect --workdir target/artifact-cleanup/NEW`; tests normal/O and guard omissions per mode, with a stubbed census. It deletes approved files: a bounded fresh run of `scripts/check_no_background_jobs.sh` must exit 0 with its `handoff: OK` verdict (exit 1 refuses, exit 2/timeout/empty/oversized/no-verdict refuse as unavailable), then the guarded core runs and one JSON receipt names disposition, stage, counts, failure and journal; exit 0 complete/nothing, 1 stale/partial, 2 refused, 130 interrupted. |
| `scripts/regenerate_pages.py` | which generated pages does the repository stop tracking, and do they all regenerate? | `python3 -B scripts/regenerate_pages.py` (`make generated`): the book index, every registered unit's materials pages, the five gate reports (BREADTH last, it reads GC) and the knowledge map, each by its own generator, in order; a fresh clone runs it after `case_outcome.py --regenerate`; `--list` names each page and command, `--reports` each declared gate report (profile, gate, path), which GATE-REPORT judges; exit 0 / 1 a generator failed / 2 the unit registry unreadable |
| `scripts/regenerate_excerpts.py` · `scripts/probe_excerpt_regeneration.py` | do the retained specification excerpts the cases read still regenerate from their pages, each equal to its module's pin? | `python3 -B scripts/regenerate_excerpts.py [--acquire] [--rebuild]`: the 30 excerpts, from the pinned cache where it holds a page and from the served pages otherwise; a current excerpt reads no page; rc 1 refused, 2 a page unavailable; `python3 -B scripts/probe_excerpt_regeneration.py` (synthetic pages; PROFILE-CONSISTENCY's self-test) |
| `scripts/regenerate_sources.py` | which generated files do builds, tests and books read, and are they current? | `python3 -B scripts/regenerate_sources.py` (`make sources`): first the ten definition fragments from the opcode tables `make refs` acquires (refused, naming it, without them), then the 42 owned rv64gc expectation records (`scripts/gen_owned_expectations.py`), then the crates' generated files and each board's artifacts, then each board's platform export, written into scratch and installed only when missing or stale, each stage only if every generator in it succeeds; `--list` names each file and its command, and an xtask test holds each one to an ignore rule (GEN-UNTRACK.5 to .8) |

The passive input is `scripts/fixtures/artifact_cleanup_0067.py.txt`, the
byte-exact 5,815 B source from the AC0067 event. The release reproduction demonstrates
the old missing-receipt defect; it does not rerun that historical event or grant
execution provenance to the later tool. Original source and new behavior remain
separately identified. The supported operator act is `scripts/artifact_cleanup_operator.py --delete`; every cleanup event since `ARTIFACT-CLEANUP.14` runs through it.

## Cleanup and attempt inspection

<!-- ANCHOR: workflow -->
Cleanup follows ownership/commit rules: overwrite its latest record; keep
censuses/retained-input checks in its tree and retain evidence/dependencies.

{{#include ../ARTIFACT_CLEANUP.md:latest}}

{{#include ../../scripts/artifact_cleanup.py:usage}}

{{#include ../../scripts/artifact_cleanup_journal.py:usage}}

{{#include ../../scripts/artifact_output_provenance.py:usage}}
{{#include ../../scripts/artifact_cargo.py:usage}}
{{#include ../../scripts/artifact_cleanup_selection.py:usage}}
{{#include ../../scripts/artifact_cleanup_guarded.py:usage}}
{{#include ../../scripts/artifact_cleanup_operator.py:usage}}
<!-- ANCHOR_END: workflow -->
