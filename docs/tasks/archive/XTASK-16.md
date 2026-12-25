# XTASK ordinary history — part 16

Ordinary, directly readable task history: the records of the finished leaves `XTASK.22`, `XTASK.23` and `XTASK.24`, and the acceptance rows of the
last two, retained verbatim from `docs/tasks/XTASK.md` as staged for `SEMULITH-XTASK-0118`. The live tree keeps each leaf's title, status and a pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed
records verbatim into an ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| leaf records XTASK.22 to XTASK.24 | 12273 | `5c418f850abd684ae7a39e577afe0c91b49599547139389edafa66de4988a32b` |
| acceptance checklists of XTASK.24 and XTASK.23 | 3362 | `338edc5562d30e9f33ccb0a2283a2c477f37f3adfe59c1c553f2e6adaf6332fa` |

<a id="leaf-records-22-to-24"></a>

- ID: `XTASK.22` — **the CSR author-engine probe runs an engine its sibling invocations are rewriting**
  Status: `done` (`2026-11-24`, `SEMULITH-XTASK-0103`; opened by `GEN-UNTRACK.4` e2, `SEMULITH-GU-0028`; maintenance,
  counted as neither a feature nor an XTASK turn)
  Defect: `probe_csr_author_engine.py` builds with `cargo build -q --offline -p semulith-cli`, then checks and runs
  `target/debug/semulith` about 246 times. A build with nothing to compile still replaces that file, and PROFILE-CONSISTENCY's
  prefetch pool (`XTASK.8`) runs the probe's three invocations at once, so one can check or run the engine while a sibling's
  build has it removed. XTASK.8's lane keeps cargo-invoking doctrines apart for this reason (measured 2026-10-27); this probe,
  added at `P4-SYSTEM.20` b1, brought a cargo build inside one doctrine's pool, which the lane does not reach.
  Reproduce: the first chain of `SEMULITH-GU-0028` was refused: `CSR-AUTHOR-ENGINE: REFUSED — the engine did not build (exit 0
  but target/debug/semulith is absent)` (`target/gen-untrack/gu0028/commit-1-refused.log`). A no-op build gave the file a new
  inode (`…/gu0028/uplift-probe.txt`), and over 10 a poller found it absent 2 times in 1402 polls (`…/uplift-race.txt`). The
  three invocations run at once (`target/xtask/xt0103/stress.py`): 1 of 15 off its pin over 5 rounds, the gate's refusal word
  for word (`stress-before.txt`); 4 of 24 over 8 rounds counting two shorter tries.
  Impact: a refusal costs a 25-minute chain. An engine run inside the window raises (`subprocess.run` on an absent file), so
  the probe stops without a verdict line: loud, not a miscount. It is the cause XTASK.21's message was built to expose
  (silent refusals 2026-10-21, 10-23, 11-24).
  Census: of the 61 scripts the pool runs (`grep -o '"scripts/[a-z0-9_]*\.py"' xtask/src/check_profile_consistency.rs`), only
  this probe calls cargo (`pool-cargo.txt`); of the two cargo-calling modules pool scripts import, `measure_walk_trace` is
  handed a fake engine by its probe and `selections` runs only `cargo tree`, which writes no binary.
  Fix: build and copy the engine under a lock the probe's invocations share (`target/tmp/csr-author-engine.lock`), then run
  every case against the private copy, removed at exit. Containment first: the closed checklists of XTASK.19 and XTASK.21
  move verbatim to `archive/XTASK-12.md` (the live tree 127,684 to 122,636 B; `move.log`).

  Result (`2026-11-24`, `SEMULITH-XTASK-0103`, evidence `target/xtask/xt0103`): `private_engine` builds and copies the engine
  under `fcntl.flock` on the shared lock, and both engine calls take the copy. The three invocations at once, 10 rounds: 0 of
  30 off their pins (`stress-after.txt`), where 1 of 15 were before. The pins hold run singly: 0, 6 and 146 differ, rc 0, 1
  and 1 (`pins-after.txt`). XTASK.21's three refusals through the real `main()` with the build replaced (`controls.py`,
  `controls.txt`): `(killed by signal 9)`, `(exit 101): error[E0425] …`, `(exit 0 but … is absent)`, each rc=2. No scratch
  directory is left; the lock file stays under `target/tmp`. The knowledge record of the race gains this recurrence:
  pools inside a check need the same census. promotion: the knowledge record (`two-cargo-runs-of-one-binary-race.md`).

