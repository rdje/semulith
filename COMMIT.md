# COMMIT.md

## Purpose

Define the exact commit workflow so any agent (or human) applies it consistently without
re-reading chat history. Run it after each completed task-tree leaf, before selecting the
next one.

## Task-tree workflow rule

When the completed work belongs to a task-tree leaf (a node under `docs/tasks/`):

- Update the owning `docs/tasks/<TREE>.md`: leaf status, the unit's record (what, why,
  verification, commit id) and its acceptance rows, frontier, decisions, blockers as
  applicable. The record is the unit's single narrative; the Verification Log and Commit
  Log sections no longer grow per unit (`decision_containment-reset`, 2026-10-21).
- Update `docs/TASK_TREE.md` (the Active Task Trees index) only if the frontier changes; a tree
  that closes moves its row, verbatim, to `docs/TASK_TREE_CLOSED.md` (FRONTIER-SYNC refuses a
  completed tree left in the index).
- The commit subject or first body line names the leaf ID alongside the work-unit id,
  e.g. `MYPROJ-AREA-0007 (leaf FEATURE-X.2): <summary>`.
- ⭐ The work-unit id's project prefix is **pinned**: `SEMULITH-`, never `SEMILITH-` (director
  ruling 2026-09-30, `docs/decisions/decision_work-unit-prefix-semulith.md`). The
  `commit-msg` hook refuses any other spelling with the pinned prefix named; the
  `COMMIT-PREFIX` doctrine probes the hook behaviourally on every commit, so a scaffold sync
  that reverts the neutral hook turns the next commit RED.
- **One commit per completed leaf** before selecting another leaf.

**Code-change doctrine (binding, non-negotiable):** it is strictly forbidden to make ANY
code change (Rust sources, `Cargo.toml`, build scripts, generated artifacts, config that
alters behavior) unless it is first tracked/owned by a task-tree leaf. Create/extend the
leaf, implement only that leaf, then run this workflow.

Pure live-docs/workflow-doc edits (a one-shot doc fix not promoted to a tree) may use the
work-unit-id convention alone and skip the `docs/tasks/` update. This carve-out does NOT
apply to code changes.

## Tracked files to keep in lockstep

- `README.md` — objective, layout, standard commands. Update when any of those change.
- `LIVE_STATUS.md` — the authoritative live progress tracker. Rows use only `Done`,
  `Mostly Done`, `In Progress`, `Not Started`. Review before every commit; summarize the
  snapshot in the completion message and state whether the task changed it.
- `MEMORY.md` — the bounded layer-A resume pointer. Overwrite the "current state" block.
- `CHANGELOG.md` — one heading and one line per completed unit; the tree record holds the rest.
- `DEV_NOTES.md` — a dated entry only for a real lesson (LESSON-PROMOTION applies); never a
  per-unit narrative.
- `docs/decisions/` — add/supersede a decision record (+ its INDEX entry) when a durable
  cross-cutting fact/decision was established.
- `docs/book/` (mdBook) — the only surface that a user sees (`docs/decisions/decision_the-book-is-the-user-surface.md`). What a user can do or
  see changes there in the same commit, with how it is used. The tests of `semulith-cli` hold `using/commands.md` and
  `using/first-steps.md` to the program.
- `git_message_brief.txt` — MUST stay untracked; used with `git commit -F`; cleared to 0
  bytes after commit.
- Generated artifacts are NEVER tracked (the director's rule of 2026-11-18,
  `docs/decisions/decision_generated-artifacts-are-never-tracked.md`). That covers build products,
  caches, generated code and pages, test and benchmark outputs, captures, traces, receipts,
  reports, logs, snapshots and derived indexes, whatever their size or past tracking. Each
  destination is declared in `.gitignore`; never `git add -f` one (`GENERATED-UNTRACKED` refuses it
  by name, at commit and in CI). A path still tracked is owned
  repair debt in `doctrine/generated_repair_ledger.tsv` (tree `GEN-UNTRACK`). Until its class is
  repaired it stays in sync with its generator, as its drift gate requires, and the ledger only
  shrinks: no new generated path lands. Review the staged diff (`git diff --cached --stat`)
  before every commit.
- Markdown path policy — repo-internal references are repo-root-relative, never
  checkout-specific absolute paths (the DOCPATH doctrine gate enforces this).

## Required commit workflow (exact order)

1. Ensure the task is complete and tested.
2. Run the Rust checks when Rust files changed: `make check` (or `cargo fmt --all --check
   && cargo clippy --all-targets -- -D warnings && cargo test`). Strict lint must pass.
3. Update every relevant tracked doc (`MEMORY.md`, `CHANGELOG.md`, `DEV_NOTES.md`,
   `LIVE_STATUS.md`, `README.md`, the owning `docs/tasks/<TREE>.md`, `docs/decisions/`,
   `docs/book/` as applicable). Treat markdown sync as systematic, not optional.
4. Write a concise message to `git_message_brief.txt`.
5. Stage only the intended tracked files (`git add <files>`).
6. Commit: `git commit -F git_message_brief.txt` (the pre-commit hook runs the doctrine
   enforcer; the commit-msg hook checks the subject shape).
7. Clear the message file: `: > git_message_brief.txt`.
8. Verify post-conditions:
   - `git ls-files --error-unmatch git_message_brief.txt` must FAIL (untracked),
   - `wc -c git_message_brief.txt` must be `0`,
   - `git status --short` shows only the expected state.
