# GEN-UNTRACK ordinary history — part 1

Ordinary, directly readable task history: the acceptance checklists of the closed leaves `GEN-UNTRACK.1` to `GEN-UNTRACK.4`, retained verbatim
from `docs/tasks/GEN-UNTRACK.md` as staged for `SEMULITH-GU-0032` on top of commit `62690e62c711df9a496dfee70416e99875c97a5a`. The live tree keeps one pointer line for each span. Relative links inside the
retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed records verbatim into an ordinary archive part is the
task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance checklists GEN-UNTRACK.1 to GEN-UNTRACK.4 | 38864 | `6bf4c5efcb0ed5e3938596331d8931bffb54f02460f7121edc42edc51961396b` |

<a id="acceptance-checklists-gen-untrack-1-to-4"></a>

## acceptance-checklists-gen-untrack-1-to-4

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice e2)

- [x] **REPRODUCE / ISSUE** — at `de59798e`, `git ls-files -ci --exclude-per-directory=.gitignore | grep -cE
  '^(evidence/[^/]+/[^/]+|profiles/[^/]+/reference/[^/]+\.(effect|walk)\.[^/]+)$'` → 951, owned by three ledger rows (924, 24, 3).
- [x] **ROOT CAUSE (WHY + WHERE)** — tracked since before the director's rule; `git grep -n "evidence/" -- crates/` is empty (d) and
  e1's simulated clone read `1578 pass / 0 fail`, so no reader needs the tracked bytes any more.
- [x] **FIX** — `git rm --cached` of the 951; the three ledger rows; `evidence/README.md`; the routes row; the two decision addenda;
  the claim scope; the probe's comment.
- [x] **ADDRESSED (verified)** — `shasum -a 256 -c` over 951 digests: all OK; `GENERATED-UNTRACKED: ok (71 generated path(s) …)`;
  `git ls-files evidence | wc -l` → 89.
- [x] **NO REGRESSION** — on the staged tree's fresh clone: `=== all doctrines green ===`, gate rc=0 in 985 s; `cargo test --all`:
  548 passed, 0 failed.
- [x] **LOCKSTEP** — README, LIVE_STATUS (4/11; 71 left), the book, the model book, `docs/TASK_TREE.md`, MEMORY, CHANGELOG, the
  two decision records.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice e1)

- [x] **REPRODUCE / ISSUE** — on a scratch clone of `ccadb7ca` with e simulated and `--regenerate` run, `gate_run.sh e`: 53 checks
  green, PROFILE-CONSISTENCY rc=2; self-test `1576 pass / 2 fail`, both misses `RED config effect declared-ignored` (`e-selftest.log`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -c '("declared-ignored", "10", "0")' xtask/src/check_profile_consistency.rs` → 1: the pin counts seven real arms;
  `probe_config_effect.py`'s real arm skips when the effect capture is absent, so the clone reads `3 failures … 12 skipped (absent here)`.
- [x] **FIX** — `host_reading`: the pin states both readings, the probe's skip suffix selects one; the CONFIG-EFFECT loop gives
  `declared-ignored` its absent reading; three unit tests.
- [x] **ADDRESSED (verified)** — on the clone with the fix: `PROFILE-CONSISTENCY --self-test: 1578 pass / 0 fail`, rc=0
  (`e1-clone-selftest.log`); a partial store reads `4 failures … 11 skipped`, neither reading (`red-partial-store.txt`).
- [x] **NO REGRESSION** — `cargo test -p xtask check_profile_consistency`: `test result: ok. 3 passed; 0 failed`, and 2 FAILED with the
  skip guard disabled (`red-host-reading.txt`); this host's reading is unchanged, held by the chain's gate.
- [x] **LOCKSTEP** — the book page, `docs/TASK_TREE.md`, MEMORY, CHANGELOG; LIVE_STATUS unchanged (no count moves).

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice e3)

- [x] **REPRODUCE / ISSUE** — `git ls-files docs/changelog/SHARDS.sha256` → tracked, owned by the ledger row
  `/docs/changelog/SHARDS.sha256 1 GEN-UNTRACK.4`; `git show HEAD:scripts/shard_history.py | grep -c 'manifest.write_text'` → 1: the sharder wrote it.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git grep -n 'SHARDS.sha256' -- scripts xtask` after e2: only `shard_history.py` writes it
  and nothing reads it; it stayed tracked from before the director's rule.
- [x] **FIX** — the sharder's write, option and parameter go, its arms re-aimed; the probe's call; `git rm --cached`, the working
  copy deleted; the ledger −1 row.
- [x] **ADDRESSED (verified)** — `GENERATED-UNTRACKED: ok (1022 generated path(s) still tracked, each owned by one of 28 ledger
  row(s) …)`; the clone: no manifest, a shard event committed, `__CHECKED__ 431`, partition rc=0 (`clone-check.txt`).
- [x] **NO REGRESSION** — `SHARD-FREEZE: ok (430 …)`; `shard_history --self-test: 12 pass / 0 fail`; the probe `Ran 38 tests` OK
  in both modes; the restored write fails three checks (`red-manifest-write.txt`).
- [x] **LOCKSTEP** — the book page, LIVE_STATUS, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice e2)

