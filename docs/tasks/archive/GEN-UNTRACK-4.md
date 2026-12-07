# GEN-UNTRACK ordinary history — part 4

Ordinary, directly readable task history: the acceptance checklists of the closed leaf `GEN-UNTRACK.7` (slices a1, a2,
b and c), retained verbatim from `docs/tasks/GEN-UNTRACK.md` as staged for `SEMULITH-GU-0058` on top of commit
`7c25edbe0943881a0cb7f2bfc35b7fd07bd2192f`. The live tree keeps one pointer line for the span. Relative links inside retained text are
written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed records
verbatim into an ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance checklists GEN-UNTRACK.7 | 9081 | `4a382bf21e0525e95317b71245cb9ae58bedebc0093f3a2248b75f8677ca5acc` |

<a id="acceptance-checklists-gen-untrack-7"></a>

## acceptance-checklists-gen-untrack-7

## Acceptance Checklist (leaf GEN-UNTRACK.7 slice c)

- [x] **REPRODUCE / ISSUE** — at `41301715`, `git ls-files definitions/riscv/*.sexp profiles/*/retained/*.html | grep -vc
  '\.sem\.sexp$'` → 40 (`the40.txt`), each in a ledger row (`/definitions/riscv/*.sexp 10`, `/profiles/*/retained/*.html
  30`): generated outputs still tracked, owned by `.7`. Run 1 of the clone proof on the staged tree (`run-c-clone-1.txt`):
  `make refs` rc=2, `DIFFERS definitions/riscv differs from (or lacks)` all ten; `case_outcome.py --regenerate` rc=1,
  `REFUSED: rv64gc-alu-imm-v3 … canonical snapshot author context is unavailable`.
- [x] **ROOT CAUSE (WHY + WHERE)** — the 40 were tracked since before the rule; b and a2 made them regenerable. Run 1:
  `fetch_references.sh` 4b compared every generated fragment with `definitions/riscv/` and counted an absent one as
  drift, which only a tracked copy had hidden; `matched_gpr_image.canonical_guest_assembler` reads
  `profiles/rv64gc-lab-v0/encoding.sexp`, which composes the fragments, so the cases need `make sources` first, and the
  documented order (Makefile, CI, `evidence/README.md`, MEMORY) had it after them.
- [x] **FIX** — `git rm --cached` the 40, both ledger rows gone; 4b: absent is `PENDING` (rc 0), present with other bytes
  `DIFFERS` (rc≠0); `make sources` after `make refs` in `doctrines.yml`, the Makefile, `evidence/README.md`, the book and
  MEMORY; the closed `.3` and `.4` records to archive part 3.
- [x] **ADDRESSED (verified)** — run 2 (`run-c-clone.txt`), nothing acquired: `make refs` rc=0, 23 fetched, `PENDING
  owned fragments not yet written`; `make sources` 27 written; `make refs` both profiles `MATCH`; `m.sexp` altered → rc=2
  `DIFFERS … m.sexp`, restored equal; excerpts 30 written, each equal to its pin; `CASE-OUTCOME: regenerated 300 file(s) in
  44 of 44`; `make generated` rc=0; `sha256 -c` 40 OK; `git status` 0 lines.
