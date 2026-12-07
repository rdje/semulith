# GEN-UNTRACK ordinary history — part 6

Ordinary, directly readable task history: the acceptance checklists of the closed leaf `GEN-UNTRACK.9` (slices a to
e), retained verbatim from `docs/tasks/GEN-UNTRACK.md` as staged for `SEMULITH-GU-0063` on top of commit
`35649f5366469a4de7fe6345d1def80ba4f24b3d`. The live tree keeps one pointer line for the span. Relative links inside retained text are
written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed records
verbatim into an ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance checklists GEN-UNTRACK.9 | 11254 | `608b59f39e2700930829109711fd0aa5afaa133f5486e88313755153bdbe8d0b` |

<a id="acceptance-checklists-gen-untrack-9"></a>

## acceptance-checklists-gen-untrack-9

## Acceptance Checklist (leaf GEN-UNTRACK.9 slice e)

- [x] **REPRODUCE / ISSUE** — the brief's census lists 4 `generated-header` fixtures (`fixtures-census.tsv`, `awk -F'\t'
  '$2=="generated-header"' … | grep -c .` = 4): STATE-GEN's, GUEST-GEN's, DEF-GEN's and BOOK-INDEX's golden snapshots,
  tracked.
- [x] **ROOT CAUSE (WHY + WHERE)** — XTASK.13 froze each generator family with its expected output, so a self-test
  compared the generator with a tracked snapshot (`grep -c 'FIXTURE_OUT_GC' xtask/src/check_state_gen.rs` = 3); each is
  the generator's output on frozen inputs (`plan.md` 21:41Z: `cmp` of a fresh run against each tracked snapshot, 4 of 4
  equal).
- [x] **FIX** — `scripts/write_fixture_snapshots.py` (the four commands) and `scripts/fixtures/generated-snapshots.tsv`
  (four pins); a job in the last stage of `regenerate_sources.py`; `.gitignore` declares the four, `git rm --cached`
  takes them out; the toolbox row, the book, leaf `.9` done. The leaf file had reached 133,135 bytes of its 131,072
  ceiling (README-ROUTES), so `.7`'s four checklists move verbatim to `archive/GEN-UNTRACK-4.md` (9,081 bytes, digest in
  its table), one pointer left: 124,185 bytes.
- [x] **ADDRESSED (verified)** — fast path `FIXTURE-SNAPSHOTS: 4 snapshot(s) written, already held their pins`; one
  absent → `4 snapshot(s) written, regenerated from their frozen inputs, each equal to its pin`, `diff -r` against the
  pinned bytes empty; a pin altered → rc=1 `PIN …/book-index/book/src/index.md: …`, `1 of 4 snapshot(s) refused; nothing
  written` (`red-pin.txt`); `make sources` `15 generator invocation(s) run; 0 file(s) written, 131 already current`.
- [x] **NO REGRESSION** — DEF-GEN `56 pass / 0 fail`, STATE-GEN `29 pass / 0 fail`, BOOK-INDEX `15 pass / 0 fail`
  (`selftest-*.log`); GENERATED-UNTRACKED `ok (0 generated path(s) still tracked …)`; GUEST-GEN `416 pass / 0 fail`;
  `cargo test -p xtask` `test result: ok. 47 passed; 0 failed` (`heavy.log`). None of the paths this slice changes is
  pinned by the 44 dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — the book (fixtures that copy generated files: slice e, the class closed), the toolbox row
  (`write_fixture_snapshots.py`), leaf `.9` done, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG (65,989 bytes
  with the entry, over its 65,536 ceiling, so `scripts/shard_history.py --max-bytes 58000` moved 15 entries verbatim to
  `docs/changelog/shard-0431.md`: `78 entries before == 63 kept + 15 moved`, head 57,619 bytes).

## Acceptance Checklist (leaf GEN-UNTRACK.9 slice d)

- [x] **REPRODUCE / ISSUE** — the brief's census (`fixtures-census.tsv`) lists 16 `copy-of-generated` files under
  `scripts/fixtures/profile-consistency/div-capture-retention/`; `awk -F'\t' '$2=="copy-of-generated"'
  fixtures-census.tsv | grep -c div-capture-retention` = 16: 15 runtime copies each equal to the live file at its path
  (`plan.md`, 20:15Z) and `first-receipt.json`, a copy of the div case's receipt, a capture.
- [x] **ROOT CAUSE (WHY + WHERE)** — XTASK.13 n froze the probe's runtime (`probe_div_capture_retention.py` reads
  `runtime/<path>.frozen`; `grep -c '\.frozen' scripts/probe_div_capture_retention.py` = 5) when those files were
  tracked; `.7` and `.3` made the fragments, the excerpt and the prepared inputs outputs, and the receipt was always
  local capture evidence.
- [x] **FIX** — the manifest's `step` column and 15 `generated` rows; `write_fixture_copies.py --step`;
  `regenerate_sources.py` passes `--step sources`; `regenerate_pages.py` step 5 and `--pages`; `.gitignore` declares the
  15, `git rm --cached` takes them out, `git rm` removes the receipt copy; the probe states the three key sets; the
  toolbox rows, the book.
- [x] **ADDRESSED (verified)** — `REGENERATE-PAGES: 14 generator(s) run, every page written`; `--pages` 47;
  `FIXTURE-COPIES: 15 fixture(s) written, each equal to its pin`; a pin altered → rc=1 `PIN …/guest.elf.frozen: …`, `1
  of 15 row(s) refused; nothing written` (`red-pin.txt`), restored; the probe `DIV-CAPTURE-RETENTION: 12 tests / 0
  failures / 0 errors` (`probe.log`).
- [x] **NO REGRESSION** — `make sources` `14 generator invocation(s) run; 0 file(s) written, 127 already current`;
  GENERATED-UNTRACKED `ok (0 generated path(s) still tracked …)`; PROFILE-CONSISTENCY `ok (5 profile dossier(s)
  internally consistent)` with its self-test; `cargo test -p xtask` `47 passed; 0 failed`; the whole gate at the commit.
  None of the paths this slice changes is pinned by the 44 dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — the book (fixtures that copy generated files), the toolbox rows (`write_fixture_copies.py`,
  `regenerate_pages.py`), leaf `.9`, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.9 slice c)

- [x] **REPRODUCE / ISSUE** — at `9b4ab607`, `git ls-files scripts/fixtures/guest-gen/owned` lists 84 files, 42 of them
  `.expected.sexp`; with `frozen_owned.rooted`, `check_owned_guest(<frozen .s>, Assembler(frozen encoding))` gives `42
  equal, 0 differ` (`plan.md`): the deriver's output, tracked. The brief's census counted 28 of them.
- [x] **ROOT CAUSE (WHY + WHERE)** — XTASK.13 b4 and b5 froze the records with their sources (14 at `8aa34ba0`, as the
  live records then were: `git log -1 --format=%h -- …/d-fs-off.expected.sexp` = `8aa34ba0`); the brief's rule saw only
  a byte copy of today's generated file or a generator header, and the 14's sources had drifted: comparing at the
  fixture's last change (`historical-copies.tsv`) finds them, and no other (`grep -c . historical-copies.tsv` = 14).
- [x] **FIX** — `scripts/write_frozen_owned.py` and `scripts/fixtures/guest-gen/owned-records.tsv` (42 pins); the last
  stage of `regenerate_sources.py`; `.gitignore` declares the records, `git rm --cached` takes the 42 out; the corrected
  count (78) in the leaf, the book and the CHANGELOG.
- [x] **ADDRESSED (verified)** — fast path `FROZEN-OWNED: 42 record(s) written, already held their pins`; one record
  absent → `42 record(s) written, derived from their frozen sources, each equal to its pin`, `diff -r` against the
  pinned bytes empty; a pin altered → rc=1 `PIN …/m-mul.expected.sexp: … review the change in the author probes' terms,
  then re-pin the row`, nothing written (`red-pin.txt`); `make sources` `14 generator invocation(s) run; 0 file(s)
  written, 127 already current`.
- [x] **NO REGRESSION** — GENERATED-UNTRACKED `ok (0 generated path(s) still tracked …)`; `git ls-files
  scripts/fixtures/guest-gen/owned | wc -l` = 42, the frozen sources; no index-readers `none` row meets the 42
  (`index_corpus.named`); GUEST-GEN `416 pass / 0 fail`; `cargo test -p xtask` `47 passed; 0 failed`; the whole gate at
  the commit. None of the paths this slice changes is pinned by the 44 dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — the book (fixtures that copy generated files: the corrected count, slice c), leaf `.9`, the toolbox
  row (`write_frozen_owned.py`), `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.9 slice b)