- [x] **REPRODUCE / ISSUE** — with the manifest moved aside, `python3 -B scripts/check_history_partition.py … docs/changelog
  docs/changelog/SHARDS.sha256 <HEAD's copy> …` (HEAD's driver call) → rc=1, `grep -c UNMANIFESTED` 62, `REMOVED ROW` 62.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git grep -n 'SHARDS.sha256' -- xtask` → `check_changelog_shards.rs` read the working
  file and `git show HEAD:docs/changelog/SHARDS.sha256`, and its 14 shard arms wrote manifests by hand.
- [x] **FIX** — `scripts/shard_manifest.py`; the driver derives both and refuses a failed derivation; arms re-aimed, five
  retired by name, two added; the shim, `main.rs` and doctrine docs; the toolbox row.
- [x] **ADDRESSED (verified)** — the same state, `cargo xtask check-changelog-shards` → `SHARD-FREEZE: ok (430 shard row(s)
  frozen, …)`; an edited committed shard → `MODIFIED ROW`, rc=1 (`real-runs.txt`).
- [x] **NO REGRESSION** — `SHARD-FREEZE --self-test: 41 pass / 0 fail`; four mutations each miss their arms (`mutations.txt`);
  `cargo clippy -p xtask -- -D warnings` clean; `DERIVED-COUNTS` re-derives 1791.
- [x] **LOCKSTEP** — the book pages, LIVE_STATUS, the doctrine and toolbox rows, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice e1)

- [x] **REPRODUCE / ISSUE** — `python3 -B target/gen-untrack/gu0027/manifest_gone.py target/gen-untrack/gu0027/head/scripts` →
  HEAD's guard refuses with the manifest out of the index: `e3: changed — 122 finding line(s)`, `after: … 61`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git grep -n -e 'H\.MANIFEST' -e 'SHARDS' -- scripts xtask` → `history_predecessor.py`
  `relevant`, `working_snapshot`, `rows` and `judge_index` read the staged manifest; the brief's census had missed them.
- [x] **FIX** — `history_archive.live_manifest`/`manifest_bytes`; `shard_history.py` writes through them; `history_predecessor.py`
  derives each snapshot's manifest; the probe's fixtures drop it (one test retired, one re-aimed, one added).
- [x] **ADDRESSED (verified)** — `python3 -B target/gen-untrack/gu0027/manifest_gone.py scripts` → `e3: accepted`, `after:
  accepted`; the derivation equals the tracked manifest (`derived == tracked: True`, 61 rows); after the shard event that
  wrote shard-0428 through it, `sha256sum -c docs/changelog/SHARDS.sha256 | grep -vc ': OK$'` → `0` of 62 rows.
- [x] **NO REGRESSION** — `cargo xtask check-changelog-shards --self-test` → `44 pass / 0 fail`; the real check `ok (429 …)`;
  `probe-after.txt` 38 tests OK in both modes, omissions 16/1/2/2/1; `shard_history --self-test: 12 pass`.
- [x] **LOCKSTEP** — the book page, the predecessor decision's amendment, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice d)

- [x] **REPRODUCE / ISSUE** — `git ls-files KNOWLEDGE_MAP.md` → tracked, and `.githooks/pre-commit` ran `git add "$MAP"` at
  every commit, owned by the ledger row `/KNOWLEDGE_MAP.md 1 GEN-UNTRACK.4`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show a7a9104c:.githooks/pre-commit | grep -nF 'git add "$MAP"'` → line 22: the hook staged
  a derived file by design, from before the director's rule.
- [x] **FIX** — the hook's `git add` and comment; `git rm --cached KNOWLEDGE_MAP.md`; the ledger −1 row.
- [x] **ADDRESSED (verified)** — the clone: before the step rc=1 naming `make generated`; after, `map check rc=0`, `map equals
  this host's`, `git status: 0 line(s)` (`clone-check.txt`).
- [x] **NO REGRESSION** — here `GENERATED-UNTRACKED: ok (1023 …)`, KNOWLEDGE-MAP rc=0, README-ROUTING rc=0, `bash -n
  .githooks/pre-commit` clean; the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice c)

- [x] **REPRODUCE / ISSUE** — untracked and regenerated here before the fix: `diff` of `docs/BREADTH-REPORT.md` against
  HEAD → 2 rows `registered dossier; no unit gate report` for `rv64i-lab-v0` and `rv64gc-lab-v0`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 59befadf:scripts/gate_report.py | grep -n 'Attribute only tracked reports'` →
  axis 3 read a unit's reports from `git ls-files` only.
- [x] **FIX** — `gate_report.py` (`declared_reports` in `build_breadth`, the docstring, the import);
  `probe_gate_runtime_root.py` (the module copied and checked); `git rm --cached` of the five; the ledger −2 rows.
- [x] **ADDRESSED (verified)** — the clone: `git show HEAD:<report> | cmp -s - <report>` for each of the five → `equals
  HEAD's`; `git status: 0 line(s)` (`clone-check.txt`).
- [x] **NO REGRESSION** — here `GENERATED-UNTRACKED: ok (1024 …)`, `GATE-REPORT: ok (5 …)`, `gate_report --self-test: 58 pass
  / 0 fail`, `GATE-RUNTIME-ROOT: 6 tests / 0 failures / 0 errors`, `CREDIT-RECORDS: … 46 current`; the focused set and the
  full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice b)