- ID: `XTASK.23` — **the API-DOCS rustdoc peaks near 6 GiB, twice a chain, on a host shared by three projects**
  Status: `done` (`2026-11-30`, `SEMULITH-XTASK-0106`; opened `2026-11-25` by `GEN-UNTRACK.4` e3's chain, `SEMULITH-GU-0029`;
  brief `SEMULITH-XTASK-0105`; maintenance, counted as neither a feature nor an XTASK turn)
  Observation: on `2026-11-25` the archogen session's RAM guard paused its landing at 00:16 with host RAM at 86% and a
  `rustdoc` at 5.25 GiB, from `SEMULITH-XTASK-0103`'s gate. Sampled once a second through `SEMULITH-GU-0029`'s chain
  (`target/xtask/xt0104/rss-samples.tsv`): two bursts, each about a minute with up to five `rustdoc` processes, the largest
  at 5.92 GiB (00:48, the focused set's API-DOCS) and 5.68 GiB (01:03, the gate's); the host stayed at 46% free or more.
  Impact: about 6 GiB for a minute, twice per commit, beside two other projects' landings; the chain was announced to peers
  as heavy only for its build and test, so the gate's peak was unannounced (the peer protocol now calls the whole chain heavy).
  Not yet known: which crate's `rustdoc` peaks, and why a commit that changes no Rust re-documents at all. A hypothesis to
  measure, not a finding: `make book` (`Makefile:62`, `cargo doc --workspace --no-deps --offline`) documents into the same
  target with no `RUSTDOCFLAGS`, while API-DOCS sets them, so each run may invalidate the other's output.
  Brief: sample `rustdoc` with its arguments through one chain; run API-DOCS twice back to back, then `make book` between,
  and read whether the second run documents; then choose: a separate target directory, one set of flags, or a bound on the
  largest crate's peak (whatever drives it).

  Brief result (`2026-11-30`, `SEMULITH-XTASK-0105`, evidence `target/xtask/xt0105`): the peak is not a crate's, it is the
  output's. rustdoc 1.95.0 merges each crate into the output's shared `search.index`, a re-documentation leaves the data it
  replaces behind, and every rustdoc reads and merges the whole accumulation. Each rustdoc ran under `/usr/bin/time -l`
  through a `RUSTDOC` wrapper (`rustdoc-timed.sh`), one at a time (`-j1`), in disposable target directories:
  - `xtask` into an empty output: 0.85 s, 153 MiB peak footprint (`expA.report`). The same crate and flags into a copy of
    the real `target/doc`, whose index held 104,215,372 B in 746 files (`real-index-before.txt`): 16.6 s, 2,644 MiB max
    RSS, 7,158 MiB peak footprint, host free 47% to 33% during that one process (`expB.report`, `expB.free`).
  - The whole workspace into an empty output: 5 crates in 5 s, each rustdoc 108 to 187 MiB, index 1,260 KiB (`expC.report`).
  - The flags toggle re-documents everything: API-DOCS sets `RUSTDOCFLAGS`, `make book` does not, and cargo fingerprints
    them. On one output, unchanged flags documented 0 crates and each of four switches all 5, the index growing 1,260,
    1,408, 1,580, 1,720, 1,880 KiB and the largest footprint 188 to 226 MiB (`expD.summary`). A chain runs API-DOCS, `make
    book`, then the gate's API-DOCS: two full re-documentations per commit, Rust changed or not, so a ledger commit
    documents too.
  - The earlier caveat, RSS overstating through shared pages (`target/xtask/xt0104/NOTE.txt`), is refuted: the footprint is
    private and exceeds RSS, since macOS charges compressed pages to it.
  - The residue reads as dead weight, not duplicate results: `grep -o check_rustdoc | wc -l` gives 4 in both the 104 MB and
    a fresh index. `make book` copies it into the book (`docs/book/book/api/search.index`, 102 MB).
  - Removing only the output re-documents every crate into a fresh 1,260 KiB index (`expE1.log`; `cargo clean --doc`,
    `expE3.log`). Once, by hand, `cargo clean --doc --offline` removed the real output (2,415 files, 136.1 MiB,
    `real-reset.log`), so this unit's chain documents from empty.
  Choice: each documentation starts from an empty output. API-DOCS and `make book`, the only writers of `target/doc` (census:
  `git grep -n -E` of `cargo doc`, a quoted `doc` and `target/doc` over `Makefile`, `scripts`, `xtask`, `.githooks`,
  `.github` finds five invocations, three with a scratch `--target-dir`: `unit_books.py:109` and the self-test's two;
  `doc-writers.txt`), each run `cargo clean --doc` before `cargo doc`:
  about 5 s for the workspace and 108 to 187 MiB per rustdoc one at a time, whatever ran before (the parallel peak is the
  next slice's to measure). Rejected: one set of flags (no
  toggle, yet every Rust commit still grows the index by about 150 KiB: a slower leak, not a bound); a separate target
  directory (two outputs, each still growing). Next slice: that change; RED, the current check grows the index across a
  toggle; GREEN, the chain's order three times stays at 1,260 KiB with every footprint measured; the 15 self-test arms and
  the gate's `API-DOCS: ok` line unchanged; the doctrine row and the book's API-reference page. Whether rustdoc should
  replace a re-documented crate's data is upstream's question; a report there is outward, so the director's.
  Upstream (`2026-11-30`, `SEMULITH-UT-0056`): the director asked for the report. Reproduced first on a standalone crate
  (1.95.0 to 1.99.1 grow, 1.90.0 does not). It was already reported as rust-lang/rust#166236 and fixed by #166420
  (milestone 1.102.0), so nothing was filed; it is tracked as `RUST-001` in `docs/upstream/rust-lang/` until our re-run.

  Result (`2026-11-30`, `SEMULITH-XTASK-0106`, evidence `target/xtask/xt0106`): `document` in `xtask/src/check_rustdoc.rs` runs
  `cargo clean --doc`, then `cargo doc`; API-DOCS documents through it and refuses (rc=2) when the old output cannot be
  removed, naming cargo's error. The Makefile's `book` runs the same two commands. The chain's documentation order
  (API-DOCS, `make book`'s lines read from the Makefile, the gate's API-DOCS) three times at cargo's default parallelism
  (`measure.sh`): before, the index grew 1,260 to 2,124 KiB and the largest footprint 186 to 228 MiB, with two full
  re-documentations a chain and no Rust change (`red.summary`); after, every step documented all 5 crates into 1,260 KiB
  and 182 files, the largest footprint 186 to 188 MiB (`green2.summary`). A sixteenth self-test arm plants a file in the
  scratch workspace's previous output and requires it gone. Planted beside the index, not in it: rustdoc deletes
  unreferenced files in `search.index/` on every write, while the index still grows across toggles, so what accumulates
  is data it keeps referenced (`plant.sh`, `plant.txt`); the first plant, inside the index, never fired RED. The control
  that exposed this also exposed `XTASK.24`. The measuring wrapper wrote a record in three appends, so two parallel
  rustdocs once shared a line (`green.r2-book.report`); it now writes one, and `green2` is the clean rerun.