- [x] **REPRODUCE / ISSUE** — the brief's census (`fixtures-census.tsv`) lists
  `scripts/fixtures/board-verdict/{contract-obligations,requirements,sources}.sexp` as `copy-of-generated`: byte copies
  of netboard's generated board documents, tracked; `git ls-files scripts/fixtures/board-verdict | wc -l` was 4 at
  `275407ae`, these 3 and the authored `board.sexp`.
- [x] **ROOT CAUSE (WHY + WHERE)** — XTASK.13 froze the board's documents for its self-tests before `.6` e2 made them
  outputs of `make sources` (`gen_board.py`), so the copies kept tracking what the live files no longer track.
- [x] **FIX** — three rows in `scripts/fixtures/generated-copies.tsv`; `.gitignore` declares the three; `git rm
  --cached` takes them out; the leaf, the book, the status files.
- [x] **ADDRESSED (verified)** — `make sources` `13 generator invocation(s) run; 0 file(s) written, 85 already current`;
  a pin altered → rc=1 `PIN scripts/fixtures/board-verdict/requirements.sexp: … review the change in the self-test's
  terms, then re-pin the row` (`red-pin.txt`), restored; GENERATED-UNTRACKED `ok (0 generated path(s) still tracked …)`.
- [x] **NO REGRESSION** — BOARD-GEN `12 pass / 0 fail`, BOARD-VERDICT `6 pass / 0 fail`, PLATFORM-GEN `15 pass / 0 fail`
  (`selftest-*.log`); no index-readers row meets the three (`index_corpus.meets`, every `none` row); the whole gate at
  the commit. None of the paths this slice changes is pinned by the 44 dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — the book (fixtures that copy generated files), leaf `.9`, `LIVE_STATUS.md`, `docs/TASK_TREE.md`,
  MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.9 slice a)