- [x] **REPRODUCE / ISSUE** — `git ls-files docs/book/src/index.md 'docs/models/*/src/materials/*.md' | wc -l` → 26 generated
  pages tracked, owned by two ledger rows of `GEN-UNTRACK.4`.
- [x] **ROOT CAUSE (WHY + WHERE)** — they were tracked before the director's rule; slice a made every reader refuse their
  absence and `make generated` write them, so nothing needs them tracked.
- [x] **FIX** — `git rm --cached` of the 26; `doctrine/generated_repair_ledger.tsv` −2 rows; `.github/workflows/doctrines.yml`
  writes them before `make gate`.
- [x] **ADDRESSED (verified)** — the clone: `absent before the step: 26 of 26`, then `present after the step: 26`, `git status
  --short | wc -l` → 0, `index --check ok`, seven books built, rc=0 (`clone-check.txt`).
- [x] **NO REGRESSION** — here `GENERATED-UNTRACKED: ok (1029 generated path(s) still tracked … 32 ledger row(s)`, `BOOK-INDEX:
  ok`, `MATERIALS-BILL: ok`, `UNIT-BOOKS: ok`; the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, the workflow, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice a3)

- [x] **REPRODUCE / ISSUE** — the brief's clone: the materials check reads five absent fragments as `DRIFT`
  (`target/gen-untrack/gu0018/checks-clone.txt`); the index's absence was `DRIFT — … does not exist` and the map's named no
  step.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show a8643136:scripts/gen_model_book.py | grep -n 'not (out_dir / name).is_file()
  or'` → absent and stale fragments were one list; `git show a8643136:xtask/src/check_book_index.rs | grep -n 'DRIFT — "'`
  → BOOK-INDEX recognised only DRIFT as a defect.
- [x] **FIX** — `gen_model_book.py`, `gen_book_index.py`, `check_materials_bill.rs`, `check_book_index.rs` (a branch and an
  arm), `knowledge-map/scripts/check_knowledge_map.sh`; the 25 fragments regenerated; `LIVE_STATUS.md` 1794.
- [x] **ADDRESSED (verified)** — `BOOK-INDEX: FAIL — docs/book/src/index.md is absent here`, rc=1; `ABSENT rv64gc-lab-v0`,
  rc=1, no DRIFT; the map's message names the step (`red-real.txt`, `red-materials.txt`).
- [x] **NO REGRESSION** — after `make generated` all three rc=0, the tree status unchanged; `BOOK-INDEX --self-test: 15 pass
  / 0 fail`; `DERIVED-COUNTS` re-derives 1794; `cargo clippy -p xtask -- -D warnings` clean; the focused set and the full
  gate in the chain.
- [x] **LOCKSTEP** — the book page section, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice a2)

- [x] **REPRODUCE / ISSUE** — the brief's clone: `GATE-REPORT: ok (0 generated report(s) in sync with their inputs)` with
  every report absent (`target/gen-untrack/gu0018/checks-clone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 869198ad:xtask/src/check_gate_report.rs | grep -n 'p.is_file()\|continue;'`
  → the check judged the `G?-REPORT.md` files present and skipped an absent BREADTH.
- [x] **FIX** — `xtask/src/check_gate_report.rs`: `Declared`, `declared_reports`, `parse_declared`, `present_reports`,
  `presence`, the run loop and self-test over the declared set, two controls; `scripts/regenerate_pages.py --reports`.
- [x] **ADDRESSED (verified)** — this host, restored after: `ABSENT profiles/rv64gc-lab-v0/GS-REPORT.md`, rc=1; `UNDECLARED
  profiles/rv64gc-lab-v0/GX-REPORT.md`, rc=1 (`red-real.txt`).
- [x] **NO REGRESSION** — `GATE-REPORT: ok (5 generated report(s) in sync with their inputs)`, `GATE-REPORT --self-test: 24
  pass / 0 fail`; `cargo clippy -p xtask -- -D warnings` clean; the tree status unchanged after the RED arms; the focused
  set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, the toolbox row, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.4 slice a1)

- [x] **REPRODUCE / ISSUE** — the brief's clone: `mdbook build docs/book` rc=0 writing an 8-byte `index.md`; no step writes
  the generated pages (`target/gen-untrack/gu0018/checks-clone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -c create-missing docs/book/book.toml docs/models/*/book.toml` → 0 in all seven;
  `git show 39910cdb:scripts/gen_book_index.py | grep -n 'no such chapter exists'` → the index generator required its own
  output to exist.
- [x] **FIX** — `scripts/regenerate_pages.py`; `Makefile` (`generated`, `book: generated`, help); seven `book.toml`;
  `scripts/gen_book_index.py` (`INDEX_CHAPTER`); the toolbox row; the README's `make book` row.
- [x] **ADDRESSED (verified)** — the clone: the book refused (rc=101), `REGENERATE-PAGES: 13 generator(s) run, every page
  written`, `pages differing from HEAD: 0` (`clone-check.txt`).
- [x] **NO REGRESSION** — this host: the step rc=0 with no diff; seven `mdbook build` rc=0; `BOOK-INDEX: ok`, `UNIT-BOOKS:
  ok`, `MATERIALS-BILL: ok`, `GATE-REPORT: ok (5 generated report(s) …)`; the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, the README row, the toolbox row, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice d)

