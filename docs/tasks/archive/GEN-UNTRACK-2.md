# GEN-UNTRACK ordinary history — part 2

Ordinary, directly readable task history: the acceptance checklists of the closed leaves `GEN-UNTRACK.5` and `GEN-UNTRACK.6`, retained verbatim
from `docs/tasks/GEN-UNTRACK.md` as staged for `SEMULITH-GU-0043` on top of commit `9a6a3f3cb7f0b66db039de25db39d4a7c5b0d8d5`. The live tree keeps one pointer line for each span. Relative links inside the
retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed records verbatim into an ordinary archive part is the
task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance checklists GEN-UNTRACK.5 and GEN-UNTRACK.6 | 7136 | `494e5c4b3889f386d50a08382bbf18e78360250eee1a480fd8438fe43e850dd7` |

<a id="acceptance-checklists-gen-untrack-5-to-6"></a>

## acceptance-checklists-gen-untrack-5-to-6

## Acceptance Checklist (leaf GEN-UNTRACK.6 slice e2)

- [x] **REPRODUCE / ISSUE** — at `824e5941`, `git ls-files profiles/netboard-lab-v0 | wc -l` → 11, the eight generated
  files among them, each owned by a ledger row; untracked with the old corpus code, the xtask tests' corpus would hold
  707 `.sexp` files instead of 714 (`corpus-sizes.txt`), the only documents of three schemas gone.
- [x] **ROOT CAUSE (WHY + WHERE)** — the three tests listed their corpus with `git ls-files -z '*.sexp'`
  (`git grep -n 'ls-files", "-z", "\*.sexp"' xtask/src` → `records.rs`, `schema.rs`, `sexp.rs`), which sees no ignored
  file; the eight stayed tracked because nothing regenerated them before `.6` e1.
- [x] **FIX** — `git rm --cached` the eight and drop their eight ledger rows; `harness::sexp_corpus` and
  `regenerated_sexp` for the three tests; `gen_board.py`'s docstring, the board's dossier and both books.
- [x] **ADDRESSED (verified)** — `bash scripts/check_generated_untracked.sh` rc=0, `54 generated path(s) … 8 ledger row(s)`;
  the corpus 714, equal to HEAD's set; real tree `cargo test` `4 passed; 0 failed`; the fresh clone: tests without the
  eight rc=101 naming `make sources`, after the step gate rc=0, `cargo test --all` passed 548 failed 0, `make book` rc=0,
  the eight equal to this host's (`cmp`, 8 equal).
- [x] **NO REGRESSION** — the six index-scoped counts drop by exactly the predicted files (DOSSIER-SCHEMA 345 to 338, rc=0
  before and after); `bash scripts/check_tree_claims.sh` rc=0 with `.6` done; the clone's tree `9dc65568` equals the
  staged tree; the gate at the commit.