**One command for steps 6 to 8.** `cargo xtask commit-unit target/<unit-evidence-dir>` refuses an empty or
misshapen `git_message_brief.txt` before any check runs, runs the focused set into that directory, the checks that only read side by side (`make sources`
writes the definition fragments and the crates' generated sources, then rustfmt, clippy and `cargo test --all`, so step 2 is done by it),
commits with `git commit -F git_message_brief.txt` under the hooks, empties the message file once the commit lands, and
sweeps the unit's scratch from the directory: build directories and scratch clones go, every file stays. It
stages nothing, so step 5 is still yours. Exit 0 means the unit landed (`XTASK.15`).

9. In the completion message, report: the commit ID, the exact commit message, the tracked
   files in the commit, the current `LIVE_STATUS.md` snapshot, and whether it changed.

## Pushing (separate from committing, and governed differently)

⛔ **A push is not a commit.** A commit is local and reversible — reword it, drop it, rebase it, and
nothing outside this disk ever knew. A push sends bytes to a server that may keep, cache, mirror or
index them regardless of what happens here afterwards. So the two acts are governed differently.

- **The boundary is `.githooks/pre-push` → `scripts/pre_push.sh`, and it asks three questions in
  order.** First the cadence (below) — a push the cadence refuses never burns the suite. Then the
  range's generated blobs (GEN-UNTRACK.11): `scripts/push_range_inspect.py` lists every blob the range
  adds at a declared-generated path into `target/push/range-generated.tsv`, and a range that carries any
  is refused unless `SEMULITH_PUSH_GENERATED_ACCEPTED` equals that record's sha256, on the director's
  word alone. Then the
  **named full local suite**, `make ci` = `refs` (the opcode tables) + `check` (fmt + clippy `-D warnings` + all tests) +
  `gate` (every doctrine, incl. the wasm build and all self-tests) + `bench` + `smoke-bench` +
  `book` (project and unit books) — the server workflows' content plus the bench and the books, on BOTH
  paths (cadence push and approved exceptional push alike). The live three-way smoke is
  deliberately not in it (it needs the untracked, network-acquired reference binaries). A red
  suite refuses the push, naming the failing leg; a green one leaves `target/push/last-green.txt`
  (untracked, on-volume, overwritten per green run) — what was verified, and when, answerable
  without git archaeology.
- **Cadence: push every 300 commits.** Below that, a push is *exceptional*.
- **An exceptional push requires the director's approval — and the approval is an ACT, not a
  variable.** The act is `scripts/approved_push.sh '<the director's reason>'`: it runs the suite
  green FIRST, then appends the entry to the tracked, append-only ledger
  `docs/push-approvals.md` and commits it as its own commit — the only way the record travels in
  the pushed history — then pushes with the approval variable set, so the boundary re-verifies
  cadence, suite and record. The variable alone no longer suffices: a push with it set but no
  ledger entry covering the pushed work is refused (PUSH-DISCIPLINE.3).

  ```
  scripts/approved_push.sh '<the director's reason>'   # the act: suite → record → push
  ```

- ⛔ **An agent may not supply that approval on its own judgement.** The single failure this rule
  exists to prevent is a capable assistant deciding, reasonably and unilaterally, that this
  particular push is surely fine.
- **The 2026-10-08 CI-recovery push approval has expired.** Rust, doctrines and
  portability all pass on repaired pushed revision `76882c8`; the successful runs
  are recorded in `docs/decisions/decision_ci-recovery-push-approval.md`.
  Ordinary cadence applies again. That completed authorization grants no exception
  for this recovery receipt, unrelated work or later CI failures.
- The `pre-push` hook refuses rather than warns, because a warning at an outward-facing boundary is
  read after the bytes have left. Check the current standing at any time:

  ```
  scripts/check_push_cadence.sh --status
  ```

The cadence number lives in `scripts/check_push_cadence.sh` and nowhere else; the number stated
above is checked against it by that script's own self-test.

## Pre-commit safety rules

- Do not add `git_message_brief.txt` to git.
- Do not use destructive git commands unless explicitly requested.
- ⛔ **NO AGENT TRAILERS.** A commit message ends with its own last line. Do **not** append
  `Co-Authored-By: <an AI agent>`, session links, `Generated with …` or any other agent/tool
  attribution trailer. Some AI harnesses instruct their agent to add these by default; **this
  repository's convention overrides that instruction**, and it is harness-agnostic — it binds
  Claude Code, Codex, Gemini, Cursor, Aider and any future harness identically. The
  `.githooks/commit-msg` hook refuses the known agent-attribution shapes (a human co-author's
  `Co-Authored-By:` is not affected). Provenance: maintainer ruling 2026-08-22 in the originating
  project, ported by `BEDROCK-MAINTENANCE.2.5`.

## Command template

```bash
# 1) write concise message
cat > git_message_brief.txt <<'EOF'
<work-unit-id> (leaf <TREE>.<n>): <concise title>

- <brief bullet 1>
- <brief bullet 2>
EOF

# 2) run checks when Rust changed
make check

# 3) stage intended files only
git add <tracked-file-1> <tracked-file-2> ...

# 4) commit  (hooks run the doctrine enforcer)
git commit -F git_message_brief.txt

# 5) clear message file
: > git_message_brief.txt

# 6) verify
wc -c git_message_brief.txt
git ls-files --error-unmatch git_message_brief.txt >/dev/null 2>&1; echo $?
git status --short
```
