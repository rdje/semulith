# XTASK: cargo xtask becomes the front door, incrementally and with extreme care

## Metadata

- Tree ID: `XTASK`
- Status: `active`
- Roadmap lane: cross-cutting — Rust-native tooling (director, 2026-10-23; `decision_rust-native-tooling.md`)
- Gate: none of its own — every existing doctrine must stay green through every leaf
- Consumed by: the commit workflow — every slice of every tree runs the focused checks and the gate, which
  `XTASK.1`–`XTASK.2` front; consumption point: the first P4-SYSTEM slice after `XTASK.2` (`decision_lane-consumption`)
- Created: `2026-10-23`
- Owner: repo-local workflow

## Goal

`cargo xtask` is the project's automation entry point — check, gate, book, CI, focused checks — reached
through a dependency-free Rust crate, while every existing check keeps its behaviour. Python and shell tooling
moves behind it one shimmed, measured leaf at a time; nothing breaks on the way.

## Non-Goals

- No big-bang rewrite. A leaf ports one thing, keeps the old path as a shim, and proves equality.
- No change to the 35 scripts pinned by the retained M case or to their probes unless a new capture is planned.
- No new crate dependency, no network, no change to the vendored Cargo.lock identity.
- No change to the git hooks until xtask has run green behind them for a reviewed period.

## Acceptance Criteria (every leaf)

1. **Behaviour preserved, measured:** the same exit codes and the same output lines the gate matches, recorded
   before and after on the real tree.
2. **Shim first:** the old script or target stays and delegates (or is delegated to) until every gate arm that
   names it has moved and been fired RED again.
3. **No weakening:** no arm removed, no expected count lowered, no check skipped to make a port pass.
4. **Workspace health:** the wasm build, clippy at deny-warnings, `cargo test`, every doctrine and `make ci` green.
5. One leaf per commit, `COMMIT.md` workflow.
6. **Disposable target for altered builds:** a measurement that builds the workspace under altered sources or
   flags (a RED, a mutation copy, a bogus-flag probe) sets `CARGO_TARGET_DIR` (or `--target-dir`) under the unit's
   evidence directory or `target/tmp/<unit>` and removes it; the acceptance row names it
   (`decision_orphan-incremental-sessions.md`, 2026-10-26).

## Task Tree

- ID: `XTASK`
  Status: `active`
  Goal: cargo xtask as the front door, incrementally.
  Children: `XTASK.1` … `XTASK.7`, `XTASK.8`, `XTASK.9`, `XTASK.10`, `XTASK.11`, `XTASK.12`, `XTASK.13`, `XTASK.14`, `XTASK.15`, `XTASK.16`, `XTASK.17`, `XTASK.18`, `XTASK.19`, `XTASK.20`, `XTASK.21`, `XTASK.22`, `XTASK.23`, `XTASK.24`, `XTASK.25`, `XTASK.26`

- ID: `XTASK.1` — **the front door, delegation only**
  Status: `done` (`2026-10-23`, `SEMULITH-XTASK-0001`; owned on clean 79644a8; evidence target/xtask/xt0001;
  prototyped first in a detached worktree, target/xtask-proto, then removed)
  Goal: a std-only `xtask` crate and the `cargo xtask` alias; subcommands `check`, `gate`, `book`, `ci`,
  `vendor`, `hooks` that run exactly what the Makefile targets run; excluded from (or clean under) the
  workspace wasm32 build; registry and toolbox rows.
  Acceptance: each subcommand's exit code and output equal its Makefile target's on the real tree, including a
  RED case (a deliberately broken copy); `make` targets unchanged.
  Result: `xtask/` (std only, no dependency, `[lints] workspace = true`) forwards every argument to `make` from
  the repository root — `env!("CARGO_MANIFEST_DIR")`'s parent, never `make -C`, whose "Entering directory" lines
  would change the output — with the same streams and exit status (a signal is never success; a missing make is
  127); no argument runs `make help`. So every target keeps one definition, the Makefile, and the subcommand set
  is the Makefile's. `.cargo/config.toml` gains the alias `xtask = "run --quiet --offline --package xtask --"`;
  the workspace gains the member (Cargo.lock +4 lines, no dependency). Measured before landing, in a detached
  worktree sharing the vendored store: fmt, clippy -D warnings, the wasm32 workspace build and API-DOCS green;
  the Makefile's own vendor command for the new lock ran from the local cache with the workspace's three crates
  byte-identical. One effect to know: the lock change makes `make vendor` re-vendor once, which prunes the
  standard library's 31 crates the portability check's Miri leg keeps in the same store (34 → 3); that leg
  re-syncs them with `cargo vendor --sync` on every run, so this is churn, not loss. The API-DOCS ratchet counts
  `xtask/` too (record row `xtask 0`); README (layout, commands, `make book` now names the API reference — a
  RUSTDOC.2 alignment gap closed here), `docs/ARCHITECTURE.md` §4 (one ownership row; the book includes it) and
  the execution toolbox row follow.

- ID: `XTASK.2` — **the focused-check runner is tracked**
  Status: `done` (`2026-10-23`, `SEMULITH-XTASK-0002`; owned on clean 31f64ba; evidence target/xtask/xt0002)
  Goal: `cargo xtask focused` runs the focused check set the commit workflow uses today (26 checks plus
  `make book`), replacing the scratch runner scripts rebuilt per unit under target/.
  Acceptance: the same 26 results as the scratch runner on the same tree; RED when one check is broken.
  Result: `cargo xtask focused [--out DIR]` is native in the xtask crate (still std only); every other
  argument list still goes to make. The set is the `FOCUSED` table — the 26 commands the scratch runners have
  run since 2026-10-22, in their order — and it is now tracked for the first time. Each check runs from the
  root with stdin closed; its combined output goes to `DIR/<script stem>.log`, one line `HH:MM:SS <command>
  rc=<n>: <last line>` is printed, `focused-checks.json` records `[[command], rc]` per check, and the run
  ends `focused: <n> red of 26`, exit 1 on any red, 2 on bad arguments or an unwritable directory. It never
  commits; the commit stays the `COMMIT.md` workflow's. Three unit tests (every listed script exists and the
  set is 26; log names unique; the clock and verdict helpers). The runner is documented in the README and the
  execution toolbox, not in `COMMIT.md` or the task-tree guide: those are spine files the scaffold updater
  overwrites. From this unit on, the commit chain runs `cargo xtask focused` instead of a scratch copy.

- ID: `XTASK.3` — **one source of truth for the targets**
  Status: `done` (`2026-10-23`, `SEMULITH-XTASK-0003`; owned on clean dea2560; evidence target/xtask/xt0003)
  Goal: the Makefile targets delegate to xtask (or the reverse), never two definitions.
  Result: already true by XTASK.1's design, the reverse direction: xtask forwards every non-native argument
  list to make, and its one native command, `focused`, has no Makefile twin (measured: 14 Makefile rules,
  all `.PHONY`; one native). Now guarded: the natives are declared once in `NATIVE`, `main` dispatches
  through it, and a unit test reads the real Makefile, requires its rules and its `.PHONY` list to agree,
  and refuses a native name that is also a rule; a second test pins the rule parse (variables, recipes,
  comments ignored). Fired RED by a temporary `focused:` rule (`focused is defined twice`), the Makefile
  restored byte-identical. Moving a target's logic into Rust stays a later, per-target, shimmed step. The
  same unit sharded CHANGELOG.md (62,075 → 48,125 B; 18 oldest entries to docs/changelog/shard-0414.md,
  completeness `70 entries before == 52 kept + 18 moved`, SHARD-FREEZE 416 rows).
  Two defects owned mid-slice. The first focused run was RED on SEAM-INTEGRITY: the ROOT CAUSE box quoted a
  Python print, not a recognised evidence token; re-evidenced with `wc -l` and the Makefile's digest. Then the
  gate refused (18:56Z → 19:48Z) on API-DOCS: this unit's crate doc linked the private `NATIVE`
  (`rustdoc::private_intra_doc_links`, denied) — and the refusal's listing showed only missing-docs warnings,
  because since RUSTDOC.3 the failing build also warns on 267 undocumented items and the listing printed every
  diagnostic up to a 60-line cut-off, burying the one error. The link is now a code span; the check lists
  only denied errors (`defects()`), with two arms on an 80-warning crate proving the error is named and no
  warning line shown (self-test 15 / 0; arm total 1670). The focused set does not run API-DOCS (it predates
  it), so this cost a gate run; whether to add it is an open question below, not changed here.