- [x] **REPRODUCE / ISSUE** — `git show 4a90e472:crates/semulith-cli/tests/option_spellings.rs | grep -n
  'evidence/rv64gc-svade-v2/guest.elf'` → two tests read a prepared input that a fresh clone lacks before the
  regeneration step (the brief's census at `c0dc1d5f`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 4a90e472:crates/semulith-cli/tests/option_spellings.rs | grep -c
  'evidence/rv64gc-svade-v2/guest.elf'` → 2: the tests took their guest from `evidence/`, the capture store, though the
  verify crate embeds the same program: `IMAGE_SVADE_FORMS` 510 B equals the ELF's payload, `equal: True` (`image-check.txt`).
- [x] **FIX** — `crates/semulith-cli/tests/option_spellings.rs`: `svade_guest`, `elf64`, both tests on them; `cargo fmt`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test option_spellings`: `test result: ok. 5 passed; 0 failed`;
  the scratch ELFs under `target/tmp`; `git grep -n "evidence/" -- crates/` finds no test read.
- [x] **NO REGRESSION** — the three other tests of the file pass unchanged (`5 passed`); `cargo fmt --check` rc=0; the
  focused set (`cargo test --all`) and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c6)

- [x] **REPRODUCE / ISSUE** — the clone of `d65b5072`: `DIV-METHOD: 0 tests / 0 failures / 1 errors`, `RuntimeError:
  retained method runtime population changed` in `setUpClass` (`target/gen-untrack/gu0015/method-clone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show d65b5072:scripts/probe_div_method.py | grep -n 'case_files = '` → the
  population takes the case directory's members present; the real-tree arm predicts only satisfied or stale.
- [x] **FIX** — `probe_div_method.py`: the population by present or listed member; the real-tree arm's `unavailable`
  branch; its docstring.
- [x] **ADDRESSED (verified)** — the clone: `DIV-METHOD: 24 tests / 0 failures / 0 errors`, rc=0, both modes, `seams: bad=0`
  over its 17 RED tuples there; controls RED (`controls.txt`); the nine probes `rc=0` (`nine-probes.txt`).
- [x] **NO REGRESSION** — this host: `DIV-METHOD: 24 tests / 0 failures / 0 errors`, and `seams: bad=0` over its GREEN line
  and 17 RED tuples, both modes (`seams-real.txt`); the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c5)

- [x] **REPRODUCE / ISSUE** — the clone of `120b72ac`: `DIV-COMMAND: 20 tests / 0 failures / 20 errors`, each
  `FileNotFoundError` on `evidence/rv64gc-signed-div-truncation-v2/reference-config.json` in `setUp` (`before-clone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 120b72ac:scripts/probe_div_command.py | grep -n 'shutil.copy2(ROOT / relative,
  path)'` → the copy takes every reviewed path from the tree, and the default case's configuration is one no step rebuilds.
- [x] **FIX** — `prepare_div_inputs.py`: `before_slice_d`, `before_slice_d_bytes`; `probe_div_capture_inputs.py` reads them;
  `probe_div_command.py`: `recorded_replays`, `built_input`, `skip_if_absent`, the two skips, the summary suffix.
- [x] **ADDRESSED (verified)** — the clone: `DIV-COMMAND: 20 tests / 0 failures / 0 errors; … 2 skipped (absent here)`,
  rc=0, both modes; the built file 7609 B, sha256 `666d937305f503aa…`, equal to its pin; controls RED (`controls.txt`: 20
  errors each).
- [x] **NO REGRESSION** — this host: `seams: bad=0` over `DIV-COMMAND` (GREEN and nine RED) and `DIV-CAPTURE-INPUTS` (GREEN
  and `actual-layout`), both modes (`seams-real.txt`); on the clone `DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors;
  … 30 skipped (absent here)`; the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c4)

- [x] **REPRODUCE / ISSUE** — the clone of `386147d6`: `DIV-CAPTURE-INPUTS: 80 tests / 1 failures / 39 errors`, 30
  `prepared artifact pin/size differs: reference-config.json`, 9 `FileNotFoundError` on
  `evidence/rv64gc-signed-div-truncation-v2/reference-config.json`, `AssertionError: 389 != 1013` (`before-clone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 386147d6:scripts/probe_div_capture_inputs.py | grep -n 'bounded_bytes(ROOT /
  prefix(case_id) / name)\|1 + 44 \* 23'` → two arms copy every case's inputs, legacy included, and the census counts
  members present; the legacy classes read their unreproducible configuration in `setUp`.
- [x] **FIX** — `probe_div_capture_inputs.py`: `recorded_replays`, `absent_prepared`, `copy_present_prepared`,
  `LAYOUT_SUBJECT`, `LAYOUT_REMOVED`, the skip in `setUp`, the census by present or vouched slot, the refusal arm's control
  and reasons, the summary suffix.
- [x] **ADDRESSED (verified)** — the clone: `DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors; … 30 skipped (absent
  here)`, rc=0, both modes; the seam `80 tests / 6 failures` there; controls RED (`controls.txt`: `(0, 1, 40, …)`, `(0, 0,
  22, …)`).
- [x] **NO REGRESSION** — this host: `DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors` and `80 tests / 6 failures / 0
  errors` under `actual-layout`, both modes, byte-exact against the pins; the six failing subtests are the six variants
  (`seam-variants.txt`); the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c3)