- ID: `XTASK.24` — **API-DOCS reads any failed `cargo doc` as a link or HTML defect**
  Status: `done` (`2026-11-30`, `SEMULITH-XTASK-0107`; opened `2026-11-30` by `XTASK.23`'s controls, `SEMULITH-XTASK-0106`;
  maintenance, counted as neither a feature nor an XTASK turn)
  Defect: `run` takes every non-zero `cargo doc` to `API-DOCS: FAIL — the workspace's rustdoc carries link or HTML
  defects`, rc=1, and lists the denied lints it finds. A build that fails for another cause lists nothing, so the
  verdict names a defect that does not exist and hides the one that does.
  Reproduce: `CARGO_TARGET_DIR=<a regular file> target/debug/xtask check-rustdoc` → that FAIL line, the empty listing and
  rc=1 (`target/xtask/xt0106/misreport.out`); the same `cargo doc` says `failed to create directory … Not a directory (os
  error 20)` (`misreport-cause.out`). HEAD's `run` has the same branch (`if rc != 0`), so it predates `XTASK.23`.
  Impact: a gate refusal that sends its reader to doc comments when the cause is the environment; rc=1 instead of the
  refused status 2. The self-test's `REFUSE a failure with an unrelated cause` arm checks only that the listing names no
  lint, not the verdict.
  Fix: a failure whose output names no denied lint is REFUSED (rc=2) with the tail of cargo's own output; the arm checks
  the verdict through `run`'s path.

  Result (`2026-11-30`, `SEMULITH-XTASK-0107`, evidence `target/xtask/xt0107`): `failure` classifies a failed build. It
  is a defect when the output names a lint `LINTS` denies, as rustdoc prints it (the constant's names, `_` read as
  `-`), and otherwise `API-DOCS: REFUSED — cargo doc failed (rc=N) without naming a denied lint`, with cargo's last 12
  lines, rc=2. The reproduction now reads `Not a directory (os error 20)`, rc=2 (`after.out`; `before.out` the old FAIL).
  Two arms judge the verdict, through `verdict`, the self-test's mirror of `run`'s branch: the source that does not parse
  and a target path that is a regular file, each refused. The two noisy arms now judge it too, expecting 1 where they
  read cargo's 101.