- [x] **REPRODUCE / ISSUE** — at `bc1e34bc` the brief's census (`fixtures-census.tsv`) lists 13 tracked fixtures under
  `scripts/fixtures/def-gen/definitions/riscv/` and `scripts/fixtures/exercise-coverage/definitions/riscv/` that are
  byte copies of the generated definition fragments (`copy-of-generated`): generated bytes, tracked.
- [x] **ROOT CAUSE (WHY + WHERE)** — XTASK.13 froze the fragments as copies before they were generated (`.7` made them
  outputs of `make sources`), so the copies kept tracking what the live files no longer track; and
  `probe_gc_parcel_guest.py` `check_cold` listed its frozen inputs with `git ls-files -z -- scripts schema` (`grep -n`
  at `bc1e34bc`: line 176), so an untracked copy would leave its cold tree.
- [x] **FIX** — `scripts/fixtures/generated-copies.tsv` (13 pinned rows); `scripts/write_fixture_copies.py`; the last
  stage of `regenerate_sources.py`; `.gitignore` declares the 13, `git rm --cached` takes them out; the cold probe lists
  through `index_corpus`; the index-readers ledger (the probe's row, the code listing `excluded`); the toolbox rows, the
  book, the status files.
- [x] **ADDRESSED (verified)** — `make sources` `13 generator invocation(s) run; 0 file(s) written, 82 already current`;
  `FIXTURE-COPIES: 13 fixture(s) written, each equal to its pin`; pin altered → rc=1 `PIN
  scripts/fixtures/def-gen/definitions/riscv/m.sexp: … review the change in the self-test's terms, then re-pin the row`
  (`red-pin.txt`); the cold probe after untracking rc=0, HEAD's rc=1 `composes 'risc…', but … does not exist`
  (`parcel-cold-head-red.txt`).
- [x] **NO REGRESSION** — DEF-GEN `56 pass / 0 fail`, EXERCISE-COVERAGE `23 pass / 0 fail`; GENERATED-UNTRACKED `ok (0
  generated path(s) still tracked …)`; the index-readers ledger emulated, `148 lines, 148 rows`, none unlisted or stale;
  GUEST-GEN `416 pass / 0 fail`; `cargo test -p xtask` `47 passed; 0 failed`; the whole gate at the commit. None of the
  paths this slice changes is pinned by the 44 dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — the book (fixtures that copy generated files), the toolbox rows (`write_fixture_copies.py`,
  `regenerate_sources.py`), leaf `.9`, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