- [x] **REPRODUCE / ISSUE** — the c brief's clone: `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures / 6 errors`, each in
  `setUp` reading `evidence/rv64gc-m-forms-v3/dependencies.sexp` (`target/gen-untrack/gu0009/probe-probe_dossier_qualification.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 4c6439f8:scripts/probe_dossier_qualification.py | grep -n
  'shutil.copytree(case_src\|case_src / "dependencies.sexp"'` → the mirror copies the legacy case's capture and manifest,
  and the frozen record pins that capture's digests.
- [x] **FIX** — `probe_dossier_qualification.py`: `PIN`, `pin`, `frozen_binding`, `build_capture`, the mirror re-pinned,
  `skip_if_absent`, the summary suffix; the decision addendum.
- [x] **ADDRESSED (verified)** — the clone of `4c6439f8`: `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures / 0 errors;
  the credit decides, never the record; 44 skipped (absent here)`, rc=0, both modes; the three seams `1 tests / 1 failures`
  there; with no record vouching, `failures 44` (`controls.txt`).
- [x] **NO REGRESSION** — this host: `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures / 0 errors`, both modes, and the
  three seams at their pins, each failing for its reason (`seam-reasons.txt`); the focused set and the full gate in the
  chain.
- [x] **LOCKSTEP** — the book page section, the decision addendum, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c2b)

- [x] **REPRODUCE / ISSUE** — c2a's clone (`target/gen-untrack/gu0011`) and this slice's at HEAD: `REQUIREMENT-STATUS: ok
  (… 42 case(s), 42 credited, 42 declared, 4 of 46 credit record(s) current, 42 unavailable here …)`
  (`clone-status-before.txt`); `REQUIREMENT-STATUS-PROBE: 27 tests / 1 failures` in the c brief
  (`target/gen-untrack/gu0009/probe-probe_requirement_status.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 8e3922c5:scripts/requirement_status.py | grep -n 'disposition="declared"\|not
  an experiment case'` → a planned record without a receipt is `declared`, and a directory with neither is skipped,
  whatever its outcome record says.
- [x] **FIX** — `requirement_status.py`: `_planned`, `_captured`, `_unavailable_case`, `_declared_bindings`, the
  `unavailable_cases` count and its summary phrase; `probe_requirement_status.py`: two tests, two seams, the presence
  prediction; `xtask/src/check_profile_consistency.rs`: the GREEN pin at 29 tests and the two seams.
- [x] **ADDRESSED (verified)** — the clone of `8e3922c5`: `44 case(s), 42 credited, 0 declared, 44 captured with no receipt
  here`, REQ-GC-M `['rv64gc-m-forms-v3:unavailable', 'rv64gc-signed-div-truncation-v2:unavailable']`;
  `REQUIREMENT-STATUS-PROBE: 29 tests / 0 failures / 0 errors`, rc=0, both modes (`clone-probe.txt`); bindings from the
  declaration equal the planned record's for 44 of 44 cases.
- [x] **NO REGRESSION** — this host: `REQUIREMENT-STATUS: ok (… 44 case(s), 42 credited, 0 declared, 46 of 46 credit
  record(s) current …)` unchanged; `seams: bad=0` over the GREEN line and 15 RED tuples, both modes (`seams-real.txt`);
  `SELECTIONS-PROBE: 46 tests / 0 failures / 0 errors`, `GATE-RUNTIME-ROOT: 6 tests / 0 failures / 0 errors`; the
  focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c2a)

- [x] **REPRODUCE / ISSUE** — the c brief's clone: `DIV-POLICY-PROBE: 86 tests / 43 failures / 0 errors` (42 cases
  `('unavailable', [], [], False) != ('satisfied', [], [], True)`, and the tail on an effect text) and `MATCHED-GPR-CASE:
  11 tests / 1 failures` (`target/gen-untrack/gu0009/probe-probe_div_policy.txt`, `probe-probe_matched_gpr_case.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show f41a4ad0:scripts/probe_div_policy.py | grep -n '"satisfied", \[\], \[\],
  bool(ids)'` → every case not moved is predicted satisfied, whatever is present; `git show
  f41a4ad0:scripts/probe_matched_gpr_case.py | grep -n 'assertEqual(ids, PLANNED)'` → a planned record absent here fails
  the table, vouched or not.
- [x] **FIX** — `probe_div_policy.py`: `RESULT_NAMES`, `CAPTURE_LEGS`, `results_present`, `control_text`, a presence-aware
  `effect_text`, `absent_capture`, the `unavailable` branch; `probe_matched_gpr_case.py`: the skip by recorded replay, the
  summary suffix.
- [x] **ADDRESSED (verified)** — the clone of `f41a4ad0`: `DIV-POLICY-PROBE: 86 tests / 0 failures / 0 errors`, rc=0;
  `MATCHED-GPR-CASE: 11 tests / 0 failures / 0 errors; declarations as data, no capture; 2 skipped (absent here)`, rc=0,
  both modes; the risk-method rule against the clone's tables, 42 of 42; controls RED (`policy-controls.txt`: 17, 1, 1, 1
  failures; `gpr-controls.txt`: 2, 2, 1).