<a id="acceptance-checklists-23-and-24"></a>

## Acceptance Checklist (leaf XTASK.24)

- [x] **REPRODUCE / ISSUE** — at `021601c8`, `CARGO_TARGET_DIR=<a regular file> target/debug/xtask check-rustdoc` → `API-DOCS:
  FAIL — the workspace's rustdoc carries link or HTML defects`, no listed line, rc=1 (`before.out`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `run`'s `if rc != 0` branch took every failure to FAIL; the cause, `cargo doc` alone:
  `failed to create directory … Not a directory (os error 20)` (`../xt0106/misreport-cause.out`).
- [x] **FIX** — `Failure` and `failure` in `xtask/src/check_rustdoc.rs`; `run` refuses `Failure::Other` with cargo's tail.
- [x] **ADDRESSED (verified)** — the reproduction → `API-DOCS: REFUSED — cargo doc failed (rc=101) without naming a denied
  lint`, then `Not a directory (os error 20)`, rc=2 (`after.out`); the real tree `bash scripts/check_rustdoc.sh` rc=0, its
  `API-DOCS: ok (5 crate(s) documented; …)` line unchanged.
- [x] **NO REGRESSION** — `cargo xtask check-rustdoc --self-test` → `18 pass / 0 fail`; with every failure read as a defect in
  a disposable target `16 pass / 2 fail`, rc=1, both refusal arms missed by name, the source restored by `cmp`; `cargo test
  -p xtask` `37 passed`; clippy `-D warnings` rc=0.
- [x] **LOCKSTEP** — `docs/doctrines/evidence.md`, the book's API-reference page, `LIVE_STATUS.md` (re-derived),
  `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf XTASK.23)

- [x] **REPRODUCE / ISSUE** — `bash target/xtask/xt0106/measure.sh red` at `bc75e61d`: `r1-api-docs … index=1260KiB` to
  `r3-gate-api-docs rc=0 documented=5 index=2124KiB … max_footprint=228MiB`; `r2-api-docs … documented=0`, so each chain's two
  re-documentations are `make book`'s and the gate's (`red.summary`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `/usr/bin/time -l` per rustdoc: `crate=xtask rc=0 wall=16.63s max_rss=2644MiB
  peak_footprint=7158MiB` into the 104 MB index, `wall=0.85s … peak_footprint=153MiB` into an empty one
  (`../xt0105/expB.report`, `expA.report`); at `bc75e61d`, `Makefile:62` documents without the flags `check_rustdoc.rs:46` sets.
- [x] **FIX** — `document` (`cargo clean --doc`, then `cargo doc`) in `xtask/src/check_rustdoc.rs`; the same two lines in the
  Makefile's `book`; the sixteenth arm.
- [x] **ADDRESSED (verified)** — `bash target/xtask/xt0106/measure.sh green2`: nine steps each `rc=0 documented=5
  index=1260KiB index_files=182`, `max_footprint` 186 to 188 MiB; the real tree `bash scripts/check_rustdoc.sh` rc=0, its
  `API-DOCS: ok (5 crate(s) documented; …)` line equal to `bc75e61d`'s, `du -sk target/doc/search.index` → 1260.
- [x] **NO REGRESSION** — `cargo xtask check-rustdoc --self-test` → `16 pass / 0 fail`; with the reset removed in a
  disposable target `15 pass / 1 fail`, rc=1, the new arm missed by name, the source restored by `cmp`; an undeletable old
  output → `API-DOCS: REFUSED — the previous documentation could not be removed` (cargo's rc=101 and `Permission denied`),
  rc=2 (`refuse-control.out`); `cargo clean --doc` on an absent target rc=0, `Removed 0 files`; `cargo test -p xtask` `37 passed`; clippy `-D warnings` rc=0.
- [x] **LOCKSTEP** — `docs/doctrines/evidence.md`, the book's API-reference page, the knowledge card, `LIVE_STATUS.md` (1792
  arms, re-derived), `docs/TASK_TREE.md`, MEMORY, CHANGELOG.
