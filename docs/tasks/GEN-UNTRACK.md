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
  Children: `GEN-UNTRACK.1`, `GEN-UNTRACK.2`, `GEN-UNTRACK.3`, `GEN-UNTRACK.4`, `GEN-UNTRACK.5`, `GEN-UNTRACK.6`, `GEN-UNTRACK.7`, `GEN-UNTRACK.8`, `GEN-UNTRACK.9`, `GEN-UNTRACK.10`, `GEN-UNTRACK.11`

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
  Status: `pending`
  Goal: a project doctrine (Rust driver behind a shim, like `TOOLCHAIN-PIN`) refuses an index entry
  that the repository's own ignore rules ignore, forced additions included, unless a ledger row
  covers it within that row's count; refuses a ledger that grows (a new row, a count that rises), a
  stale row (matching nothing tracked) and a row no ignore rule declares. It reads only the
  repository's `.gitignore` files, so it judges the same on every host. RED arms for each.

- ID: `GEN-UNTRACK.3` — **evidence and reference captures leave tracking (brief first)**
  Status: `pending`
  Goal: the 924 produced files under `evidence/` (prepared inputs, declarations, observations,
  results) and the 27 reference captures under `profiles/rv64gc-lab-v0/reference/` move to ignored
  on-volume storage. Credits and gate verdicts re-rest on tracked concise outcomes (digests,
  verdicts, the regeneration command), and the live-Sail replay is disclosed where it cannot run.
  The CLI test that reads `evidence/rv64gc-svade-v2/guest.elf` takes a regenerated input. Also
  fixes `evidence/README.md`, which says "1013 present" where 969 are tracked (defect found by the
  census). Precedes `P4-SYSTEM.23` b, whose 42 re-captures would otherwise add exactly what the
  rule forbids.

- ID: `GEN-UNTRACK.4` — **the generated book and report pages leave tracking**
  Status: `pending`
  Goal: `docs/book/src/index.md`, the 25 unit-book materials pages, the five gate reports,
  `KNOWLEDGE_MAP.md` (the pre-commit hook stops regenerating and staging it) and
  `docs/changelog/SHARDS.sha256` are regenerated by `make book` and the gate, never tracked.

- ID: `GEN-UNTRACK.5` — **the generated Rust modules are generated at build time**
  Status: `pending`
  Goal: `definition.rs`, `definition_rv64gc.rs`, `state.rs`, `state_rv64gc.rs`, `guests.rs`,
  `guests_rv64gc.rs`, the FP vectors and fixtures and the M vectors stop being tracked; the crates
  build them from tracked inputs (brief first: a build script, or a generation step under the
  already-ignored `generated/`).

- ID: `GEN-UNTRACK.6` — **the board and platform outputs leave tracking**
  Status: `pending`
  Goal: the seven `gen_board.py` outputs and `platform.sexp` of `profiles/netboard-lab-v0`, and the
  xtask test that reads two of them.

- ID: `GEN-UNTRACK.7` — **outputs of acquired inputs: the ISA fragments and the retained spec excerpts**
  Status: `pending`
  Goal: the 10 `definitions/riscv/*.sexp` fragments (from fetched riscv-opcodes) and the 30
  `profiles/rv64gc-lab-v0/retained/*.html` excerpts (from acquired spec pages) regenerate from their
  pinned, digest-checked acquisitions; what rests on them states the acquisition it needs.

- ID: `GEN-UNTRACK.8` — **run receipts and records**
  Status: `pending`
  Goal: the campaign records (`act4.sexp`, `workload.sexp`), hosted-matrix and portability
  receipts, selection records, the compiled ABI objects and the 42 owned rv64gc expectations become
  concise tracked outcomes or regenerated outputs.

- ID: `GEN-UNTRACK.9` — **self-test fixtures that are copies of generated files**
  Status: `pending`
  Goal: the 75 fixture files under `scripts/fixtures/` that are generator outputs or frozen copies of
  them are produced at self-test time from tracked fixture inputs.

- ID: `GEN-UNTRACK.10` — **derived indexes, navigation stubs, and the files the census could not classify**
  Status: `pending`
  Goal: the four history descriptors, the 16 navigation stubs, and the 13 unclassified files
  (among them `profiles/rv64i-lab-v0/baseline.sexp`, the upstream issue evidence and
  `docs/push-approvals.md`) are each settled as authored or generated, and handled.

- ID: `GEN-UNTRACK.11` — **the unpublished range is inspected before any push**
  Status: `pending`
  Goal: the pre-push boundary inspects the range it would publish for generated blobs and records
  the result. A range that carries them is the director's call, not a silent push.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `GEN-UNTRACK.2` | `pending` | the check, so no new generated path lands |
| 2 | `GEN-UNTRACK.3` | `pending` | then the evidence, which blocks the next feature slice |

## Decisions

- `2026-11-23`: the rule binds here and supersedes the tracked-generated-output practice
  (`decision_generated-artifacts-are-never-tracked.md`). The repair runs ahead of feature work,
  since each feature commit until then writes more generated bytes into history.

## Open Questions

- None.

## Blockers

- None.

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

## Changelog

- `2026-11-23`: tree created on the director's rule of 2026-11-18; census 1,188 generated of 3,312
  tracked files. `.1` done (`SEMULITH-GU-0001`): the rule adopted, 1,055 paths declared and owned.