- [x] **NO REGRESSION** — this host: `DIV-POLICY-PROBE: 86 tests / 0 failures / 0 errors`, `MATCHED-GPR-CASE: 11 tests / 0
  failures / 0 errors`, and `seams: bad=0` over both GREEN lines and the 55 + 7 RED tuples, both modes, byte-exact
  against `xtask/src/check_profile_consistency.rs` (`seams-real.txt`); the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice c1)

- [x] **REPRODUCE / ISSUE** — the c brief's scratch clone of `e1740a46` (e simulated, `--regenerate` run):
  `CONFIG-EFFECT: 14 tests / 7 failures / 1 errors`, rc=1, six synthetic arms on `the reference process failed: rc=1` and the
  retained arm on `Lists differ: [] != [...]` (`target/gen-untrack/gu0009/probe-probe_config_effect.txt`); `git diff --stat
  e1740a46 2ffb09a3 -- scripts/probe_config_effect.py` is empty, so the probe at HEAD is the one measured.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 2ffb09a3:scripts/probe_config_effect.py | grep -n 'baseline.trace'` → the
  stand-in's default trace is the captured `CASE_DIR / "baseline.trace"`, and the retained arm's table check globs present
  `*.effect.sexp` only; both read captures a fresh clone does not hold.
- [x] **FIX** — `scripts/probe_config_effect.py`: `rendered_trace`, `prepared`, `recorded_effects`, the skip with its
  reasons, the summary suffix, and the oversized arm bounded at `TRACE_BYTES // len + 1` repetitions.
- [x] **ADDRESSED (verified)** — the clone of `2ffb09a3`: `CONFIG-EFFECT: 14 tests / 0 failures / 0 errors; … no capture
  credit; 12 skipped (absent here)`, rc=0, normal and `-O` (`clone-probe.txt`); controls (`controls.txt`): no record → `(0,
  1, 0, … a retained effect this table does not judge)`, one unvouched trace → `(11, 1, 0, … an absent effect no outcome
  record lists)`, a declared wait refused; an absent `guest.elf` → `14 errors`, `grep -c` of the step's name → 14.
- [x] **NO REGRESSION** — this host: `CONFIG-EFFECT: 14 tests / 0 failures / 0 errors`, rc=0, and `seams: bad=0` over the
  GREEN line and the 12 RED tuples, both modes, byte-exact against
  `xtask/src/check_profile_consistency.rs` (`seams-real.txt`); the rendered trace's `Comparison` equals the capture's against
  both expectations; peak 939261952 → 37404672 B (`cost-before.txt`, `cost-after.txt`); the focused set and the full gate in
  the chain.
- [x] **LOCKSTEP** — the book page section, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice b3)