- [x] **LOCKSTEP** — the book (generated artifacts: the counts table, the boards bullet), the board's unit book, the
  dossier, `LIVE_STATUS.md` (6/11, 54 left), `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.6 slice e1)

- [x] **REPRODUCE / ISSUE** — at `7e46b923`, `git grep -c gen_board scripts/regenerate_sources.py` → 0: `make sources` does
  not write the board's eight, so a clone without them could not run the xtask test that reads two. And a part whose
  requirement composes into a catalogue its schema refuses was generated anyway: `bash badpart.sh before` → `gen_board
  rc=0`, 7 artifacts, while the schema judge on the composed `requirements.sexp` gave rc=1.
- [x] **ROOT CAUSE (WHY + WHERE)** — `SOURCES` in `regenerate_sources.py` lists only the crates' invocations, and
  `compose_resolved` validates only the manifest (`grep -n _schema_validate scripts/compose_units.py` → the one call,
  in `compose`). DOSSIER-SCHEMA was the composed catalogues' only schema judge, and it reads `git ls-files` (the brief's
  `populations.txt`).
- [x] **FIX** — the step's two stages (the board's artifacts with the first, the platform export second, names read from
  the generators); `_validate_composed` in `compose_resolved`; the composer's self-test fixture and RED arm; BOARD-GEN's
  RED arm.
- [x] **ADDRESSED (verified)** — real tree rc=0, `0 file(s) written, 17 already current`, 17 mtimes equal (`cmp`);
  `controls.txt`: rc=0 for A to C with 0 board files changed, rc=1 for D (first stage present, platform absent) and E
  (nothing installed); `bash badpart.sh after` → rc=2 naming `the composed requirements.sexp`; `compose_units.py
  --self-test` 10 pass / 0 fail, 9 pass / 1 fail withdrawn; BOARD-GEN `--self-test` 12 pass / 0 fail, 11 pass / 1 fail
  with HEAD's composer.
- [x] **NO REGRESSION** — real runs rc=0: BOARD-GEN, PLATFORM-GEN (self-test 15 pass / 0 fail), BOARD-VERDICT (6 pass /
  0 fail); `cargo fmt --all -- --check` rc=0; `bash scripts/check_derived_counts.sh` rc=0 after the arm total moved to
  1798; `git status --short -- profiles` empty after the step; the gate at the commit.
- [x] **LOCKSTEP** — the book (generated artifacts: the boards' outputs, the step's output), the Makefile's help and
  comment, the toolbox row (no counts now), BOARD-GEN's doctrine row, `LIVE_STATUS.md` (1798 arms), `docs/TASK_TREE.md`,
  MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.5 slice e2)

- [x] **REPRODUCE / ISSUE** — with the nine untracked and the old `_tracked`, `python3 -B scripts/regenerate_pages.py` rc=0
  but the GC and GS reports change: `G-REGRESSION` and `G-PORTABILITY` (scalar) and `G-PORTABILITY` (GC) from green to
  open (`red-reports.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `_covered_digest` hashes only `_tracked()`, which was `git ls-files`; `grep -c` of
  `covers (path "crates/semulith-verify/src/guests` in the two `gate.sexp` → the recorded runs that name them. The focused
  set's `cargo test --all` ran before `make book` regenerated (`FOCUSED.len()` 30, the test first).
- [x] **FIX** — `git rm --cached` the nine; nine ledger rows removed; `_tracked` counts `regenerate_sources.SOURCES`;
  Makefile prerequisites; `make sources` first in the focused set.
- [x] **ADDRESSED (verified)** — all five reports byte-identical after the fix (`cmp`); `python3 -B scripts/gate_report.py
  --self-test` → `58 pass / 0 fail`; the fresh clone: bare build rc=101 naming `make sources`, `sha256 -c` 9 OK, gate rc=0,
  `cargo test --all` passed 548 failed 0 (`run-e2-clone.txt`).
- [x] **NO REGRESSION** — `bash scripts/check_generated_untracked.sh` → `ok (62 generated path(s) still tracked … 16 ledger
  row(s))`; `bash scripts/check_gate_report.sh` rc=0; `cargo test -p xtask` `37 passed`; clippy `-D warnings` rc=0; the
  clone's tree `2d454e2d` equals the staged tree.
- [x] **LOCKSTEP** — `COMMIT.md`, the book (generated artifacts, building the first model), `docs/TASK_TREE.md`,
  `LIVE_STATUS.md` (5/11, 62 left; re-derived by TREE-CLAIMS), MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.5 slice e1)

- [x] **REPRODUCE / ISSUE** — at `f64b44ad`, `cargo check -p semulith-core` with `state_rv64gc.rs` removed → `error[E0583]: file
  not found for module` and rustc's help to create the file, rc=101 (`before.log`).
- [x] **ROOT CAUSE (WHY + WHERE)** — the nine reach a build only because they are tracked: `grep -c` of a generation step in
  `rust.yml` at `f64b44ad` → 0; `git ls-tree` of the crates' `build.rs` → 0 files.
- [x] **FIX** — `scripts/regenerate_sources.py`, `make sources`, both crates' `build.rs`, the step in `rust.yml` and
  `portability.yml`.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/regenerate_sources.py` on the real tree rc=0, `git status` clean for the
  nine; `bash target/gen-untrack/gu0033/controls.sh` → rc=0 `0 file(s) written, 9 already current`, rc=0 `1 file(s)
  written` twice with 0 tracked files changed, rc=1 `nothing installed`; `guard.sh` → rc=101 twice naming `make sources`,
  rc=0 with nothing missing.
- [x] **NO REGRESSION** — `cargo fmt --all -- --check` rc=0; `cargo clippy -p semulith-core -p semulith-verify --all-targets
  --all-features -- -D warnings` rc=0; Ruby's YAML parses both workflows (rc=0); the gate at the commit.
- [x] **LOCKSTEP** — the book's generated-artifacts page, the toolbox row, `docs/TASK_TREE.md`, MEMORY, CHANGELOG; the
  brief's count corrected.