- ID: `XTASK.4` — **the small shell glue, one script per leaf**
  Status: `done` (`2026-10-29`, `SEMULITH-XTASK-0072`: one script of fourteen ported, 13 stay shell by ruling 2, `decision_xtask-closes-with-shell-remainder.md`)
  Goal: the 14 shell scripts that are neither doctrine drivers nor pinned, each ported behind a shim.
  Inventory (measured 2026-10-24 on 90c69268; target/xtask/xt0004/inventory.md): 74 tracked `*.sh` — 55 doctrine
  drivers named by `check_doctrines.sh` or its project slot, 0 named by the retained case's
  `dependencies.sexp` (196 entries, none a shell script), 5 evidence or upstream artifacts (the three probe
  runners under `docs/tasks/artifacts/`, the two LinkedSpec repros) — leaving 14. Three are hook-coupled and
  wait for the hooks (non-goal above): `pre_push.sh` and `approved_push.sh` (the pre-push hook's body) and
  `gen_knowledge_map.sh` (called by the pre-commit hook). The others, smallest first: `build_bench.sh` (11
  lines), `build_c_guest.sh` (18, already one `exec python3`), `install_ci_mdbook.sh` (35, CI), `fetch_act4.sh`
  (37), `update_scaffold.sh` (78), `fetch_sources.sh` (96), `check_push_cadence.sh` (187),
  `check_no_background_jobs.sh` (188), `bootstrap.sh` (200), `check_portability.sh` (250, CI),
  `fetch_references.sh` (330). The thin wrappers gain little from a port; each slice states its gain.
  One script per slice and per commit, not per leaf: the task-source reader knows direct leaves only
  (`TREE.N`; a nested `XTASK.4.1` was refused as `foreign leaf`, measured), as P4-SYSTEM's slices do.
  Slice `4a` — `build_bench.sh` becomes `cargo xtask build-bench`: done (`2026-10-24`, `SEMULITH-XTASK-0004`;
  owned on clean 90c69268; evidence target/xtask/xt0004). The bench's wasm build is a native subcommand,
  `build_bench`, run by `make bench` through the old script, now a shim of three commands (`set -euo pipefail`,
  `cd` to the root, `exec cargo xtask build-bench "$@"`); `PORTED` lists it and a unit test refuses any other
  line in it, so the shim cannot grow a second definition. Measured equal before and after on the real tree:
  stdout byte-identical through the shim, the subcommand and `make bench`; module digest unchanged; the same
  exit status for a wasm-only build failure (101), a copy failure (1) and success (0). Gain: the first script
  out of shell, and the shape later slices follow — a native subcommand, a shim, a test holding the shim.
  Found while measuring (front door, not this slice): when the environment breaks rustc's target probe for the
  host (an invalid `RUSTFLAGS`), `cargo xtask` exits 1 with no message, because quiet `cargo run` prints
  nothing there, where `cargo build` exits 101 and names the flag; a compile error in xtask is still shown
  (101). Owned as an open question below: the fix trades XTASK.1's quiet output against the message.
  The remaining 13, measured on 557d2f56 (target/xtask/xt0004/findings.md), each with what limits its port:
  four are hook-coupled (`pre_push.sh`, `approved_push.sh`, `gen_knowledge_map.sh`, and `check_push_cadence.sh`,
  which `pre_push.sh` calls); three fetch over the network, so their clone or download path cannot be measured
  equal offline (`fetch_act4.sh`, `fetch_sources.sh`, `fetch_references.sh`); `install_ci_mdbook.sh` is read as
  text by `capture_book_dependencies.py`; `update_scaffold.sh` is the template's own updater;
  `build_c_guest.sh` is one `exec python3`, so a port adds a Rust forwarder and removes no shell;
  `check_no_background_jobs.sh` comes from the template and its ancestry exclusion would change under cargo;
  `bootstrap.sh` (a temporary local clone) and `check_portability.sh` are measurable offline. The doctrine
  drivers carry the larger gain, so `XTASK.6` goes first; these wait, each constraint recorded.
  Slice `4b` — the closing review (`2026-10-28`, `SEMULITH-XTASK-0062`; on clean a8d4d526, taken while every feature leaf waits on
  a ruling; evidence target/xtask/xt0062, census.sh → census.txt), documentation only. Every remaining script re-measured against
  what limits its port. Four are hook-family: `pre_push.sh` (called by `.githooks/pre-push`), `approved_push.sh` and
  `check_push_cadence.sh` (called from it), and `knowledge-map/scripts/gen_knowledge_map.sh` (called by `.githooks/pre-commit`;
  ordinary tracked bash) — the hooks change only after a reviewed period (Non-Goals). Three fetch over the network
  (`fetch_act4.sh`, `fetch_sources.sh`, `fetch_references.sh`: 2, 2 and 5 network lines), so their download paths cannot be
  measured equal offline, and the pinned `gate_report.py` prints `fetch_references.sh --verify-only` and names
  `build_c_guest.sh` in its report. `install_ci_mdbook.sh` is run by `doctrines.yml` and read as text by
  `capture_book_dependencies.py`; `update_scaffold.sh` is the bedrock template's own updater; `build_c_guest.sh` is one
  `exec python3` (18 lines: a port adds a forwarder and removes no shell); `check_no_background_jobs.sh` is the handoff rule's
  census, which the cleanup's delete act also runs as its fresh census, and its process-ancestry exclusion would change under
  cargo; `bootstrap.sh` is a fresh clone's first command and runs cargo only `if command -v cargo` — a shim would make the
  bootstrap need the toolchain it may come before (`decision_universal-registry-checks-stay-bash.md`'s first reason);
  `check_portability.sh`'s cold controls put stub `git`, `cargo`, `rustup`, `uname`, `arch` and `xcrun` first on PATH, so a
  shim's `exec cargo xtask` would be answered by the stub and the controls could not reach the instrument, and its equality
  needs the nightly Miri legs (about 100 min) and the Rosetta leg. Proposed: all 13 stay shell, the leaf closing with one
  script of fourteen ported (`build_bench.sh`, 4a) and the tree with it (9 of 9) — a change to the lane the director set, so
  the close waits on the director's word (Open Questions). Correction (§15, own defect): slice 6av recorded
  `knowledge-map/scripts/check_knowledge_map.sh` as "a submodule, read-only"; `git ls-files -s knowledge-map` lists ordinary
  tracked files (mode 100755) and `.gitmodules` names `vendor/linkedspec` alone. It is the universal registry's conditional
  `KNOWLEDGE-MAP` check, held local against a scaffold sync since `LIVE-CONTAINMENT.4` and run as text in crate-less fixtures
  by the orientation qualifier, so it stays bash by that decision's own reasons; the record gains the correction and the 6av
  paragraph is marked. Containment: XTASK.6's closed rows 6aq–6av (13,683 B) moved verbatim to `archive/XTASK-5.md` and its
  slice paragraphs 6ab–6av (43,129 B) to `archive/XTASK-6.md` (the a43b mechanism; the live file 125,750 B before
  this slice's text, ceiling 131,072 B); CHANGELOG.md sharded (14 oldest entries to `docs/changelog/shard-0420.md`, the head 64,688 → 48,558 B).

- ID: `XTASK.5` — **check-examples leaves the product CLI**
  Status: `done` (`2026-10-26`, `SEMULITH-XTASK-0010`; closed by decision, no code change)
  Goal: the development check `semulith check-examples` (called by RECORD-SCHEMA through `cargo run`) becomes
  `cargo xtask check-examples`; the product CLI keeps product commands only.
  Result: closed without a code change by `decision_check-examples-stays-in-the-cli.md` (the workflow, under the
  director's delegation of 2026-10-26, `decision_four-rulings-delegated.md`). The command validates the frozen
  records bundle and presents its report — the CLI's architectural role (`docs/ARCHITECTURE.md` §4, "user
  commands and report presentation") — so it was never development-only tooling, and the goal's premise
  ("the product CLI keeps product commands only") already holds. Moving it would have turned G1's criterion 3
  false unless the pinned `gate_report.py` changed, a planned capture of the retained M case for no product
  gain. The gate keeps calling it through `cargo run`; a future move travels with a capture that also teaches
  the report its new location. Measured unchanged: `grep -c 'Some("check-examples")' crates/semulith-cli/src/main.rs`
  = 1, `grep -c check-examples scripts/check_requirements.sh` = 2; `python3 scripts/gate_report.py`
  regenerates G1 byte-identical (GATE-REPORT ok).

- ID: `XTASK.6` — **doctrine drivers, one per slice**
  Status: `done` (`2026-10-28`, `SEMULITH-XTASK-0060`; slices 6a–6av: the project registry's 41 drivers in Rust behind held shims;
  the four universal-registry checks the project owns stay bash — `decision_universal-registry-checks-stay-bash.md`)
  Goal: unpinned doctrine drivers ported one at a time, output lines kept identical, arms re-fired RED.
  Inventory (measured 2026-10-24 on 557d2f56; target/xtask/xt0004/drivers.md): 54 drivers registered by
  `check_doctrines.sh` and its project slot — 7 spine (in `update_scaffold.sh`'s `NEUTRAL` list, so a scaffold
  sync would overwrite a port), 8 calling a pinned script directly (`gate_report.py`, `specfp.py`, `sexp.py`,
  `record_catalog.py`, `check_sexp_schema.py`, `records_sexp.py`, `dossier_sexp.py`,
  `retain_div_statement.py`), 39 free (transitive Python imports traced per slice, not yet in bulk). One
  driver per slice and per commit, as in `XTASK.4`. A ported driver's arms move into its xtask module, so the
  `DERIVED-COUNTS` arm total must count them there, or the claimed total would drop with no arm removed.
  Slices 6a–6aa (with 6r-b): [retained verbatim](archive/XTASK-3.md#slice-paragraphs-6a-to-6aa).
  Slices 6ab–6av: [retained verbatim](archive/XTASK-6.md#slice-paragraphs-6ab-to-6av).
  Slice 6k (`2026-10-27`, `SEMULITH-XTASK-0019`; on clean 04b650e7, the tooling slice taken while every feature leaf waits on a
  ruling — recorded in the Decisions): `EXERCISE-COVERAGE` is Rust — `xtask/src/check_exercise_coverage.rs` (874 lines; the
  220-line inline Python ported line for line as the first consumer of the Rust reader, with `riscv_asm.resolve_composition`
  ported beside it: one resolver, a missing fragment or an unmet `requires` refused by the pinned words) behind a held shim
  (`scripts/check_exercise_coverage.sh` → `cargo xtask check-exercise-coverage`). Measured before the apply in a disposable
  draft crate: the self-test `23 pass / 0 fail` (23 bash arms out, 23 `tally.arm(` in — the arm total unchanged), the real
  tree's stdout and stderr byte-identical to the bash driver's (`ok (5 profile(s) — every declared form exercised, 19/19 /
  200/200 / 52/52)`), and seven scratch fixture trees — green, unexercised, denominator lie, no composition, unresolved form,
  no guests, device contradiction — identical in stdout, stderr and exit status (`7 identical, 0 differ`; the first pass
  compared only the refusal path: the fixture roots lacked the two fragments the pseudo arms copy, both drivers refused
  alike). In tree: `cargo test -p xtask` `test result: ok. 12 passed`; clippy at deny-warnings rc=0 (clean on the first run; rustfmt reflowed the hand-written module before the chain). Next: slice `6l` — `check_unit_composition.sh`,
  the second consumer of the composition resolver, after the next five feature units.

- ID: `XTASK.7` — **the focused set runs API-DOCS**
  Status: `done` (`2026-10-26`, `SEMULITH-XTASK-0011`; owned on clean eaa63f58; evidence target/xtask/xt0012)
  Goal: `cargo xtask focused` runs the rustdoc check before `make book` (`decision_focused-set-runs-api-docs.md`).
  Result: `FOCUSED` gains `bash scripts/check_rustdoc.sh` (the registered driver path, a shim of
  `cargo xtask check-rustdoc`) between `check_requirements.sh` and `make book`; the set is 27 checks and the
  test says so. Measured on the clean HEAD and on the finished slice: `focused: 0 red of 26` → `0 red of 27`, 25 of
  the 26 earlier verdict lines byte-identical, the one difference `SEAM-INTEGRITY`'s box count (1543 → 1548: this
  leaf's five acceptance rows), one new line `API-DOCS: ok (5 crate(s) documented …)`; RED: a broken intra-doc
  link in `semulith-core` makes the run `1 red of 27` naming the lint and the line, restored byte-identical, the
  altered source built only in a disposable target directory. Documentation commits no longer run the check by
  hand.

- ID: `XTASK.8` — **the commit gate under ten minutes**
  Status: `done` (`2026-10-27`; opened `2026-10-26` on the director's instruction: "50min is not acceptable, that is way too
  long, we need to shorten it by a lot to accelerate feature implementation"; the tooling unit of the 5:1 ratio in
  place of slice 6j — slices a–c `SEMULITH-XTASK-0016`, slice d `SEMULITH-XTASK-0017`: 52–56 min → 6.8 min for a code
  commit, 27 s for a documentation commit)
  Goal: the pre-commit gate well under ten minutes for a code commit and a few minutes for a docs-only commit —
  the same checks, the same verdict lines, the same refusals; only wall time and the order of EXECUTION change,
  the order of REPORTING kept.
  Measured before (ddcee89f): the gate ran the 11 universal checks and the project slot's 41 one after another;
  the lived gates of 2026-10-26 (chain logs): 52–56 min (56, 52, 52 and 55 min); the per-check census (every project check at once on
  12 cores) put PROFILE-CONSISTENCY at 45 of those minutes, and alone, serial, on an idle machine its self-test
  is 2746 s (45.8 min) — 51 fixture arms 2.7 s in total, 1114 probe invocations (each a distinct `python3 [-O]
  scripts/probe_*.py [--mutation m]`) 2730 s of it — the heaviest script probe_matched_gpr_unit_evaluation.py at 11 s × 54, the longest single invocation probe_div_method.py 47 s; the census's serial sum, 3253 s (54 min), agrees with the lived
  gates (census under load: PROFILE-CONSISTENCY 2687 s, GUEST-GEN 201 s, RECORD-SCHEMA 97 s, ARTIFACT-COHORT 48 s, the rest ≤ 40 s).
  Slice a — the censuses (above). Slice b — `scripts/check_doctrines.project.sh` runs its registered checks
  through a bounded pool (`xargs -P`, POSIX, so the hook runs under any bash; `DOCTRINE_JOBS=1` is the old serial
  run, `DOCTRINE_TIMES=<file>` records each check's wall time) and reports them in registry order: a failing
  check's complete output, nothing for a green one — byte-for-byte the serial loop's output, measured on a stub
  registry (two red, three green, two cargo, one missing path) under pools of 1 and 12. Safe because every check
  owns its scratch (mktemp under target/doctrine-selftest, or a path only it uses — census in target/xtask/xt0017),
  no check writes a tracked file (mtime census over two pooled runs), and the cargo-invoking checks run one after
  another in a single LANE beside the pool: cargo re-uplifts a binary by copy to a fresh inode on every
  `cargo run` and releases its lock before the exec, so two concurrent runs of one binary race (the chain's own
  gate refused once with `never executed`; 4 of 36 runs failed at six-way concurrency). The lane is detected from
  each script's text (`grep -q cargo`): 13 checks summing 197 s, never overlapping (red_pool.sh `LANE-SERIAL`).
  Project slot: the pooled gate 406 s, its checks' own walls summing to 1137 s.
  The pool exposed a latent race in `scripts/artifact_cargo.py`: on macOS `killpg` on a group whose only member
  is an exited, unreaped leader returns EPERM (measured: zombie leader → EPERM, reaped → ESRCH, zombie leader
  with a live descendant → OK and the descendant dies); `_stop` tolerated ESRCH alone, so the pipe-overflow
  test's child, finishing first under load, made ARTIFACT-COHORT refuse once in the pooled run. `_stop` now
  tolerates EPERM too (nothing owned can be alive when it is returned); a 24th Cargo test with its omission
  seam `stop-zombie` reproduces the exact failure (ARTIFACT-COHORT self-test 148 → 150 arms).
  Slice c — PROFILE-CONSISTENCY's self-test prefetches its probe invocations in parallel
  (`scripts/doctrine_prefetch.py`, which enumerates them from the script's own text) and answers each
  `out="$(python3 …)"` from the record through a `python3` function that shadows the command inside the
  self-test only (an exact argv match is answered; anything else — a program on stdin included — runs live: a
  missed shape costs time, never a wrong answer; `PROFILE_CONSISTENCY_PREFETCH=0` is the serial control; eight
  unit controls in target/xtask/xt0017/control_shadow.sh). `--self-test` output identical with and without it;
  wall 2746 s (45.8 min) → 447 s (7.5 min: 5 s recording, ~350 s parallel, the rest answering; 0 misses; 24 jobs no faster than 12 — CPU-bound). The full gate after slices b and c, idle machine: 406 s (6.8 min), `=== all doctrines green ===`: PROFILE-CONSISTENCY 403 s, GUEST-GEN 323 s, RECORD-SCHEMA 97 s, ARTIFACT-COHORT 67 s, the rest under 45 s; the eleven universal checks together 3.1 s.
  Slice d (`2026-10-27`, applied on clean fa536bf7; evidence target/xtask/xt0018; `decision_docs-only-gate-path.md`
  first) — the docs-only path, one level up from the arms: a check that DECLARES its input closure (the tracked
  prefixes it reads, `DOCTRINE_CLOSURES` beside the registry, declared only after reading the check and the Python
  it calls for every path they open) is answered from its last GREEN run when the commit stages nothing inside the
  closure and the closure's content key (`git ls-files -s` over it, digested — every blob id as the commit will
  carry it) equals the recorded one (target/doctrine-gate/green/<ID>, per clone). No declaration, no staged set
  (a run outside a commit), a staged path inside, or a differing key: the check runs; a refusal is never recorded;
  `DOCTRINE_DOCS_ONLY=0` is the control and `DOCTRINE_TIMES` records a skip as `skipped`. Six closures declared —
  PROFILE-CONSISTENCY, GUEST-GEN, RECORD-SCHEMA, ARTIFACT-COHORT, DEF-GEN, CONTRACT-FREEZE — every one of them
  reading `scripts/` and none a document, so a documentation commit skips exactly the checks that bound the gate.
  Controls in a scratch repository (red_docs_only.sh): ten scenarios as predicted — no staged set runs everything; the first docs-only run records green (the red stub never); the second skips the closure stub only, serial and pooled alike with identical stderr; `DOCTRINE_DOCS_ONLY=0`, a staged path inside the closure and committed closure content no run has seen each run it; green again after. Measured: 27 s, `=== all doctrines green ===`, the six declared checks answered from the record (the recording run before it, every check running: 508 s); a code commit: every check runs — 406 s alone, 8–9.4 min as the chains lived it.
  Acceptance: the gate's verdict lines and refusals unchanged on the same tree (measured on the stub registry
  and on a real refusal); a code commit's gate well under ten minutes; every check's own scratch untouched by
  the others.

- ID: `XTASK.9` — **the units' own scratch removed**
  Status: `done` (`2026-10-28`, `SEMULITH-XTASK-0061`; opened by `ARTIFACT-CLEANUP.30`'s census, AC0086; on clean d860ac3f;
  evidence target/xtask/xt0061)
  Goal: every disposable build directory and scratch clone repository the XTASK units left under `target/xtask/` removed —
  rule 1 of `decision_orphan-incremental-sessions.md`, this tree's Acceptance Criterion 6 — every output, log and summary
  kept, and the removal made mechanical.
  Result: the cleanup's census attributed 450 of its 784 unrecorded files (2,295,034,299 B) to 40 draft-crate target
  directories (`target/xtask/xt0013` … `xt0059`, each a cargo target with `CACHEDIR.TAG`); a wider census found 228 scratch
  clone repositories in the `red-<epoch>` fixture directories beside them. Why they stayed: a draft target was rebuilt across
  a slice's iterations and nothing removed it at the unit's close, and `red_clone.sh` wrote each fixture's compared outputs
  (`*.bash.out`, `*.rs.out`, `tally`, the `summary.txt` the acceptance rows cite through the `red` link) into the directory
  that held its clones — a whole-directory removal would have destroyed cited evidence, and nothing removed the clones inside.
  `remove_scratch.py` validated every path by shape and content (a target: `CACHEDIR.TAG` and only cargo's entries; a clone:
  `.git`) and removed exactly 268 directories (11,125,043,200 B by `du -sk`): `target/xtask` 11,258,164 KB → 393,888 KB, the
  1,408 output files beside the clones all present after; of the AC0086 unrecorded population 450 gone and 334 left
  (1,399,591,247 B, the shared target's own orphan sessions, the `.29` ruling's), none under `target/xtask/`. Mechanical from
  now on, in the local helpers (untracked): `target/xtask/sweep_unit_scratch.sh <evidence-dir>` removes only a directory of
  the evidence dir carrying `CACHEDIR.TAG` and a directory inside a `red-*` carrying `.git`, refuses a path outside
  `target/`, and runs after every successful commit of the chain; `red_clone.sh` removes a clone once its outputs compare
  equal (a DIFFER keeps it for inspection). The sweep's control on a scratch layout removed exactly the target and the clone
  and kept the outputs, a plain directory and a link. Outside this leaf, listed for the director beside the `.29` ruling:
  18 nested cargo target roots of other trees' units (`target/p4-system-7`, `-11`, `-12`, `-13`, `target/refs`,
  `target/linkedspec`, `target/miri`, `target/miri.stale-*`), 24,135,434,240 B, all but `target/miri` older than the rule
  [corrected by `ARTIFACT-CLEANUP.33`: three of them are live — two cargo producer roots, 22.6 GB, and the dsp56300 build;
  the 15 stale ones, 968 MB, were removed].
  Card: `docs/knowledge/scratch-kept-beside-its-outputs-is-never-removed.md`.

- ID: `XTASK.10` — **the focused set runs rustfmt and clippy**
  Status: `done` (`2026-10-28`, `SEMULITH-XTASK-0063`; routed from `P4-SYSTEM.15` slice e-b with its evidence; on clean b917d1ba;
  evidence target/xtask/xt0063)
  Goal: a crate's formatting or lint drift is caught at the commit that makes it, not at the push boundary hundreds of commits
  later — the granted push of 2026-10-28 was refused by `make ci`'s `check` leg over two files formatted wrong since 2026-10-27.
  Result: `FOCUSED` (`xtask/src/main.rs`) begins with the first two steps of `make check`, `cargo fmt --all -- --check` and
  `cargo clippy --all-targets --all-features -- -D warnings`; a cargo step's log is named by its subcommand (`cargo-fmt.log`,
  `cargo-clippy.log`), and the tests hold the set at 29 and the two names. Measured on the clean HEAD and on the change:
  `focused: 0 red of 27` (192 s) → `0 red of 29` (198 s), the 27 earlier verdict lines identical; RED — one appended line both
  misformatted and a clippy error (`clone` on a `Copy` value) makes the run `2 red of 29`, exactly the two new checks
  (`cargo fmt` rc=1, `cargo clippy` rc=101), built in the disposable target/tmp/xt0063-red and removed, the file restored
  byte-identical. The change's own first draft was misformatted and the new check's command caught it before the commit.

- ID: `XTASK.11` — **the doctrine controls refuse and freeze (ruling 5)**
  Status: `done` (`2026-10-28`, slices a–e, `SEMULITH-XTASK-0064` … `0068`; the director's ruling 5, `decision_doctrine-controls-refuse-and-freeze.md`)
  Goal: the three doctrine-owner questions answered as ruled — `CITATION-QUOTES`' availability probe refuses on any
  unexpected exception (6r); `BOARD-VERDICT`'s and `STATE-GEN`'s controls judge frozen fixture copies, so a wrong live board or
  a hand-edited live rv64gc pair fails by name (6u, 6x). One doctrine per slice, each change fired RED. Widened by slice c:
  the ruling's rule is general (a self-test judges frozen copies, never live data), and a deleted source must fail by name, not
  read as "nothing declared yet" — so slice d censuses every doctrine whose controls read live data (BOARD-GEN measured so,
  GUEST-GEN noted at 6aq) and one slice follows per doctrine found.
  Slices 11a–11e: [retained verbatim](archive/XTASK-7.md#slice-paragraphs-11a-to-11e).

- ID: `XTASK.12` — **a quiet refusal names the arm that missed**
  Status: `done` (`2026-10-29`, slices a–c; hosted CI green on cefb0d84: doctrines 40782096575 `=== all doctrines green ===`, rust 40782096560 success; opened by the hosted doctrines run 40746652030 on 45f970c0)
  Goal: when a doctrine's quiet self-test (the one its real run makes before judging) misses, the refusal names every missed arm
  and its output, so a hosted refusal can be diagnosed from its log.
  Slices 12a–12c: [retained verbatim](archive/XTASK-7.md#slice-paragraphs-12a-to-12c).

- ID: `XTASK.13` — **the eleven fragile doctrines judge frozen copies (ruling 5's rule)**
  Status: `active` (slice a done `2026-10-29`; opened `2026-10-29`; open question (e) answered by the workflow under the director's delegation of 2026-10-28:
  "I do not think you need my input to take your decision on what to do next … schedule what you need to schedule")
  Goal: each doctrine `XTASK.11` slice e classified FRAGILE (target/xtask/xt0068/classification.md) judges frozen copies in its
  self-test, and a deleted or damaged live source fails by name instead of refusing; one slice per doctrine, each fired RED with
  the binary before and after on the doctrine's own corpus states. Order: DEF-GEN and GUEST-GEN (their live in-sync arm repeats
  the real check — dropped, a frozen pair kept), BOOK-INDEX, BOARD-GEN, PLATFORM-GEN, MATERIALS-BILL, EXERCISE-COVERAGE,
  CONTRACT-FREEZE, the RECORD-SCHEMA and UNIT-BOOKS probes, then PROFILE-CONSISTENCY's 14 probes case by case (a real-tree arm
  that is a deliberate prediction stays, named); DOSSIER-SCHEMA's legacy arm is checked on the way. Scheduled between the
  feature units (5:1).
  Slices 13a–13b3: [retained verbatim](archive/XTASK-7.md#slice-paragraphs-13a-to-13b3).
  Slices 13b4–13c: [retained verbatim](archive/XTASK-8.md#slice-paragraphs-13b4-to-13c).
  Slice k (`2026-11-14`, `SEMULITH-XTASK-0092`; on clean 1fa19741; evidence target/xtask/xt0092): the first of PROFILE-CONSISTENCY's probes, `probe_experiment_graph.py`, judges a frozen subset. The 5:1 turn, after `P4-SYSTEM.20` a to c. **What measuring found.** Of the 14 probes the classification named (target/xtask/xt0068/classification.md), two hold deliberate real-tree predictions and stay, named: `probe_requirement_status.py` and `probe_dossier_qualification.py` (both re-predicted at `P4-SYSTEM.20` slice a). This one ran three scope arms over the live rv64gc dossier through `load_scope`, which also reads the contract's registry under `crates/`. **The change.** Those arms read `scripts/fixtures/profile-consistency/experiment-graph/`: `REQ-D-FP-DEFER` and `REQ-D-ABI`, its one dependency, the three FP obligations and their four-version supersession chain, copied from 1fa19741 (8,407 B). Same arms, same counts. **The chain's focused set caught the first draft:** RECORD-SCHEMA validates every `requirements.sexp` in the tree, and `REQ-D-FP-DEFER` alone named a dependency the file did not hold (`DANGLING DEP … 'REQ-D-ABI'`); the fixture carries the dependency closure, and RECORD-SCHEMA reads 42 record files.
  Slice r (`2026-12-23`, `SEMULITH-XTASK-0112`; evidence target/xtask/xt0112): `probe_matched_gpr_property.py` and `probe_matched_gpr_property_evaluation.py` judge the frozen copy. The 5:1 turn, after `P5-BOARD.13` a to c2b. **What measuring found.** 36 and 38 live reads: the instruction definitions, the profile's catalogues, three cases and the m-forms guest, through eight modules that each resolve the repository from their own path. Pointing them at a copy one by one is how slice q's first draft missed two. **The change.** The new `scripts/frozen_probe.py` runs a probe again from a root of frozen data and today's code, so every module resolves to that root. Slice n's copy held all but three files; the m-forms case, its guest and its expectations are the new fixture `matched-gpr-property`. Two controls that named other live cases name the copy's second case.

  | Damaged live state | Before: property; evaluation | After, both | Still named by |
  | --- | --- | --- | --- |
  | none | `rc=0`; `rc=0` | `rc=0` | — |
  | `contract-obligations.sexp` garbled | 0 tests run; 25 | `rc=0` | DOSSIER-SCHEMA, RECORD-SCHEMA |
  | `requirements.sexp` deleted | 0 tests run; 25 | `rc=0` | DOSSIER-SCHEMA, RECORD-SCHEMA |
  | `state.sexp` garbled | 0 tests run; 25 | `rc=0` | DOSSIER-SCHEMA |
  | `m-forms.s` changed | 25; 12 | `rc=0` | `probe_matched_gpr_case.py`, `probe_div_capture_inputs.py`, GATE-REPORT |
  | the default case's `case.sexp` deleted | 0 tests run; 25 | `rc=0` | `probe_matched_gpr_case.py` |
  | `schema/expectations.sexp` deleted | 0 tests run; 25 | `rc=0` | DOSSIER-SCHEMA, which refuses to judge without naming the file |

  **What the move would have lost.** The property probe also pinned the list of 42 live cases, and it was one of two probes that read a recorded case's live guest: `probe_div_capture_inputs.py` reads four of the 42 guests, `derive_rv64gc_expectations.py --check-owned` none of them (its 42 guests are others). `probe_matched_gpr_case.py`, whose subject is the live declarations, now pins the list and compares all 42 live guests with the size and digest their cases recorded; a changed `fence-forms.s` is refused by guest and case. The `derived-status` count no longer follows the live status of `REQ-GC-M`. Every seam at the driver's count, plain and `-O` (112 of 112). Next at the 5:1 turn: `probe_div_capture_inputs.py` (256 live reads), then `probe_div_policy.py` (620).
  Slices 13o–13q: [retained verbatim](archive/XTASK-15.md#slice-paragraphs-13o-to-13q).
  Slices 13h–13j and 13l–13n: [retained verbatim](archive/XTASK-14.md#slice-paragraphs-13h-to-13n).
  Slices 13d–13g: [retained verbatim](archive/XTASK-9.md#slice-paragraphs-13d-to-13g).

- ID: `XTASK.14` — **a killed gate cannot block a cleanup: printable prefetch keys**
  Status: `done` (`2026-11-06`, `SEMULITH-XTASK-0083`; on clean f73cbf53; evidence target/xtask/xt0083)
  Goal: the defect `ARTIFACT-CLEANUP.37` found. `XTASK.8`'s prefetch names its record files with U+001F and U+001E. A gate that dies leaves them under `target/doctrine-selftest/`, and the artifact census rightly refuses a control character, so one killed gate blocks every later cleanup until someone removes them by hand. **This is the second time:** AC0085 hit it on 2026-10-27, and `docs/knowledge/a-name-one-tool-writes-is-a-path-another-tool-refuses.md` named the fix without scheduling it.
  Result: a record key is now each argument percent-encoded, joined by commas, on both sides (`record_key`, `doctrine_prefetch.key`); a new arm holds the two equal through `doctrine_prefetch.py --key`, because a difference would not fail anything: every arm would quietly run live. Not counted in the 5:1, being a defect's fix. **Measured** (red-before.txt, red-after.txt, misses.txt): before, `census refuses: unsafe relative path`; after, the census accepts it; `PROFILE_CONSISTENCY_PREFETCH_MISSES` over a whole self-test wrote nothing: 0 misses, `PROFILE-CONSISTENCY: ok`. Left alone: a dead process's scratch directory stays until a cleanup's hand reaches it, which the census can now read and the recurring record can name.

- ID: `XTASK.15` — **the commit chain and its scratch sweep are tracked**
  Status: `done` (`2026-11-10`, `SEMULITH-XTASK-0089`; found by `ARTIFACT-CLEANUP.40`, AC0096; on clean 8f8caa23; evidence target/xtask/xt0089)
  Goal: `target/xtask/xt0002/commit-chain.sh` and `target/xtask/sweep_unit_scratch.sh` run for every unit, yet both are untracked files under `target/`. A fix to either is not versioned, and removing `target/` removes them. AC0096 found the cost: the sweep had left 21 scratch clones of 13 landed units (524,516 KiB), because it looked only inside `red-*`. It is fixed in place, with a control, on this disk only. Move both behind `cargo xtask`, the chain's refusal of an empty message and the sweep's control as tests: a repository one and two levels down removed; a broken `.git`, a symlink and every file kept. One slice, at the next XTASK turn, ahead of `XTASK.13`'s next: it is small, and every unit's commit runs through it.
  Result: `cargo xtask commit-unit <evidence-dir>` is the chain and `cargo xtask sweep-scratch <evidence-dir>` the sweep, in `xtask/src/commit_unit.rs`. The 5:1 turn, after `P4-SYSTEM.18` slice c1. **Kept:** the refusal of an empty or misshapen message before any check runs, the focused set into `<dir>/commit-focused`, `git commit -F` under the hooks with its output in `<dir>/commit.log`, the message emptied only when the commit lands, then the sweep. **Measured equal:** on two identical layouts the shell sweep and this one remove the same four directories and leave the same 16 paths (equivalence.txt). **Two hazards closed, each measured.** (1) A hook's `GIT_DIR` and `GIT_INDEX_FILE` would send a scratch repository's git into the committing one. Every git here drops those variables: pointed at a decoy repository, the tests pass and the decoy is untouched, and with the scrub omitted seven of eight fail and the decoy's config is written (decoy.txt). (2) Under `cargo run` the gate would inherit 16 variables that describe the `xtask` package (env-xtask.txt), so `git commit` starts without them. **Controls:** 10 tests on scratch repositories; each of 17 guards, weakened alone, fails one (mutations.tsv). **Corrected at `XTASK.16`:** this record and its commit message said `cargo test` ran them at every commit. Nothing did then. The focused set does since `XTASK.16`. The shell files stay under `target/` as one-line callers. This unit lands through `cargo xtask commit-unit`.

- ID: `XTASK.16` — **a check runs when its driver changes: the gate's skip is turned round, and the chain runs the tests**
  Status: `done` (`2026-11-10`, `SEMULITH-XTASK-0090`; found landing `XTASK.15`; on clean 276ce805; evidence target/xtask/xt0090)
  Goal: `XTASK.15`'s gate took 2.5 minutes where the two before it took 21. The gate may answer six heavy checks from their last green run when a commit stages nothing inside the inputs each declares (`XTASK.8` slice d). No declaration named `xtask/`, where all six drivers have lived since 2026-10-27, so a commit changing only a driver skipped that driver's own check.
  Result: not counted in the 5:1, being a defect's fix. **Measured.** (1) Of 189 commits since 2026-10-27, 11 change `xtask/` and stage nothing inside any of the six declarations, and `447ad5f9` changed three of the six drivers that way. (2) Nothing wrong landed: all 42 doctrines pass with nothing skipped, and `cargo test --all` passes 529 tests. (3) The declarations were incomplete for documents too. With every documentation file absent, five of the six pass. `PROFILE-CONSISTENCY` passes only with four present: three decision records the dossier's selections name, and one unit-book page a probe opens. **The fix.** The declaration is turned round. `scripts/doctrine_skip.sh` keeps a short ledger of documentation that records the work. A check skips only when every staged path is ledger and every tracked byte outside the ledger is as it was at the check's last green run. A ledger document that tracked data names is derived at each commit and counts as an input. So code never skips, and nothing has to list it. The gate runs the rule's 37 controls before it may skip, and refuses in one second when they fail. `scripts/probe_ledger_independence.sh` repeats the measurement. **The tests.** Nothing ran `cargo test` at a commit, though `XTASK.15`'s record said so. The focused set now runs `cargo test --all` third: 30 checks, and 40 s more. **Room.** `XTASK.13`'s slices d to g moved verbatim to archive part 9, and six count clauses left the toolbox. `decision_docs-only-gate-path.md` carries the addendum.

- ID: `XTASK.17` — **the ledger's independence is re-measured at the push boundary**
  Status: `pending` (opened `2026-11-10` by `XTASK.16`)
  Goal: the gate's own controls hold the skip rule to its logic, and the documents data names are derived. One thing they cannot see is a script that starts reading a ledger document. `scripts/probe_ledger_independence.sh` measures exactly that in about 20 minutes, and today it runs by hand. Run it where the push suite runs, on a scratch copy of the tree if the suite's other legs must not see documents vanish, and refuse the push when a skipping check reads the ledger.

- ID: `XTASK.18` — **the chain's message check says what it wants, and accepts what the hook accepts**
  Status: `done` (`2026-11-10`, `SEMULITH-XTASK-0091`; found landing `SEMULITH-LC-0056`; the XTASK turn after five features; evidence target/xtask/xt0091)
  Goal: `cargo xtask commit-unit` refused the subject `SEMULITH-LC-0056: …` in one second with `EMPTY-OR-MALFORMED git_message_brief.txt: not starting the gate`. The commit-msg hook accepts that shape, and the four push records carry it. The check wants a space after the number, as the shell chain's did, and its refusal does not say so. Accept a colon there too, and print the shape it wants. Small: a one-second refusal, and the unit landed with the usual `(leaf …)` subject.
  Result: the XTASK turn after five feature units (`.18` c2a, c2b, `.19` a, `P5-BOARD.13`'s brief, `.20`'s brief). `subject_shaped` in `xtask/src/commit_unit.rs` accepts a space or a colon after the number, and the refusal prints the shape it wants and the first line it got, cut at 80 characters. Before: `SEMULITH-LC-0056: …` refused with no reason. After: the same subject passes the check (a unit test), and `SEMULITH-P4-0396; another mark` is refused with both halves printed. The hook stays the judge of the subject; this only keeps the gate from running on a message that cannot pass it.

- ID: `XTASK.19` — **the toolchain floats: hosted CI installs today's stable, so a Rust release turns it red with no code change**
  Status: `done` (`2026-11-15`, `SEMULITH-XTASK-0099`: hosted `rust`, `doctrines` and `portability` green on `becb13cc`; found `2026-11-14` by the approved push `SEMULITH-PUSH-0007`: hosted run `43633628211`, `rust`, failed on `aa93d858` while `make ci` was green twice locally; slices a and a2 done `2026-11-14`, `SEMULITH-XTASK-0096` and `-0097`; slice b `2026-11-15`, `SEMULITH-XTASK-0098`)
  Defect: `rust-toolchain.toml` names `channel = "stable"`, and all three workflows install and select `stable` (`RUSTUP_TOOLCHAIN=stable`), so each hosted run takes that day's release while this host's `stable` is 1.95.0. Rust 1.100.0 came out on 2026-11-09, after the last hosted run (2026-11-07), and its clippy flags `needless_range_loop` at four sites in `crates/semulith-dsp56300`: `dump.rs` lines 42, 45 and 48, and a test at `exec.rs` line 882. `cargo clippy --all-targets --all-features -- -D warnings` fails on them. **Reproduce:** `RUSTUP_HOME=.app-data/rustup-ci rustup toolchain install 1.100.0 --profile minimal --component clippy,rustfmt`, then that clippy command under `RUSTUP_TOOLCHAIN=1.100.0` and an on-volume `CARGO_TARGET_DIR`: the same four errors (target/ci-recovery/toolchain-drift/clippy-1.100.log). Crates that depend on `semulith-dsp56300` were not reached, so more may follow. **Impact:** the hosted `rust` workflow is red; any later push can fail the same way on a release nobody chose.
  Plan: (a) the four loops iterate their arrays, and clippy 1.100 runs again until the workspace is clean; (b) the toolchain is pinned to one exact version that `rust-toolchain.toml` names and every workflow installs, so local and hosted builds judge with the same clippy, and a version bump becomes a unit of its own, with a decision record (after `LIVE-CONTAINMENT.6`: the decisions index has 23 B left); (c) the push that turns hosted CI green is the director's to approve. **Approved, 2026-11-14, the director's words:** "Granted \"Your call, later: turning hosted CI green needs one more push after XTASK.19 lands. I'll ask then.\"." With a caution, also theirs: "Look push shall be exceptional so please do not use exceptionality to push without honoring the push cadence. So I hope these pushes of yours are really exceptional." So: exactly one push, for this purpose only, after this leaf lands and `make ci` is green on the pinned toolchain, through `scripts/approved_push.sh` with those words; nothing else rides on it, and every later push waits for the 300-commit cadence.
  Second symptom (found `2026-11-14` reading hosted run `43633628199`, `portability`): the native leg `host (ubuntu-latest, rv64i-lab-v0)` failed and the matrix cancelled the other three. Rust 1.100.0's cargo puts integration-test executables under `target/debug/build/<package>/<hash>/out/`, and five test files in `crates/semulith-cli/tests` found the `semulith` binary two directories above their own executable: ten tests panicked on `NotFound` (the uploaded `native.log`). **Reproduced** on 1.100.0 here: `cargo test --all --no-fail-fast` 529 passed, 10 failed, every failure that spawn (target/xtask/xt0097/test-1.100-before.log). The same root cause: a release nobody chose.
  Acceptance: `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all` pass on the pinned toolchain locally and in the hosted `rust` and `portability` workflows; the pin is held by a check, so a workflow that floats again refuses.
  Order: next, before `P4-SYSTEM.20` g: a red hosted CI is a defect owned now. Maintenance, not a feature unit.
  Slice a (`SEMULITH-XTASK-0096`, evidence target/xtask/xt0096): the three register loops in `dump.rs` iterate `m.r`, `m.n` and `m.m` with `enumerate()`, and the test at `exec.rs` zips the addresses with the slice `m.x[0x200..=0x20D]`. Clippy 1.100.0 now passes over the whole workspace (`clippy-1.100.log`, every crate checked, `rc=0`); on the same target directory HEAD's files fail with exactly the four errors (`red-head.log`, `rc=101`). On this host's 1.95.0, fmt, clippy and the crate's 17 tests pass, and the runner's dump is byte-identical to HEAD's on all six DSP guests with `--dump-mem --dump-stack` (`dump/cmp.log`). Slice b, the pin and the check that holds it, follows `LIVE-CONTAINMENT.6`, so its decision record has room.
  Slice a2 (`SEMULITH-XTASK-0097`, evidence target/xtask/xt0097): the `cli` helper in the five test files runs `env!("CARGO_BIN_EXE_semulith")`, the path Cargo sets for a package's integration tests, instead of climbing from its own executable. On 1.100.0 `cargo test --all --no-fail-fast` now passes 539 of 539 (`test-1.100-after.log`), and clippy 1.100.0 stays clean; on 1.95.0, fmt, clippy and the crate's 14 tests pass. The tests' `root()` helpers still climb to the repository root from their executable, which holds while `target/` lives inside the repository, as it must on this volume; they were left. The closed acceptance checklists of `XTASK.7` to `XTASK.12`, `XTASK.15`, `XTASK.16` and `XTASK.18` moved verbatim to `archive/XTASK-11.md` (`move.log`: two spans, 22,377 B, each found once with its digest), so this file has room for slice b: 129,456 → 107,392 B before this record.
  Slice b (`SEMULITH-XTASK-0098`, evidence target/xtask/xt0098): `rust-toolchain.toml` names `channel = "1.95.0"`, and the three workflows set `RUSTUP_TOOLCHAIN=1.95.0` and run `rustup toolchain install 1.95.0`. 1.95.0, not the newest release, because it is the exact build (`59807616e`) behind every local gate, the version-0 release and the recorded portability rows: pinning it changes nothing this host measures, and moving to 1.100.0 is a later unit of its own, which slices a and a2 already prepared. The new doctrine `TOOLCHAIN-PIN` (`xtask/src/check_toolchain_pin.rs`, shim `scripts/check_toolchain_pin.sh`, registered after `ARTIFACT-COHORT`) refuses a channel or a partial version in the toolchain file, and a workflow step that selects a channel, another release, or a variable not assigned from the Miri leg's printer; its self-test judges ten frozen fixtures. Born in Rust behind a shim, like the 42 ported drivers. The local toolchain stays the same build: `rustup show active-toolchain` names `1.95.0-aarch64-apple-darwin`, `rustc 1.95.0 (59807616e 2026-04-14)`. Its targets match what local checks need (`wasm32-unknown-unknown`); the Rosetta leg's `x86_64-apple-darwin` is not installed in it, and since that leg runs only by hand, the target is added when a unit next records it (`.20` g), as the leg's hint says. Recorded in `decision_the-toolchain-is-pinned.md`.
  Closed (`SEMULITH-XTASK-0099`, evidence target/xtask/xt0099): the director's one push, `SEMULITH-PUSH-0008` (`aa93d858..becb13cc`, `make ci` green before the record and again at the boundary), and the three hosted workflows on `becb13cc` all `success`: `rust` 43659032658 (fmt, clippy, tests; `1.95.0-x86_64-unknown-linux-gnu installed - rustc 1.95.0 (59807616e 2026-04-14)`, the same build as this host), `doctrines` 43659032615, `portability` 43659032609 (`miri`, the four native host legs and `agree`). The native x86-64 leg on the version-1 engine, the purpose of `SEMULITH-PUSH-0007`, is recorded by `P4-SYSTEM.20` g from that run. Every later push waits for the 300-commit cadence.

- ID: `XTASK.20` — **a seam that does not apply exactly once is an error, never a RED**
  Status: `pending` (opened `2026-11-23` by `GEN-UNTRACK.3` b2, `SEMULITH-GU-0007`)
  Defect: a probe checks that a seam's target text occurs once with `assert src.count(old) == 1`. Where that runs inside a
  unittest test or its `setUp`, an `AssertionError` is scored as a failure, so a seam whose target matches twice or not at
  all reads `1 tests / 1 failures`, which is exactly the RED the gate expects; under `-O` the assert is stripped and
  `replace(old, new, 1)` mutates the first match. Found in `probe_div_policy.py`: `effect-case` and `effect-guest` matched
  both `_config_effect` and `_walk_record` since their walk lines were added. Normal mode scored them RED through the
  assert, and `-O` hit the effect's lines only because that function comes first. b2 made the check a `RuntimeError` there
  (an error in both modes) and gave each seam the effect's next line; all 55 seams then went RED in both modes.
  Reproduce: at `5ee57ab6`, `python3 -B scripts/probe_div_policy.py --mutation effect-case` prints `AssertionError:
  effect-case` and `1 tests / 1 failures / 0 errors` (its target occurs 2 times; `target/gen-untrack/gu0007/head-effect-case.txt`).
  Impact: a guard whose seam stopped applying would still read RED.
  Census (`2026-11-23`): 12 more probes use an assert for it (`probe_c_author`, `probe_c_guest_image`, `probe_gc_author`,
  `probe_gc_cache_author`, `probe_gc_counter_author`, `probe_gc_fetch`, `probe_gc_integer_author`, `probe_gc_owned_extent`,
  `probe_gc_parcel_guest`, `probe_gc_privilege_author`, `probe_gc_provenance`, `probe_statement_trace`). Ten run it in
  `main()`, where a failed assert crashes the run and the gate's exact-line match catches it. In two it runs inside a test
  or helper (`probe_statement_trace.load_module`, `probe_gc_counter_author.terminal_control`), and in
  `probe_gc_owned_extent` it runs in `run()`, not yet read. `probe_statement_trace`'s 7 seams are singular today. The other
  11 keep their seams in other structures, not yet counted.
  Plan: each of the 12 raises an error when a target is not singular; a census proves every seam target singular in its
  module; and `probe_div_policy.py` gains a seam for the walk record's own `its case` pin, which no seam covers today.
  Order: the next XTASK turn after `XTASK.13` o, or sooner if a seam is found non-singular. Maintenance, not a feature unit.

- ID: `XTASK.21` — **a probe whose build fails says how it failed**
  Status: `done` (`2026-11-24`, `SEMULITH-XTASK-0102`; opened by `GEN-UNTRACK.4` c, `SEMULITH-GU-0023`; maintenance, counted as
  neither a feature nor an XTASK turn)
  Defect: `probe_csr_author_engine.py` runs `cargo build -q --offline -p semulith-cli` and, on failure, prints `REFUSED — the
  engine did not build: <the last 300 characters of stderr>`. It drops the exit status, so a build killed by a signal, or
  one that fails without writing to stderr, reads as an empty reason and cannot be diagnosed.
  Reproduce: the first chain of `SEMULITH-GU-0023` (`2026-11-24`, 12:21 to 12:41 UTC) was refused at PROFILE-CONSISTENCY's
  self-test: `RED the author's pre-b1 tvec rule is named expected rc=1 … got rc=2`, `CSR-AUTHOR-ENGINE: REFUSED — the engine
  did not build: ` (`target/gen-untrack/gu0023/commit-refused.log`). Both arms passed on rerun at their pins (0 and 6 differ,
  `csr-rerun.txt`), and `target/debug/semulith` was last written before the chain, so the build exited non-zero with no
  stderr: most likely killed. The same silent self-test refusal is recorded twice before (2026-10-21, 2026-10-23).
  Impact: a transient refusal costs a whole commit chain, about 25 minutes, and leaves no evidence of its cause.
  Census: of the two scripts that run `cargo build`, `run_dsp56300_smoke.py` uses `check=True`, whose exception carries the
  status, and the gate does not run it; this probe is the only one that loses it.
  Fix: the refusal names the exit status, or the signal when the process was killed, then any stderr.

  Result (`2026-11-24`, `SEMULITH-XTASK-0102`, evidence `target/xtask/xt0102`): the refusal reads `the engine did not build
  (<status>): <stderr>`, where the status is `killed by signal N`, `exit N`, or `exit 0 but target/debug/semulith is absent`.
  Controls through the real `main()` with the build call replaced (`controls.txt`): SIGKILL with no stderr → `(killed by signal
  9)`; exit 101 → `(exit 101): error[E0425] …`; exit 0 with the binary absent → `(exit 0 but … is absent)`; each rc=2. The
  gate's two arms keep their pins (0 and 6 differ). The next silent refusal will name its cause; its root cause is then
  measured, not guessed.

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

- ID: `XTASK.25` — **DOSSIER-SCHEMA's ok line prints its internal marker**
  Status: `pending` (opened `2026-11-30` by the `GEN-UNTRACK.6` brief, `SEMULITH-GU-0035`; maintenance, counted as neither
  a feature nor an XTASK turn)
  Defect: the verdict on the real tree reads `DOSSIER-SCHEMA: ok (345 __SKIPPED__ 6 (baseline.sexp, hosted-matrix.sexp,
  portability.sexp, sail-identity.sexp))`. `run` strips the sweep's leading `__VALIDATED__ ` and prints the rest, so the
  inner `__SKIPPED__` marker reaches the reader, and the parenthesis lists 4 distinct names for 6 skipped files.
  Reproduce: `bash scripts/check_dossier_schema.sh | tail -1`. The shell driver printed the same line before the port
  (`git show 258c10f6^:scripts/check_dossier_schema.sh`, its `sed -n 's/^__VALIDATED__ //p'`), so the port reproduced it.
  Impact: cosmetic; the verdict and exit status are right.
  Goal: the ok line reads its counts in words (validated, skipped, and the skipped names with their counts); a self-test
  arm holds the line's shape.

- ID: `XTASK.26` — **the gate's own probes do not fail because the host is busy**
  Status: `done` (`2026-12-23`, `SEMULITH-XTASK-0111`; evidence target/xtask/xt0111; maintenance, counted as neither a
  feature nor an XTASK turn)
  Defect: PROFILE-CONSISTENCY's self-test was refused three times on `2026-12-23`: the chains of XTASK-0110 (06:18Z) and
  GU-0067 (07:32Z), and the second suite run of `SEMULITH-PUSH-0010`, whose push was refused with it
  (`target/push/refused-0010/`, 1634 pass / 3 fail). Each time macOS, at a load of 80 to 150, answered EPERM where the capture
  collector signals the group of a child it has already reaped, and a finished run read `unavailable`.
  Root cause of the third: GU-0067's repair wrapped `os.killpg` in the probe's own process. `probe_div_command.py`,
  `probe_div_capture_retention.py` and `probe_div_method.py` run the collector in a child Python. The check behind that
  repair's claim ("the four probes that run the collector") imitated the refusal in the parent alone, so it could not see them.
  Goal: an EPERM that passes never decides an arm, wherever the collector runs; an EPERM that stays still fails it.
  Result: `scripts/settle_killpg.py`, imported by a probe, makes `os.killpg` ask again for up to 5 s, there and in every Python
  it starts (`scripts/settled_killpg/usercustomize.py` through PYTHONPATH; `python -I`, the collector's own launcher, ignores
  it). **The census, now across processes** (`census.py`, one EPERM imitated per group in each Python of the tree): of the 57
  probes the driver names, 8 reach `killpg`. Before, 3 of the 7 that run the collector failed, the three of the push. After,
  all 7 pass with one EPERM per group and with three. The eighth, `probe_capture_guarded.py`, fails under this imitation by
  construction, since each of its attempts makes new groups; it repeats the attempt itself (XTASK.13 q). The xtask test
  `settled_killpg` holds the three promises. When `P4-SYSTEM.24`'s window repairs the collector, both files go (they went on `2026-12-24`, `SEMULITH-P4-0453`).
  Not explained: why macOS answers EPERM there. Listing every process in four loops beside 1,392 trials did not provoke it.
  Second finding (`2026-12-25`, `SEMULITH-XTASK-0119`; evidence target/xtask/xt0119; maintenance, as the first): the commit of `SEMULITH-P6-0004` was refused at a load above 40. A control
  plants a fault in the collector, one that does not wait for the host to settle, and expects one of 26 tests to fail. The other tests start real children, and on a busy host the
  same fault loses some of those too: 2 and 3 failed. The fault was caught; the count was the host's.
  Result: the probe judges this fault by its own test, which imitates the host. `busy.py` answers the first signal to each finished group with EPERM: before, the fault
  lost 14 of 26 tests there and 1 on a calm host; now it loses 1 of 1 on both. The unchanged collector passes all 26 on both.

- ID: `XTASK.27` — **the gate's checks run side by side again**
  Status: `done` (`2026-12-24`, `SEMULITH-XTASK-0113`; evidence target/xtask/xt0113; the XTASK turn due after `P5-0035`, taken early
  because it shortens every commit before it)
  Defect: `XTASK.8` gave the gate a pool, and kept a lane beside it for the checks whose script names cargo, because two `cargo run` of
  one binary race for it. Every port to Rust moved a check into the lane. Since the last port (`XTASK.6`) all 45 were in it and the
  pool was empty, so the gate ran one check after another: in the commit of `P5-0027` they took about 2,370 of its 2,519 seconds, of which PROFILE-CONSISTENCY 1,218 and GUEST-GEN 294.
  Goal: no check waits for another unless both need cargo, and the verdicts, their order and their text stay as they are.
  Result: the gate builds xtask once and puts a private copy of it first on the checks' `PATH` under the name `cargo`
  (`xtask/src/gate_cargo.rs`). `cargo xtask <check>` is then that copy; any other cargo command goes to the real one, one at a time, under
  a kernel lock that ends with its holder. The pool is half the machine's cores wide, since the longest checks have pools of their own.
  Measured: all 45 checks, 2,778 s of work, ended in 1,254 s on a machine that other projects kept busy (load 32 to 42 on 12 cores). PROFILE-CONSISTENCY alone took 1,253 s of them, so it is now the length of the gate; the next longest is GUEST-GEN. In that copy four checks were red for one reason, a build script compiled for another copy of the tree; after a rebuild three were run again and are green, and the fourth, PROFILE-CONSISTENCY, had missed only the self-test cases that build the engine. This commit's own gate runs all 45.
  Found on the way: an earlier note of this session named `probe_div_policy.py` as the gate's cost. It was the lane.

- ID: `XTASK.28` — **the gate's probes read the definition once**
  Status: `done` (`2026-12-24`, `SEMULITH-XTASK-0114`; evidence target/xtask/xt0114; the 5:1 turn, after `P4-0450` and `P5-0027` to `P5-0030`)
  Defect: PROFILE-CONSISTENCY's self-test makes 1,583 probe runs at every commit, and the gate of `SEMULITH-GU-0068` spent 37 min on a host at load 28,
  nearly all of it there. Root cause for a third of those runs: `matched_gpr_image.canonical_guest_assembler` reads the 23 files of the guest
  definition at every call. `probe_matched_gpr_unit_evaluation.py` calls it for each fixture and so parsed the same files 118 times: 20.5 of its 41.7 s under
  the profiler (`ue.txt`). The module is pinned by the 42 cases' manifests, so the repair cannot be made there.
  Goal: the same probes, tests, planted defects and verdicts, without the repeated reads.
  Result: `scripts/definition_memo.py` keeps the last context while the 23 files hold the same bytes; it compares them at every call. Any change is a new
  read, and a refusal is never kept. 14 probes whose subject lies after the context install it at the start of `main`; the probes of the assembler and of the
  definition do not. Over the 14, one run of each costs 25 s of CPU instead of 56 s (`before.txt`, `after.txt`), so the 522 runs they make at a commit go
  from about 2,130 s to about 1,010 s, an estimate from those runs. **Nothing else moved**: all 522 runs give the verdict line, exit status and failing tests the
  gate itself recorded without the memo (`compare.txt`).
  Not done: `probe_div_policy.py`'s real-tree test and `probe_matched_gpr_unit_evaluation.py`'s own child processes are the largest costs left.
  Tried and rejected: the memo inside the children that `probe_div_command.py`, `probe_div_capture_retention.py` and `probe_div_method.py` start. Each child reads the
  context twice, on purpose, while the review watches which files a preparation opens; run side by side, the three cost 3 to 6 % less (27.6 to 26.1, 20.9 to 19.6 and
  108.4 to 105.0 s of CPU), too little for one more rule to keep.

- ID: `XTASK.29` — **a check that finds its text cannot say it did not**
  Status: `done` (`2026-12-24`, `SEMULITH-XTASK-0115`; evidence target/xtask/xt0115; the 5:1 turn due after `P5-0040`, taken early)
  Defect: SEAM-INTEGRITY refused twice in one morning with `9 pass / 1 fail` while the text it looked for stood in its own output, and passed when asked again.
  **Reproduce:** `bash target/xtask/xt0115/pause.sh`. **Impact:** a busy host refuses a good commit; in `check_lesson_promotion.sh` the same shape failed open, so a staged lesson
  could pass unread.
  Root cause: `printf '%s' "$out" | grep -qF …` under `pipefail`. Bash writes a text line by line: the refused one, 1,129 bytes, in 12 writes. `grep -q` leaves at its first match, here in
  the first line. If the host pauses the writer there, its next write is killed (exit 141), and the pipeline reports a failure. Two scripts had warned against the shape in
  a comment, and nothing read the others.
  Goal: no script asks this question in a way that a busy host can answer wrongly.
  Result: 28 places in 11 scripts read a here-string, which has no writer to kill. The xtask test `no_script_reads_a_pipe_with_grep_q_under_pipefail` reads every tracked shell script that sets
  `pipefail` and names each such pipe. Two exceptions, both stated in it: `head -1`, which writes once, and the control that plants the shape in a copy.
  First guess, corrected by measurement: 6,500 runs of the pipe on a quiet host missed none, so the shape alone proves nothing; the paused writer does.

- ID: `XTASK.30` — **the requirements check does not read the practice copies**
  Status: `done` (`2026-12-24`, `SEMULITH-XTASK-0116`; evidence target/xtask/xt0116; taken early because it runs three times for each commit)
  Defect: `RECORD-SCHEMA` took 294 to 327 s in the main folder and 42 s in a fresh copy of it.
  Root cause: `root.rglob(name)`, once for each of eleven names, over the whole folder; what lay under `target/` was dropped only after it was found. `target/` held 2.8 million files that day.
  Goal: the check's time depends on the project, not on what lies in `target/`.
  Result: one walk that never enters `target/` or `vendor/`, for all names. The same 3 and 41 files as before, and `--audit` the same 104 folders. No arm of the self-test was changed.

- ID: `XTASK.31` — **the focused checks run side by side**
  Status: `done` (`2026-12-24`, `SEMULITH-XTASK-0117`; evidence target/xtask/xt0117; taken early because it runs for each commit)
  Finding: of the focused set's 31 commands 25 only read the project, and they ran one after another. The gate has run the same checks side by side since `XTASK.27`.
  Goal: the same 31 commands, the same report in the same order, in less time.
  Result: `xtask/src/beside.rs`. The checks run in a pool of half the cores behind the gate's own front, so each is this program and none waits for another one's cargo. What compiles or
  writes still runs alone and in order. Measured in turns on one tree: 383 and 480 s before, 213 and 317 s after, with the same record, and the same report but for cargo's own
  seconds. One check was red each time, before and after: a report of a later step lay in the practice copy. Without it the check is green.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `XTASK.13` | `active` | ruling 5's rule for the eleven fragile doctrines, one slice each, between feature units: slices a (DEF-GEN), b1 (GUEST-GEN's census and surgical arms), b2 (its mirror and parcel-count arms) b3 (its parcel author probe), b4 (the author probes' owned corpus, and the real-run step) and b5 (their other corpus reads), b6 (the rest of its self-test: GUEST-GEN whole), c (BOOK-INDEX), d (BOARD-GEN), e (PLATFORM-GEN), f (MATERIALS-BILL), g (EXERCISE-COVERAGE), h (CONTRACT-FREEZE), i (RECORD-SCHEMA) and j (UNIT-BOOKS) done; PROFILE-CONSISTENCY's probes: k (`probe_experiment_graph.py`) and l (`probe_retained_sail_identity.py`) done 2026-11-14; m done 2026-11-15 (`SEMULITH-XTASK-0100`: the policy review's blocked finding names the method's reason); n done 2026-11-16 (`SEMULITH-XTASK-0101`: `probe_div_capture_retention.py` builds its runtime from a frozen copy); o done 2026-12-09 (`SEMULITH-XTASK-0108`: `probe_div_command.py` judges that frozen copy, which builds its own inputs); p done 2026-12-10 (`SEMULITH-XTASK-0109`: `probe_div_method.py` judges it too, its real-tree arm alone live); q done 2026-12-22 (`SEMULITH-XTASK-0110`: `probe_div_capture_review.py` and `probe_div_authorities.py` judge it, no live read left); r done 2026-12-23 (`SEMULITH-XTASK-0112`: the two property probes, run from a frozen root); next, `probe_div_capture_inputs.py`, after five feature units |
| 2 | `XTASK.17` | `pending` | the ledger probe runs by hand; at the push boundary it would run every time |
| 3 | `XTASK.20` | `pending` | a seam whose target is not singular reads RED in normal mode; 12 probes check it with an assert |
| 4 | `XTASK.25` | `pending` | DOSSIER-SCHEMA's ok line prints its internal `__SKIPPED__` marker (cosmetic, pre-port) |

## Decisions

- `2026-10-23`: the director: "Migration to xtask shall be done with extrem care, and incrementally for not
  breaking anything" (`decision_rust-native-tooling.md`).
- `2026-10-26`: the director: "Please alternate Rust tooling port and project feature implementation. Do not get
  stuck on Rust's tooling because the project work needs to progress" (`decision_alternate-port-and-features.md`):
  after a slice lands, the next unit is a project feature leaf; a slice drafted ahead waits its turn.
- `2026-10-28`: `XTASK.6` closes on the project registry; the four universal-registry checks the project owns —
  `MEMORY-ARCH`, `README-STABILITY`, `TASK-ACCEPTANCE`, `GAP-CLAIM-CENSUS` — stay bash (`decision_universal-registry-checks-stay-bash.md`, ruled under
  the delegation of 2026-10-26, authority `review`).

## Open Questions

- (Resolved 2026-10-26 by `decision_focused-set-runs-api-docs.md`, executed by `XTASK.7`.) Whether `cargo xtask
  focused` should also run API-DOCS: the set reproduced the pre-XTASK scratch set, which predates the doctrine,
  and XTASK.3's gate refusal is what it would have caught.
- The front door's silent exit (found in `XTASK.4` slice `4a`, measured with cargo 1.95.0 in a throwaway
  crate): with an invalid host `RUSTFLAGS`, `cargo run --quiet` exits 1 and prints nothing; without `--quiet`
  it prints the cause; `cargo build --quiet` exits 101 with the cause. Options: drop `--quiet` from the alias
  (cargo's "Finished/Running" lines join stderr; stdout unchanged), or leave it, since only a broken
  environment reaches it. Not changed in `4a`; a change to XTASK.1's measured output is its own slice.
- Whether new tooling must be born in Rust once XTASK.1 exists — proposed in the decision record; to be
  confirmed by the director before any check enforces it. Does not block XTASK.1.
- (Answered 2026-10-28 by ruling 5; executed by `XTASK.11` slice a.) (6r, `2026-10-27`) `CITATION-QUOTES`'s availability probe exits 1 for "pages absent" and Python exits 1 for an uncaught exception, so a sources manifest the reader refuses outside the probe's `except` tuple reads as absence — NAMED SKIP, exit 0 (measured in the 6r fixture `manifest-unreadable`; the card: `docs/knowledge/a-crash-that-exits-one-reads-as-an-absence.md`, landed with the family's second re-derivation in 6r-b). The port reproduces it; the doctrine's owner decides whether the probe should refuse (exit 2) on any exception — a one-line change to the script, re-measured through the shim.
- (Answered 2026-10-28 by ruling 5; `XTASK.11` slice b.) (6u, `2026-10-27`) `BOARD-VERDICT`'s controls copy the LIVE board (`profiles/netboard-lab-v0`) and expect it ACCEPTED, so a corpus whose live board is rejected makes the check refuse as non-discriminating (exit 2) instead of failing by name (exit 1) — measured in the 6u fixtures `no-board` and `rejected`. The port reproduces it; the doctrine's owner decides whether the controls should run over a frozen fixture board instead.
- (Answered 2026-10-28 by ruling 5; `XTASK.11` slice c.) (6x, `2026-10-27`) `STATE-GEN`'s controls judge the LIVE rv64gc pair (`profiles/rv64gc-lab-v0/state.sexp` against `crates/semulith-core/src/state_rv64gc.rs`) and expect it in sync, so a corpus whose live rv64gc module or census is edited makes the check refuse as non-discriminating (exit 2) instead of failing by name (exit 1) — measured in the 6x fixtures `gc-module-hand-edited` and `gc-census-silent`; the rv64i pair fails by name. The port reproduces it; the doctrine's owner decides, beside 6u's question, whether the controls should run over frozen fixture copies.
- (Answered 2026-10-28 by ruling 2, `decision_xtask-closes-with-shell-remainder.md`: yes, after `XTASK.11`.) (4b, `2026-10-28`) Whether `XTASK.4` — and with it the tree — closes with its 13 remaining scripts in shell, each for the
  constraint slice 4b measured (hooks, network, pinned readers, the template, the controls' stub cargo). The lane is the
  director's (`decision_rust-native-tooling.md`); until the word, the leaf stays active and no port of them is started.
- (Answered 2026-10-29 by the workflow under the director's delegation of scheduling: yes — `XTASK.13`.) (e, `2026-10-28`) Whether ruling 5's rule (a self-test judges frozen copies; a deleted source fails by name) extends to the 11
  doctrines `XTASK.11` slice e classified FRAGILE (target/xtask/xt0068/classification.md). Recommended: yes, one slice per
  doctrine in this order — DEF-GEN and GUEST-GEN (their live in-sync arm repeats the real check: drop it, keep a frozen pair),
  BOOK-INDEX (freeze a small book), then BOARD-GEN, PLATFORM-GEN, MATERIALS-BILL, EXERCISE-COVERAGE, CONTRACT-FREEZE, the
  RECORD-SCHEMA and UNIT-BOOKS probes, and PROFILE-CONSISTENCY's 14 probes last, case by case (some real-tree arms are deliberate
  predictions and stay, named). The director's.

## Blockers

- None. (`XTASK.5`'s blocker of 2026-10-24 — the pinned `gate_report.py` reading `check-examples` in the CLI source —
  was resolved by decision on 2026-10-26: the command stays in the CLI; see the leaf.)

## Acceptance Checklist (leaf XTASK.31)

- [x] **ROOT CAUSE** — `grep -c 'for (index, command) in FOCUSED' xtask/src/main.rs` printed 1: one loop ran every command, the checks that only read as well.
- [x] **ADDRESSED** — `grep -c ' s, load' target/xtask/xt0117/measure.log` printed 4: 383 and 480 s before, 213 and 317 s after, on a busy host.
- [x] **NO REGRESSION** — `cmp` found the two `focused-checks.json` the same, and `diff` the two reports but for cargo's seconds: 30 green, and one red over a file left in the practice copy; `cargo test -p xtask` prints `0 failed`.

## Acceptance Checklist (leaf XTASK.30)

- [x] **ROOT CAUSE** — `grep -c 'root.rglob' xtask/src/check_requirements.rs` printed 2, one of them inside a loop over ten names; `find target -type f | wc -l` counts 2.8 million files.
- [x] **ADDRESSED** — `python3 -B target/xtask/xt0116/same.py .` prints `the same: True; 340.9 s before, 0.6 s after`; `RECORD-SCHEMA: ok (54 record file(s) validate and agree with their profile`.
- [x] **NO REGRESSION** — `scripts/check_requirements.sh --self-test`: every arm as before, none added and none removed; `cargo clippy -p xtask` without a warning.

## Acceptance Checklist (leaf XTASK.29)

- [x] **ROOT CAUSE** — `printf '%s' "$out" | grep -qF …` reads a writer that needs several writes: `python3 -I target/xtask/xt0115/writes.py` prints `CTRL-2, the refused one: 1129 bytes in 12 writes`; `bash target/xtask/xt0115/pause.sh` prints `the pipe missed 50 of 50, the here-string 0 of 50`, in bash 3.2 and in 5.3.
- [x] **ADDRESSED** — `cargo test -p xtask shell_parse` → `test result: ok. 4 passed; 0 failed`; before the repair the new test failed and named 28 places.
- [x] **NO REGRESSION** — `bash -n` and `/bin/bash -n` read the 11 scripts; the `--self-test` of each that has one and the three probe files, before and after: `tail -1 target/xtask/xt0115/selftests.txt` → `10 self-tests, 0 differ`.

## Acceptance Checklist (leaf XTASK.28)

- [x] **ROOT CAUSE** — `grep -h canonical_guest target/xtask/xt0114/ue.txt` prints `118    0.008    0.000   20.498`, of 41.7 s for the whole probe under
  the profiler; an audit hook on one call of `canonical_guest_assembler` lists 23 opened files, and no schema.
- [x] **ADDRESSED** — `cat target/xtask/xt0114/compare.txt` → `compared 522 runs (before 522, after 522): 522 pass / 0 fail; 494 of them planted defects still refused`.
- [x] **NO REGRESSION** — `python3 scripts/definition_memo.py --self-test` → `DEFINITION-MEMO --self-test: 6 tests / 0 failures / 0 errors`, plain and `-O`, held by the
  xtask test `definition_memo`; seven defects planted in the memo → `7 planted, 0 missed` (`memo-mutations.log`). No manifest pins a changed file (`grep -l` over
  `evidence/*/dependencies.sexp` prints 0 for each).
- [x] **LOCKSTEP** — `docs/toolbox/execution.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG; slices o to q of `XTASK.13` archived (part 15).

## Acceptance Checklist (leaf XTASK.27)

- [x] **ROOT CAUSE** — `grep -c cargo scripts/check_*.sh` over the registry: 45 of 45 name cargo, each a shim of `cargo xtask`;
  `target/xtask/xt0113/timeline.txt`, sampled every 5 s through two commits, never shows two of them at once.
- [x] **ADDRESSED** — `DOCTRINE_TIMES=… bash scripts/check_doctrines.project.sh` → `XTASK-GATE-FRONT: 45 checks, 2,778 s of work, in 1,254 s`.
- [x] **NO REGRESSION** — `cargo test -p xtask --test gate_front` → `test result: ok. 4 passed`; planted defects: `10 planted, 0 missed`
  (`target/xtask/xt0113/mutations.log`): no lock, a second lock by the same cargo, a front outside the gate, a failure or a signal read as success and five more. On a tree with three damages the old gate and the new one, at one and at six checks at once, print the same 16 lines in the same order (`red.sh`).
- [x] **LOCKSTEP** — `docs/toolbox/execution.md`, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf XTASK.26)

- [x] **ROOT CAUSE** — `target/push/refused-0010/profile-consistency-selftest.log`: `RuntimeError: synthetic current capture failed:
  {"status": "unavailable", "reason": "collection: unit run: process/output I/O: Operation not permitted"}` from a child Python,
  then `DIV-METHOD: 0 tests / 0 failures / 1 errors` and `PROFILE-CONSISTENCY --self-test: 1634 pass / 3 fail`; `census.py 1 before` → `57 probes; 8 reach killpg`, with `12 tests / 3 failures`, `20 tests / 2 failures` and `0 tests / 1 errors`
  in the three probes the push named.
- [x] **ADDRESSED** — `census.py 1 after1` and `census.py 3 after3`: the 7 probes that run the collector at 0 failures and 0 errors;
  the three refused arms alone read the driver's counts (`failed-arms.txt`: `DIV-COMMAND: 20 tests / 1 failures`,
  `DIV-CAPTURE-RETENTION: 12 tests / 2 failures`, `DIV-METHOD: 1 tests / 1 failures`).
- [x] **NO REGRESSION** — the same three probes' `-O` arms at 0 failures; `cargo test -p xtask settled_killpg`: `test result: ok. 1
  passed; 0 failed`; no manifest pins a changed file (`grep -l` over `evidence/*/dependencies.sexp` prints 0 for each).
- [x] **LOCKSTEP** — `decision_capture-guard-measured-at-load.md` (GU-0067's claim corrected), `docs/toolbox/execution.md`,
  `P4-SYSTEM.24`'s window, `docs/TASK_TREE.md`, MEMORY, CHANGELOG.

The second finding (`2026-12-25`):

- [x] **ROOT CAUSE** — the kept `target/profile-consistency-selftest.log` of the refused commit, `grep -n group-settles`: `RED fresh process collector group-settles normal expected rc=1 reason=MATCHED-GPR-COLLECTOR: 26 tests / 1
  failures`, got `26 tests / 3 failures / 0 errors`, the two others over `process/output I/O: Operation not permitted`.
- [x] **ADDRESSED** — `try.sh` before: `MATCHED-GPR-COLLECTOR: 26 tests / 14 failures / 0 errors` on the imitated busy host; after: `MATCHED-GPR-COLLECTOR: 1 tests / 1 failures / 0 errors` on both hosts, in both modes.
- [x] **NO REGRESSION** — the eight other trials print the same before and after: `MATCHED-GPR-COLLECTOR: 26 tests / 0 failures / 0 errors` for the unchanged collector, `26 tests / 1 failures / 0 errors` for the fault
  beside it; no capture pins the probe (`grep -l` over `evidence/*/dependencies.sexp` prints 0).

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

## Acceptance Checklist (leaf XTASK.22)

[Retained verbatim](archive/XTASK-13.md#acceptance-checklist-xtask-22).

## Acceptance Checklist (leaf XTASK.21)

[Retained verbatim](archive/XTASK-12.md#acceptance-checklist-xtask-21).

## Acceptance Checklists (leaves XTASK.1 to XTASK.4)

[Retained verbatim](archive/XTASK-10.md#acceptance-checklists-xtask-1-to-xtask-4).

## Acceptance Checklist (leaf XTASK.6)

Rows 6a–6o: [retained verbatim](archive/XTASK-1.md#acceptance-rows-6a-to-6o).
Rows 6p–6x (with 6r-b): [retained verbatim](archive/XTASK-2.md#acceptance-rows-6p-to-6x).
Rows 6y–6ap: [retained verbatim](archive/XTASK-4.md#acceptance-rows-6y-to-6ap).
Rows 6aq–6av: [retained verbatim](archive/XTASK-5.md#acceptance-rows-6aq-to-6av).

## Acceptance Checklists (leaves XTASK.7 to XTASK.9)

[Retained verbatim](archive/XTASK-11.md#acceptance-checklists-xtask-7-to-xtask-9).

## Acceptance Checklist (leaf XTASK.13)

Slices a to n: [retained verbatim](archive/XTASK-13.md#acceptance-checklist-xtask-13-a-to-n).

- [x] slice r **ROOT CAUSE** — `python3 -B scripts/live_reads.py scripts/probe_matched_gpr_property.py` → 36 live reads, 38 for the evaluation probe; `grep -c '^before .* rc=1' target/xtask/xt0112/damage.log` = 12, both probes in all six damaged states.
- [x] slice r **ADDRESSED** — `grep -c '^after .* rc=0' target/xtask/xt0112/damage.log` = 14: both probes pass undamaged and in the same six states, each of which a check that reads the live file still names.
- [x] slice r **NO REGRESSION** — `mutations.py` → `112 of 112 at the driver's count`, plain and `-O`; `MATCHED-GPR-PROPERTY: 36 tests / 0 failures / 0 errors`, `MATCHED-GPR-PROPERTY-EVALUATION: 25 tests / 0 failures / 0 errors`, `MATCHED-GPR-CASE: 11 tests / 0 failures / 0 errors`.
Slice q: [retained verbatim](archive/XTASK-15.md#acceptance-rows-13q).
- [x] slice p **ROOT CAUSE** — the template copied the live default case: `python3 -B scripts/live_reads.py scripts/probe_div_method.py` → 160 live reads, 0 frozen (`live-reads-before.json`); in clones of 61621ebb `grep -l 'DIV-METHOD: 0 tests / 0 failures / 1 errors' target/xtask/xt0109/before-*.txt | wc -l` = 6, every damaged state (`before-none`: 24 / 0).
- [x] slice p **ADDRESSED** — `python3 -B scripts/probe_div_method.py` → `DIV-METHOD: 24 tests / 0 failures / 0 errors` on the real tree; `attribute-method.txt`: the class setup and 23 tests `none`, the real-tree arm 140; after the change in the damaged clones every `ERROR:`/`FAIL:` line is `test_actual_retained_method_is_satisfied_or_stale_as_its_manifest_predicts` (`grep -E '^(ERROR|FAIL):' after-*.txt`).
- [x] slice p **NO REGRESSION** — `grep -c ' MATCH ' target/xtask/xt0109/mutations.log` = 46, 0 MISS: both probes' GREEN arms and every seam at the driver's pinned lines, plain and `-O`; `cargo xtask check-profile-consistency` → `PROFILE-CONSISTENCY: ok (5 profile dossier(s) internally consistent)` (`slot-profile-consistency.out`, 674 s).
- [x] slice o **ROOT CAUSE** — every runtime was a live copy and the helper authored through the live tree: `python3 -B scripts/live_reads.py scripts/probe_div_command.py` → `rc=0`, 50 live (`target/xtask/xt0108/live-reads-before.json`); in clones of 2a6fd39c each damaged live state refused the probe whole (`rc=1`, 0 tests run or 20 errors), and three refused the retention probe whole (`rc=1`, 0 tests run), its inputs built by the live preparer since `P4-SYSTEM.23` c (`target/xtask/xt0108/before-summary.txt`).
- [x] slice o **ADDRESSED** — `python3 -B scripts/probe_div_command.py` → `20 tests / 0 failures / 0 errors` on the real tree, its 18 synthetic controls opening no live file in process (`target/xtask/xt0108/attribute-command.txt`); in seven damaged clones `rc=1` with only the two live arms erroring, and `probe_div_capture_retention.py` `rc=0`, `12 tests / 0 failures` in each (`target/xtask/xt0108/after-summary.txt`).
- [x] slice o **NO REGRESSION** — `grep -c MATCH target/xtask/xt0108/mutations.log` = 38, 0 MISS: both probes' GREEN arms and every seam at the driver's pinned count, plain and `-O`; `grep -c MATCH target/xtask/xt0108/mutations2.log` = 46: `probe_div_method.py` and `probe_div_authorities.py`, which call the changed helpers, GREEN and every seam at their pins, plain and `-O`; `bash scripts/check_profile_consistency.sh` → `rc=0`, `PROFILE-CONSISTENCY: ok (5 profile dossier(s) internally consistent)`; `cargo test -p xtask` `47 passed; 0 failed`.

## Acceptance Checklists (leaves XTASK.10 to XTASK.12, XTASK.15, XTASK.16 and XTASK.18)

[Retained verbatim](archive/XTASK-11.md#acceptance-checklists-xtask-10-to-xtask-18).

## Acceptance Checklist (leaf XTASK.19)

[Retained verbatim](archive/XTASK-12.md#acceptance-checklist-xtask-19).

## Changelog

- `2026-12-24`: XTASK.31 done — the focused checks that only read the project run side by side.
- `2026-12-24`: XTASK.30 done — the requirements check walks the project once and stays out of `target/`: 341 s of searching became 0.6 s.
- `2026-12-24`: XTASK.29 done — no check reads a pipe with `grep -q` under `pipefail`; on a busy host 28 places could report a text missing that was there.
- `2026-12-24`: XTASK.28 done — 14 of the gate's probes read the guest definition once instead of at every fixture, with every verdict unchanged.
- `2026-12-24`: XTASK.27 done — the gate's checks run side by side again; every port to Rust had moved one more of them into the line beside the pool.
- `2026-12-23`: XTASK.26 done — an EPERM that macOS answers under load no longer decides a probe that runs the collector, in its own process or a child; found by the refused push `SEMULITH-PUSH-0010`
- `2026-12-23`: XTASK.13 slice r done — the two property probes run from a frozen root; the live cases' list and all 42 guests are pinned by `probe_matched_gpr_case.py`.
- `2026-12-23`: XTASK.13 slice q done — `probe_div_capture_review.py` and `probe_div_authorities.py` judge slice n's frozen copy and read no live file; slices h to n's records archived (part 14).
- `2026-12-10`: XTASK.13 slice p done — `probe_div_method.py`'s synthetic controls judge slice n's frozen copy, so a damaged
  live dossier no longer refuses the probe whole; its real-tree arm stays live, named.
- `2026-12-09`: XTASK.13 slice o done — `probe_div_command.py`'s synthetic controls judge slice n's frozen copy, which builds its own inputs; the retention probe, refusing whole on a damaged live definition since `P4-SYSTEM.23` c, passes again; two live arms stay, named.
- `2026-11-30`: XTASK.24 done — a `cargo doc` failure that names no denied lint is refused with cargo's last lines, rc=2, never listed as a link defect; two arms hold it (18).
- `2026-11-30`: XTASK.23 done — every documentation starts from an empty output (`cargo clean --doc`): the chain's order holds the index at 1,260 KiB and each rustdoc under 190 MiB; a sixteenth arm holds it. XTASK.24 opened: a non-lint `cargo doc` failure is misread as a link defect.
- `2026-11-30`: XTASK.23 brief done — the peak is the output's: every rustdoc merges the accumulated search index (104 MB; `xtask` 7,158 MiB footprint into it, 153 MiB into an empty one), and the flags toggle re-documents twice a chain; the fix starts each documentation from an empty output. Closed checklists to archive part 13.
- `2026-11-16`: XTASK.13 slice n done — `probe_div_capture_retention.py` builds its runtime from a frozen copy (50 files); its own live reads gone, the rest owned by `probe_div_command.py`'s slice.
- `2026-11-15`: XTASK.19 done — the director's push `SEMULITH-PUSH-0008`, and `rust`, `doctrines` and `portability` green on `becb13cc` with Rust 1.95.0.
- `2026-11-15`: XTASK.19 slice b done — 1.95.0 pinned in `rust-toolchain.toml` and every workflow; `TOOLCHAIN-PIN` holds it; the director's push and the hosted runs remain.
- `2026-11-14`: XTASK.19 slice a2 done — the CLI's tests run the binary Cargo names for them, so Rust 1.100.0's new test layout passes all 539 tests; closed checklists to archive part 11.
- `2026-11-14`: XTASK.19 slice a done — the four loops Rust 1.100.0's clippy flags iterate their arrays; clippy 1.100.0 is clean over the workspace, and the DSP runner's dump is unchanged.
- `2026-11-10`: XTASK.18 done — the chain accepts a colon after the work-unit number, as the hook does, and its refusal says what it wants and what it got.
- `2026-11-10`: XTASK.16 done — a check skips only on a ledger-only commit, so a driver's change runs its check; the gate holds the rule to 37 controls; the focused set runs the tests. XTASK.17 opened.
- `2026-11-10`: XTASK.15 done — the commit chain and its sweep are `cargo xtask commit-unit` and `sweep-scratch`; every git drops a hook's repository variables, and the gate starts without the `xtask` package's.
- `2026-11-05`: XTASK.13 slice b6 done — the rest of GUEST-GEN's self-test judges frozen copies; six damaged states each fail by name at 400 of 400; DEF-GEN's frozen tree gains `profile.sexp`; taken at 4 of 5 features, recorded why.
- `2026-11-05`: XTASK.13 slice b5 done — the author probes' other corpus reads judge 26 frozen records; the mirror governor already names a damaged live one, so the drafted step was dropped; `scripts/live_reads.py` measures what a probe reads; seven probes' composition reads are b6.
- `2026-11-04`: XTASK.13 slice b4 done — the author probes judge a frozen owned corpus; GUEST-GEN's real check re-derives the live one; the probes' other corpus reads are b5.
- `2026-11-03`: XTASK.13 slice b3 done — the parcel author probe judges frozen copies; the author probes' owned-corpus arms and the real-run step are b4.
- `2026-11-02`: XTASK.13 slice b2 done — GUEST-GEN's base-mirror and parcel-count arms judge a frozen owner→mirror pair; the parcel author's cold and legacy arms are b3.
- `2026-10-29`: XTASK.13 slice b1 done — GUEST-GEN's census and surgical arms judge frozen mini corpora; the mirror and count arms are b2.
- `2026-10-29`: XTASK.13 slice a done — DEF-GEN's controls judge a frozen copy (scripts/fixtures/def-gen); an orphaned module fails by name.
- `2026-10-23`: Created task tree from the director's direction and the measured assessment
  (target/rustdoc-xtask-assessment/).
- `2026-10-23`: XTASK.1 done — `cargo xtask` delegates to the Makefile, measured equal; XTASK.2 next.
- `2026-10-23`: XTASK.2 done — `cargo xtask focused` is the tracked focused set, measured equal to the scratch runner; XTASK.3 next.
- `2026-10-23`: XTASK.3 done — one definition per target, guarded by a test that reads the Makefile; XTASK.4 next.
- `2026-10-24`: XTASK.4 opened with its measured inventory (14 scripts, 3 hook-coupled); slice 4a done — `build_bench.sh` is `cargo xtask build-bench` behind a held shim, measured equal.
- `2026-10-24`: XTASK.5 blocked (pinned `gate_report.py` reads `check-examples` in the CLI); XTASK.6 slice 6a done — `PORT-WEB` is Rust behind a held shim, measured byte-identical; the arm total counts a shim's module (1672).
- `2026-10-24`: XTASK.6 slice 6b done — `COMMIT-PREFIX` is Rust behind a held shim, measured byte-identical with the real hook swapped and restored; the doctrine modules share `harness.rs`.
- `2026-10-24`: XTASK.6 slice 6c done — `DELIVERY-PROVENANCE` is Rust behind a held shim keeping the locality preamble, measured byte-identical on nine paths of the real package.
- `2026-10-24`: XTASK.6 slice 6d done — `API-DOCS` is Rust (`cargo xtask check-rustdoc`), its Python ratchet ported with it, measured byte-identical on twelve paths.
- `2026-10-24`: XTASK.6 slice 6e done — `PUSH-RECORD` is Rust behind a held shim, byte-identical on nine paths; the bash self-test's unguarded scratch acted on the real repository during a failure-injection run (stopped, restored, verified; owned, card written); slice 6f guards the two drivers with the same form.
- `2026-10-26`: XTASK.5 closed by decision — `check-examples` stays a product command; no code change, no capture spent.
- `2026-10-26`: XTASK.7 done — `cargo xtask focused` runs API-DOCS before `make book`, 27 checks; the leaf-wide criteria gain the disposable-target rule for altered builds.
- `2026-10-26`: XTASK.6 slice 6f done — all 32 bash self-tests check their scratch allocation and stop before any command (both allocation forms, one census); ok and `--self-test` byte-identical, the guarded failure path leaves `.git/config`, HEAD and the index unchanged; slice 6g is `FIXTURE-FINGERPRINT`.
- `2026-10-26`: XTASK.6 slice 6g done — `FIXTURE-FINGERPRINT` is Rust behind a held shim (a JSON reader with Python's messages, the hasher shared through the harness), byte-identical on eight paths and a fifteen-finding scratch tree; CHANGELOG.md sharded; slice 6h is `FACT-OWNERSHIP`.
- `2026-10-26`: XTASK.6 slice 6h done — `FACT-OWNERSHIP` is Rust behind a held shim (a `glob` reader with Python's rules, the string helpers shared through the harness), byte-identical on eleven paths; the arm total re-derived 1675 → 1677 (the bash idiom had missed two `armp` arms); slice 6i is `REGISTRY-MIRROR`.
- `2026-10-26`: XTASK.6 slice 6i done — `REGISTRY-MIRROR` is Rust behind a held shim (three regular expressions by hand, the family union written as before), byte-identical on twelve paths; the six uncoupled drivers left all need a Rust S-expression reader first — slice 6j is that design.
- `2026-10-26`: XTASK.8 opened on the director's instruction and its slices a–c done — the pooled project slot and PROFILE-CONSISTENCY's parallel prefetch take the commit gate from 52–56 min to 6.8 min, every verdict line unchanged.
- `2026-10-27`: XTASK.8 slice d done — the docs-only path (`decision_docs-only-gate-path.md`): six declared closures, a documentation commit's gate 27 s, `=== all doctrines green ===`, the six declared checks answered from the record (the recording run before it, every check running: 508 s); the leaf is done.
- `2026-10-27`: XTASK.6 slice 6j done — the Rust S-expression reader `xtask/src/sexp.rs` is in the harness, equal to the pinned `scripts/sexp.py` by a unit test over every tracked `.sexp` file and 389 of 390 command-line cases (the 41-digit-integer fixture is the documented limit); nothing ported, the pinned reader untouched; slice 6k ports the first consumer.
- `2026-10-27`: XTASK.6 slice 6k done — `EXERCISE-COVERAGE` is Rust behind a held shim (the inline Python and `resolve_composition` ported line for line onto the 6j reader), byte-identical on the real tree and on seven fixture states, 23 arms; taken out of turn because no feature leaf was unblocked (the `.14` declarations and ZICNTR wait on the pinned-tooling ruling, LAB-BENCH.2 on a user-feedback round, P5-BOARD.5 on the CPU's acceptance) — the alternation resumes with features the day a ruling lands; slice 6l ports `check_unit_composition.sh`.
- `2026-10-27`: XTASK.6 slice 6l done — the schema validator `xtask/src/schema.rs` is in the harness, equal to the pinned `scripts/check_sexp_schema.py` by its 51 arms (byte-identical output) and by a unit test over every (file, schema) pair the project validates (315); regex facets are an enumerated anchored subset refusing unknown shapes by name; nothing ported, the pinned validator untouched; taken out of turn — no feature leaf is unblocked until the pinned-tooling ruling lands; slice 6m ports the disjointness judge.
- `2026-10-27`: XTASK.6 slice 6m done — the encoding-disjointness judge is Rust (`xtask/src/disjoint.rs`, with the one composition resolver moved to `composition.rs` and shared with the exercise-coverage census): 17 arms byte-identical to the pinned judge's self-test, 23 tracked documents identical in stdout, stderr and exit status; nothing ported, no shim, the pinned judge untouched; taken out of turn — no feature leaf is unblocked until the pinned-tooling ruling lands; slice 6n ports `check_unit_composition.sh` behind a held shim.
- `2026-10-27`: XTASK.6 slice 6n done — `UNIT-COMPOSITION` is Rust behind a held shim over the Rust judge, validator and resolver, byte-identical on the real tree and nine fixture states, nine arms; the three-unit port that began with the schema validator closes; four uncoupled drivers remain, all reading through `records_sexp.py` — slice 6o measures that reader's port the way 6j measured `sexp.py`; taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6o done — the record mapping is Rust (`xtask/src/records.rs`), equal to the pinned `records_sexp.py` on all 16 tracked catalogues and held there by two unit tests; nothing ported, nothing shimmed (`decision_rust-records-mapping.md`); of the four uncoupled drivers two read records as dictionaries (6n's "three" corrected); slice 6p ports `check_scope_coverage.sh`; taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6p done — `SCOPE-COVERAGE` is Rust behind a held shim over the Rust record mapping, byte-identical on the real tree and 11 fixture repositories, ten arms; the first driver ported over the mapping; three uncoupled drivers remain (`check_extraction.sh` next, slice 6q); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6q done — `EXTRACTION`'s driver is Rust behind a held shim (the pinned Python judge spawned as before, not ported; the fixtures written through the Rust record mapping), byte-identical on the real tree and 8 fixture repositories, eleven arms; the closed slices' acceptance rows 6a–6o moved verbatim to `docs/tasks/archive/XTASK-1.md` (this leaf 125,454 → 81406 B); two uncoupled drivers remain (`check_citation_quotes.sh` next, slice 6r); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6r done — `CITATION-QUOTES`'s driver is Rust behind a held shim (the pinned Python tool and its two inline controls spawned verbatim), byte-identical on the real tree and 5 fixture repositories, twenty-two arms; CHANGELOG.md sharded (`docs/changelog/shard-0417.md`); one uncoupled driver remains (`check_m_vectors.sh`, slice 6s); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6s done — `M-VECTORS`'s driver is Rust behind a held shim (the inline Python judge run verbatim), byte-identical on the real tree and 5 fixture repositories, six arms; the uncoupled drivers are all ported (6k–6s); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6t done — `BOOK-INDEX`'s driver is Rust behind a held shim (the generator spawned as before), byte-identical on the real tree and 5 fixture repositories, ten arms; next `check_board_verdict.sh` (slice 6u); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6u done — `BOARD-VERDICT`'s driver is Rust behind a held shim (the judge spawned as before), byte-identical on the real tree and 5 fixture repositories, six arms; §9: the controls copy the live board, so a rejected live board refuses the check instead of failing by name (an open question); next `check_board_gen.sh` (slice 6v); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6r-b done — the knowledge family's second re-derivation (`decision_knowledge-family-second-rederivation.md`: ceiling 56 files / 180,224 B, health 48 / 157,696) and the deferred 6r card landed; §15: the health line had fired four slices earlier and was read as noise — the slice runners now print it.
- `2026-10-27`: XTASK.6 slice 6v done — `BOARD-GEN`'s driver is Rust behind a held shim (the generator spawned as before), byte-identical on the real tree and 5 fixture repositories, nine arms; next `check_platform_gen.sh` (slice 6w); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6w done — `PLATFORM-GEN`'s driver is Rust behind a held shim (the generator spawned as before), byte-identical on the real tree and 5 fixture repositories, eleven arms; next `check_state_gen.sh` (slice 6x); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6x done — `STATE-GEN`'s driver is Rust behind a held shim (the generator spawned as before; the script's rv64gc template embedded verbatim), byte-identical on the real tree and 5 fixture repositories, twenty-nine arms; CHANGELOG.md sharded (`docs/changelog/shard-0418.md`); next `check_interaction_matrix.sh` (slice 6y); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6y done — `INTERACTION-MATRIX`'s driver is Rust behind a held shim (the judge spawned as before), byte-identical on the real tree and 4 fixture repositories, fifteen arms; XTASK.md's closed rows 6p–6x archived (part 2); next `check_unit_books.sh` (slice 6z); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6z done — `UNIT-BOOKS`'s driver is Rust behind a held shim (the judge spawned as before over a fresh mdbook bundle), byte-identical on the real tree and 4 fixture repositories, eighteen arms; next `check_tree_claims.sh` (slice 6aa); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6aa done — `TREE-CLAIMS`'s driver is Rust behind a held shim (the inline Python judge run verbatim), byte-identical on the real tree and 4 fixture repositories, thirty-eight arms; next `check_frontier_sync.sh` (slice 6ab); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ab done — `FRONTIER-SYNC`'s driver is Rust behind a held shim (the inline Python judge run verbatim), byte-identical on the real tree and 4 fixture repositories, forty-one arms; XTASK.md's closed-slice paragraphs 6a–6aa archived (part 3); next `check_task_history.sh` (slice 6ac); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ac done — `TASK-HISTORY`'s driver is Rust behind a held shim (the five Python judges run as before), byte-identical on the real tree and 3 fixture repositories, fifty-two arms; next `check_changelog_shards.sh` (slice 6ad); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ad done — `SHARD-FREEZE`'s driver is Rust behind a held shim (the partition and predecessor judges run as before), byte-identical on the real tree and 3 fixture repositories, forty-four arms; next `check_derived_counts.sh` (slice 6ae); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ae done — `DERIVED-COUNTS` is Rust behind a held shim (a native port: the claims, the enumerators through `bash -c`, the arm total by the script's rules), byte-identical on the real tree and 3 fixture repositories, twelve arms; next `check_artifact_cleanup.sh` (slice 6af); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6af done — `ARTIFACT-COHORT`'s driver is Rust behind a held shim (the probe suites run as before), byte-identical on the real tree and 2 fixture repositories, sixteen scorings; `check_readme_routes.sh` deferred with its reason (PATH-shadowing controls, ~600 lines); next `check_source_format.sh` over `sexp.rs` (slice 6ag); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ag done — `SOURCE-FORMAT` is Rust behind a held shim over the harness's reader (the first `sexp`-only caller ported; the refusal probe run as before), byte-identical on the real tree and 3 fixture repositories, seven arms and eighteen scorings; next `check_semantics_corpus.sh` (slice 6ah); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ah done — `SEMANTICS`'s driver is Rust behind a held shim (the encoding documents over the harness's reader, the judges spawned as before), byte-identical on the real tree and 3 fixture repositories, eight arms; next `check_upstream_index.sh` (slice 6ai); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ai done — `UPSTREAM-INDEX`'s driver is Rust behind a held shim (the inline Python judge run verbatim), byte-identical on the real tree and 4 fixture repositories, twenty-one arms; the `sexp` callers are all ported — 29 of 42 drivers answer through shims, one deferred, eleven call other pinned modules; next `check_contract_freeze.sh` (slice 6aj); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6aj done — `CONTRACT-FREEZE`'s driver is Rust behind a held shim (the inline Python judge run verbatim), byte-identical on the real tree and 3 fixture repositories, nine arms; the first of the eleven pinned-module callers; next `check_fp_vectors.sh` (slice 6ak); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ak done — `FP-VECTORS`'s driver is Rust behind a held shim (the generator spawned and the hardware cross-check run verbatim), byte-identical on the real tree and 3 fixture repositories, seven arms; next `check_gate_report.sh` (slice 6al); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6al done — `GATE-REPORT`'s driver is Rust behind a held shim (the generator and its probe spawned as before), byte-identical on the real tree and 3 fixture repositories, two arms; next `check_materials_bill.sh` (slice 6am); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6am done — `MATERIALS-BILL`'s driver is Rust behind a held shim (the inline Python judge run verbatim, the generator spawned as before), byte-identical on the real tree and 3 fixture repositories, eleven arms; CHANGELOG.md sharded (`docs/changelog/shard-0419.md`); next `check_definition_gen.sh` (slice 6an); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6an done — `DEF-GEN`'s driver is Rust behind a held shim (the generator, the probes and the controls' inline programs spawned as before), byte-identical on the real tree and 3 fixture repositories, forty-two arms; next `check_dossier_schema.sh` (slice 6ao); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-27`: XTASK.6 slice 6ao done — `DOSSIER-SCHEMA`'s driver is Rust behind a held shim (the inline sweep run verbatim, the probes spawned as before), byte-identical on the real tree and 3 fixture repositories, forty-seven arms; next `check_requirements.sh` (slice 6ap); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-28`: XTASK.6 slice 6ap done — `RECORD-SCHEMA`'s driver is Rust behind a held shim (the inline judge run verbatim, the writers, probes and the Rust graph checker spawned as before), byte-identical on the real tree and 3 fixture repositories, seventy-nine arms; next `check_guest_gen.sh` (slice 6aq); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-28`: XTASK.6 slice 6aq done — `GUEST-GEN`'s driver is Rust behind a held shim (generator, governor, probes and inline edits spawned as before; the module generated from the script), byte-identical on the real tree and 3 fixture repositories, 332 arms; XTASK.md's closed rows 6y–6ap archived (part 4, named by 6aq-b); next `check_profile_consistency.sh` (slice 6ar, the last pinned-module caller); taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-28`: XTASK.6 slice 6ar done — `PROFILE-CONSISTENCY`'s driver is Rust behind a held shim (the inline judge run verbatim, tools and probes spawned as before, the XTASK.8 prefetch kept), byte-identical on the real tree and 2 fixture repositories, 51 arms + 494 scores; every pinned-module caller now answers through a shim; next `check_readme_routes.sh` (slice 6as) or the leaf's closing review; taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-28`: XTASK.6 slice 6as done — the leaf's driver count re-derived (39 of 41 through shims, not 38 of 42) and owned by `DERIVED-COUNTS` (two claim rows, RED on the old text, GREEN on the corrected); next `check_readme_routes.sh` (slice 6at), a design first; taken out of turn while every feature leaf waits on the pinned-tooling ruling.
- `2026-10-28`: XTASK.6 slice 6at done — `README-ROUTING-CLOSURE`'s driver is Rust behind a held shim (the three Python readers run verbatim, the tools spawned under each fixture's environment, the five redefined functions as seams), byte-identical on the real tree and 4 fixture repositories, ninety-four arms; 40 of 41 drivers through shims; next the leaf's closing review (slice 6au).
- `2026-10-28`: XTASK.6 slice 6au done — `SEAM-INTEGRITY`'s driver is Rust behind a held shim (the owner's rules asked of it, the box scoper and pattern tests spawned as before), byte-identical on the real tree and 4 fixture repositories, nineteen scores; the recorded hold on it was examined and found empty; 41 of 41 project drivers through shims; next the leaf's closing review (slice 6av).
- `2026-10-28`: XTASK.6 slice 6av done — the leaf's closing review: 41 of 41 project drivers behind held shims; the four universal-registry checks the project owns stay bash (`decision_universal-registry-checks-stay-bash.md`); XTASK.6 `done`, the frontier `XTASK.4`.
- `2026-10-28`: XTASK.9 done — the units' own scratch removed: 40 draft-crate targets and 228 scratch clones (11.1 GB) the units had left under `target/xtask/`, every output kept; a sweep after every landed commit makes it mechanical.
- `2026-10-28`: XTASK.4 slice 4b — the closing review: all 13 remaining scripts stay shell, each for a measured constraint (proposed; the close waits on the director); the 6av "submodule" claim corrected; XTASK.6's closed rows and paragraphs moved to archive parts 5 and 6.
- `2026-10-28`: XTASK.10 done — `cargo xtask focused` runs rustfmt and clippy first (29 checks); routed from P4-SYSTEM.15 slice e-b after the push boundary refused over formatting drift.
- `2026-10-28`: XTASK.11 slice a — CITATION-QUOTES' availability probe refuses an unexpected exception (ruling 5); 24 arms.
- `2026-10-28`: XTASK.11 slice b — BOARD-VERDICT's controls judge a frozen board; a rejected live board fails by name instead of refusing.
- `2026-10-28`: XTASK.11 slice c — STATE-GEN's controls judge a frozen pair; each pair judged on its own, an orphaned module fails by name; slice b's missing-board claim corrected.
- `2026-10-28`: XTASK.11 slice d — a deleted board fails by name; the live-data census measured (21 of 41 drivers; classification next).
- `2026-10-28`: XTASK.11 done — slice e classifies the live-data census (11 fragile doctrines); extending ruling 5 to them is raised to the director.
- `2026-10-28`: XTASK.12 slice a — UNIT-BOOKS' quiet refusal names its missed arms (the hosted refusal on 45f970c0 said only "self-test failed"); 28 drivers next.
- `2026-10-28`: XTASK.12 slice b — every driver's quiet refusal names its missed arms (28 more drivers; 29 of 29).
- `2026-10-28`: XTASK.12 slice c — the include probe asserts the refusal's reason, not pathlib's call count (3 on Python 3.12, 1 on 3.14); the doctrines suite green under 3.12.
- `2026-10-29`: XTASK.12 done — hosted doctrines green on cefb0d84; XTASK.4 done by ruling 2 (13 scripts stay shell); open question (e) answered: XTASK.13 extends ruling 5 to the eleven fragile doctrines.