- [x] **REPRODUCE / ISSUE** — on a scratch clone of `f43e39a3` with e simulated and `--regenerate` run, `gate_report.py
  rv64gc-lab-v0 --gate GS --stdout` against the tracked report → 93 diff lines, G-TRACE open, 42 rows `no current credit
  names the case`; `gen_model_book.py --check --unit rv64gc-lab-v0` → rc=1, `retained-cases.md` drift, 44 rows
  `declared` (`rv64gc-lab-v0-GS.out`, `modelbook-clone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n 'disposition"\] == "current" and c\["case_id"\]' scripts/gate_report.py` (at
  HEAD) → G-TRACE took only current credits; `grep -n 'verification.json").is_file()' scripts/gen_model_book.py` → a case
  with no receipt read as never captured.
- [x] **FIX** — `gate_report.py` (`absent_here`, the label, two arms, 58 declared); `gen_model_book.py` (`crediting`, the
  outcome record); `test_gen_model_book.py` (two tests); the 25 fragments regenerated.
- [x] **ADDRESSED (verified)** — the clone: `grep -c "(unavailable here: its outcome record vouches) | yes"` → 42, the
  verdict line reads `Open axes (3 of 10)`; the cases page `Counter({'credited (unavailable here)': 42})`, 84 changed
  lines; `gate_report --self-test: 58 pass / 0 fail`, each seam rc=1 `57 pass / 1 fail` (`gate-seams.txt`).
- [x] **NO REGRESSION** — this host: `GATE-REPORT: ok (5 generated report(s) in sync with their inputs)`, `MATERIALS-BILL:
  ok (6 unit(s) …)` after the regeneration, `git diff` of the 25 fragments = their generator line only; `CASE-OUTCOME: 44
  record(s): 951 file(s) current`, `CREDIT-RECORDS: … 46 current`, `REQUIREMENT-STATUS: ok`,
  `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures / 0 errors`, `REQUIREMENT-STATUS-PROBE: 27 tests / 0 failures / 0
  errors`; the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, the unit book's state legend, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice b2)

- [x] **REPRODUCE / ISSUE** — on a scratch clone of `5ee57ab6` with e simulated and `--regenerate` run,
  `python3 -B scripts/review_div_policy.py --case rv64gc-m-forms-v8` → `refused — unavailable: …/verification.json:
  FileNotFoundError`, rc=2, and the method → `unavailable`, rc=2 (`after.txt`): PROFILE-CONSISTENCY would fail there.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n 'receipt = json.loads' scripts/review_div_policy.py` → the receipt was
  read unconditionally, and a leg had two dispositions; `grep -n 'type(error).__name__)' scripts/review_div_method.py`
  → a `CaptureUnavailable` lost its path.
- [x] **FIX** — `ABSENT`, `_conjoin`, `_outcome`, `_absent_capture`, `_absent_reference` and the measured pin in
  `review_div_policy.py`; the named path in `review_div_method.py`; arms and seams in both probes and the gate's lists.
- [x] **ADDRESSED (verified)** — the clone, `clone-every.txt`: `grep -c "DIV-POLICY: unavailable"` → 42, `grep -c
  FINDING` → 0, rc=0; `DIV-POLICY-PROBE: 86 tests / 0 failures / 0 errors` in both modes (`arms-policy-green.txt`);
  `seams: 110 run, 0 not red` (`arms-policy-seams.txt`); `DIV-METHOD: 24 tests / 0 failures / 0 errors` in both modes,
  `method seams: 34 run, 0 not at their tuple` (`arms-method-seams.txt`).
- [x] **NO REGRESSION** — this host, `review_div_policy.py --every-retained` rc=0, its 42 lines identical to HEAD's
  (`diff` empty, `real-every.txt`); `cargo fmt --all -- --check` rc=0; DERIVED-COUNTS ok (1793 arms); the focused set
  and the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, the toolbox row, the decision addendum, `XTASK.20`, `docs/TASK_TREE.md`,
  MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice b1)

- [x] **REPRODUCE / ISSUE** — on a scratch clone of `808755e0` with e simulated, `python3 -B scripts/credit_records.py
  --profile rv64gc-lab-v0` → `4 current, 42 lapsed` and `requirement_status.py` → `42 drift, 42 finding(s)`
  (`target/gen-untrack/gu0005`): an absent capture read as a lapsed one, and nothing rebuilt what tracked sources can.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n "receipt missing" scripts/credit_records.py` → the only verdict an absent
  file had was a lapse reason; `grep -n 'disposition"\] == "current"' scripts/requirement_status.py` → `credited()`
  knew two states; no tool rebuilt prepared inputs or declarations against a record.
- [x] **FIX** — `case_outcome.regenerate` and `--regenerate`; `credit_records` `unavailable` with `sources_checked`;
  `requirement_status` `crediting()`; the `lapsed` findings guarded; controls and seams in two probes; the runtime probe.
- [x] **ADDRESSED (verified)** — the scratch clone, `fresh-clone.txt`: before `42 unavailable here … 42 drift`, the step
  `regenerated 300 file(s) in 44 of 44`, after `REQUIREMENT-STATUS: ok … 42 unavailable here; 0 drift, 0 finding(s)`;
  `CASE-OUTCOME-CONTROLS: 27 tests / 0 failures / 0 errors`, `REQUIREMENT-STATUS-PROBE: 27 tests / 0 failures / 0 errors`,
  every seam RED, normal equal to optimized (`arms-case-outcome.txt`, `arms-status.txt`).
- [x] **NO REGRESSION** — this host: `CREDIT-RECORDS: … 46 current, 0 unavailable here, 0 lapsed`, `REQUIREMENT-STATUS:
  ok`; `DIV-POLICY-PROBE: 70 tests / 0 failures / 0 errors`, `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures`,
  `SELECTIONS-PROBE: 46 tests / 0 failures`, `GATE-RUNTIME-ROOT: 6 tests / 0 failures / 0 errors` and its seams at 5 and 4;
  clippy clean; the full gate in the chain.
- [x] **LOCKSTEP** — the book page section, the book index, the model book's credit line, two toolbox rows, the decision
  addendum (b brief), `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.3 slice a)

- [x] **REPRODUCE / ISSUE** — at `92885fbd`, `python3 -B scripts/case_outcome.py --check` (the new tool, before any record)
  → `44 finding(s)`, each `captured with no outcome record`: no tracked trace of any capture would survive untracking,
  and `retain_div_capture.py --preflight-only` on a case without its outputs would capture it again.
- [x] **ROOT CAUSE (WHY + WHERE)** — `retain_div_capture.py` preflight refused only on present outputs
  (`grep -n "outputs already exist" scripts/retain_div_capture.py`), `capture_guarded.py` skipped only on a present
  `verification.json`, and the measure tools only on existing names: "captured" was the bytes' presence, which slice e
  removes; no tracked record held a capture's verdicts or digests.
- [x] **FIX** — `schema/case-outcome.sexp`, `scripts/case_outcome.py`, 44 records, `!/evidence/*/outcome.sexp`, the guard
  in the four capture tools, the input probe's census slot, `probe_case_outcome.py` and four probes' controls.
- [x] **ADDRESSED (verified)** — `--check` → `44 record(s): 951 file(s) current, 0 unavailable; … 0 finding(s)`; the
  fresh-clone copy → `0 file(s) current, 951 unavailable; … 0 finding(s)`; preflight on `rv64gc-sv39-v2` → `refused`,
  `the case holds an outcome record` (rc=1); `CASE-OUTCOME-CONTROLS: 21 tests / 0 failures / 0 errors`, each of 14 seams
  RED in both modes (`arms-case-outcome.txt`).
- [x] **NO REGRESSION** — every existing seam of the four guard probes keeps its pinned tuple, normal and `-O`
  (`arms-existing.txt`, `arms-retention.txt`); `DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors`, its layout seam
  `80 / 6`; `DIV-METHOD: 22 tests / 0 failures / 0 errors`, 15 seams at their tuples; `TOKEN-FACETS: ok (170 … 34 schema(s))`; README-ROUTES rc=0; DERIVED-COUNTS re-derived 1793 arms; the focused
  set and the full gate in the chain.
- [x] **LOCKSTEP** — book page section, book index, toolbox row, both decisions, `evidence/README.md`, the registry row, the
  model book, `LIVE_STATUS.md` (1793 arms), `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.2)

- [x] **REPRODUCE / ISSUE** — at `63cdd94f`, `grep -c check_generated_untracked scripts/check_doctrines.project.sh` → 0:
  nothing refused a forced addition; `git add -f` of a capture into a copy of the index gave 925 ignored entries for
  `/evidence/*/*` and no doctrine reads them.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git grep -n -E "exclude-standard|check-ignore|ls-files -o"` over scripts, xtask
  and the hooks (`.1`) finds no reader of the ignore rules: the declarations of `.1` bind nothing until a doctrine
  judges the index against them.
- [x] **FIX** — `xtask/src/check_generated_untracked.rs`, its shim, the doctrine slot row, the governance row, the
  index row, the book's registry row and section; `REPOSITORY_VARIABLES` shared.
- [x] **ADDRESSED (verified)** — `bash scripts/check_generated_untracked.sh` rc=0 → `GENERATED-UNTRACKED: ok (1055
  generated path(s) still tracked, each owned by one of 34 ledger row(s); …)`; on an index copy `forced rc=1` naming
  `evidence/rv64gc-svade-v2/extra.trace` (ABOVE LEDGER) and `target/gu0002-probe/out.bin` (UNLEDGERED), and
  `stale rc=1` (`STALE COUNT … lower the row to 923`); the real index's sha256 prefix unchanged (`red-forced.out`,
  `red-stale.out`).