- [x] **NO REGRESSION** — in the clone the gate rc=0 (1,159 s, `all doctrines green`), `cargo test --all` 548
  passed / 0 failed (14 results, as `gu0044`'s chain), `make book` rc=0, `git status` 0 lines; on this host
  `fetch_references.sh --encoding-only` both profiles rc=0 `MATCH`, credits 46 of 46 current, SOURCE-FORMAT 402 → 392
  (the ten fragments only), CITATION-QUOTES 233 and SEAM-INTEGRITY 2,570 unchanged, the xtask corpus 714 = 714; none of
  the edited files is pinned by a dependency manifest on disk (`grep` over `evidence/*/dependencies.sexp`: 0).
- [x] **LOCKSTEP** — the book (generated artifacts: the definition fragments, the retained excerpts, what changes for a
  reader), the toolbox row (`fetch_references.sh`), the Makefile, `evidence/README.md`, `doctrines.yml`, the xtask
  comments, the decision record's outcome, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.7 slice b)

- [x] **REPRODUCE / ISSUE** — at `93ce2a7c`, `python3 -B scripts/regenerate_sources.py --list | grep -c definitions` → 0:
  nothing writes the fragments before a build. On the scratch clone with them untracked, HEAD's `_tracked` reads the
  covered `definitions` digest as `a92ce734…`, not the pinned `bb41ed1e…`, so all 11 rows would read as moved.
- [x] **ROOT CAUSE (WHY + WHERE)** — `SOURCES` lists only the crates' invocations, and `_tracked` adds only their outputs
  (`grep -n 'from regenerate_sources import' scripts/gate_report.py`). `gen_fragments.py` read any file present in
  `target/refs/riscv-opcodes` unchecked and wrote only into `definitions/`; `fetch_references.sh` 4b ran it there.
- [x] **FIX** — the fragments' stage in `regenerate_sources.py` and `covered()`; `check_acquisition`, `pinned_tables`,
  `tables_read` and `--out-dir` in `gen_fragments.py`; `_tracked` through `covered()`; `make refs`; 4b into scratch; the
  probe and its 12 arms; `make refs` in the rust, portability (two jobs) and doctrines workflows.
- [x] **ADDRESSED (verified)** — `prove-on-clone.txt`: no acquisition, `make sources` rc≠0 naming `make refs`, 0 crate
  files written; `make refs` rc=0, 23 fetched; fragments untracked, `10 file(s) written`, 10 of 10 equal to HEAD, digest
  `bb41ed1e…`. On this host `make sources` → `0 file(s) written, 27 already current`; `gen_fragments.py --out-dir` 10
  of 10 equal to `definitions/riscv`.
- [x] **NO REGRESSION** — `gate_report --self-test` 58 pass / 0 fail; GATE-REPORT rc=0; credits 46 current; `make refs`
  on this host fetches nothing, both profiles ok; the probe 10 tests / 0 failures, each mutation RED with its registered
  count in both modes and on the clone without an acquisition; `cargo fmt --all -- --check` rc=0; DERIVED-COUNTS rc=0 at
  1802 arms. `scripts/gate_report.py` is pinned only by the two legacy cases (`grep` over `evidence/`), at a digest
  already stale, with no credit; the gate at the commit runs the new arms.
- [x] **LOCKSTEP** — the book (generated artifacts: the definition fragments; building the first model, step 8), the
  toolbox rows (artifacts, execution, definition), the Makefile, `COMMIT.md`, the decision record, `LIVE_STATUS.md`
  (1802 arms), `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.7 slice a2)

- [x] **REPRODUCE / ISSUE** — `bash make_clone.sh` then `measure_readers.sh` (`target/gen-untrack/gu0042`): without the 30
  excerpts, `case_outcome.py --regenerate` refuses at `rv64gc-alu-imm-v3` (`FileNotFoundError … rvi-rv32i-statements.html`);
  credits 4 current, 42 unavailable; REQUIREMENT-STATUS rc=1 with 42 drift; DIV-POLICY rc=2.
- [x] **ROOT CAUSE (WHY + WHERE)** — each module's `--emit` reads only `.materials/riscv/pinned-v20260120/` and its pure
  transformation refuses any page but the pinned one (`grep -n 'pin differs' scripts/retain_*.py`); the site re-rendered,
  so a clone had no way to write an excerpt, while 30 of 30 still regenerate from the served pages
  (`measure-served-spans.txt`).
- [x] **FIX** — `scripts/regenerate_excerpts.py` (cache first, the acquisition otherwise, the excerpt's own pin binding a
  served page, current excerpts unread, all-or-nothing install); `scripts/probe_excerpt_regeneration.py` and its 16 arms
  in `xtask/src/check_profile_consistency.rs`; the CI step.
- [x] **ADDRESSED (verified)** — `prove-on-clone.txt`: tracked excerpts, no cache, rc=0 with 30 current and no page read;
  removed, rc=2 naming `--acquire`; `--acquire` rc=0, `30 regenerated, … 30 from the served pages`, `30 file(s) written`,
  0 lines changed against HEAD; `CASE-OUTCOME: regenerated 300 file(s) in 44 of 44`; REQUIREMENT-STATUS ok. On this host
  `--rebuild` rc=0, `30 from the pinned pages`, `0 file(s) written`.
- [x] **NO REGRESSION** — `cargo xtask check-profile-consistency --self-test` → `1590 pass / 0 fail` with the probe's
  first, 12-test form (1578 before; `pc-selftest.txt`); its final 15 tests and 7 mutations fired by hand in both modes,
  each RED with its registered count, and the gate at the commit runs all 16 arms; credits 46 current on this host;
  `cargo fmt --all -- --check` rc=0; DERIVED-COUNTS rc=0 at 1800 arms; `scripts/retain_div_statement.py` unchanged
  (`git diff --quiet` on it); the gate at the commit.
- [x] **LOCKSTEP** — the book (generated artifacts: the retained excerpts), `evidence/README.md`, the toolbox row, the
  decision record, the CI workflow, `LIVE_STATUS.md` (1800 arms), `docs/TASK_TREE.md`, MEMORY, CHANGELOG; the closed
  `.5` and `.6` checklists moved verbatim to archive part 2 (the leaf file was 133,187 B of 131,072).

## Acceptance Checklist (leaf GEN-UNTRACK.7 slice a1)

- [x] **REPRODUCE / ISSUE** — `python3 -B repro_fetch.py master f5befa29…` → `master: 23 fetched, 9 differ from their pin`;
  the pinned commit, 0 differ. From nothing, `fetch_references.sh` fetched from `master` and `--encoding-only rv64i-lab-v0`
  crashed in `gen_fragments.py` (`FileNotFoundError: … rv_zicsr`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n 'riscv-opcodes/master' scripts/fetch_references.sh` → the one fetch URL, a
  branch; section 4b regenerated the fragments whenever `ENC_DIR` existed, though they read tables both ledgers pin.
- [x] **FIX** — `RISCV_OPCODES_COMMIT` and the URL from it; `--encoding-only`; option parsing that refuses an unknown option;
  4b waits, naming the missing tables. The ledger-field design was measured and reverted (42 credits lapsed).
- [x] **ADDRESSED (verified)** — `prove-from-nothing.txt`: rv64i rc=0 (`FETCH 6`, its check pending), rv64gc rc=0
  (`FETCH 17`, `MATCH 22`, the fragments agree), 23 files, `definitions` unchanged; from `master`, rc=1 for both.
- [x] **NO REGRESSION** — `current_credits` → 46 `current`; `python3 -B scripts/gate_report.py --self-test` → `58 pass / 0
  fail`; GATE-REPORT, BOARD-GEN, PLATFORM-GEN and DOSSIER-SCHEMA rc=0; `bash -n scripts/fetch_references.sh` rc=0.
- [x] **LOCKSTEP** — the book (building the first model, step 10), the toolbox row, `docs/TASK_TREE.md`, MEMORY, CHANGELOG
  (sharded), the decision record's consequence.

