# GEN-UNTRACK: generated artifacts leave Git

## Metadata

- Tree ID: `GEN-UNTRACK`
- Status: `active`
- Roadmap lane: repository integrity (the director's rule of 2026-11-18, binding on every project)
- Created: `2026-11-23`
- Owner: repo-local workflow

## Goal

No generated artifact is tracked. Every generated destination is declared in the ignore rules, a
staged-file check in pre-commit and CI refuses one (forced additions included), each producer
writes into ignored on-volume storage, and every consumer (the crates, the books, the gates, the
credits) works from regenerated output, with recipes, required source inputs and concise outcomes
tracked. This is the director's rule of 2026-11-18 ("Global agent rule: generated artifacts stay out
of Git"), which supersedes this repository's practice of committing regenerable outputs
(`decision_generated-artifacts-are-never-tracked.md`).

## Non-Goals

- Rewriting published history. The generated blobs already on `origin/main` stay there, and any
  rewrite is the director's to coordinate (the rule's own words).
- Manufacturing durable evidence. A capture that cannot be replayed from tracked inputs (a live
  Sail run, a hosted CI run) is disclosed as unavailable for replay, never re-tracked.
- Deleting local outputs. Bytes leave tracking and stay in ignored storage on the repository's
  volume until the owning leaf's recipe can regenerate them.

## Acceptance Criteria

- `git ls-files` lists no path in a generated class; the repair ledger is empty and removed.
- `GENERATED-UNTRACKED` runs in pre-commit and CI and refuses a forced addition by name.
- A fresh clone builds, tests, builds both books and runs the gate after one documented
  regeneration step, with no network beyond what the gate already needs.
- Every credit and gate verdict that rested on a retained capture rests on a tracked concise
  outcome plus a regeneration command, or states that its replay is unavailable.
- Before the next push, the unpublished range is inspected for generated blobs and the result
  recorded (`.11`).

## Task Tree

- ID: `GEN-UNTRACK`
  Status: `active`
  Goal: the repository tracks no generated artifact, enforced at commit and in CI.
  Children: `GEN-UNTRACK.1`, `GEN-UNTRACK.2`, `GEN-UNTRACK.3`, `GEN-UNTRACK.4`, `GEN-UNTRACK.5`, `GEN-UNTRACK.6`, `GEN-UNTRACK.7`, `GEN-UNTRACK.8`, `GEN-UNTRACK.9`, `GEN-UNTRACK.10`, `GEN-UNTRACK.11`, `GEN-UNTRACK.12`, `GEN-UNTRACK.13`, `GEN-UNTRACK.14`

- ID: `GEN-UNTRACK.1` — **adopt the rule: census, policy, declared destinations, the repair ledger**
  Status: `done` (`2026-11-23` UTC, `SEMULITH-GU-0001`; evidence `target/gen-untrack/gu0001`)
  Goal: record the census of tracked generated outputs by class; adopt the rule in the agent
  bootstrap (`CLAUDE.md`, which `AGENTS.md` points to) and `COMMIT.md`, with the decision record as
  its canonical policy; declare every generated class in `.gitignore`; list the still-tracked paths in
  `doctrine/generated_repair_ledger.tsv`, one row per class with its tracked count and owning leaf.

  Result (`2026-11-23`, `SEMULITH-GU-0001`): census at `902df3fb`. Of 3,312 tracked files (the
  submodule aside), 1,188 are generated (11,059,791 B), 2,111 authored and 13 unclassified. A
  read-only census traced each producer's writes and drift checks; three of its claims were
  re-checked by hand (969 evidence files in 44 cases, `pub mod definition` compiled in, a CLI test
  reading `evidence/rv64gc-svade-v2/guest.elf`). 34 ignore rules declare the seven settled classes:
  evidence (924), reference captures (27), book, report and index pages (33), Rust modules and
  tables (9), board and platform outputs (8), outputs of acquired inputs (40), run receipts and
  records (14). Git decides 1,055 tracked paths by them, and each rule's count is the ledger's row:
  34 rows, total 1,055, owned by `.3` to `.8`. The other 133 (42 owned rv64gc expectations, 75
  fixtures, 16 navigation stubs) and the 13 unclassified are declared by `.8` to `.10`. The rule is
  in `CLAUDE.md` (which `AGENTS.md` points to), `COMMIT.md`, the decision record and the book page
  `working/generated-artifacts.md`. `RULES.md` is not edited: it is a frozen-in-place delivered input
  (`docs/provenance/planning-package-v0.2`), and `DELIVERY-PROVENANCE` refused the first attempt to add a rule
  there (`commit.log`), rightly. No tool reads `.gitignore`, and none consumes the ignore rules
  for its logic, so no tracked file changes state. Found by the census: `evidence/README.md` says
  "1013 present" where 969 are tracked, now owned by `.3`. The book index was regenerated for the
  new page; it is still tracked, and stays in sync with its generator until `.4`.
  promotion: declined (the decision record carries it).