- [x] **NO REGRESSION** — `GENERATED-UNTRACKED --self-test: 14 pass / 0 fail`; `cargo clippy -p xtask --all-targets --
  -D warnings` clean; `cargo test -p xtask` → `test result: ok. 34 passed`, the shim test among them;
  `DERIVED-COUNTS: ok`, `REGISTRY-MIRROR: ok (3 document(s) mirror the registry)`; the focused set before the chain.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md`, `docs/doctrines/governance.md`, the book (registry row, section),
  `COMMIT.md`, `LIVE_STATUS.md` (44 doctrines, 1791 arms), `docs/TASK_TREE.md` (44 of 44), MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.1)

- [x] **REPRODUCE / ISSUE** — at `902df3fb`, `git ls-files -ci --exclude-from=gitignore.before | wc -l` → 0: no
  generated destination was declared beyond `/target` and `/generated`, while the census counted 1,188
  generated of 3,312 tracked files (`target/gen-untrack/gu0001/measure.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — the repository tracked outputs by design: `grep -n "Regenerate — never edit"
  xtask/src/check_definition_gen.rs` → 1043, one of eleven drift gates that hold a tracked output byte-exact;
  `grep -n 'git add' .githooks/pre-commit` → 22, the hook stages the generated map on every commit; and
  `evidence/README.md` keeps every capture's bytes. The director's rule of 2026-11-18 supersedes that practice.
- [x] **FIX** — the rule in `CLAUDE.md`, `COMMIT.md`, the decision record and the book; 34
  ignore rules; `doctrine/generated_repair_ledger.tsv`, 34 rows owned by `.3` to `.8`.
- [x] **ADDRESSED (verified)** — `git ls-files -ci --exclude-per-directory=.gitignore | wc -l` → 1055; the
  per-rule attribution (`git check-ignore --no-index -v`, `attribution.txt`) is identical to the ledger
  (`diff` empty); ledger total 1055, 34 rows, `grep -vxFf .gitignore` finds 0 rows that no rule writes.
- [x] **NO REGRESSION** — `git ls-files | wc -l` → 3313 before the new files, no tracked path changes state;
  `git grep -n -E "exclude-standard|check-ignore|--ignored|ls-files -o"` in scripts, xtask, hooks and the
  Makefile finds only a probe's list of allowed subcommands, and `git grep -l "\.gitignore"` there finds none;
  `scripts/check_frontier_sync.sh`, `scripts/check_readme_routes.sh` and the other prechecks rc=0; the focused
  set before the chain.
- [x] **LOCKSTEP** — book page and SUMMARY (51 chapters), book index regenerated, `LIVE_STATUS.md` row,
  `docs/TASK_TREE.md`, decision and index row, MEMORY, CHANGELOG.