- ID: `GEN-UNTRACK.2` — **`GENERATED-UNTRACKED`: the staged-file check, in pre-commit and CI**
  Status: `done` (`2026-11-23` UTC, `SEMULITH-GU-0002`; evidence `target/gen-untrack/gu0002`)
  Goal: a project doctrine (Rust driver behind a shim, like `TOOLCHAIN-PIN`) refuses an index entry
  that the repository's own ignore rules ignore, forced additions included, unless a ledger row
  covers it within that row's count; refuses a ledger that grows (a new row, a count that rises), a
  stale row (matching nothing tracked) and a row no ignore rule declares. It reads only the
  repository's `.gitignore` files, so it judges the same on every host. RED arms for each.

  Result (`2026-11-23`, `SEMULITH-GU-0002`): `xtask/src/check_generated_untracked.rs` behind
  `scripts/check_generated_untracked.sh`, registered as the 44th project doctrine, so it runs in the
  pre-commit hook and in CI through `make gate`. It judges the index: `git ls-files -ci
  --exclude-per-directory=.gitignore` and `git check-ignore --no-index -v`, with global excludes off
  and without optional locks, since a commit holds the index lock. It names a forced addition: under
  an owned rule through the index's additions over HEAD, under no row by its own path. It refuses a
  stale count with the number to write, a stale row, an undeclared row, a malformed row, and ledger
  growth, staged or anywhere along the ledger's first-parent history (CI fetches full history). It
  also refuses an ignore file changed but not staged. Fourteen self-test arms run against fresh
  fixture repositories, with the hook's repository variables dropped. On the real repository: green,
  1,055 owned by 34 rows, 1.8 s with the self-test. On a copy of the real index (`GIT_INDEX_FILE`,
  the real index's digest unchanged): RED, naming the forced capture and the forced `target/` file,
  and RED on a repair that forgot its row. The first version named only a count for an unledgered
  rule, against the rule's "by name"; fixed before landing. `REPOSITORY_VARIABLES` in
  `commit_unit.rs` is now `pub(crate)` and shared, not copied.
  promotion: declined (the decision record and the doctrine row carry it).

- ID: `GEN-UNTRACK.3` — **evidence and reference captures leave tracking (brief first)**
  Status: `done` (`2026-11-30`, `SEMULITH-GU-0031`; brief done `2026-11-23`, `SEMULITH-GU-0003`; slice a done, `SEMULITH-GU-0004`; b brief done, `SEMULITH-GU-0005`; b1 done, `SEMULITH-GU-0006`; b2 done, `SEMULITH-GU-0007`; b3 done, `SEMULITH-GU-0008`; c brief done, `SEMULITH-GU-0009`; c1 done, `SEMULITH-GU-0010`; c2a done, `SEMULITH-GU-0011`; c2b done, `SEMULITH-GU-0012`; c3 done, `SEMULITH-GU-0013`; c4 done, `SEMULITH-GU-0014`; c5 done, `SEMULITH-GU-0015`; c6 done, `SEMULITH-GU-0016`, slice c closed; d done, `SEMULITH-GU-0017`; e1 done, `SEMULITH-GU-0030`; e2 done, `SEMULITH-GU-0031`)
  Record: [retained verbatim](archive/GEN-UNTRACK-3.md#gen-untrack-3-record).

- ID: `GEN-UNTRACK.4` — **the generated book and report pages leave tracking**
  Status: `done` (`2026-11-25`, `SEMULITH-GU-0029`; brief done `2026-11-24`, `SEMULITH-GU-0018`; a1 done, `SEMULITH-GU-0019`; a2 done, `SEMULITH-GU-0020`; a3 done, `SEMULITH-GU-0021`, slice a closed; b done, `SEMULITH-GU-0022`; c done, `SEMULITH-GU-0023`; d done, `SEMULITH-GU-0024`; e brief done, `SEMULITH-GU-0025`; e1 done, `SEMULITH-GU-0027`; e2 done, `SEMULITH-GU-0028`; e3 done, `SEMULITH-GU-0029`, the leaf closed)
  Record: [retained verbatim](archive/GEN-UNTRACK-3.md#gen-untrack-4-record).

- ID: `GEN-UNTRACK.5` — **the generated Rust modules leave tracking and are regenerated before the build**
  Status: `done` (`2026-11-30`, e2 `SEMULITH-GU-0034`; brief `SEMULITH-GU-0032`, e1 `SEMULITH-GU-0033`. The title said
  "generated at build time"; the brief chose a regeneration step before the build, so it now says that.)
  Goal: `definition.rs`, `definition_rv64gc.rs`, `state.rs`, `state_rv64gc.rs`, `guests.rs`,
  `guests_rv64gc.rs`, the FP vectors and fixtures and the M vectors stop being tracked; the crates
  build them from tracked inputs (brief first: a build script, or a generation step under the
  already-ignored `generated/`).

  Brief result (`2026-11-30`, `SEMULITH-GU-0032`, evidence `target/gen-untrack/gu0032`):
  - The nine files come from eight invocations of five Python generators, with the arguments the doctrine drivers pass
    (`measure.py`). Written into scratch outputs, each is byte-identical to the tracked file under Python 3.14 (twice),
    3.12 and 3.11 (`measure.txt`). The eight take 1.17 s in all on 3.14, the largest 0.70 s, and read 1 to 448
    repository files each (an audit hook, `measure.json`); the tracked files were never written.
  - 26 lines in 13 files outside the generators and their doctrines name the paths (`readers.txt`):
    `snapshot_rv64gc.rs` `include_str!`s four modules, `floating.rs` the FP fixtures across crates, and the portability
    legs, `hosted_matrix.py`, `gate_report.py`, `selections.py` and `check_gc_contract_scope.py` use them by path. 9 pins
    in three evidence records name them with digests: both `gate.sexp` and `SEL-ROUTE-FLIP` (`pins.txt`).
  - In CI, `doctrines.yml` runs `make generated` before the gate; `rust.yml` and `portability.yml` compile the crates with
    no generation step (`ci.txt`).
  Choice: the nine files stay at their paths, ignored, and one documented step regenerates them before the build. Every
  reader and pin above keeps working unchanged, and a doctrine that compares a module with its generator keeps comparing
  the working copy. Rejected: a build script writing into `OUT_DIR`. It would move every path above, so the
  `include_str!`s, the readers and the evidence pins would change (gate records rewritten), and every cargo build would
  need Python. Also rejected for this leaf: a Rust port of the generators. That is the Rust-native shape for later, but it
  is a port of 2,855 generator lines plus their modules beside working, gated Python.
  Plan: e1, the regeneration step covers the eight invocations, `rust.yml` and `portability.yml` run it before cargo, and
  each crate's build script refuses a missing generated file by naming that step, where rustc would suggest creating the
  file by hand; the files are still tracked, so the step is proved equal on the real tree. e2, `git rm --cached` the
  nine, their nine ledger rows go, and a fresh clone of the staged tree runs the step, builds, tests and runs the gate.
  Containment first: the closed checklists of `.1` to `.4` moved verbatim to `archive/GEN-UNTRACK-1.md` (124,546 to
  85,837 B; `move.log`).
  Correction (`SEMULITH-GU-0033`): the brief first said seven invocations; there are eight (definition, state and guests
  twice each, then the FP and M vectors), as `measure.py`'s eight jobs and its 1.17 s total show. The leaf now says eight;
  the brief's commit message and changelog entry keep the old number.

  Slice e1 (`2026-11-30`, `SEMULITH-GU-0033`, evidence `target/gen-untrack/gu0033`): `scripts/regenerate_sources.py` (`make
  sources`) runs the eight invocations with the drivers' arguments. Every generator writes into scratch under `target/tmp`,
  a file is installed by rename only when missing or stale, and nothing is installed unless every invocation succeeded.
  The first version wrote each file unconditionally: on the real tree all nine came back byte for byte but with new
  modification times (`run-real.txt`). That would make cargo recompile both crates after every run, and `make check` is to
  run the step first. Its controls also showed that a failure left earlier invocations installed beside the failing one,
  and `gen_definition.py` pins the state descriptor by digest, so half an update could pair a fresh pin with a stale
  module. In a scratch clone (`controls.sh`, `controls.txt`): all current, `0 file(s) written, 9 already current` with
  mtimes kept; one file removed, then one made stale, `1 file(s) written` and no tracked file changed; an unparseable state
  descriptor, rc=1, `nothing installed`, mtimes kept. Each crate's `build.rs` refuses a missing generated file by naming
  `make sources`. Before, rustc's help said to create the file by hand (`before.log`); after, rc=101 with the step for either
  crate, and rc=0 when nothing is missing (`guard.sh`, `guard.txt`). `rust.yml` and both compiling jobs of `portability.yml`
  run `make sources` first. `make sources` is a target of its own, not yet a prerequisite. While the nine are tracked, a
  target that refreshed them would update the working copies the generator doctrines judge and hide a stale tracked one;
  e2 adds the prerequisites as it untracks. Every input the generators read is tracked (`inputs-tracked.txt`: 561 files,
  of them six byte-code caches of tracked modules), and none reads another's output.
  Found for e2: `gate_report.py` judges each `covers` row with `_covered_digest`, which hashes only what `git ls-files`
  lists (`_tracked`). The two `gate.sexp` records cover `guests.rs` and `guests_rv64gc.rs`, so untracked, those recorded
  runs would read as moved. e2 counts the regenerated sources as held. `gate_report.py` is a pinned input of the retained
  case `rv64gc-signed-div-truncation-v2`; its pin already differs from the live file (17 commits since the capture),
  and `review_div_policy.py` reads `satisfied — 11 of 11 legs`, so the change is judged as before.

  Slice e2 (`2026-11-30`, `SEMULITH-GU-0034`, evidence `target/gen-untrack/gu0034`): `git rm --cached` takes the nine out of
  the index; they stay on disk, ignored, byte for byte (`bytes-before.sha256`), and their nine ledger rows go: 62 generated
  paths remain tracked, in 16 rows. `_tracked` in `gate_report.py` adds the generated sources present on disk, read from
  `regenerate_sources.SOURCES`. RED with the old function: the scalar report's `G-REGRESSION` and `G-PORTABILITY` and the
  GC report's `G-PORTABILITY` turn from green to open; with the new one, all five reports are byte-identical to the
  tracked-era ones (`red-reports.txt`), and `gate_report.py --self-test` reads `58 pass / 0 fail`. `check`, `clippy`,
  `test`, `gate`, `bench` and `generated` depend on `sources`. The commit chain's focused set runs `make sources` first
  (31 entries): it ran rustfmt, clippy and the tests before `make book`, whose regeneration would have refreshed a module
  left stale by an edited descriptor after the tests had compiled it, and before the drift doctrines could see it. A
  fresh clone of the staged tree (`make_e2_clone.sh`: tree `2d454e2d`, none of the nine on disk, status clean;
  `run_e2_clone.sh`, `run-e2-clone.txt`): a bare `cargo build -p semulith-verify` stopped at both crates' build scripts,
  rc=101, naming the missing files and `make sources`; `case_outcome.py --regenerate` rebuilt 300 files in 44 of 44 cases;
  `make generated` wrote the 9 sources and 13 pages, each source byte-identical to this host's (`sha256 -c`, 9 OK), and
  Git saw no change; the whole gate passed (rc=0, 1,337 s) and `cargo test --all` passed 548, failed 0.

- ID: `GEN-UNTRACK.6` — **the board and platform outputs leave tracking**
  Status: `done` (`2026-12-01`, e2 `SEMULITH-GU-0037`; brief `SEMULITH-GU-0035`, e1 `SEMULITH-GU-0036`)
  Goal: the seven `gen_board.py` outputs and `platform.sexp` of `profiles/netboard-lab-v0`, and the
  xtask test that reads two of them.

  Brief result (`2026-11-30`, `SEMULITH-GU-0035`, evidence `target/gen-untrack/gu0035`):
  - The eight files come from two generators, run as BOARD-GEN and PLATFORM-GEN run them (every `profiles/*/board.sexp`).
    Written into scratch with `--out-dir`, each is byte-identical to the tracked file under Python 3.14 (twice), 3.12 and
    3.11 (`measure.py`, `measure.txt`). Each takes about 0.10 s. `gen_board.py` reads 22 repository files, `gen_platform.py`
    141, of them 121 under `profiles/rv64i-lab-v0` for the pinned dossier's digest (an audit hook, `measure.json`). Both
    write the board's path into their outputs, so both read the real board directory and only `--out-dir` may move.
    `gen_platform.py` reads one of `gen_board.py`'s outputs, `contract-obligations.sexp`. In a scratch board directory
    holding only `board.sexp` it refuses, rc=2, naming `gen_board.py` as the step to run first; after `gen_board.py` it
    passes, rc=0. The order is fixed: the board's seven, installed, then the platform export.
  - Readers by path (`readers.txt`): the unit book includes `map.md` and `platform.sexp`; 11 FACT-OWNERSHIP rows name the
    eight; the xtask test `the_renderer_round_trips_the_rendered_catalogues` reads `requirements.sexp` and
    `contract-obligations.sexp`; the board's dossier links `map.md`, `hardware.sexp` and `platform.sexp`. No gate record
    covers a path under the board, and no evidence pin names one. CI runs `make sources` before `cargo test --all`
    (`rust.yml`) and `make generated` before the gate (`doctrines.yml`).
  - Readers by population (`populations.py`, `populations.txt`): the tools hold 58 `ls-files` lines, every one classified,
    and the skip rule's `git grep --cached`. Nine readers stop judging some of the eight once they leave the index:
    DOSSIER-SCHEMA (7), SOURCE-FORMAT (8), CITATION-QUOTES (8), SEMANTICS and UNIT-COMPOSITION (`encoding.sexp`),
    PROSE-SPACING and LIVE-DOC-CURRENCY (`map.md`), and three xtask corpus tests (`records.rs` 2, `schema.rs` 7,
    `sexp.rs` 7). Most of that loses no judgment. CITATION-QUOTES judges 0 quotes in them (`citations.py`,
    `citations.txt`). The board's encoding has the same composition forms as `rv64i-lab-v0`'s (`encoding-forms.txt`), so
    UNIT-COMPOSITION and SEMANTICS judge the same union there. RECORD-SCHEMA finds catalogues on disk (`rglob`), so it
    keeps validating `requirements.sexp` and `contract-obligations.sexp`. `gen_board.py` validates `composition.sexp` and
    `hardware.sexp` against their schemas as it writes them, and `gen_platform.py` validates `platform.sexp`. `map.md`
    leaves the Markdown readers as `.4`'s generated pages did. Two losses are real. `sources.sexp` and `encoding.sexp`
    are schema-validated by DOSSIER-SCHEMA alone, because `compose_resolved` validates only the manifest. And the three
    xtask tests lose the only tracked instance of each of three schemas (`composition`, `hardware`, `platform`), so the
    Rust schema layer's parity test would hold no document of them and stay green.
  Choice: as in `.5`, the eight stay at their paths, ignored, and `make sources` regenerates them. An xtask test reads
  two of them, so the step that precedes `cargo test` must write them; `make generated` and `make book` already depend on
  it. Every reader by path keeps working unchanged. Cost, measured: `gen_platform.py` refuses a stale `dossier-sha256`
  pin, so an edit under `profiles/rv64i-lab-v0` now refuses `make sources` until the board is re-pinned, where today only
  the commit's gate refuses it. That fired on 4 of 203 commits since 2026-10-30, and each of the 4 re-pinned the board
  (`git log --since=2026-10-30 -- profiles/rv64i-lab-v0`). Rejected: the platform export in `make generated`. `rust.yml`
  runs only `make sources` before the tests, so the parity test would lose its only platform document there. Also
  rejected: moving the eight under `target/`. The includes, the ownership rows, the test and the dossier links would all
  move, and the export names its inputs by path, so its bytes would change too.
  Plan: e1, the eight still tracked. `regenerate_sources.py` runs `gen_board.py` into scratch beside its existing eight
  invocations, installing only stale files and nothing at all if one fails, then runs `gen_platform.py` likewise. If the
  platform export fails, the board's seven stay installed, the step says so and exits 1, and PLATFORM-GEN names the stale
  export. `compose_resolved` validates each composed catalogue against its schema as it writes it and refuses by name,
  with a RED control. The step is proved equal on the real tree: 0 written, mtimes kept. e2: `git rm --cached` the eight
  and drop their eight ledger rows. The three xtask corpus tests count the regenerated outputs and refuse a listed one
  that is absent, naming `make sources`. Record DOSSIER-SCHEMA's and SOURCE-FORMAT's counts before and after. The
  dossier says `make sources` writes the three files it links. A fresh clone of the staged tree builds, tests and runs
  the gate.
  Found: DOSSIER-SCHEMA's ok line prints its internal marker, `ok (345 __SKIPPED__ 6 (…))`. The shell driver printed it
  the same way before the port (`git show 258c10f6^:scripts/check_dossier_schema.sh`), so it is old and cosmetic; owned
  as `XTASK.25`. Found for `.8`: three of its files sit under `profiles/rv64i-lab-v0`, so untracking them moves that
  dossier's digest, and the board's pin with it (noted in `.8`).

  Slice e1 (`2026-11-30`, `SEMULITH-GU-0036`, evidence `target/gen-untrack/gu0036`): `scripts/regenerate_sources.py` runs
  in two stages. The first holds the eight crate invocations and, per board, `gen_board.py --board-dir <board>` with
  `--out-dir` in scratch; it is installed whole or not at all. The second runs `gen_platform.py` likewise, after the first
  is installed, because it reads the composed obligations from the board's directory. The artifact names come from the
  generators' own constants (`gen_board.ARTIFACTS`, `gen_platform.ARTIFACT`), and `SOURCES` keeps the crates' list that
  `gate_report._tracked` reads. On the real tree: `10 generator invocation(s) run; 0 file(s) written, 17 already current`,
  and the 17 files keep their `st_mtime_ns` (`run-real.txt`, `mtimes-*.txt`). In a scratch clone (`controls.sh`,
  `controls.txt`): a fresh clone writes the crates' 9; with every file current, 0 are written and the board's mtimes are
  kept; two missing board outputs, then one stale one, are rewritten byte-identically to HEAD; a stale dossier pin (an
  edit under `profiles/rv64i-lab-v0`) exits 1 with the first stage installed and the platform export not, and once the
  pin holds again the next run writes it; an unparseable board definition exits 1 with nothing installed, a missing crate
  file included; no scratch is left. `compose_units.compose_resolved` now holds each composed catalogue to its
  same-named schema and refuses one by name. Before, a frozen board tree whose part requirement lacks `obligation_ids`
  generated seven artifacts, rc=0, while the schema judge refused the composed `requirements.sexp`, rc=1
  (`badpart.sh`, `badpart-before.txt`); after, the generator refuses it, rc=2, naming the file (`badpart-after.txt`).
  The composer's own self-test built requirements with no obligation id, which the schema refuses
  (`probe_validate_composed.txt`). Its fixture now names one, and it gains that refusal as a RED arm: 10 pass, and 9
  pass / 1 fail with the check withdrawn. BOARD-GEN's self-test gains the same refusal as a RED arm over its frozen tree,
  whose composed catalogues validate (`probe_frozen_tree.txt`): 12 pass / 0 fail, and 11 pass / 1 fail with HEAD's
  composer swapped in and restored by sha256. No gate runs the composer's self-test (`git grep`: one task record names a
  hand run), so BOARD-GEN's arm is the one that holds the refusal at every commit. An edit to `gen_board.py`'s docstring
  changed three tracked outputs, because they carry the generator's digest; it was reverted, and the docstring line moves
  to e2, when those outputs are untracked.

  Slice e2 (`2026-12-01`, `SEMULITH-GU-0037`, evidence `target/gen-untrack/gu0037`): `git rm --cached` takes the eight out
  of the index. They stay on disk, ignored, byte for byte (`bytes-before.sha256`, 8 OK), and their eight ledger rows go:
  54 generated paths remain tracked, in 8 rows. The six index-scoped doctrines whose counts include them drop exactly as
  the brief predicted (`before-*.txt`, `after-*.txt`): DOSSIER-SCHEMA 345 to 338 and SOURCE-FORMAT 409 to 402 (the
  seven `.sexp`; SOURCE-FORMAT counts what it parses, and `map.md` is only screened), UNIT-COMPOSITION 3 to 2 and
  SEMANTICS 14 to 13 (the board's encoding), PROSE-SPACING 144 to 143 and LIVE-DOC-CURRENCY 620 to 619 (`map.md`). The
  three xtask corpus tests now read `harness::sexp_corpus`: the index's `.sexp` files and the `.sexp` files
  `regenerate_sources.py --list` names, sorted, each once. `harness::regenerated_sexp` fails a test by name, with the
  step, when a listed file is absent, and the round-trip test calls it before reading two of them by path. Untracked, the
  old corpus would have held 707 files; the new one holds 714, the same set as HEAD's (`corpus-sizes.txt`), so the
  manifest, hardware description and export stay the only documents of their schemas in the Rust schema layer's parity
  test. On the real tree the four tests pass (`tests-real.txt`). `gen_board.py`'s docstring names the composer's refusal
  and the step (deferred from e1); `make sources` rewrote the three untracked outputs that carry its digest, and Git saw
  no change. The board's dossier says its generated files are written by `make sources`, so its links resolve on a
  checkout after the step, not on the hosted web view; both unit-book pages that include them say the same.
  A fresh clone of the staged tree (`make_e2_clone.sh`: tree `9dc65568`, none of the eight on disk, status clean;
  `run_e2_clone.sh`, `run-e2-clone.txt`): with the crates' files written and the board's eight absent, the four tests
  fail, rc=101, each naming `make sources` and the 7 missing `.sexp` files (`map.md` is not a corpus file);
  `case_outcome.py --regenerate` rebuilt 300 files in 44 of 44 cases; `make generated` wrote the board's 8 and 13 pages,
  and Git saw no change; the whole gate passed (rc=0, 1,509 s), `cargo test --all` passed 548, failed 0, and `make book`
  passed. Against `bytes-before.sha256`, 5 of the 8 matched. The other 3 are the outputs that carry `gen_board.py`'s
  digest, and each differs from HEAD's only in that line: the manifest was taken before the docstring edit. The clone's
  eight equal this host's current eight byte for byte (`bytes-compare.txt`, 8 equal).

- ID: `GEN-UNTRACK.7` — **outputs of acquired inputs: the ISA fragments and the retained spec excerpts**
  Status: `done` (`2026-12-01`, c `SEMULITH-GU-0045`; brief `SEMULITH-GU-0038`, slice a brief `SEMULITH-GU-0039`, a1
  `SEMULITH-GU-0040`, a2 brief `SEMULITH-GU-0041`, a2 measurement `SEMULITH-GU-0042` (the brief's choice replaced), a2
  `SEMULITH-GU-0043`, b `SEMULITH-GU-0044`)
  Goal: the 10 `definitions/riscv/*.sexp` fragments (from fetched riscv-opcodes) and the 30
  `profiles/rv64gc-lab-v0/retained/*.html` excerpts (from acquired spec pages) regenerate from their
  pinned, digest-checked acquisitions; what rests on them states the acquisition it needs.

  Brief result (`2026-12-01`, `SEMULITH-GU-0038`, evidence `target/gen-untrack/gu0038`):
  - Both classes regenerate byte for byte from the acquisitions on this host. In a scratch clone with the opcodes
    acquisition linked in, `gen_fragments.py` rewrote the 10 fragments with no change against HEAD under Python 3.14,
    3.12 and 3.11, about 0.27 s each; without the acquisition it refuses, rc=2, naming `scripts/fetch_references.sh`
    (`measure_fragments.sh`, `measure-fragments.txt`). `--emit` of all 30 excerpts (stdout only) equals the tracked file and
    the digest each module pins (`retained_sha256`, `RETAINED_SHA`) under the same three, 1.36 s in all
    (`measure_retained.py`, `measure-retained.txt`).
  - Neither acquisition is yet a recipe a fresh clone can rely on. `fetch_references.sh` fetches the 24 opcodes files from
    `raw.githubusercontent.com/riscv/riscv-opcodes/master` and checks each against its pinned sha256: the files are
    pinned, the branch moves, and its own comment records one upstream relocation already. While the fragments are
    tracked nothing builds from the network; untracked, a clone's `make sources` would depend on `master` still holding
    those bytes. Of the 21 pages the retain modules pin, 19 are also pinned by a `sources.sexp`, which `fetch_sources.sh`
    acquires from the versioned `docs.riscv.org/reference/isa/v20260120` into `target/sources/<profile>`; two licence
    pages (`unpriv/colophon.html`, `priv/priv-preface.html`) are in no ledger. And the retain modules read
    `.materials/riscv/pinned-v20260120/` (73 files on this host), which no tracked script writes (`page-pins.txt`).
  - Readers (`populations.txt`): the gate records cover `definitions` by path in 11 rows of the two `gate.sexp`, and
    `gate_report._tracked` hashes only what is held, so untracked fragments would read those recorded runs as moved, as
    `.5` e2 found for `guests.rs`; the fragments are the only documents of `schema/fragment.sexp`; SOURCE-FORMAT,
    CITATION-QUOTES, the reader corpus and the xtask reader-parity test list them from the index. 45 tracked files pin an
    excerpt by path. `gen_definition.py` composes the fragments, so the crates' generated sources need them first.
  Choice: untrack both, and make each acquisition an immutable, digest-checked recipe a fresh clone runs before
  `make sources`, as `make vendor` acquires the cargo dependencies (`decision_acquired-inputs-are-fetched-by-pin.md`).
  Rejected: tracking the acquired third-party files instead (the rule keeps dependency declarations, not dependencies,
  and the cargo store and the chipdoc corpus already stay out of Git), and keeping the outputs (prior tracking is no
  exemption).
  Plan: a, with both still tracked: pin the opcodes acquisition to the upstream commit that holds the pinned bytes and
  fetch from it; add the two licence pages to a ledger; one acquisition step lands every pinned page where the retain
  modules read; a scratch acquisition from nothing reproduces every pinned digest (network). b: `gen_fragments.py` joins
  `make sources` first, refusing by name without the acquisition; the excerpts join the regeneration; `_tracked` counts
  the regenerated fragments, so the 11 `covers` rows hold; CI acquires before it builds. c: untrack the 40, drop the two
  ledger rows; a fresh clone acquires, builds, tests and gates; an unavailable acquisition is disclosed, never re-tracked.

  Slice a brief (`2026-12-01`, `SEMULITH-GU-0039`, evidence `target/gen-untrack/gu0039`). Defect, found and owned here: the
  opcodes acquisition no longer reproduces its pins. Reproduce: `fetch_references.sh` fetches each file from
  `raw.githubusercontent.com/riscv/riscv-opcodes/master/<path>`; upstream's commits of 2026-11-24 and 2026-11-25 (`5e641d2`,
  CSR XLEN classification; `0a7bd76`, floating-point operand names) changed 8 of the 23 pinned files (`arg_lut.csv`,
  `constants.py`, `csrs.csv`, `rv64_d`, `rv64_f`, `rv_c_d`, `rv_d`, `rv_f`; `moved-pins.txt`). Impact: a host without
  `target/refs/riscv-opcodes` fails eight digest checks and cannot regenerate the fragments. That is harmless while they
  are tracked, and fatal for a fresh clone's build once they are not. In a scratch clone of the upstream (`riscv-opcodes`,
  793 commits; its own toplevel checked), `find_opcodes_commit.py` walked the 546 first-parent commits of its HEAD: 6, from
  `bf6a8a47` (2026-08-19) to `6c98418f` (2026-09-16), hold all 23 pinned files byte for byte at the paths the fetch maps
  them to, and HEAD does not (`find-commit.txt`); the acquired copies on this host equal every pin. The pin: `f5befa29`
  (2026-09-11), `master`'s tip on the ledger's retrieval date, 2026-09-14. Staying on it is also the modelling choice:
  upstream's new tables are a deliberate re-pin, never a drift. What a1 changes, measured: the `encoding_source`
  construct and `dossier_sexp`'s mapping have no commit field (a new anchored pattern moves `LIVE_FACETS`); both
  profiles' `references.sexp` gain it, and `rv64i-lab-v0`'s is inside the dossier digest the board pins, so the board is
  re-pinned in the same commit; the fetch reads the commit from the ledger; and an acquisition of the encoding files
  alone, without the Sail and Spike references the rest of `fetch_references.sh` builds, proves the pin from nothing.
  a2: the two licence pages enter a ledger, and one step acquires every page the retain modules pin where they read it.
  Correction (`SEMULITH-GU-0040`): the brief said 8 of the 23 pinned files moved on `master`; a live fetch shows 9
  (`repro-fetch.txt`): `encoding.h` too, which the brief's diff pathspec left out. The brief's commit message and changelog
  entry keep the old number.

  Slice a1 (`2026-12-01`, `SEMULITH-GU-0040`, evidence `target/gen-untrack/gu0040`): `fetch_references.sh` fetches every
  encoding file from one upstream commit, `RISCV_OPCODES_COMMIT=f5befa29…`, never from a branch; `--encoding-only` runs only
  the encoding section and the fragments' agreement, with no reference model and no C++ toolchain, and an unknown option
  is refused. The brief's plan put the commit in the ledgers. Measured, that cost too much: with a `source_commit` field in
  `schema/references.sexp`, `credit_records.current_credits` read 42 of the 46 rv64gc credits `lapsed`, each for one
  reason, `manifest input schema/references.sexp: SHA256 differs`, and the CPU-SYSTEM report's G-TRACE turned from green
  to open and unowned (`gate_report --self-test` 56 pass / 2 fail). The schema, the mapping, both ledgers and the board's
  re-pin were reverted, and all 46 credits read `current` again. The commit is where to fetch from, like the path mapping
  the script already holds, and not what the bytes are, so it lives in the script, and the ledgers' digests stay the pins.
  A second defect surfaced and is fixed: from nothing, one profile's acquisition crashed in `gen_fragments.py` (no
  `rv_zicsr`), because the fragments read tables both ledgers pin. The fragments' check now waits, naming the missing
  tables, until every pinned table is present. In a scratch clone with no `target/refs` (`prove_from_nothing.sh`,
  `prove-from-nothing.txt`): `--encoding-only rv64i-lab-v0` fetched 6 and matched, its fragments' check pending;
  `--encoding-only rv64gc-lab-v0` fetched the other 17, 22 matches, and the fragments agree, unchanged; the same script
  fetching from `master` fails both profiles, rc=1, by name. The CHANGELOG was sharded first (64,922 to 49,147 B, 30 entries
  to `shard-0429.md`, `shard.txt`).

  Slice a2 brief (`2026-12-01`, `SEMULITH-GU-0041`, evidence `target/gen-untrack/gu0041`): the pages cannot be re-acquired.
  No credit manifest pins a `sources.sexp` ledger, its schema or a retain module (`git grep` over `evidence/`: 0 each), so
  either route was open. But the versioned site serves none of the 21 pinned pages byte for byte today: every fetch is
  HTTP 200 and differs from its pin, while this host's untracked cache `.materials/riscv/pinned-v20260120/` holds all 21
  (`measure_pages.py`, `measure-pages.txt`). The site re-rendered: 20 pages differ only in the theme's build hash
  (`<meta name="antora-ui-version">`, `a7f720f0…` pinned, `3a2643c8…` served) and are rebuilt exactly by restoring it; the
  21st, `priv/priv-intro.html`, also gained a dark-mode class on one image (`measure_chrome.py`, `measure-chrome.txt`).
  Nothing normative changed in the pages measured, yet the excerpts are bound to the pinned page bytes by design:
  `retain_statements` refuses a page whose digest differs ("RVI-A pin differs"), all 27 from today's pages
  (`measure-excerpts-fresh.txt`). A rebuild recipe of presentation edits would break at the next re-render.
  Choice: the 30 excerpts follow `decision_captured-evidence-stays-local.md`, as `.3` did for the captures: untracked, the
  bytes kept on this volume, each pinned by the digest its module already holds; a clone reads them as unavailable here,
  which `--verify` already reports (rc=2); the published history keeps their blobs. The pages' cache is unique source
  data on this host and is kept. Rejected: a reconstruction recipe (fragile, and it manufactures bytes the upstream no
  longer serves), and keeping the excerpts tracked (prior tracking is no exemption). a2 is therefore no acquisition step:
  it is the excerpts' unavailable path, measured on a simulated clone before `c` untracks them.

  Slice a2 measurement (`2026-12-01`, `SEMULITH-GU-0042`, evidence `target/gen-untrack/gu0042`): the brief's choice is
  refuted and replaced. In a scratch clone of HEAD without the 30 excerpts (`make_clone.sh`, `measure_readers.sh`,
  `measure-readers.txt`), the four `--verify` runs say `unavailable` (rc=2), as predicted, but the excerpts are inputs
  too: `case_outcome.py --regenerate`, which a fresh clone runs before `make generated`, refuses at its first case
  (`rv64gc-alu-imm-v3`'s declared tool cannot read `retained/rvi-rv32i-statements.html`; `prepare-clone.txt`), so no
  case's declarations are rebuilt: credits read 4 current and 42 unavailable, REQUIREMENT-STATUS refuses with 42 drift,
  and DIV-POLICY refuses. A clone without the excerpts would check none of the 44 cases; today it checks all 44. And the
  served pages still yield them: each of the 30, emitted by its module's own transformation from the 21 pages served
  today with only the page-digest comparison skipped, equals the digest its module pins (`measure_served_spans.py`,
  `measure-served-spans.txt`, 30 of 30). The re-render touched no quoted statement.
  Defect, found and owned here: the brief's "no credit pins a retain module" came from an index-scoped census (`git grep`
  over `evidence/`), blind to the 44 dependency manifests `.3` untracked. Every one pins `scripts/retain_div_statement.py`
  and `scripts/experiment_artifacts.py`, so a change to either lapses every case credit on this host. Fixed: the census
  reads the disk (`grep` over `evidence/*/dependencies.sexp`), and `MEMORY.md` carries the guard.
  New choice: the excerpts leave tracking and regenerate from the versioned pages as served, which is point 1 of
  `decision_acquired-inputs-are-fetched-by-pin.md`. Each excerpt's own digest, already pinned by its module, binds the
  result. The page's digest becomes provenance, still checked where the pinned cache is present (this host). A re-render
  that changes a quoted statement is a named refusal, never a re-track, and the cache stays. The pages stay untracked
  (`materials/RVI_M_RETENTION.md`: the licence covers the manual text, not the website). Rejected: the unavailable path
  (a clone would check none of the 44 cases). Plan: a2, one step writes each excerpt from the acquired pages
  (`fetch_sources.sh`'s `target/sources/<profile>`, the two licence pages added to `rv64gc-lab-v0`'s ledger) and checks it
  against its module's pin, leaving `scripts/retain_div_statement.py` unchanged; the fresh-clone recipe runs it before
  `case_outcome.py --regenerate`. Then b and c as planned.

  Slice a2 (`2026-12-01`, `SEMULITH-GU-0043`, evidence `target/gen-untrack/gu0043`): `scripts/regenerate_excerpts.py`
  writes the 30 excerpts, its job list read from the four retain modules. Each page comes from the cache when the cache
  holds its pinned bytes, which runs the module's transformation unchanged; otherwise from the pages `--acquire` fetched
  into `target/sources/retained-pages/`. For one call, `page_digests_as_provenance` then keeps each relaxed module's byte
  bound and drops only its digest comparison, and the excerpt must equal its module's pin. A cache page that differs from
  its pin is refused. An excerpt present with its pinned bytes is current and reads no page, so a clone with the excerpts
  tracked needs no network; `--rebuild` regenerates every one anyway. Everything is generated before anything is
  installed, and a file is installed by rename only when its bytes differ. Exit 0, 1 refused, 2 a page unavailable.
  `scripts/retain_div_statement.py` is unchanged. The probe `scripts/probe_excerpt_regeneration.py` (15 synthetic controls,
  7 mutations) joins PROFILE-CONSISTENCY's self-test, and hosted CI runs the step before `case_outcome.py --regenerate`.
  On a scratch clone with the excerpts removed and no cache (`prove_on_clone.sh`, `prove-on-clone.txt`): without an
  acquisition the step is unavailable, rc=2, naming `--acquire`; with it, 30 written from the served pages, equal to HEAD;
  the four `--verify` runs rc=0; `case_outcome.py --regenerate` rebuilt 300 files in 44 of 44 cases, and the readers read
  as on any clone (credits 4 current and 42 unavailable, REQUIREMENT-STATUS ok, DIV-POLICY rc=0).

  Slice b (`2026-12-01`, `SEMULITH-GU-0044`, evidence `target/gen-untrack/gu0044`): `make sources` writes the ten fragments
  first, as a stage of their own installed whole or not at all, because the profiles' encodings compose them.
  `gen_fragments.py` checks the acquisition before reading a table (`check_acquisition`): every table it reads must be
  pinned by a ledger, a regular file, and equal to its pin. Absent is rc=2, naming `make refs`; differing, unpinned or
  linked is rc=1; two ledgers pinning one table twice are refused. It gains `--out-dir`, and its root no longer comes from
  `git rev-parse`. `make refs` runs `fetch_references.sh --encoding-only` for both profiles; a present table is only
  re-checked. That script's fragment check now generates into scratch, behind an empty-path guard, instead of rewriting
  `definitions/`. `regenerate_sources.covered()` lists the generated files the gate records cover by path, the crates'
  sources and the fragments, and `gate_report._tracked` counts each one present. The probe
  `scripts/probe_fragment_acquisition.py` (10 controls, 5 mutations) joins PROFILE-CONSISTENCY's self-test, and every CI
  job that runs `make sources` runs `make refs` first. On a scratch clone with no acquisition (`prove_on_clone.sh`,
  `prove-on-clone.txt`), the probe's counts are the same as here. `make sources` stopped, naming `make refs`, with nothing
  installed. `make refs` fetched 23 files, and `make sources` then wrote 17 with the fragments current. With the ten
  untracked and removed, it wrote them equal to HEAD, and the `definitions` digest went from `a92ce734…` back to the
  pinned `bb41ed1e…`; HEAD's `_tracked` would have left it at `a92ce734…`.

  Slice c (`2026-12-01`, `SEMULITH-GU-0045`, evidence `target/gen-untrack/gu0045`): `git rm --cached` takes the 10
  fragments and the 30 excerpts out of the index. They stay on disk, ignored by the rules `.1` declared, byte for byte
  (`bytes-before.sha256`, 40 OK), and their two ledger rows go: 14 generated paths remain tracked, in 6 rows, all `.8`'s.
  Of the index-scoped readers the brief listed (`populations.txt`), SOURCE-FORMAT drops from 402 to 392, the ten
  fragments (it parses no HTML); CITATION-QUOTES judges 233 quotes before and after, since no fragment holds a citation;
  SEAM-INTEGRITY's 2,570 boxes are unchanged (`before-*.txt`, `after-*.txt`). The xtask corpus reads the index and
  `regenerate_sources.py --list`, which names the fragments since b: 714 files before and after, the same set
  (`corpus-sizes.txt`), so the fragments remain the documents of `schema/fragment.sexp` in the schema layer's parity
  test. The credits hash the bytes on disk (`credit_records.py`, `read_bytes`), and the 44 dependency manifests that pin
  an excerpt still match: 46 of 46 credits current (`credits-after.txt`). No gate record covers an excerpt: the three
  `gate.sexp` cover `definitions`, the crates' sources and the profiles' `act4` and `workload` only.
  `scripts/compare_readers.py` still lists the index alone, but no gate or workflow runs it. The book, the Makefile's
  fresh-clone order and two xtask comments say where the 40 come from. The live file stood at 130,635 B of its 131,072 B
  ceiling, so the closed `.3` and `.4` records, from each Goal line on, moved verbatim to archive part 3 (72,295 B;
  `move_closed_records.py`, `move.log`), each leaf keeping its ID and Status lines and a pointer.
  The proof on a scratch clone of the staged tree (`make_c_clone.sh`, tree hash equal to the staged one; `run_c_clone.sh`)
  found two defects the tracked copies had hidden, both fixed in this slice. Run 1 (`run-c-clone-1.txt`): `make refs`
  failed, because `fetch_references.sh` 4b counted an absent fragment as drift; and `case_outcome.py --regenerate` refused
  at its first case, because the cases' assembler (`matched_gpr_image.canonical_guest_assembler`) reads the GC profile's
  encoding, which composes the fragments, while the documented order ran `make sources` only after the cases. Now 4b reads
  an absent fragment as pending (`make sources` writes it from the same checked tables) and one present with other bytes
  as drift, and the fresh-clone order is `make refs`, `make sources`, `regenerate_excerpts.py --acquire`,
  `case_outcome.py --regenerate`, `make generated`: in `doctrines.yml`, the Makefile, `evidence/README.md`, the book and
  MEMORY. Run 2 (`run-c-clone.txt`), no acquisition: `make sources` rc=2 naming `make refs`; `make refs` rc=0, 23
  fetched, the fragments pending; `make sources` 27 written; `make refs` again, both profiles `MATCH`; with `m.sexp`
  altered, rc=2 `DIFFERS … m.sexp`, and `make sources` restored it equal; the excerpts 30 written from the served pages,
  each equal to its pin; the cases 300 files in 44 of 44; `make generated` rc=0; the 40 equal to this host's bytes (40 OK)
  and Git saw no change. Then the whole gate as the pre-commit hook
  runs it, rc=0 in 1,159 s (`all doctrines green`), `cargo test --all` 548 passed and 0 failed in 14 results (as this
  host's last chain), and `make book` rc=0; Git still saw no change. Hosted CI's doctrines job runs the same order on a
  fresh checkout, so a check that again read an absent fragment as drift would fail there.

- ID: `GEN-UNTRACK.8` — **run receipts and records**
  Status: `done` (`2026-12-02`, c `SEMULITH-GU-0052`; brief `SEMULITH-GU-0046`, a `SEMULITH-GU-0047`, b `SEMULITH-GU-0051`)
  Goal: the campaign records (`act4.sexp`, `workload.sexp`), hosted-matrix and portability
  receipts, selection records, the compiled ABI objects and the 42 owned rv64gc expectations become
  concise tracked outcomes or regenerated outputs.
  Note (`.6` brief, `SEMULITH-GU-0035`): `act4.sexp`, `hosted-matrix.sexp` and `portability.sexp` of `rv64i-lab-v0` are
  among the files `gate_report.dossier_digest` hashes (every tracked file there but the reports). Untracking them moves
  that digest, so `netboard-lab-v0`'s `dossier-sha256` pin goes stale and `gen_platform.py`, inside `make sources` after
  `.6`, refuses. The slice that untracks them re-pins the board in the same commit, or settles first whether the digest
  covers generated records at all.

  Brief result (`2026-12-01`, `SEMULITH-GU-0046`, evidence `target/gen-untrack/gu0046`, `census.txt`):
  - The 14 tracked paths in 6 rows are two kinds. Eleven are records of one run or one measurement: the two ACT4 campaigns
    (`act4.sexp`, 58,988 and 10,535 B), the workload campaign (2,333 B), the hosted matrix and the local portability legs
    of both units (four files, 1,865 to 2,606 B) and the four selection records (1,941 to 3,389 B). Each holds verdicts,
    digests, host and tool identities and the command that re-runs it; none holds copied output (no trace, signature
    dump, log or ELF; no hex run over 64 characters). What they summarise is already untracked: the suite clone, the
    reference binaries, the stores' traces, and the hosted run's logs, which the service drops after a time
    (`hosted-matrix.sexp`: "this record is what stays"). No tracked input replays them: a campaign needs Sail, spike and
    the pinned toolchain, and a hosted record names one run of the service. The other three are compiled objects,
    `selections/abi-lp64{,d,f}.o` (984 B each): the pinned clang's output from the tracked `abi-probe.c`
    (`selections.build_abi_objects`). `SEL-ABI` pins each by digest, and every read of it re-reads the facts from their
    bytes (`selections.abi_facts`).
  - The 42 owned rv64gc expectations `.1` left to this leaf undeclared are generated: 41 word-route records
    (`OWNED_GUESTS`) and `env-irq-sources` (`PARCEL_OWNED_GUESTS`). `derive_rv64gc_expectations.py --check-owned` re-derives
    all 42 byte for byte from the tracked guest sources in under a second (`check-owned.txt`). 45 tracked scripts and
    sources name `expected.sexp`; `gen_guests.py` composes the records into `guests_rv64gc.rs`.
  - No credit manifest on disk pins any of the 14 or the 42 (0 each). `profiles/rv64gc-lab-v0/credits.sexp` pins the four
    selection records by digest: 4 of the 46 credits, the 4 a clone reads current (`.7` a2 measurement). The two
    `gate.sexp` name the seven campaign and portability records as G-REGRESSION and G-PORTABILITY evidence, and
    `gate_report` reads an untracked one as "the record is not tracked". `rv64i-lab-v0`'s three records are inside the
    dossier digest `netboard-lab-v0/board.sexp` pins.
  Choice (`decision_run-records-are-the-tracked-outcomes.md`): the eleven records are the concise outcomes point 5 of
  `decision_generated-artifacts-are-never-tracked.md` asks for, exactly as each case's `outcome.sexp` is (`.gitignore`
  keeps it tracked by name). They stay tracked; their five ignore patterns and ledger rows go. The three objects are
  generated: untracked, rebuilt by the pinned toolchain where it is present, each bound by `SEL-ABI`'s digest, and
  `unavailable` where it is not. The 42 expectations are generated: declared, written by `make sources` before the guests'
  modules, untracked. With `rv64i-lab-v0`'s records tracked, the board's pin does not move (the note above is settled).
  Rejected: untracking the records with only a verdict line left in `gate.sexp` (every clone loses the per-test rows
  RECORD-SCHEMA re-derives counts from and the hosted run's identity, and once the service drops the run no copy holds
  it); treating them as captures, `unavailable` on a clone (a capture is bulk the outcome vouches for; these are the
  outcome).
  Plan: a: the 42 expectations declared and written by `make sources` before `gen_guests.py`, refusing a re-derivation that
  differs; every reader that lists them from the index reads the step's list too; untracked; a fresh clone builds, tests
  and gates. b: the three objects: a rebuild bound by `SEL-ABI`'s pins, `unavailable` without the pinned toolchain,
  untracked, their row gone. c, last, so that the director can overrule the choice before it lands: the five patterns
  and rows go, and the census counts, the book and the decision record say so.

  Slice a (`SEMULITH-GU-0047`, evidence `target/gen-untrack/gu0047`), done `2026-12-01`. Design: `scripts/derive_rv64gc_expectations.py`
  is pinned by all 44 dependency manifests on disk (as is `scripts/riscv_asm.py`), so it does not change. A new generator,
  `scripts/gen_owned_expectations.py`, imports it and writes each owned record from `check_owned_guest`, the derivation
  `--check-owned` already compares, which reads only the guest's source. `make sources` runs it as a stage of its own,
  after the fragments (its assembler reads the GC encoding, which composes them) and before the crates' sources
  (`gen_guests.py` composes the records into `guests_rv64gc.rs`), installed whole or not at all; `--list` names the 42, so
  the xtask corpus keeps them. The root `.gitignore` declares the 42 by path, and `git rm --cached` takes them out of the
  index in the same commit, so no ledger row is needed. A new xtask test holds every file `--list` names to an ignore
  rule, so a generated output the step gains without its declaration fails `cargo test`. Nothing pins the GC dossier
  digest the untracking moves (only the generated GC report records it). The after-checks found two gates reading their
  documents from the index alone: CITATION-QUOTES judged 230 quotes, not 233 (the three in `fp-fcsr-view`'s record,
  which its source states only in comments), and DOSSIER-SCHEMA validated 296 documents, missing the 42 and, since
  `.6` e2 (`9a9ab58f`), the board's seven generated ones. Both now add `regenerate_sources.py --list` to the index and
  refuse an absent listed file by name; an xtask test holds the quotes tool's corpus equal to `harness::sexp_corpus`,
  and two new DOSSIER-SCHEMA arms prove a listed document is judged and an absent one is a finding. The class is
  `.12`'s. Result: on a scratch clone of the staged tree with nothing acquired, the generator run before the fragments
  stopped rc=2 naming them, nothing written; `make refs` rc=0, `make sources` wrote 69 files, the 42 equal to this
  host's bytes, and Git saw no change; an altered record was named by `--check-owned` and restored by `make sources`;
  the gate's one breach was this checklist's own unfilled box; `cargo test --all` 550 passed / 0 failed; `make book`
  rc=0.
  Slice b (`SEMULITH-GU-0051`, evidence `target/gen-untrack/gu0051`), done `2026-12-02`. Design, settled and recorded
  here before its code. Measured: only `scripts/selections.py` (`abi_facts`, `build_abi_objects`), its probe and the
  `SEL-ABI` record name the three objects outside `evidence/`; no dependency manifest pins those files or the record;
  this host's clang 21.1.8 rebuilds all three byte for byte into `target/`, each equal to the record's pin. Untracked as
  they stand, a clone lapses the credit: `selections.review` re-reads every fact and `abi_facts` refuses an absent
  object. So: `selections.py --regenerate` keeps an object holding its pinned bytes; otherwise it selects the pinned
  toolchain (a refusal: `unavailable`, exit 3, nothing written), builds all three under `target/tmp`, and installs them
  only when each equals its pin (a differing one: named, exit 1). `--build` stays the record's run. The record is the
  voucher, as a case's outcome record is for absent captures (`.3` b1): an object absent here and pinned by the record
  is not re-read, every other fact still is, and the credit reads `unavailable` with its sources checked, which
  `requirement_status.py` credits; a present object that differs still lapses it, and `--record` refuses while one is
  absent. The three leave the index, their ledger row goes, and the clone sequence gains the step after `make sources`.
  Result: the three objects leave the index and their ledger row goes (11 generated paths still tracked, in 5 rows).
  `requirement_status.py` credits a selection through `crediting`, as it does a case: it had credited a selection only
  when `current`, which read `REQ-D-ABI` as drift with the objects absent. `probe_selections.py` holds 61 tests (46, 9
  for the voucher, 6 for `--regenerate` on a fake toolchain and synthetic pins) and three new mutations
  (`vouch-unpinned`, `absent-silent`, `regenerate-pin`), each RED in both modes; PROFILE-CONSISTENCY's table moves with
  them (`live-fact` 5, `unremembered-read` 29 and 1 error). On this host with the objects moved aside: `SEL-ABI` reads
  `unavailable here`, REQUIREMENT-STATUS ok (45 of 46 credits current, 1 unavailable, 0 drift); the toolchain hidden,
  `--regenerate` exits 3 and writes nothing; then `3 object(s) written … each equals its pin`, byte for byte the
  originals, and a corrupted object is rewritten. On a scratch clone of the staged tree (`70d14133`) with nothing
  acquired, after `make refs` and `make sources` (69 written): the step with the toolchain hidden rc=3, 0 objects
  written, `SEL-ABI: stands, unavailable here`; after the excerpts, the cases (300 files in 44 of 44) and `make
  generated` Git saw no change; with the objects absent REQUIREMENT-STATUS ok (46 implemented; 3 of 46 credits current,
  43 unavailable, the 42 cases' captures and `SEL-ABI`; 0 drift), the whole gate rc=0 `=== all doctrines green ===`
  (1117 s), `cargo test --all` 558 passed / 0 failed; then the step with the toolchain wrote the three, each equal to
  this host's bytes, and 4 of 46 credits read current. The clone's first gate found one stale prediction:
  `probe_requirement_status.py`'s real-tree arm counted only cases as unavailable; it now counts a selection whose
  generated file is absent too. Hosted CI has no pinned clang, so its step accepts exit 3 alone.
  Slice c (`SEMULITH-GU-0052`, evidence `target/gen-untrack/gu0052`), done `2026-12-02`, and with it `.8`. The eleven
  records are the tracked outcomes the decision names, so the five ignore patterns that declared them generated go from
  `.gitignore`, and their five ledger rows with them; the objects' pattern stays, under a comment that says why the
  records beside it are tracked. Measured (`measure.txt`): with `.gitignore` at `3fdf2a20`, `git ls-files -ci` lists the
  11 records; without the five patterns it lists 0, and no other rule meets them. GENERATED-UNTRACKED reads `ok (0
  generated path(s) still tracked, each owned by one of 0 ledger row(s); the ledger never grew across 11 version(s))`:
  the repair debt the rule of 2026-11-18 found is paid. The ledger file stays, empty, until the tree closes (its
  acceptance criterion removes it): `.9` and `.10` untrack each class in the commit that declares it, since the ledger
  takes no new row. The decision was the director's to overrule before this slice; none came.

- ID: `GEN-UNTRACK.9` — **self-test fixtures that are copies of generated files**
  Status: `done` (`2026-12-07`, e `SEMULITH-GU-0058`; brief `SEMULITH-GU-0053`, a to d `SEMULITH-GU-0054` to `SEMULITH-GU-0057`)
  Goal: the fixture files under `scripts/fixtures/` that are generator outputs or frozen copies of
  them are produced at self-test time from tracked fixture inputs.
  Brief (`SEMULITH-GU-0053`, evidence `target/gen-untrack/gu0053`, `fixtures-census.tsv`), `2026-12-02`. Census: `git
  ls-files scripts/fixtures` lists 364 files; by sha256 against the 1,086 generated files on disk and every other
  tracked file, 60 are byte copies of a generated file (the ten definition fragments in DEF-GEN's tree and three in
  EXERCISE-COVERAGE's, the board's three generated documents in BOARD-VERDICT's, 28 owned expectations in GUEST-GEN's
  author corpus, and 16 in the capture-retention probe's frozen runtime: the fragments, four prepared inputs of the two
  cases, the div excerpt and the div receipt); 4 are generator outputs that match no live file, the golden snapshots
  each generator test compares with (`book/src/index.md`, `definition_rv64gc.rs`, `guests_rv64gc.rs`,
  `state_rv64gc.rs`); 218 are frozen copies of tracked sources (XTASK.13's rule: sources, not outputs); 82 are authored
  inputs. The 75 was counted at `902df3fb` by tracing producers, with no list kept; the rule, applied today, gives these
  64. None is pinned by the 44 dependency manifests. Every reader holds the paths in a doctrine self-test (no `mod
  tests`), which the gate runs after the generation steps, here and in CI. The frozen copies exist so that a live change
  fails by name instead of moving the test (ruling 5); a pin keeps that without the bytes. Plan: each copy becomes a row
  of a tracked manifest (fixture path, live path, sha256), written by a step from its live file only when the digest
  equals the pin and refused by name otherwise, its path declared ignored and untracked in the same commit (the repair
  ledger takes no row); a golden snapshot becomes its expected digest, the self-test regenerating into scratch and
  comparing. The receipt copy is a capture, which no clone holds: the probe reads only its key sets
  (`probe_div_capture_retention.py:222`), so an authored statement of those keys replaces it. The excerpt and the
  prepared inputs exist only after the excerpts' and the cases' regeneration, so that family is written after them.
  Slices: a, DEF-GEN and EXERCISE-COVERAGE (13); b, BOARD-VERDICT (3); c, GUEST-GEN's corpus (28); d, the
  capture-retention runtime (16, the receipt's keys authored); e, the four snapshots as digests.
  Slice a (`SEMULITH-GU-0054`, evidence `target/gen-untrack/gu0054`), done `2026-12-02`. Design, settled and recorded
  here before its code: a tracked manifest, `scripts/fixtures/generated-copies.tsv`, holds one row per copy (the
  fixture's path, the live file it copies, the sha256 its reviewed bytes have); `scripts/write_fixture_copies.py
  --out-dir DIR` writes each row's fixture from its live file only when the live digest equals the pin, and refuses by
  name otherwise (review the change, then re-pin), or when the live file is absent (naming its step). It is the last
  stage of `make sources`, after every stage whose output it copies, so `--list` names the copies and the ignore-rule
  test, `index_corpus` and the index-readers ledger see them; the readers keep their paths. Slice a's 13 rows are the
  ten fragments in DEF-GEN's tree and three in EXERCISE-COVERAGE's; the paths are declared in `.gitignore` and untracked
  in the same commit. The ledger rows whose pathspecs then meet a named copy are settled in the slice. Result: the
  manifest's 13 rows, each pinned to the tracked fixture's bytes, equal to its live file; `make sources` runs 13
  invocations and `--list` names 82 files (69 and the 13); the 13 are declared by path in `.gitignore` and untracked,
  GENERATED-UNTRACKED still `ok (0 generated path(s) still tracked …)`. A pin altered (`m.sexp`) stops `make sources` at
  the last stage naming the row, every earlier stage installed and no copy written (`red-pin.txt`); an absent live file
  is named with its step. The index-readers ledger found what this slice would have broken: GUEST-GEN's cold parcel
  probe (`probe_gc_parcel_guest.py --cold`) copies the tracked files under `scripts/fixtures/def-gen/definitions/` into
  a cold tree with `git ls-files`, and its `none` row now met the 13. It lists through `index_corpus` now; HEAD's probe,
  run after the untracking, stops with the fragment absent (`parcel-cold-head-red.txt`), the new one passes. The
  ledger's own code listing, which drops data files, became `excluded`; 148 lines, 148 rows. DEF-GEN's self-test `56
  pass / 0 fail`, EXERCISE-COVERAGE's `23 pass / 0 fail` with the copies untracked; GUEST-GEN's self-test, which runs
  the cold probe, `416 pass / 0 fail`; `cargo test -p xtask` `47 passed; 0 failed` (the index-readers ledger, and the
  ignore-rule test over the 82 files `make sources` lists).
  Slice b (`SEMULITH-GU-0055`, evidence `target/gen-untrack/gu0055`), done `2026-12-02`, by slice a's design: the three
  copies of the board's generated documents in BOARD-VERDICT's frozen board (`contract-obligations.sexp`,
  `requirements.sexp`, `sources.sexp`, each equal to `profiles/netboard-lab-v0/`'s) become three pinned rows, declared
  in `.gitignore` and untracked; the copy stage runs after the boards' stage, so each live file is current. No ledger
  row's pathspecs meet them, and their three readers (BOARD-GEN, BOARD-VERDICT, PLATFORM-GEN) read the frozen board from
  the disk. Result: `--list` names 85 files; `make sources` 85 current; a pin altered (`requirements.sexp`) stops it at
  the last stage naming the row (`red-pin.txt`); BOARD-GEN `12 pass / 0 fail`, BOARD-VERDICT `6 pass / 0 fail`,
  PLATFORM-GEN `15 pass / 0 fail` with the copies untracked.
  Slice c (`SEMULITH-GU-0056`, evidence `target/gen-untrack/gu0056`), done `2026-12-02`. Design, settled and recorded
  here before its code, with a correction to the brief's count (`target/gen-untrack/gu0053/plan.md`,
  `historical-copies.tsv`): preparing c found that GUEST-GEN's frozen owned corpus (`scripts/fixtures/guest-gen/owned/`,
  the author probes' tree) holds 42 expectation records beside 42 frozen guest sources, and the pinned deriver, pointed
  at that tree (`frozen_owned.rooted`), reproduces all 42 byte for byte. 28 equal today's live records (the census's
  copies); the other 14 were frozen at `8aa34ba0` as copies of the live records as they then were, and their sources
  have since drifted, so no byte match saw them. Comparing every other fixture with each generated path of its name at
  the fixture's last change finds those 14 and no other: the class is 78 (60 copies of today's generated files, 14 of a
  generated file as it was, 4 snapshots), not 64. Slice c covers the corpus's 42 records together: a stage after the
  copy stage (the deriver reads DEF-GEN's frozen encoding, which composes the fragment copies) derives each from its
  frozen source with the pinned deriver and installs it only when its digest equals its pin
  (`scripts/fixtures/guest-gen/owned-records.tsv`), refusing by name otherwise; when every record already holds its pin
  it derives nothing. The 42 are declared in `.gitignore` and untracked. d keeps the capture runtime's 16 and e the 4
  snapshots: 13 + 3 + 42 + 16 + 4 = 78. Result: `scripts/write_frozen_owned.py` and its 42-row manifest; `make sources`
  runs 14 invocations and lists 127 files (85 and the 42), all current; the 42 records are declared and untracked, the
  42 frozen sources stay tracked; GENERATED-UNTRACKED `ok (0 generated path(s) still tracked …)`. With one record absent
  the step derives all 42 in 0.3 s, each equal to its pin; a pin altered (`m-mul`) is refused by name and nothing
  written (`red-pin.txt`). No index-readers row meets the records. GUEST-GEN's self-test, whose author probes judge the
  frozen corpus, `416 pass / 0 fail` with the 42 untracked; `cargo test -p xtask` `47 passed; 0 failed` (the ignore-rule
  test over the 127 files `make sources` lists).
  Slice d (`SEMULITH-GU-0057`, evidence `target/gen-untrack/gu0057`), done `2026-12-02`. Design, settled and recorded
  here before its code: the capture-retention probe's frozen runtime holds 15 copies of generated files (the ten
  fragments, the div case's two expectation records, `guest.elf` and `reference-config.json`, and the div excerpt), each
  equal today to the live file at its own path, and `first-receipt.json`, a copy of the div case's receipt, a capture no
  clone holds. Five of the 15 exist only after the excerpts' and the cases' regeneration, which `make generated`
  follows, so the copies cannot be a `make sources` stage; and sourcing them inside the probe would make a changed live
  file fail PROFILE-CONSISTENCY's self-test, against XTASK.13's ruling 5. So the manifest gains a `step` column
  (`sources` for a and b's 16 rows, `generated` for d's 15); `write_fixture_copies.py --step` writes one step's rows;
  `make generated` runs the `generated` step, and `--pages` names those files too, so the index readers see them. The
  probe keeps reading `runtime/<path>.frozen`. The receipt copy becomes an authored statement of the three key sets the
  probe reads (`probe_div_capture_retention.py:222`), stated as derived once from that receipt, and leaves the tree.
  Result: 15 `generated` rows; `make generated` runs 14 steps and `--pages` names 47 files (32 pages and the 15); the 15
  are declared and untracked and the receipt copy removed, GENERATED-UNTRACKED still `ok (0 generated path(s) still
  tracked …)`; the probe `12 tests / 0 failures / 0 errors` with the copies untracked and the key sets stated; a pin
  altered (`guest.elf.frozen`) stops `make generated` naming the row, nothing written (`red-pin.txt`); no index-readers
  row meets the 15. PROFILE-CONSISTENCY `ok (5 profile dossier(s) internally consistent)` with its self-test (the
  probe's 12 tests and 8 mutations, normal and `-O`); `cargo test -p xtask` `47 passed; 0 failed`.
  Slice e (`SEMULITH-GU-0058`, evidence `target/gen-untrack/gu0058`), done `2026-12-07`, and with it `.9`. Design,
  settled and recorded here before its code (`target/gen-untrack/gu0053/plan.md`, measured in
  `target/gen-untrack/gu0058/snap`): the four golden snapshots, STATE-GEN's `state_rv64gc.rs`, GUEST-GEN's
  `guests_rv64gc.rs`, DEF-GEN's `definition_rv64gc.rs` and BOOK-INDEX's `index.md`, are each its generator's output on
  the family's frozen inputs, and today's generators reproduce all four byte for byte with the arguments the self-tests
  hold them to. As in c, a stage of `make sources` after the copy stage (two of them read DEF-GEN's frozen encoding,
  which composes the fragment copies) runs the four commands into scratch and installs each snapshot only when its
  digest equals its pin (`scripts/fixtures/generated-snapshots.tsv`, through `scripts/write_fixture_snapshots.py`); when
  all four already hold their pins it runs nothing. The self-tests keep reading the same files. The four are declared in
  `.gitignore` and untracked, and with them the class is done: 78 of 78. Result: `make sources` runs 15 invocations and
  lists 131 files (127 and the four), all current; the four are untracked, GENERATED-UNTRACKED still `ok (0 generated
  path(s) still tracked …)`; with one snapshot absent the step regenerates all four, each equal to its pin; a pin
  altered (`index.md`) is refused by name and nothing written (`red-pin.txt`); DEF-GEN `56 pass / 0 fail`, STATE-GEN `29
  pass / 0 fail`, BOOK-INDEX `15 pass / 0 fail` with the snapshots untracked; no index-readers row meets them. GUEST-GEN
  `416 pass / 0 fail` with them untracked; `cargo test -p xtask` `47 passed; 0 failed` (`heavy.log`, 2026-12-07). The
  class the brief opened is closed: 78 fixtures, none tracked.

- ID: `GEN-UNTRACK.10` — **derived indexes, navigation stubs, and the files the census could not classify**
  Status: `done` (`2026-12-07`, b `SEMULITH-GU-0061`; brief `SEMULITH-GU-0059`, a `SEMULITH-GU-0060`)
  Goal: the four history descriptors, the 16 navigation stubs, and the 13 unclassified files
  (among them `profiles/rv64i-lab-v0/baseline.sexp`, the upstream issue evidence and
  `docs/push-approvals.md`) are each settled as authored or generated, and handled. It also settles the evidence a
  `verified` upstream issue carries: `UPSTREAM-INDEX` requires a tracked `(repro …)` capture inside the subtree, and
  `RUST-001` (`UPSTREAM-TRACK.5`, 2026-11-30) keeps its captured runs untracked until then.
  Brief (`SEMULITH-GU-0059`, evidence `target/gen-untrack/gu0059`, `census.tsv`), `2026-12-07`. The census at `902df3fb`
  kept no list of its 13, so they are re-derived by producer and checked against that commit (13 of 13 present there):
  the 4 history descriptors, `profiles/rv64i-lab-v0/baseline.sexp` (the benchmark record), `docs/push-approvals.md`, and
  the 7 upstream re-run captures under `docs/upstream/linkedspec/*/evidence*` (7 there too). The 16 stubs are the P4
  seal's 12 (`docs/tasks/archive/P4-SYSTEM*.md`, from `task_history_archive.py --list`) and the qualification seal's 4
  (`docs/tasks/artifacts/live-containment/*.md`, the members with a `stub_sha256`). Both verifiers re-derive each stub
  from its descriptor and object and require the file to equal it, and both pass (`TASK-HISTORY: ok (12 originals, …)`,
  `QUALIFICATION-HISTORY: ok (4 records, 1 book snapshot; …)`). Rulings
  (`decision_history-seals-stay-their-stubs-are-generated.md`): the 16 stubs (12,056 B) are generated; the 4 descriptors
  (9,952 B) are records of approved acts, pinned by digest in the readers' code, and stay; the 4 sealed objects and 6
  cleanup ledgers (1,432,299 B), outside the census's 13, are retained authored history with no tracked writer, and
  stay; `baseline.sexp`, `push-approvals.md` and the 7 captures (18,005 B) are records, kept by the run-records
  decision. A `verified` upstream issue carries its concise re-run capture tracked inside its subtree (UPSTREAM-INDEX's
  rule) and keeps bulk output local, which settles RUST-001 (`fixed-upstream`) for when it is verified. The stubs'
  obstacle: TASK-PRESERVATION holds every published `docs/tasks/archive/` file exact in the index and working views, and
  QUALIFICATION-PRESERVATION the 4 retired paths, so untracking a stub is refused today. Plan: a writer derives each
  stub from the authenticated seal as a `make sources` stage and installs it only when its verifier would accept it;
  each preservation gate lets a published path declared generated leave the index only while its working bytes equal the
  published bytes; the paths are declared in `.gitignore` and untracked in the same commit. Slices: a, the qualification
  seal's 4 (QUALIFICATION-PRESERVATION); b, the P4 seal's 12 (TASK-PRESERVATION). The leaf file had reached 124,914 of
  its 131,072 bytes, so `.8`'s and `.12`'s closed checklists move verbatim to `archive/GEN-UNTRACK-5.md` (19,171 bytes,
  digest in its table), one pointer left.
  Slice a (`SEMULITH-GU-0060`, evidence `target/gen-untrack/gu0060`), done `2026-12-07`. Design, settled and recorded
  here before its code: the qualification seal's 4 stubs. The descriptor already pins each stub's bytes (`stub_sha256`),
  and `validate_view` re-derives each with `navigation_stub`, so the stub is fully determined by the immutable
  descriptor and object. (1) The reader gains `derive_stubs(root)`: it authenticates the descriptor (its pinned digest)
  and the object as `validate_view` does, but without reading the stubs, and returns each derived stub, each equal to
  its `stub_sha256`. (2) `scripts/write_history_stubs.py --out-dir DIR | --list` writes them; it is a job in the last
  stage of `make sources`, so `--list` names them and `index_corpus`, the ignore-rule test and TASK-HISTORY-LINKS see
  them. (3) `validate_view` takes `stubs_required`: the working view (`load_terminal`) still requires all 4, each equal
  to its derivation, while an index or HEAD view may omit any of them, and any it holds must still equal its derivation.
  (4) QUALIFICATION-PRESERVATION, once published, keeps the descriptor, front door and object exact across HEAD, index
  and working views as now. A stub may leave the index, but may not enter it with bytes HEAD did not hold. The working
  stubs are judged by the reader against the pins. Its Git-reading lines keep their text, so the index-readers ledger
  rows stand. (5) The 4 paths are declared in `.gitignore` and untracked in the same commit. Controls in
  `probe_qualification_history.py`: untracked with the stubs written passes; a working stub altered is refused; a stub
  re-staged with other bytes is refused; the descriptor changed is still refused; the writer refuses a stub whose
  derivation misses its pin. Result: `scripts/write_history_stubs.py` writes the 4, each equal to the tracked file
  (`writer.txt`); `make sources` runs 16 invocations and lists 135 files (131 and the 4), all current; the 4 are
  declared and untracked, GENERATED-UNTRACKED still `ok (0 generated path(s) still tracked …)`.
  QUALIFICATION-PRESERVATION reads `ok (published index/working exact)` as the stubs leave the index
  (`gate-untracked.txt`). With one stub deleted the reader refuses, and `make sources` writes it again, byte for byte
  the published page (`red-absent.txt`). The probe: `42 tests / 0 failures / 0 errors`, normal and `-O` (32 and 10 new
  controls), and TASK-HISTORY's self-test pins the new count. The reader's two descriptor checks move into one
  `descriptor_row`, because the probe's guard-omission control needs each guard in one statement. The index-readers
  ledger found three `none` rows whose pathspecs now meet the stubs: GAP-CLAIM-CENSUS's `docs/tasks/*.md` and
  SEAM-INTEGRITY's two `docs/tasks` reads. A stub holds no claim and no acceptance box, so they become `excluded` with
  that reason. TASK-HISTORY-LINKS reads `ok (8 historical links in 662 live documents, …)`. TASK-HISTORY's self-test `52
  pass / 0 fail` (the rebuilt `xtask` pins 42); `check_task_history.sh` rc=0, every part `ok`; `cargo test -p xtask` `47
  passed; 0 failed` (`heavy.log`).
  Slice b (`SEMULITH-GU-0061`, evidence `target/gen-untrack/gu0061`), done `2026-12-07`, and with it `.10`. Design,
  settled and recorded here before its code: the P4 seal's 12 stubs (`task_history_archive.PATHS`). The reader pins the
  descriptor's digest in code (`INDEX_SHA256`), the descriptor pins the object, and `load_terminal` requires each stub
  to equal `navigation_stub` of its manifest entry, so each stub is fully determined by pinned inputs. (1) The reader's
  authentication moves into `authenticated(root, previous)`, which returns the rows and members without reading the
  stubs. `load_terminal` is that plus the stub check, and `derive_stubs(root)` returns each derived stub. No guard is
  duplicated. (2) `write_history_stubs.py` adds the P4 seal: 16 stubs in all, listed from both readers' constants. (3)
  TASK-PRESERVATION holds every published `docs/tasks/archive/` file exact in the index and the working tree. For the 12
  (`GENERATED`, imported from the reader), a published stub may be absent from the index; if present it must be exact,
  and the working tree must still hold its published bytes. Every other published file is held as before. Once the
  untracking commit lands, HEAD no longer holds them, and the reader alone verifies them on disk. Re-tracking one is
  refused by GENERATED-UNTRACKED. (4) The 12 are declared in `.gitignore` and untracked in the same commit. Controls in
  `probe_task_history_preservation.py`: a stub leaving the index passes; a stub leaving it with other working bytes is
  refused; a stub altered in the index is refused; `GENERATED` equals the reader's `PATHS`. TASK-HISTORY's self-test
  pins the probe's new count. Result: the writer derives all 16, each equal to the tracked file (`writer.txt`); `make
  sources` lists 147 files (135 and the 12); the 12 are declared and untracked, GENERATED-UNTRACKED still `ok (0
  generated path(s) still tracked …)`. TASK-PRESERVATION reads `ok (87 published files / 2375989 bytes; index/working
  exact)` as the stubs leave the index (`gate-untracked.txt`). With one stub deleted the reader refuses, and `make
  sources` writes it again, byte for byte the published page (`red-absent.txt`). The probe: `48 tests / 0 failures / 0
  errors`, normal and `-O` (43 and 5 new controls). Its `index` mutation seam followed the changed line. A new
  `generated` mutation, which drops the exemption, fails 3 tests, and all ten mutations fail (`probe.txt`); no gate runs
  them. TASK-HISTORY's self-test pins 48. Emulated in Python before the slot, its 52 arms pass. In the slot:
  TASK-HISTORY's self-test `52 pass / 0 fail` with the rebuilt `xtask`; `check_task_history.sh` rc=0, every part `ok`;
  `cargo test -p xtask` `47 passed; 0 failed` (`heavy.log`). The class the census left undeclared is closed: the 16
  stubs are generated and none is tracked.

- ID: `GEN-UNTRACK.11` — **the unpublished range is inspected before any push**
  Status: `done` (`2026-12-07`, `SEMULITH-GU-0062`)
  Goal: the pre-push boundary inspects the range it would publish for generated blobs and records
  the result. A range that carries them is the director's call, not a silent push.
  Design, settled `2026-12-07` before its code (evidence `target/gen-untrack/gu0062`). Measured first: the unpublished
  range `@{u}..HEAD` (`becb13cc`, the push of 2026-11-15, to HEAD) holds 103 commits. 361 paths are added or changed in
  it, and 49 of them are declared generated by today's ignore rules (`git check-ignore --no-index`). Those changes carry
  104 distinct generated blobs, 601,767 bytes, in 20 commits (`range-blobs.tsv`), mostly the book index and the
  materials pages, regenerated before `.4` untracked them. Untracking a file never removes the blobs already committed,
  which is the case the director's rule names. (1) `scripts/push_range_inspect.py --range A..B` lists every blob the
  range adds or changes at a declared-generated path (commit, blob, bytes, path) into `target/push/range-generated.tsv`,
  and prints its sha256. It exits 0 when the range is clean, 1 when it carries any, and 2 when the range cannot be read.
  (2) `scripts/pre_push.sh` runs it right after the cadence gate, before the suite, over the range it would publish. A
  carrying range is refused, naming the count, the bytes and the record, unless `SEMULITH_PUSH_GENERATED_ACCEPTED`
  equals that record's digest: the director's acceptance of exactly that list, carried as the approval variable is,
  never supplied on an agent's own judgement. (3) `pre_push.sh --self-test` gains arms: a clean range passes the step; a
  range adding a declared-generated file is refused, naming the record; the matching digest lets the step pass; another
  digest is refused. (4) Today's range is the director's call: accept these 104 blobs with the next push, or rewrite the
  103 unpublished commits, which changes every commit id the tracked records cite. The leaf records the question and
  does not decide it.
  Result (`SEMULITH-GU-0062`, evidence `target/gen-untrack/gu0062`), done `2026-12-07`: `push_range_inspect.py`
  reproduces the measurement, `PUSH-RANGE: carries 104 generated blob(s), 601767 bytes, in 20 of 103 commit(s) in
  origin/main..HEAD; record target/push/range-generated.tsv sha256 dff703318f77…` (`inspect.txt`, the record kept as
  `range-generated.tsv`); a clean range (`HEAD~1..HEAD`) exits 0 and an unknown one 2. `pre_push.sh --self-test` reads
  `19 pass / 0 fail` with four new arms: a carrying range is refused even when approved, naming the record and the
  director's call; another digest is refused; the record's own digest is accepted. `approved_push.sh --self-test` reads
  `8 pass / 0 fail`, and its real boundary run sees a clean range. Today's range is the director's question, under Open
  Questions. The tree's own acceptance criteria are not all met: no single target regenerates a fresh clone (the
  Makefile documents six steps), and the empty repair ledger still exists. So `.13` is added, and the tree stays open.
  The first chain refused at its focused set (`focused: 1 red of 31`): the index-readers ledger's test found the
  inspector's `cat-file` line unlisted. It reads the blobs of commits, never the index, so it gets a `history` row; the
  test passes 4 of 4.

- ID: `GEN-UNTRACK.12` — **a gate that lists its files from Git's index sees what `make sources` writes, or says why not**
  Status: `done` (raised by `.8` a, `SEMULITH-GU-0047`; census `SEMULITH-GU-0048`; a `SEMULITH-GU-0049`; b
  `SEMULITH-GU-0050`)
  Goal: untracking an output shrinks, silently, every gate that lists its files from the index (`git ls-files`,
  `ls-tree`, `git grep`, `git show :path`): its count drops and it stays green. `.8` a found two, CITATION-QUOTES and
  DOSSIER-SCHEMA (blind to the board's generated documents since `.6` e2), and fixed both. The generated files on disk
  that such a gate cannot see (`git ls-files -o -i --exclude-standard -- '*.sexp' '*.md'`, evidence
  `target/gen-untrack/gu0047/generated-on-disk.txt`): 56 `.sexp` under `profiles/rv64gc-lab-v0`, 8 under
  `netboard-lab-v0`, 10 fragments, and the generated pages since `.4` (25 under `docs/models`, the book's, the reports),
  which the Markdown gates (PROSE-SPACING, TABLE-ARITY, LIVE-DOC-CURRENCY, CITATION-QUOTES' Markdown pass) list from
  the index. The leaf: a census of every index-listing call site in the gate code against those destinations; each
  overlap settled as coverage restored (the reader adds the step's list, as `harness::sexp_corpus` does) or as an
  exclusion declared with its reason (SOURCE-FORMAT: an output is not a source of truth); then a ledger of the readers
  and an xtask test that fails on an undeclared index-listing call site, or on a declared reader whose pathspec meets a
  generated file it neither reads nor excludes. Retroactive over `.3` to `.7`.
  Census (`SEMULITH-GU-0048`, `target/gen-untrack/gu0048/census.tsv`), extending `.6`'s readers census
  (`gu0035/populations.py`, 58 `ls-files` lines against the board's eight files) to every generated destination: every
  line of tracked code under `scripts/`, `xtask/src/`, `.githooks/`, `.github/`, `knowledge-map/scripts/` and the
  `Makefile` that reads the index (`xargs grep -nE 'ls-files|ls-tree|git grep|git show :|cat-file' < code-files.txt`
  gives 114 lines, and the `git show ":path"` form 9 more; `git grep -lE` over the other code paths gives 0): 58 call
  sites in 49 files. The generated files a pathspec meets are `git ls-files -o -i --exclude-per-directory=.gitignore --
  <pathspec>` outside scratch and build output (`misses.sh`: Git's own pathspec rules, the shell's globbing off). Four
  sites already read the index and the step's list (the Rust corpus, CITATION-QUOTES' `.sexp` pass, DOSSIER-SCHEMA, the
  gate records' `_tracked`). Eight exclude generated files by design: SOURCE-FORMAT (an output is not a source of
  truth), the dossier digest (an identity over sources), SEAM-INTEGRITY's code classes and the doctrine-skip key (both
  about what a commit holds), README-ROUTES' family budgets (they bound committed documents; its single-file routes read
  the disk), and the cleanup's two and GENERATED-UNTRACKED's own tracked-set questions. Nine meet no generated file
  today (the skip key's `docs/` references among them: generated data names 0 such paths, tracked data 10); ten read a
  revision or a staged entry; ten run in no gate, hook, workflow or Makefile; three fake Git in a probe; seven match
  only in text. Seven sites miss generated files they should judge. UNIT-COMPOSITION and SEMANTICS list
  `profiles/*/encoding.sexp`: `.6` declared netboard's encoding judged by equivalence (its composition forms equal
  `rv64i-lab-v0`'s, `gu0035/encoding-forms.txt`), an equivalence nothing re-checks. Five Markdown readers list `*.md`
  and miss the 33 generated pages: the 32 `regenerate_pages.py` writes, untracked at `.4` with no reader count recorded,
  and netboard's `map.md`, declared at `.6` e2 for two of the five. They are PROSE-SPACING (31 under its roots),
  LIVE-DOC-CURRENCY, CITATION-QUOTES' Markdown pass, TASK-HISTORY-LINKS, and TABLE-ARITY, whose ratchet judges staged
  files and a page is never staged. `.6` had declared DOSSIER-SCHEMA's seven too (the generators validate them), so this
  leaf's goal calling it blind overstated it; `.8` a restored them all the same. Each passes, run unmodified with the
  generated files added to a scratch copy of the index (`git update-index --add --info-only`, no object written;
  `gates-scratch-index.txt`, `prose-measure.txt`): PROSE-SPACING 174 documents (143 from the index), LIVE-DOC-CURRENCY
  657 files (624), TABLE-ARITY `--all` 0 defective rows, TASK-HISTORY-LINKS 8 links either way, UNIT-COMPOSITION 3
  compositions (2), SEMANTICS 14 checks (13); the quotes tool's own judge finds 0 attributed quotes in the pages, and
  the arity and currency scans 0 in 416 table rows (`measure.txt`, each control firing). The corpus readers also meet
  396 evidence case `.sexp` and 13 reference captures: local bytes pinned in each case's `outcome.sexp`, 0 attributed
  quotes, read by no Rust reader, so they stay excluded. TABLE-ARITY and LIVE-DOC-CURRENCY are neutral spine files
  `update_scaffold.sh` re-syncs, so their coverage returns project-side: the unmodified scripts judge the pages through
  a scratch index that lists only them, as measured here (a ratchet over staged files would need their objects, so
  TABLE-ARITY runs `--all` and its count must be 0). Plan: a, coverage restored in the seven, each with a RED control (a
  file only the step's list reaches is judged; an absent one is named); b, `doctrine/index_readers.tsv` (each site, its
  class and disposition) and an xtask test failing on an unlisted site, or on a pathspec that meets a generated file its
  row neither reads nor excludes.
  Slice a (`SEMULITH-GU-0049`, evidence `target/gen-untrack/gu0049`), done `2026-12-02`. Design: one listing for every
  reader, `scripts/index_corpus.py`: `git ls-files -z -- <pathspecs>` joined to every file the two generation steps name
  (`regenerate_sources.py --list` and the new `regenerate_pages.py --pages`), under the same pathspecs, matched as Git
  matches them (`fnmatchcase`: `*` crosses `/`; case counts, measured with `core.ignorecase` on). A listed file that is
  absent is refused by name with its step (exit 1); a step that is missing, fails, or lists a directory, exit 2.
  `--pages` names each page file, a unit's materials by `gen_model_book.fragment_names`, which `generate` now holds
  equal to the fragments it writes: 32 pages, the census's 33 less the board's `map.md`, which `make sources` lists.
  UNIT-COMPOSITION, SEMANTICS and PROSE-SPACING call it through `harness::index_corpus`, each with two new self-test
  arms on a fixture whose stubbed steps list a file only they reach (judged: `REJECTED`, `REFINEMENT`, a finding) and
  then leave it absent (refused by name). CITATION-QUOTES' Markdown pass and TASK-HISTORY-LINKS import it, each with an
  xtask test that points the steps at a fixture page, since `rust.yml` runs `cargo test` without `make generated`.
  LIVE-DOC-CURRENCY and TABLE-ARITY stay unmodified, as the neutral spine: the new project doctrine SPINE-PAGES runs
  both over a scratch index listing only the generated pages (`git read-tree --empty`, `git update-index --add
  --info-only`: no object written, Git's index untouched). Currency must pass and count every page, `--all` must count 0
  arity defects; five arms. DOSSIER-SCHEMA's embedded union and the harness's test corpus keep their own lists, equal
  today; b's ledger names them. Result: UNIT-COMPOSITION 3 compositions (2 from the index alone), SEMANTICS 14 checks
  (13), PROSE-SPACING 174 documents (143), 509 Markdown documents for the quotes (476), 657 for the links (624);
  SPINE-PAGES 33 pages (the 32 and the board's `map.md`); 1815 arms (11 new), 45 doctrines; `cargo test -p xtask` 43 (4
  new).
  Slice b (`SEMULITH-GU-0050`, evidence `target/gen-untrack/gu0050`), done `2026-12-02`, and with it `.12`. Design,
  settled and recorded here before its code: the scan is the census's, its file set (tracked code under the six roots
  less `*.sexp`, `*.md`, `*.txt`: 559 files) and its pattern with the `show ":path"` forms folded in, 123 lines in 46
  files at `6743956f`. `doctrine/index_readers.tsv` holds one row per line, keyed by its trimmed text, not its number
  (numbers drift; identical lines counted): file, text, class (covered, spine, excluded, none, history, ungated,
  fixture, text), the pathspecs the reader judges, and the disposition (the listing it joins, or the reason). An xtask
  test fails on a site line with no row, a row whose line is gone, a `none` row whose pathspecs meet a file the steps
  name, a covered row whose file lacks its listing, and a spine row SPINE-PAGES does not run. It needs no generated
  file, since `rust.yml` runs `cargo test` without them: `index_corpus.py --named` lists the steps' names without the
  absent check (on a clone with nothing generated `--pages` names 32 and `--list` 69). The skip key's data scan
  (`doctrine_skip.sh` `doctrine_named_documents`, census: no gap today, 0 `docs/` paths in the 64 generated data files)
  also reads the files the steps write; when they cannot be listed, every ledger entry counts as named, so nothing
  skips. Callers of `index_corpus` are not scanned: joining the shared listing is the good path. Result:
  `doctrine/index_readers.tsv`, 148 rows in 48 files (covered 5, spine 3, excluded 10, none 10, history 25, ungated 31,
  fixture 15, text 49): the census's 123 lines carried with their class (by number where a file is unchanged since
  `e741062d`, by text where `SEMULITH-GU-0049` touched it), the probe's new guard, and the test's own 24 (its listing of
  code, `none`; its pattern, messages and controls, `text`). The test module `xtask/src/index_readers.rs` holds four
  tests (the pattern, the judges' controls, the lines, the rows): `cargo test -p xtask` 47 (4 new). The skip key names
  the same 10 documents as before, none from generated data; its probe has 41 controls (37 and 4). Declared limits: a
  line the census called `ungated` that a gate later runs is not caught by a line ledger (a census re-measures it), and
  files neither step names (retained excerpts, case files) are outside `--named`. Measuring "nothing generated" needs a
  scratch clone: a `git archive` export under `target/` has no `.git`, so the map generator's `--print-map-path` finds
  this repository and `--pages` exits 2.

- ID: `GEN-UNTRACK.13` — **the tree's own acceptance: one regeneration step for a fresh clone, and the empty repair ledger retired**
  Status: `active` (brief `SEMULITH-GU-0063`; next a)
  Goal: the tree's acceptance criteria hold as written. A fresh clone builds, tests, builds both books and runs the gate
  after one documented regeneration step: one Makefile target running today's six in order (`make refs`, `make sources`,
  `selections.py … --regenerate`, `regenerate_excerpts.py --acquire`, `case_outcome.py --regenerate`, `make generated`),
  verified end to end on a fresh clone. And `doctrine/generated_repair_ledger.tsv`, empty since `.8` c, is removed, with
  GENERATED-UNTRACKED judging the tracked files by the ignore rules alone. Brief first: measure the fresh clone's path
  and the ledger's readers.
  Brief (`SEMULITH-GU-0063`, evidence `target/gen-untrack/gu0063`), `2026-12-07`. (1) A fresh clone regenerates in six
  steps, written twice: as the Makefile's comment above `generated`, and as six commands in CI's doctrines workflow
  (`make refs`, `make sources`, `selections.py --profile rv64gc-lab-v0 --requirement REQ-D-ABI --regenerate || test $?
  -eq 3`, `regenerate_excerpts.py --acquire`, `case_outcome.py --regenerate`, `make generated`). No target chains them.
  Their network is the pinned acquisitions CI's gate already performs: `make refs` fetches the opcodes tables once, then
  only re-checks them, and `regenerate_excerpts.py --acquire` acquires by pin. (2) The repair ledger, empty since `.8`
  c, is read by GENERATED-UNTRACKED alone (`xtask/src/check_generated_untracked.rs`: row ownership, counts, and
  shrinking along first-parent history, with fixtures that build ledgers). It is named in `CLAUDE.md`, `COMMIT.md`, the
  decision record and the book. Plan: slice a, `make regenerate` runs the six in order, accepting `selections.py`'s exit
  3 as CI does. CI's step becomes that target, and the Makefile's comment and the docs name it. It is verified end to
  end on a fresh clone of the staged tree (`make vendor`, `make regenerate`, `make check`, `make gate`, `make book`),
  which needs a heavy host slot. Slice b: GENERATED-UNTRACKED judges the tracked files by the ignore rules alone,
  refusing by name any tracked path a rule declares generated. Its ledger parsing, its history check and their self-test
  arms go, the file is removed, and `CLAUDE.md`, `COMMIT.md`, the decision record and the book drop it. Then the tree
  closes. The leaf file had reached 126,798 of its 131,072 bytes, so `.9`'s five closed checklists move verbatim to
  `archive/GEN-UNTRACK-6.md`.
  **Found for slice a (`P4-SYSTEM.23` d, `SEMULITH-P4-0441`, 2026-12-08).** From `P4-SYSTEM.23` b1 the step stopped at
  the first recorded case whose pins the window moved (4 of some 300 files on a fresh clone of b1's or b3's commit), and
  rebuilt no case declared and not yet captured. d fixed both in `case_outcome.py`: a declared case from its pins, and an
  uncredited stale case named `STALE` and passed. Three consumers still refuse that stale case on a fresh clone, since
  they read an absent `offline` declaration as the step's to rebuild: `review_div_policy.py --every-retained` (exit 2),
  `probe_div_method.py` and `probe_matched_gpr_case.py`. None remains once `rv64gc-m-forms-v8` leaves at `.23` e, and no
  push falls between b1 and e; before slice a's fresh-clone verification is run in a later window, each reads such a
  case as invalidated, as a host holding its bytes does.
  **At `.23` e (`SEMULITH-P4-0442`, 2026-12-09)** v8 left, and on a fresh clone of the staged tree the step rebuilt 294
  files in 42 of 42 recorded cases, naming none `STALE`; the three consumers pass there: `review_div_policy.py
  --every-retained` exit 0 (42 lines, each `unavailable` with no receipt here), `probe_div_method.py` 24 tests and
  `probe_matched_gpr_case.py` 11 tests, 0 failures each (`target/p4-system-23/e/fresh-*.out`).

- ID: `GEN-UNTRACK.14` — **generated files live in one ignored `generated/` directory, not beside the sources**
  Status: `active` (slices a to c done, `SEMULITH-GU-0067`, `0068` and `0069`; next d, guest expectations, effect and walk logs, bench wasm)
  Goal: the director's ruling of `2026-12-22`: a file the repository can regenerate sits in one directory Git ignores. Each
  class moves with its generator, readers and ignore rules in one commit, and nothing a credit, a release decision or a
  recorded run rests on lapses for it.
  Brief (`2026-12-23`, evidence `target/gen-untrack/gu0066`). The census finds 258 generated files beside sources, in 15
  classes. **The place:** a file whose path would be `P` lives at `generated/P`, so its old name still finds it. **What
  a move costs** was measured per class (`impact.txt`): a tracked file naming the old path must change, which moves a
  dossier digest where a dossier names it, lapses credits where an evidence manifest pins it, and lapses recorded runs
  where the engine reads it.

  | When | Class | Files |
  | --- | --- | --- |
  | now | the knowledge map (a), the board's files (b), guest expectations, effect and walk logs, bench wasm | 79 |
  | now, after a trial that mdBook can read them there | materials pages, book index | 26 |
  | at a version window | gate reports, Rust sources, definitions, retained excerpts, selection objects, archive and artifact pages | 73 |
  | not yet measured | fixture copies | 73 |
  | not yet classed | the census's `OTHER` row, the two arch-test headers among them | 7 |

  The counts are the census's and add up to its 258. Slice b needs its own brief: four of the board's eight files carry the
  names every unit's authored documents have (`requirements.sexp` and three more), and generic checks find them by
  `profiles/*/`.
  Slice a (`2026-12-23`, `SEMULITH-GU-0067`; evidence target/gen-untrack/gu0067): the knowledge map is written to
  `generated/KNOWLEDGE_MAP.md`. Its generator owns the path (`--print-map-path`); the hook, the bootstrap and `make generated`
  create the directory. Its 187 links climb one level, its comment no longer says the hook stages it (untrue since
  `.4` d), and its size route names the new path. `/KNOWLEDGE_MAP.md` stays ignored, so a stale copy cannot be added. The
  independent qualifier renders both places: `--working-code` 22 observations and 0 defects, normal and `-O`; the immutable
  run keeps its historical 21 and 14; its three mutations give the same observations as before the move.
  **Its first chain was refused** by PROFILE-CONSISTENCY's own controls, not by the slice: at load 80 macOS answered EPERM to
  the capture collector's clean-up of a finished child (`refused-selftest.log`). The four probes that run the collector now
  ask again for up to 5 s; the collector itself is pinned and waits for `P4-SYSTEM.24`'s window
  (`decision_capture-guard-measured-at-load.md`). Corrected by `XTASK.26`: seven probes run it, three of them in a child.
  Slice b (`2026-12-23`, `SEMULITH-GU-0068`; evidence target/gen-untrack/gu0068): the board's eight files are written to
  `generated/profiles/netboard-lab-v0/`. **The risk was silence, not failure:** DOSSIER-SCHEMA, FACT-OWNERSHIP, CITATION-QUOTES and
  the citation checker walk `profiles/*/`, and a file that left would no longer be judged while each check still passed. The new
  `unit_documents.py` finds a unit's document in either place and refuses one that is in both; the generators write to its
  `home`, and a frozen or scratch board keeps its files beside its definition, as the self-tests need. **Proof:** five checks and
  RECORD-SCHEMA print the same counts before and after, and seven damages to the moved files are each refused by name
  (`damage.txt`). The old places stay ignored, and BOARD-GEN names a copy still lying there: `make sources` never deletes one.
  DOSSIER-SCHEMA now follows the links of the units' Markdown documents. 19 led nowhere before `SEMULITH-P5-0026`; the nine left are
  in two documents under `rv64gc-lab-v0`'s pinned digest, counted exactly in `OWNED_DEAD_LINKS`, and `P4-SYSTEM.25` b repairs them.
  Slice c (`2026-12-31`, `SEMULITH-GU-0069`): **what a tool writes to its error output is a generated file too.** On `2026-12-30` a prepared step had `changes.err`, the error output of a check, among the
  source files it brought, and the file was staged. GENERATED-UNTRACKED said nothing, because it goes by `.gitignore`, and that named `*.log` alone. It was seen before the commit, so no commit has it.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `GEN-UNTRACK.14` | `active` | the director's ruling of 2026-12-22; a done (the knowledge map); b done (the board's eight files); c done (error outputs); next d, guest expectations, effect and walk logs, bench wasm |
| 2 | `GEN-UNTRACK.13` | `active` | parked behind product work; brief done (`SEMULITH-GU-0063`); a, `make regenerate` verified on a fresh clone; b, the empty repair ledger retired |

## Decisions

- `2026-11-23`: the rule binds here and supersedes the tracked-generated-output practice
  (`decision_generated-artifacts-are-never-tracked.md`). The repair runs ahead of feature work,
  since each feature commit until then writes more generated bytes into history.
- `2026-11-25`: the captures' structural remedy, captures that hosted CI can replay, is its own tree, `CAPTURE-REPLAY`
  (proposed, brief first), opened by the unit after `.3` e2.

## Open Questions

- None open. **Answered `2026-12-22`** (`.11`), as asked on `2026-12-07`: the unpublished range `origin/main..HEAD` (103 commits) carries 104 generated
  blobs, 601,767 bytes, in 20 commits (`target/gen-untrack/gu0062/range-generated.tsv`, sha256
  `dff703318f77dd52f8981c86fc29e6bbe0f41c3eacf266d1ff65537a72a7b0c4`): mostly the book index and the materials pages,
  regenerated before `.4` untracked them. Accept them with the next push (set `SEMULITH_PUSH_GENERATED_ACCEPTED` to the
  record's digest on the director's word), or rewrite the unpublished range (every commit id the tracked records cite
  would change). The director accepted the range with its old copies and ruled that no history is rewritten: "What matters
  is they are no longer part of the new comits." `SEMULITH-PUSH-0009` published it on `2026-12-23`.

## Blockers

- None.

## Acceptance Checklist (leaf GEN-UNTRACK.14 slice c)

- [x] **ROOT CAUSE (the issue)** — a class of generated files had no ignore rule, so the check that goes by these rules could not see it: `git check-ignore x.err` gave `rc=1`.
- [x] **ADDRESSED (verified)** — `git check-ignore x.err` gives `rc=0`; with such a file added by force `cargo xtask check-generated-untracked` ends with `rc=1` and names it, and without it with `rc=0`.
- [x] **NO REGRESSION** — `cargo xtask check-generated-untracked --self-test` → `rc=0`; no tracked file has this ending: `git ls-files '*.err'` prints nothing.
- [x] **LOCKSTEP** — the ignore rules and this tree; nothing changes for a user of the project.

## Acceptance Checklist (leaf GEN-UNTRACK.14 slice b)

- [x] **REPRODUCE / ISSUE** — `python3 -B scripts/regenerate_sources.py --list` named eight files in `profiles/netboard-lab-v0/`, beside
  `board.sexp`; `git check-ignore` answers for each of the eight, so none was tracked.
- [x] **ROOT CAUSE (WHY + WHERE)** — `gen_board.py` and `gen_platform.py` took the board's own directory as their destination, and
  `regenerate_sources.py` installed there; with the old copies left in place `BOARD-GEN: FAIL — a unit's generated document is in two places`.
- [x] **FIX** — `scripts/unit_documents.py` and its callers; `orphaned_boards` and `stale_generated_copies` in xtask's harness; the globs of
  DOSSIER-SCHEMA and FACT-OWNERSHIP; twelve registry rows; the two book includes and four dossier links.
- [x] **ADDRESSED (verified)** — `BOARD-GEN: ok (1 board(s)`, `PLATFORM-GEN: ok (1 board(s)`; `BOARD-GEN --self-test: 17 pass / 0 fail` and
  `DOSSIER-SCHEMA --self-test: 52 pass / 0 fail`, four of these controls new.
- [x] **NO REGRESSION** — `BOARD-VERDICT`, `BOARD-GEN`, `PLATFORM-GEN`, `FACT-OWNERSHIP: ok (74 fact kind(s)`, DOSSIER-SCHEMA and
  `RECORD-SCHEMA: ok (46 record file(s)` print the same counts before and after the move; 7 of 7 damages are caught.
- [x] **LOCKSTEP** — the book (`generated-artifacts.md`, the P5 chapter), the board's own book, `docs/toolbox/composition.md`,
  `docs/TASK_TREE.md`, `LIVE_STATUS.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.14 slice a)

- [x] **REPRODUCE / ISSUE** — `python3 -B scripts/index_corpus.py --named KNOWLEDGE_MAP.md` listed the generated map at the
  repository root, beside the sources; 258 generated files sit so (`target/gen-untrack/gu0066/census.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — the rule of 2026-11-18 took each class out of Git where it stood; `/generated` was
  ignored and nothing wrote there. `git grep -n 'KNOWLEDGE_MAP.md"' 740fb8d3 -- knowledge-map/scripts/gen_knowledge_map.sh`
  prints `knowledge-map/scripts/gen_knowledge_map.sh:7:MAP="$ROOT/KNOWLEDGE_MAP.md"`, while the check of that commit reads
  `KNOWLEDGE-MAP: KNOWLEDGE_MAP.md is missing` when it is absent (`root-cause.txt`).
- [x] **FIX** — the generator's path, links and comment; the check's two messages; `mkdir -p` in the hook, the bootstrap and
  `regenerate_pages.py`; the qualifier's second place; the route row, the skip ledger and the ignore rules.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/index_corpus.py --named generated/ KNOWLEDGE_MAP.md` prints
  `generated/KNOWLEDGE_MAP.md` alone; `git check-ignore` names a rule for both places; `check_knowledge_map.sh` rc=0.
- [x] **NO REGRESSION** — `qualify_orientation_indexes.py --working-code` 22 observations, 0 defects (normal and `-O`); its
  three mutations 2, 5 and 1 defects, the same observations as at `740fb8d3`; `probe_doctrine_skip: 41 pass / 0 fail`.
  The four collector probes: 150 of 150 arms at the driver's counts, both modes; with one EPERM imitated per group the old probe
  reads `25 tests / 13 failures`, and with three the new four read 0 failures (`arms.txt`, `eperm_inject.py`).
- [x] **LOCKSTEP** — the decision record (rulings of 2026-12-22, the place), the book (`generated-artifacts.md`,
  `task-trees.md`), `docs/TASK_TREE.md`, `LIVE_STATUS.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.11)

- [x] **REPRODUCE / ISSUE** — the boundary asked nothing about generated blobs: `grep -c 'push_range_inspect'
  scripts/pre_push.sh` was 0 at HEAD, and the unpublished range carries 104 (`range-blobs.tsv`, `wc -l` = 105 with its
  header).
- [x] **ROOT CAUSE (WHY + WHERE)** — untracking a file leaves its blobs in the commits that held it, and
  `scripts/pre_push.sh` checked only the cadence, the suite and the approval record before publishing a range (`grep -c
  'make ci' scripts/pre_push.sh` names the suite; no step lists blobs).
- [x] **FIX** — `scripts/push_range_inspect.py` (record, digest, exits 0/1/2); `pre_push.sh` step 1b after the cadence,
  refusing a carrying range unless `SEMULITH_PUSH_GENERATED_ACCEPTED` equals the record's digest; four self-test arms;
  `COMMIT.md`, the toolbox rows (`pre_push.sh` in governance, the inspector in artifacts, which kept governance under
  its 16,384-byte ceiling), the book; leaf `.13` added for the tree's acceptance.
- [x] **ADDRESSED (verified)** — `PUSH-RANGE: carries 104 generated blob(s), 601767 bytes, in 20 of 103 commit(s)` rc=1
  (`inspect.txt`); `HEAD~1..HEAD` rc=0 `clean`; an unknown range rc=2 `REFUSED`; `PRE-PUSH self-test: 19 pass / 0 fail`
  (`pre-push-selftest.txt`).
- [x] **NO REGRESSION** — `APPROVED-PUSH self-test: 8 pass / 0 fail` (`approved-push-selftest.txt`); the fifteen
  previous boundary arms unchanged and green; `probe_temporary_locality.py`'s fragment (the `TMPDIR` lines) untouched.
  The index-readers ledger gains the inspector's `cat-file` row (`history`), which the first chain's `cargo test`
  demanded (`UNLISTED scripts/push_range_inspect.py:87`). None of the paths this slice changes is pinned by the 44
  dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — `COMMIT.md` (the boundary asks three questions), `docs/toolbox/governance.md` and `artifacts.md`,
  the book, leaf `.11` done and `.13` pending, Open Questions, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.10 slice b)

- [x] **REPRODUCE / ISSUE** — the P4 seal's 12 stubs are tracked although generated: `python3
  scripts/task_history_archive.py --list | wc -l` = 12, the seal's `PATHS`, each tracked at HEAD, and the brief's census
  ruled all 16 stubs generated (`gu0059/census.tsv`).
- [x] **ROOT CAUSE (WHY + WHERE)** — LC0006 sealed P4 history and kept each stub at its former path; TASK-PRESERVATION
  (`task_history_preservation.py`, `check`) required every published `docs/tasks/archive/` file in the index, so no stub
  could leave it (`grep -c 'GENERATED' scripts/task_history_preservation.py` = 3 after the fix).
- [x] **FIX** — `authenticated` and `derive_stubs` in the P4 reader (`load_terminal` = authenticated + the stub check);
  the writer's second seal; TASK-PRESERVATION's `GENERATED` exemption from the index view only; `.gitignore` declares
  the 12, `git rm --cached`; 5 probe controls, the `index` mutation seam moved and a `generated` mutation;
  TASK-HISTORY's pinned count 43 → 48.
- [x] **ADDRESSED (verified)** — `HISTORY-STUBS: 16 stub(s) written, …` with 16 of 16 `cmp`-equal (`writer.txt`);
  `TASK-PRESERVATION: ok (87 published files …)` with the 12 untracked; a stub deleted → `TASK-HISTORY: REFUSED` rc=1,
  then `make sources` `1 file(s) written, 146 already current`, equal to the published bytes (`red-absent.txt`).
- [x] **NO REGRESSION** — `TASK-PRESERVATION-PROBE: 48 tests / 0 failures / 0 errors`, normal and `-O`; each of the ten
  mutations fails at least one test; `QUALIFICATION-HISTORY-PROBE: 42 tests / 0 failures / 0 errors` (`probe.txt`); the
  self-test's 52 arms emulated, 0 miss; TASK-HISTORY-LINKS and GENERATED-UNTRACKED `ok`; `none` ledger rows meeting
  named files: 0. TASK-HISTORY `--self-test: 52 pass / 0 fail`; `check_task_history.sh` rc=0; `cargo test -p xtask`
  `test result: ok. 47 passed; 0 failed` (`heavy.log`). None of the paths this slice changes is pinned by the 44
  dependency manifests on disk (`pins-staged.txt`).
- [x] **LOCKSTEP** — the decision record (outcome), the book, the toolbox row (both seals), leaf `.10` done,
  `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf GEN-UNTRACK.10 slice a)

- [x] **REPRODUCE / ISSUE** — the 4 stubs are tracked although generated: `git ls-files
  docs/tasks/artifacts/live-containment` listed them at HEAD, and the brief's census (`gu0059/census.tsv`, `awk -F'\t'
  '$4=="stub"' … | grep -c .` = 16) ruled all 16 generated.
- [x] **ROOT CAUSE (WHY + WHERE)** — LC0041 kept each stub tracked at its former path, and QUALIFICATION-PRESERVATION
  (`qualification_history_preservation.py`, `judge`) required `proposed == previous` over the stub paths, so no stub
  could leave the index (`grep -c 'A.RETIRED' scripts/qualification_history_preservation.py`: 2 at HEAD, the paths it
  reads; 4 after the fix, where `judge` sets the stubs apart).
- [x] **FIX** — `derive_stubs` and `descriptor_row` in the reader; `validate_view(stubs_required=False)` for index and
  HEAD views; the gate compares the core exactly and lets a stub leave the index but never re-enter it with other bytes;
  `scripts/write_history_stubs.py`, a job of `make sources`; `.gitignore` declares the 4, `git rm --cached`; 10 probe
  controls; TASK-HISTORY's pinned count 32 → 42; three ledger rows `none` → `excluded`.
- [x] **ADDRESSED (verified)** — `HISTORY-STUBS: 4 stub(s) written, …` with 4 of 4 `cmp`-equal (`writer.txt`);
  `QUALIFICATION-PRESERVATION: ok (published index/working exact)` with the stubs untracked; a stub deleted →
  `QUALIFICATION-HISTORY: REFUSED` rc=1, then `make sources` `1 file(s) written, 134 already current`, equal to the
  published bytes (`red-absent.txt`).
- [x] **NO REGRESSION** — `QUALIFICATION-HISTORY-PROBE: 42 tests / 0 failures / 0 errors`, normal and `-O`
  (`probe.txt`); TASK-HISTORY-LINKS `ok (8 historical links in 662 live documents, …)`; GENERATED-UNTRACKED `ok (0
  generated path(s) still tracked …)`; the ledger's `none` rows meeting named files: 0. TASK-HISTORY `--self-test: 52
  pass / 0 fail`; `check_task_history.sh` rc=0 (TASK-HISTORY, TASK-PRESERVATION, QUALIFICATION-PRESERVATION,
  CLEANUP-TASK-PRESERVATION, TASK-HISTORY-LINKS); `cargo test -p xtask` `test result: ok. 47 passed; 0 failed`
  (`heavy.log`). None of the paths this slice changes is pinned by the 44 dependency manifests on disk
  (`pins-staged.txt`).
- [x] **LOCKSTEP** — the decision record's slice plan, the book (`working/generated-artifacts.md`), the toolbox row
  (`write_history_stubs.py`), leaf `.10`, `LIVE_STATUS.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklists (leaf GEN-UNTRACK.9)

[Retained verbatim](archive/GEN-UNTRACK-6.md#acceptance-checklists-gen-untrack-9).

## Acceptance Checklists (leaves GEN-UNTRACK.8 and GEN-UNTRACK.12)

[Retained verbatim](archive/GEN-UNTRACK-5.md#acceptance-checklists-gen-untrack-8-and-12).

## Acceptance Checklists (leaf GEN-UNTRACK.7)

[Retained verbatim](archive/GEN-UNTRACK-4.md#acceptance-checklists-gen-untrack-7).

## Acceptance Checklists (leaves GEN-UNTRACK.5 and GEN-UNTRACK.6)

[Retained verbatim](archive/GEN-UNTRACK-2.md#acceptance-checklists-gen-untrack-5-to-6).

## Acceptance Checklists (leaves GEN-UNTRACK.1 to GEN-UNTRACK.4)

[Retained verbatim](archive/GEN-UNTRACK-1.md#acceptance-checklists-gen-untrack-1-to-4).

## Changelog

- `2026-12-31`: `.14` slice c (`SEMULITH-GU-0069`): error outputs are ignored and refused like logs.
- `2026-12-23`: GEN-UNTRACK.14 slice b done — the board's eight generated files live in `generated/profiles/`; every check that walks the units looks there too, and the units' links are followed.
- `2026-12-23`: GEN-UNTRACK.14 opened, slice a done — one ignored `generated/` directory (the director, 2026-12-22): the brief costs each class's move, and the knowledge map is the first there; `.11`'s open question answered: old copies published once, no history rewritten
- `2026-12-07`: GEN-UNTRACK.13 brief — six regeneration steps, written twice and chained by no target; the empty ledger read by GENERATED-UNTRACKED alone; a, `make regenerate` on a fresh clone; b, the ledger retired
- `2026-12-07`: GEN-UNTRACK.11 done — the pre-push boundary inspects the range it would publish (`push_range_inspect.py`) and refuses generated blobs unless the director accepts the record by digest; today's range carries 104 (601,767 B), an open question for the director; `.13` added for the tree's own acceptance
- `2026-12-07`: GEN-UNTRACK.10 done (slice b) — the P4 seal's 12 navigation stubs are written by `make sources` and untracked; TASK-PRESERVATION lets a generated stub leave the index; the 16 stubs are generated, none tracked
- `2026-12-07`: GEN-UNTRACK.10 a — the qualification seal's 4 navigation stubs are written by `make sources` from the authenticated seal and untracked; QUALIFICATION-PRESERVATION lets a generated stub leave the index
- `2026-12-07`: GEN-UNTRACK.10 brief — the 13 unclassified re-derived and settled (4 seal descriptors and 9 records stay tracked), the 16 navigation stubs ruled generated; slices a (4) and b (12) amend the two preservation gates
- `2026-12-07`: GEN-UNTRACK.9 done (slice e) — the four golden snapshots are regenerated by `make sources` from their families' frozen inputs, each held to its pin, and untracked; the class is closed, 78 fixtures, none tracked
- `2026-12-02`: GEN-UNTRACK.9 slice d done — the capture-retention probe's 15 runtime copies of generated files are pinned rows of step `generated`, written by `make generated` after the excerpts and the cases, and untracked; its copy of a captured receipt is replaced by the three key sets it compares
- `2026-12-02`: GEN-UNTRACK.9 slice c done — GUEST-GEN's frozen owned corpus's 42 records are derived by `make sources` from their frozen sources with the pinned deriver, each held to its pin, and untracked; the brief's count corrected from 64 to 78 (14 records were frozen copies of generated files as they then were)
- `2026-12-02`: GEN-UNTRACK.9 slice b done — BOARD-VERDICT's three copies of the board's generated documents are pinned rows, written by `make sources`, and untracked; the three board doctrines' self-tests pass
- `2026-12-02`: GEN-UNTRACK.9 slice a done — the 13 fixture copies of the definition fragments are pinned in `scripts/fixtures/generated-copies.tsv`, written by the last stage of `make sources` only while each live file holds its pin, and untracked; the index-readers ledger caught GUEST-GEN's cold parcel probe listing them from Git's index, which now lists through `index_corpus`
- `2026-12-02`: GEN-UNTRACK.9 brief done — 64 of the 364 tracked fixtures copy generated files (60 byte copies, 4 golden snapshots); each copy becomes a pinned row written by a step from its live file, each snapshot its expected digest, the capture copy an authored key list; slices a to e
- `2026-12-02`: GEN-UNTRACK.8 done (slice c) — the eleven records are tracked outcomes: their five ignore patterns and ledger rows go; no generated path is tracked, and the repair ledger is empty (`GENERATED-UNTRACKED: ok (0 generated path(s) still tracked …)`)
- `2026-12-02`: GEN-UNTRACK.8 slice b done — the three ABI objects leave tracking: `selections.py --regenerate` rebuilds them with the pinned clang and installs only builds equal to `SEL-ABI`'s pins (exit 3, nothing written, without it); where they are absent the record vouches and the credit reads `unavailable`, still crediting (`requirement_status.py` had credited a selection only when current); the ledger row goes
- `2026-12-02`: GEN-UNTRACK.12 done (slice b) — `doctrine/index_readers.tsv` lists the 148 lines of gate code that read Git's index, by text, each with its class; an xtask test fails on a line with no row, a row whose line is gone, and a row whose claim fails (a `none` reader meeting a file the steps name, via `index_corpus.py --named`, so `cargo test` needs nothing generated); the skip key reads the generated data too, and nothing skips when it cannot
- `2026-12-02`: GEN-UNTRACK.12 slice a done — the seven gates that list their files from Git's index judge the generated files too, through one listing (`scripts/index_corpus.py`: the index and every file `make sources` and `make generated` name, an absent one refused by name): UNIT-COMPOSITION 3 compositions (2), SEMANTICS 14 checks (13), PROSE-SPACING 174 documents (143), the quotes' Markdown pass 509 (476), the links 657 (624); the two spine scripts stay unmodified, judged through a scratch index by the new SPINE-PAGES (33 pages); each reader has a RED control
- `2026-12-01`: GEN-UNTRACK.12 census done — 58 sites in 49 files read the index; four already see the generated files, eight exclude them by design, seven have gaps (UNIT-COMPOSITION and SEMANTICS miss netboard's encoding since `.6` e2; five Markdown readers miss the 33 generated pages since `.4`); each gap measured clean with its gate's own code; plan a (restore), b (ledger and xtask test)
- `2026-12-01`: GEN-UNTRACK.8 slice a done — `make sources` writes the 42 owned expectations and they are untracked; untracking them found CITATION-QUOTES and DOSSIER-SCHEMA listing only the index (the latter blind to the board's documents since `.6` e2), both fixed and locked; `.12` raised for the class
- `2026-12-01`: GEN-UNTRACK.8 brief done — the eleven run and measurement records hold only verdicts, digests, identities and their re-run command, so they stay tracked as outcomes; the three ABI objects and the 42 owned expectations are generated
- `2026-12-01`: GEN-UNTRACK.7 done (slice c) — the 10 fragments and 30 excerpts leave tracking, both ledger rows gone; a fresh clone found `make refs` reading an absent fragment as drift and the cases needing `make sources` first, both fixed; in the new order a clone writes all 40 equal to this host's bytes, gate and tests green
- `2026-12-01`: GEN-UNTRACK.7 slice b done — `make sources` writes the ten fragments first, from opcode tables checked against the ledgers' pins (`make refs` acquires them); `_tracked` counts them, so the 11 `covers` rows hold once they are untracked.
- `2026-12-01`: GEN-UNTRACK.7 slice a2 done — `scripts/regenerate_excerpts.py` writes the 30 excerpts from the pinned cache or the served pages, each bound by its module's pin; on a clone without them `--acquire` restores all 30 byte for byte and the 44 cases rebuild.
- `2026-12-01`: GEN-UNTRACK.7 slice a2 measurement done — without the excerpts a clone rebuilds none of the 44 cases (`case_outcome.py --regenerate` refuses), while all 30 regenerate byte for byte from today's pages under their own pins; the brief's unavailable path is replaced by that regeneration, and its index-scoped census is corrected (44 untracked manifests pin `retain_div_statement.py`).
- `2026-12-01`: GEN-UNTRACK.7 slice a2 brief done — the versioned spec site re-rendered, so none of the 21 pinned pages can be re-acquired byte for byte; the excerpts follow the captured-evidence pattern (local, pinned, unavailable on a clone).
- `2026-12-01`: GEN-UNTRACK.7 slice a1 done — the opcodes are fetched from pinned commit `f5befa29`, never `master`; `--encoding-only` proves the acquisition from nothing; a ledger field was measured to lapse 42 credits and rejected.
- `2026-12-01`: GEN-UNTRACK.7 slice a brief done — the opcodes fetch from `master` fails 8 of its 23 pins since upstream's commits of 2026-11-24/25; six upstream commits hold all 23, and `f5befa29` (the tip at retrieval) becomes the pin a1 fetches from.
- `2026-12-01`: GEN-UNTRACK.7 brief done — both classes regenerate byte for byte; neither acquisition is yet a recipe a fresh clone can rely on (opcodes fetched from a moving branch, two licence pages in no ledger, the pages read from a cache nothing tracked writes); slice a makes them one.
- `2026-12-01`: GEN-UNTRACK.6 done (slice e2) — the board's eight generated files leave tracking; the xtask corpus tests count them as regenerated outputs, so their corpus keeps all 714 files; a fresh clone fails the tests by name before `make sources`, and after it the whole gate, 548 tests and the books pass.
- `2026-11-30`: GEN-UNTRACK.6 slice e1 done — `make sources` writes each board's artifacts with the crates' files and the platform export after them; the composer refuses a composed catalogue its schema refuses, and BOARD-GEN's controls hold that refusal.
- `2026-11-30`: GEN-UNTRACK.6 brief done — the eight board and platform outputs regenerate byte-identically in 0.2 s; `make sources` will write them, platform last; two coverage losses found (two composed catalogues lose their only schema check; three schemas lose their only tracked document in the xtask parity tests), each with a remedy in the plan.
- `2026-11-30`: GEN-UNTRACK.5 done (slice e2) — the nine generated sources leave tracking; the gate reports count them as held, so three green axes stay green; every compiling target and the focused set write them first; a fresh clone's bare build names the step, and after it the whole gate and 548 tests pass.
- `2026-11-30`: GEN-UNTRACK.5 slice e1 done — `make sources` writes the nine generated files whole or not at all, touching only stale ones; the crates' build scripts name it when one is missing; CI runs it. The brief's count corrected: eight invocations.
- `2026-11-30`: GEN-UNTRACK.5 brief done — the nine generated Rust and data files regenerate byte-identically under Python 3.11 to 3.14 in 1.17 s; 13 files and 9 evidence pins name their paths, so they stay in place, ignored, regenerated by one step before the build. Closed checklists of .1 to .4 to archive part 1.
- `2026-11-23`: tree created on the director's rule of 2026-11-18; census 1,188 generated of 3,312
  tracked files. `.1` done (`SEMULITH-GU-0001`): the rule adopted, 1,055 paths declared and owned. `.2` done
  (`SEMULITH-GU-0002`): `GENERATED-UNTRACKED` registered; a forced addition is refused by name. `.3`
  brief done (`SEMULITH-GU-0003`): the captures stay local, each case gains a tracked outcome record. `.3` slice a done
  (`SEMULITH-GU-0004`): 44 outcome records, checked at every commit; a recorded case is never captured again. `.3` b brief
  (`SEMULITH-GU-0005`): measured on a simulated fresh clone; an `unavailable` credit with checked sources keeps crediting.
  `.3` b1 done (`SEMULITH-GU-0006`): `--regenerate`, the `unavailable` credit; a simulated fresh clone derives no drift.
  `.3` b2 and b3 done (`SEMULITH-GU-0007`, `-0008`): the policy review, the GS report and the model book read a vouched
  absent capture as `unavailable`.
- `2026-11-24`: `.3` c brief (`SEMULITH-GU-0009`): eight of nine evidence probes fail on a simulated fresh clone, for four
  reasons. `.3` c1 done (`SEMULITH-GU-0010`): `probe_config_effect` renders its stand-in trace from the prepared
  expectation and names each absent effect it skips. `.3` c2a done (`SEMULITH-GU-0011`): the policy and case-declaration
  probes predict an absent capture from its outcome record. `.3` c2b done (`SEMULITH-GU-0012`): the status tool reads a
  captured case with no receipt here as `unavailable`, bound by its declaration, never `declared`. `.3` c3 done
  (`SEMULITH-GU-0013`): the dossier probe's mirror builds its capture from tracked sources and re-pins the frozen record.
  `.3` c4 done (`SEMULITH-GU-0014`): the capture-inputs probe skips the legacy classes by name and judges the rest. `.3` c5
  done (`SEMULITH-GU-0015`): the command probe builds the legacy configuration in scratch, checked against its pin. `.3` c6
  done (`SEMULITH-GU-0016`): the method probe counts its population by declaration; slice c closed, nine probes green on a clone.
  `.3` d done (`SEMULITH-GU-0017`): the CLI tests write their guest from the embedded image; `cargo test` reads no capture.
  The legacy cases' configuration (c4's declined option) settled (`SEMULITH-GU-0026`): no outcome record is rewritten;
  the two cases retire with `P4-SYSTEM.23` b (`decision_legacy-cases-retire-with-the-next-recapture.md`).
  `.4` brief (`SEMULITH-GU-0018`): untracking the 33 pages exposes two silent passes (GATE-REPORT, mdBook's
  create-missing); one generation step, absence-aware checks, SHARD-FREEZE on Git; sub-slices a to e. `.4` a1 done
  (`SEMULITH-GU-0019`): `make generated` rewrites every page byte for byte; the books refuse a missing page. `.4` a2 done
  (`SEMULITH-GU-0020`): GATE-REPORT judges the declared reports; an absent one refuses, never `ok (0 …)`. `.4` a3 done
  (`SEMULITH-GU-0021`): the materials, index and map checks name absence and the step; slice a closed. `.4` b done
  (`SEMULITH-GU-0022`): the book index and 25 materials pages untracked (−26); CI writes them before the gate. `.4` c
  done (`SEMULITH-GU-0023`): the five reports untracked (−5); BREADTH attributes the declared reports. `.4` d done
  (`SEMULITH-GU-0024`): the knowledge map untracked (−1); the hook regenerates it and stages nothing.
