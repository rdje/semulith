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
  Goal: the 924 produced files under `evidence/` (prepared inputs, declarations, observations,
  results) and the 27 reference captures under `profiles/rv64gc-lab-v0/reference/` move to ignored
  on-volume storage. Credits and gate verdicts re-rest on tracked concise outcomes (digests,
  verdicts, the regeneration command), and the live-Sail replay is disclosed where it cannot run.
  The CLI test that reads `evidence/rv64gc-svade-v2/guest.elf` takes a regenerated input. Also
  fixes `evidence/README.md`, which says "1013 present" where 969 are tracked (defect found by the
  census). Precedes `P4-SYSTEM.23` b, whose 42 re-captures would otherwise add exactly what the
  rule forbids.

  Brief (`2026-11-23`, `SEMULITH-GU-0003`; read-only census at `c0dc1d5f`, evidence
  `target/gen-untrack/gu0003`). Measured:
  - **Who reads the bytes.** At every commit: PROFILE-CONSISTENCY, through `requirement_status.py`,
    `review_div_policy.py` and `review_div_method.py`, and nine probes that read real evidence
    (`probe_config_effect`, `probe_walk_trace`, `probe_div_capture_inputs`, `probe_div_method`,
    `probe_div_command`, `probe_div_policy`, `probe_dossier_qualification`, `probe_matched_gpr_case`,
    and `probe_requirement_status`'s real-tree arm). Also GATE-REPORT and MATERIALS-BILL, both through
    `credit_records.py`, and DOSSIER-SCHEMA, which validates the 13 reference `.sexp`. `cargo test
    --all` runs the two CLI tests that execute `evidence/rv64gc-svade-v2/guest.elf`.
    `probe_div_capture_retention` reads only its frozen copy and is unaffected.
  - **What the credits pin.** The 42 case credits pin `evidence/<case>/measured-experiment.sexp` and
    `verification.json` by sha256 and size, at those exact paths (`credit_records.py:120-127`), and
    refuse a symlink (`:98-102`). The 4 selection credits pin `.8`'s class. The snapshot reader
    refuses a directory that crosses the repository's volume (`experiment_artifacts.py:118`). So the
    bytes cannot move or be linked; ignored, in place, is the only storage the readers accept.
  - **What regenerates.** Prepared inputs regenerate offline in pure Python (`prepare_div_inputs.py`),
    except the two legacy cases (`rv64gc-signed-div-truncation-v2`, `rv64gc-m-forms-v3`), whose
    `reference-config.json` predates today's render. Declarations regenerate offline while their 67
    pinned sources are unchanged; the legacy cases are refused. Observations and results need the
    Sail 0.14 macOS-arm64 simulator (fetched over the network, sha256-pinned in
    `retained/sail-identity.sexp`). They are not byte-reproducible: `verification.json` carries
    operator-supplied fields. The effect captures need Sail too; a walk `.lab` is our engine's output.
  - **What a fresh clone does today**, and hosted CI is one: PROFILE-CONSISTENCY exits 1 at
    `requirement_status` (42 credits name unknown cases), and its self-test refuses. GATE-REPORT and
    MATERIALS-BILL drift, since every credit reads lapsed. The two CLI tests fail.

  Design (`decision_captured-evidence-stays-local.md`):
  1. The 951 files stay where they are, ignored (declared by `.1`), and leave the index by `git rm
     --cached`. The working copies are the store. `git clean -x` or `-X` would delete the only copy of
     captures that cannot be replayed, so it is never run here.
  2. Each case gains a tracked concise outcome, `evidence/<case>/outcome.sexp`: the verdict of each
     run, the digest and size of each produced file and of its reference captures, the command that
     regenerates each class, and whether replay is possible here (prepared and declared:
     offline; observed and results: needs the pinned Sail binary; legacy prepared inputs: not
     reproducible). It is written once from the local bytes and reviewed, and `.gitignore` negates it as
     it does `case.sexp`. It is what a reader without the bytes shows, and the mark that a case was
     captured.
  3. A reader without the bytes reports `unavailable`, never `current` and never `lapsed`. A credit
     whose bytes are absent stays catalogued and reads "unavailable here", with the outcome record's
     verdict and the replay it needs. A check that cannot replay names a skip and says why; it never
     passes silently.
  4. A probe's self-test builds the inputs it needs at test time, from tracked sources, in scratch.
     Its real-tree arm runs where the bytes are present and names a skip where they are not. No
     evidence bytes are copied into fixtures: a frozen copy is a generated snapshot.
  5. A case with an outcome record is captured, so `retain_div_capture.py` and `capture_guarded.py`
     refuse it whether or not its bytes are present. "Never rerun a capture" survives a fresh clone.
  6. The claim scope says what holds: version 1's 42 case credits were verified on the host that
     captured them, and a fresh clone verifies their outcome records and declarations, not their
     captures. The structural remedy, captures that CI can replay, is recorded for its own tree.

  Slice a (`SEMULITH-GU-0004`, evidence `target/gen-untrack/gu0004`). Measured at `92885fbd` (`replay.txt`): 42
  cases regenerate their four prepared inputs and three declarations byte for byte offline; the two legacy cases differ
  only in `reference-config.json` and their declarations are refused, so replay is recorded per file, not per class.
  Deliverables: `schema/case-outcome.sexp`; `scripts/case_outcome.py`, whose `--write` derives a record once from the
  local bytes (each file's replay measured, not assumed) and creates it exclusively, and whose `--check` re-derives each
  record where its bytes are present, reads absence as `unavailable`, and refuses a capture with no record, an unlisted
  output and a differing byte; the 44 records; `!/evidence/*/outcome.sexp`; the never-rerun guard in
  `retain_div_capture.py` (its preflight refuses a recorded case), `capture_guarded.py` (skips one),
  `measure_config_effect.py` and `measure_walk_trace.py` (refuse a capture the record names); `probe_case_outcome.py` in
  PROFILE-CONSISTENCY, whose real-tree arm runs `--check` at every commit; a control and a RED arm per guard.


  Result (`2026-11-23`, `SEMULITH-GU-0004`): the 44 records are written (`write.txt`): 951 files, 300 `offline`, 615
  `reference-binary`, 36 `unavailable` (the two legacy cases' configuration, declarations, observations and results).
  `--check` reads 951 current, 0 findings; `--check --replay` re-measures every replay identically; a copy holding only the
  declarations and records reads 951 `unavailable`, 0 findings (`fresh-clone-check.txt`). The record carries the
  re-derived configuration effect (12 cases) and page-table comparison (1), since neither can be re-derived once the
  bytes are gone. The never-rerun guard keys on the record's existence, as the decision words it, so a record is written
  last, after every capture of its case; the decision says so now. Found on the way: the first capture's hand-written
  receipt names each run `recorded`, where later receipts name the kind, so kinds and verdicts are read from the
  comparison and exits by position (`retain_div_capture.receipt` pairs them so); the first probe run found `--check`
  blind to a reference capture added after a record (it compared against every path a class could own, not the
  record's list), fixed before landing; two seams did not discriminate until their controls asserted the refusal's
  reason. A 23rd slot per case stopped `probe_div_capture_inputs.py`'s census (76 errors, "undeclared retained case
  member"); the census declares it, and the family cap of 1101 files now holds 47 cases, not 50 (a 48th needs 1105). No
  unit before slice e adds a case; e re-derives the family (`decision_evidence-family-two-cases.md` addendum). The
  README's "1013 present", the census's defect, is now exactly true (1 + 44 x 23); e still rewrites the README. The
  pre-chain gate (`profile-consistency.log`) refused once: `probe_div_method.py` counts the retained case's directory into
  its runtime population (106, now 107: "retained method runtime population changed", all 32 DIV-METHOD arms). The record
  is read by no step of the method, so the runtime leaves it out; 22 tests green and 15 seams at their tuples, both modes.
  promotion: declined (the decision record carries the rule; the record schema and tool row carry the rest).

  Slice b brief (`2026-11-23`, `SEMULITH-GU-0005`; read-only, evidence `target/gen-untrack/gu0005`). Measured on a scratch
  clone of `808755e0` with slice e simulated inside it (the 951 paths `git rm --cached` and deleted, committed there only;
  2,416 tracked, 89 evidence files): `case_outcome.py --check` 951 `unavailable`, 0 findings; `credit_records.py` 4
  current, 42 lapsed (receipt, planned experiment and manifest "missing"); `requirement_status.py` 42 drift and 42
  findings ("names unknown case": `load_cases` skips a case with no planned experiment); `review_div_policy.py
  --every-retained` and `review_div_method.py` exit 2 on a missing file; `gen_model_book.py --check` drifts in the
  retained cases; the GS report opens `G-TRACE` ("no current credit names the case", 93 lines). On an export with the 42
  offline cases' prepared inputs and declarations regenerated (`prepare_div_inputs.py --write`, then
  `capture_div.declaration_files`; about 1 s a case): 294 files `current` against their records, and each credit's only
  remaining reasons are its missing measured record and receipt, so the regenerated declarations pass every source check.
  No credit names a legacy case.

  Design (recorded in `decision_captured-evidence-stays-local.md`, addendum):
  1. `case_outcome.py --regenerate [--case <id>]` rebuilds each absent file whose recorded replay is `offline`, through
     its class's tool, refuses one whose bytes differ from its record, and never touches a present file. It writes
     only ignored storage; it is the "one documented regeneration step" of this tree's acceptance.
  2. `credit_records.py` gains a third disposition: a case credit is `unavailable` when its measured record and
     receipt are absent, its case's outcome record lists both with the credit's exact digests and sizes, and every
     other check holds on the files present. Its reasons carry the record's verdicts and the replay needed. It says
     whether its sources were checked: they are when its declarations are present and current.
  3. `requirement_status.py` credits a binding by a `current` credit, or by an `unavailable` one whose sources were
     checked, and names the count of each in its summary. An `unavailable` credit with unchecked sources is a finding
     that names `--regenerate`: never a silent pass, and a source that moved still lapses the credit on every host.
  4. `review_div_policy.py` and `review_div_method.py` read a case whose results are absent and vouched for as
     `unavailable`, with the record's verdicts, exit 0; `gate_report.py` and `gen_model_book.py` count a sources-checked
     `unavailable` credit as evidence and say "unavailable here". Their bytes then differ by host, which `.4` settles by
     untracking them before e.
  Sub-slices: **b1** the regeneration step, the third disposition and the status rule, with RED controls on a scratch
  copy without the bytes; **b2** the policy and method reviews; **b3** the gate report and the model book.

  Slice b1 (`SEMULITH-GU-0006`, evidence `target/gen-untrack/gu0006`): `case_outcome.regenerate` (in process: the
  prepared inputs through `prepare_div_inputs.curate`, the declarations through `capture_div.declaration_files`; each
  checked against its record before an exclusive write; a stand-in deriver for the controls, the real one checked
  against the present bytes on the real tree); `credit_records.authenticate` returns `unavailable` and `sources_checked`;
  `requirement_status.py` credits by the brief's rule and counts each disposition; controls in `probe_case_outcome.py`
  and `probe_requirement_status.py`, each with a RED seam; the module lists those probes copy gain `case_outcome.py`.

  Result (`2026-11-23`, `SEMULITH-GU-0006`): on a scratch clone of `eb744149` with e simulated and b1's four scripts
  laid over it (`fresh-clone.txt`): before `--regenerate`, `46 credit(s), 4 current, 42 unavailable here, 0 lapsed`, 42
  drift and 42 findings each naming the step; `--regenerate` writes 300 files in 44 cases (42 x 7 and the legacy cases'
  three offline inputs), each equal to its record, in 25 s; after it, `REQUIREMENT-STATUS: ok … 4 of 46 credit record(s)
  current, 42 unavailable here; 0 drift, 0 finding(s)`. On this host nothing moves: 46 current, no drift. Found on the
  way: two consumers indexed `reasons[0]` of any credit not `current` (`requirement_status.py`, `review_div_policy.py`),
  which an `unavailable` one would have crashed; both now say `lapsed` only of a lapsed one. `probe_gate_runtime_root.py`
  copies the report's modules into a runtime and proves each resolves there: 6 of 6 failed (`ModuleNotFoundError`) until
  it copied `case_outcome.py` too. The status probe's `credit-pending` seam named the line b1 rewrote and is retargeted.
  The `regenerate-offline` seam did not discriminate until a control kept a legacy-shaped `unavailable` input absent.
  `gate_report.py` is pinned by two case manifests, so b3 must not edit it without re-declaring those cases.
  `CHANGELOG.md` reached 65,733 of its 65,536 B: `shard_history.py --max-bytes 49152` moved its 32 oldest entries to
  `docs/changelog/shard-0427.md` (140 = 108 kept + 32 moved, order and bytes exact; SHARD-FREEZE ok).
  promotion: declined (the decision addendum carries the rule).

  Slice b2 (`SEMULITH-GU-0007`, evidence `target/gen-untrack/gu0007`). Measured on a scratch clone of `5ee57ab6` with e
  simulated (`make_clone.sh`, `before.txt`, `after.txt`): before `--regenerate`, `review_div_method.py` reads `unavailable`
  with the bare reason `CaptureUnavailable` and `review_div_policy.py` refuses at the planned experiment, naming an
  absolute path (rc=2); after it, the method reads `unavailable` at `evidence/<case>/measured-experiment.sexp` (rc=2) and
  the policy refuses at `verification.json` (rc=2), which PROFILE-CONSISTENCY's `--every-retained` run turns into a failed
  gate. Design: the policy review, the composition the gate runs, reads the case's outcome record. A case whose receipt and
  measured record are both absent, both listed by its record (the measured record with the method row's digest and
  size), and whose method stops `unavailable` at that measured record, is measured from the files present: a leg that
  needs the capture reads `unavailable` and quotes the record, a leg the present files decide is measured as before, and
  a leg whose present part fails stays `pending`. The case then reads `unavailable`, exit 0, and an `unavailable` credit
  agrees with it. The effect and walk captures read the same way. An absent file the record calls `offline` refuses the
  review and names `--regenerate`. The method review stays a byte review: its reviewed module census
  (`review_div_capture.import_census`, pinned by 44 manifests) would have to admit the outcome reader and the tools it
  imports, so it names the absent file and keeps rc=2, and the brief's "exit 0" for it is replaced by the policy review's.

  Result (`2026-11-23`, `SEMULITH-GU-0007`): `review_div_policy.py` gains a third leg disposition, `unavailable` (one
  `ABSENT` value and a three-valued `_conjoin`), `_outcome` (the refusal that names `--regenerate`), `_absent_capture`
  and `_absent_reference`; `review_policy` passes the method row's measured pin; messages name repository paths.
  `review_div_method.py` names a `CaptureUnavailable`'s path. On the clone (`clone-every.txt`): 42 cases `unavailable`,
  0 findings, rc=0; the method, `unavailable` at the measured record, rc=2 (`clone-method.txt`); one planned experiment
  removed, the policy refuses naming the step, and the step restores it byte-equal (`refuse-regenerate.txt`). On this
  host the 42 summaries are identical to HEAD's (`real-every.txt`). Controls: 16 policy arms and 12 seams, 2 method arms
  and 2 seams, each seam RED in both modes. Found on the way: the policy probe checked a seam's applicability with an
  assert that ran in `setUp`, where unittest scores it as a failure. `effect-case` and `effect-guest` matched twice
  (the effect's and the walk's pins) and read RED through that assert, not through their tests (`head-effect-case.txt`).
  The check is now an error and both seams name the effect's next line; the 12 other probes that use the assert are
  `XTASK.20`. The b2 effect refusal first repeated the effect's refusal line, which turned `effect-declared-refused`
  green under `-O`; it now says the effect is absent.
  promotion: declined (the decision addendum carries the rule).

  Slice b3 (`SEMULITH-GU-0008`, evidence `target/gen-untrack/gu0008`). Measured on a scratch clone of `f43e39a3` with e
  simulated and `--regenerate` run (`make_clone.sh`): of the five gate reports and the breadth report only the GS report
  moves, and only G-TRACE: 42 experiment rows read `no current credit names the case` and the verdict opens G-TRACE
  (`rv64gc-lab-v0-GS.out`, 93 diff lines). The model book's generated `materials/retained-cases.md` reads all 44 cases
  `declared` (`modelbook-clone.txt`: MATERIALS-BILL drift), since a case with no `verification.json` is taken as never
  captured. The four other generated fragments and the other units hold. Design: `gate_report.py` counts a case whose
  credit is `current`, or `unavailable` with its sources checked, as G-TRACE evidence, and labels the second
  `(unavailable here)`; `gen_model_book.emit_cases` reads such a credit as `credited, … (unavailable here)` and a case
  with an outcome record as captured. On a host with the bytes, every byte of both outputs is unchanged. Self-test arms
  in each. The two legacy cases' manifests pin `gate_report.py`: no credit names those cases, so which check would
  notice an edit is measured before landing, not assumed (b1's note).

  Result (`2026-11-23`, `SEMULITH-GU-0008`): `gate_report.py` counts a current credit's case, or an `unavailable` one's
  with `sources_checked`, as G-TRACE evidence, and labels the second `(unavailable here: its outcome record vouches)`;
  `gen_model_book.emit_cases` reads such a credit as `credited, … (unavailable here)` and a case with an outcome record
  as captured. On the clone (`GS-after.out`, `modelbook-after.txt`): the GS verdict reads this host's, `incomplete` with
  3 open axes and G-TRACE green, its 42 rows labelled; the cases page reads 42 `credited, … (unavailable here)` and the
  legacy rows as here. On this host GATE-REPORT holds (`gate-real.txt`), and MATERIALS-BILL holds once the 25 fragments
  are regenerated: each changes only its generator digest line, since every fragment pins `gen_model_book.py`. Two
  self-test arms (58 declared) and three in-place seams, each RED (`gate-seams.txt`); two model book tests. The legacy
  pin: the two manifests' pin on `gate_report.py` moved, and `case_outcome.py --check`, `credit_records.py`,
  `requirement_status.py` and the dossier, status and outcome probes stay green (no credit names those cases, and the
  dossier mirror re-pins its manifest); the chain's full gate is the rest of that measurement. Found on the way: the
  GS report's digest of the profile's tracked sources reads otherwise on the clone, since e untracks the 27 reference
  captures under the profile; it moves once, at e, which re-derives it.
  promotion: declined (the b brief addendum carries the rule).

  Slice c brief (`2026-11-24`, `SEMULITH-GU-0009`; read-only, evidence `target/gen-untrack/gu0009`). Measured on a scratch
  clone of `e1740a46` with e simulated and `--regenerate` run (`probes.sh`, `probes-summary.txt`, `probe-*.txt`):
  - `probe_walk_trace`: green (16 tests); it already builds its inputs.
  - `probe_config_effect`: 7 failures, 1 error of 14. Its stand-in reference replays the case's captured `baseline.trace`,
    absent here, so six synthetic arms fail on `the reference process failed`; the retained-effects arm reads the 12
    `*.effect.*` captures.
  - `probe_div_policy`: its real-tree arm (43 subtests) predicts `satisfied` and a current credit for every case; each reads
    `unavailable`, which b2 made right.
  - `probe_requirement_status`: its real-tree arm predicts the two legacy cases' `pending` statuses, which need their
    declarations; `probe_matched_gpr_case`: its declaration arm lists the legacy `rv64gc-m-forms-v3` among the cases with a
    planned record.
  - `probe_dossier_qualification`: 6 errors of 6. Its mirror copies `rv64gc-m-forms-v3`, whose declarations and capture
    cannot be regenerated (the frozen credit `CR-GC-M-1` names it).
  - `probe_div_capture_inputs`: 1 failure, 39 errors of 80. Two classes judge the legacy cases (`matched_gpr_property`'s
    `CASE_ID` and `M_FORMS_CASE_ID`, pinned by 44 manifests): their `reference-config.json` cannot be regenerated. The
    census member count reads 389, not `1 + 44 * 23` = 1013.
  - `probe_div_command`: 20 errors of 20, each on the legacy case's absent `reference-config.json`.
  - `probe_div_method`: an error in `setUpClass`. Its runtime copies the retained case's files and counts them
    (`retained method runtime population changed`).

  Design (decision point 4, applied):
  1. A probe builds what it can from tracked sources and regenerated files: a stand-in reference renders its trace from the
     case's prepared expectation instead of replaying a capture.
  2. An arm whose subject is captured bytes or a legacy case's unreproducible files runs where they are present, and
     otherwise skips, naming the absent file and its recorded replay. Each probe's summary line adds `; N skipped (absent
     here)` only when N > 0, so this host's lines, which the gate pins, stay byte-identical and a fresh clone names every
     skip. A skip is never a pass.
  3. A real-tree arm that predicts dispositions predicts them from presence as well: an absent, vouched capture reads
     `unavailable`, never `satisfied`.
  4. A probe that uses a legacy case only as a convenient subject (`probe_div_command`) moves to a regenerable one, so its
     arms keep running on a fresh clone. The legacy cases stay judged where they are the subject.
  Sub-slices: **c1** `probe_config_effect`; **c2** the real-tree predictions (`probe_div_policy`,
  `probe_requirement_status`, `probe_matched_gpr_case`); **c3** `probe_dossier_qualification`; **c4**
  `probe_div_capture_inputs`; **c5** `probe_div_command`; **c6** `probe_div_method`. Each lands with its probe green on
  this host at its pinned line, and green or naming its skips on a scratch clone.

  Slice c1 (`SEMULITH-GU-0010`, evidence `target/gen-untrack/gu0010`): `probe_config_effect.py`'s stand-in reference writes a
  trace rendered from the case's prepared baseline expectation (`rendered_trace`: one row per step, then its declared writes;
  the address and word fields are placeholders the comparison never reads; a declared delivery or wait is refused), never the
  captured `baseline.trace`. The retained-effects arm judges every effect an outcome record lists or the tree holds. One whose
  bytes are absent here and listed by its record is skipped, naming each file and its recorded replay; an absent one that no
  record lists fails. An absent prepared input is an error naming `--regenerate`. The summary line adds `; N skipped (absent
  here)` only when N > 0.

  Result (`2026-11-24`, `SEMULITH-GU-0010`): before the change, the rendered trace and the capture compare equally against
  both expectations (AGREE; DIVERGE at step 130, `csrrs x28, mscratch, x0`). On this host the GREEN line and the 12 RED
  tuples hold byte for byte in both modes (`seams-real.txt`). On a scratch clone of `2ffb09a3` with e simulated and
  `--regenerate` run (`make_clone.sh`): `14 tests / 0 failures / 0 errors; … no capture credit; 12 skipped (absent here)`,
  rc=0, both modes (`clone-probe.txt`), where the c brief read 7 failures and 1 error. RED controls on the clone
  (`controls.txt`): with no record listing an effect, the table check fails; with one absent trace that no record lists, that
  case fails and the 11 others skip; a declared wait refuses to render; an absent `guest.elf` errors all 14 tests, each
  naming the step (`absent-prepared.txt`). Scored as the gate scores (the output contains the pin,
  `seams-clone-contains.txt`), 24 of the 26 tuples hold on the clone. `declared-ignored` reads 3 failures where it pins 10,
  because its 7 real arms skip: a pin that counts real arms holds only where the bytes are. Slice e settles such pins for the
  fresh-clone gate. Found on the way: the oversized-trace arm repeated the capture 65,536 times, a 906 MB file and a 939 MB
  peak per run (`cost-before.txt`), at 26 runs per gate. It now repeats the trace just past the 4 MiB bound: peak 37 MB
  (`cost-after.txt`).
  promotion: declined (the probe's docstring carries the rule).

  Slice c2 splits in two, since measuring it found a defect in a tool, not a probe: **c2a** the probe-only predictions
  (`probe_div_policy`, `probe_matched_gpr_case`), **c2b** `requirement_status.py`'s reading of an absent receipt and its
  probe's real-tree arm.

  Slice c2a (`SEMULITH-GU-0011`, evidence `target/gen-untrack/gu0011`). Measured on a scratch clone of `f41a4ad0` with e
  simulated and `--regenerate` run (`make_clone.sh`; `clone-policy.json` against `real-policy.json`, `diff-policy.txt`): of
  the policy review's 42 tables, six fields move in every one (`disposition`, `credited`, `method`, `outcome`, `unavailable`,
  `unavailable_credit_ids`), and only five legs change, the five that read the capture, plus `risk-method` in 17 cases. No
  leg's text moves without its disposition. The 17 are exactly the cases that declare a second method and an adversarial
  case (42 of 42 agree): the adversarial case's execution is the capture's. Design: `probe_div_policy`'s real-tree arm
  predicts a case whose results are absent here from its outcome record, never from the review: `unavailable`, those legs
  `unavailable` and the rest satisfied, the record's words (path, date, verdicts, what a replay needs) quoted, any credit
  unavailable here, no finding. Its effect and control texts read the absent forms where the effect or receipt is absent.
  `probe_matched_gpr_case`'s planned-record arm skips a planned record absent here whose recorded replay is not `offline`,
  naming it, and fails one that is, or that no record lists.

  Result (`2026-11-24`, `SEMULITH-GU-0011`): on the clone `DIV-POLICY-PROBE: 86 tests / 0 failures / 0 errors`, rc=0
  (`policy-clone.txt`), where the c brief read 43 failures; `MATCHED-GPR-CASE: 11 tests / 0 failures / 0 errors; … ; 2
  skipped (absent here)`, both modes (`gpr-clone.txt`), where it read 1 failure. On this host both lines and their 62 RED
  tuples hold byte for byte in both modes (`seams-real.txt`). RED controls on the clone: dropping the `risk-method` rule
  fails the 17 cases; predicting an absent effect or control from capture text, and a review that reads an absent leg as
  satisfied, each fail the arm (`policy-controls.txt`); a legacy planned record called `offline`, a missing record and an
  unnamed planned record each fail the planned-record arm (`gpr-controls.txt`). Found on the way: on the clone,
  `requirement_status.py` reads the 42 captured cases whose receipts are absent as `declared` (`42 declared`), and drops
  the two legacy cases from its count without naming them (44 cases become 42), since `load_cases` skips a case with no
  planned record. c2b owns both.
  promotion: declined (each probe's docstring carries its rule).

  Slice c2b (`SEMULITH-GU-0012`, evidence `target/gen-untrack/gu0012`). `requirement_status.load_cases` read a case with a
  planned record and no receipt as `declared`, awaiting capture, and skipped a directory with neither. On a fresh clone
  both are captured cases whose receipts and, for the two legacy cases, planned records are absent here. Measured first:
  for all 44 cases, the bindings read from the planned record equal the single requirement and obligations the case's
  declaration (`case.sexp`) names. Design: a case whose receipt is absent and whose outcome record lists it is captured,
  so it reads `unavailable`. It binds through its planned record where that is here, else through its declaration. Its
  profile and qualification word are what the record quotes of the receipt, and the summary counts it as captured with no
  receipt here. A credited case's absent declarations stay the credit path's finding, which names the step (b1). A
  finding for every absent offline file was tried and dropped: binding through the declaration loses nothing, and the
  credit path already names the step where it matters.

  Result (`2026-11-24`, `SEMULITH-GU-0012`): on a scratch clone of `8e3922c5` with e simulated and `--regenerate` run
  (`make_clone.sh`, `LAY=1`): `44 case(s), 42 credited, 0 declared, 44 captured with no receipt here, 4 of 46 credit
  record(s) current, 42 unavailable here; 0 drift, 0 finding(s)`, with REQ-GC-M's two legacy cases named `unavailable`
  (`clone-status.txt`), where HEAD reads `42 case(s), 42 credited, 42 declared` (`clone-status-before.txt`).
  `REQUIREMENT-STATUS-PROBE: 29 tests / 0 failures / 0 errors` on the clone and here, both modes. Its real-tree arm
  predicts from presence and the tracked catalogue (a legacy case reads `pending` with its receipt, `unavailable` without;
  current and unavailable credits counted by the cases they name). Two tests and two seams, each RED for its reason
  (`receipt-absent-declared` reads the case `declared`; `declaration-binding` leaves it unbound); the GREEN pin moves
  from 27 to 29 tests, and the 15 RED tuples hold (`seams-real.txt`). This host's status line is unchanged.
  promotion: declined (the module docstring carries the rule).

  Slice c3 (`SEMULITH-GU-0013`, evidence `target/gen-untrack/gu0013`). `probe_dossier_qualification`'s mirror copied the
  legacy `rv64gc-m-forms-v3`'s files and kept the frozen record `CR-GC-M-1`'s pins on its measured record and receipt.
  Those are captures, absent on every fresh clone for every case, so moving to a regenerable case would not help. Design
  (decision addendum): the mirror builds its case's capture from tracked sources. The planned and measured records hold
  one property binding the frozen record's requirement and obligations, with the declaration's program and step count; the
  receipt is complete and grants nothing; the manifest pins the planned record. Every pin of the frozen record follows the
  mirror's own bytes, as its policy pin has since a49-1, and the fixture file is untouched. The real-tree arm judges each
  measured record present and skips, by name, one absent here that its outcome record lists.

  Result (`2026-11-24`, `SEMULITH-GU-0013`): this host reads `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures / 0
  errors`, both modes, and the three seams read `1 tests / 1 failures` for their reasons (`seam-reasons.txt`). On a scratch
  clone of `4c6439f8` with e simulated and `--regenerate` run: `6 tests / 0 failures / 0 errors; … ; 44 skipped (absent
  here)`, both modes, where the c brief read 6 errors (`clone-probe.txt`). The three seams also go RED on the clone
  (`clone-seams.txt`), so the qualification mechanism is now tested where no capture exists. With no outcome record
  vouching, the 44 absent measured records fail instead of skipping (`controls.txt`). What the synthetic arms no longer
  show: that the legacy case's real capture authenticates against its frozen pins. That is a property of retained
  evidence, not of the mechanism, and the real-tree arm covers the live captures wherever they are present.
  promotion: declined (the decision addendum carries the rule).

  Slice c4 (`SEMULITH-GU-0014`, evidence `target/gen-untrack/gu0014`). Measured on a scratch clone of `386147d6` with e
  simulated and `--regenerate` run (`before-clone.txt`): `DIV-CAPTURE-INPUTS: 80 tests / 1 failures / 39 errors`. One file
  explains 39 of the 40: the two legacy cases' `reference-config.json`, whose recorded replay is `unavailable`. The two
  classes whose subject is a legacy case error in every arm (26). Five classes' package-copy arm and the family-refusal
  arm copy every case's inputs, the legacy file included, as a sample (13). The census asserts 1013 members present
  (`389 != 1013`). Design (decision point 4): a case class whose prepared input is absent here, recorded as not offline,
  skips every arm by name; an absent offline input, or one no record lists, refuses, naming the step. The copying arms copy
  the inputs present. The family-refusal arm's subject and removed case become two regenerable cases, with a control (the
  unchanged copy reads) and each refusal's own exception and reason. The census asserts that every declared slot is present
  or absent here and listed by its case's outcome record.

  Result (`2026-11-24`, `SEMULITH-GU-0014`): on the clone `80 tests / 0 failures / 0 errors; … ; 30 skipped (absent here)`,
  both modes, the 30 being the legacy classes' 15 arms each (`after-clone.txt`). This host reads `80 tests / 0 failures / 0
  errors` and the `actual-layout` seam `80 tests / 6 failures`, both modes, at their pins. The six are exactly the six
  refusal variants, and the control holds (`seam-variants.txt`); the seam also reads RED on the clone (`clone-seam.txt`).
  RED controls on the clone (`controls.txt`): with no record vouching, 1 failure (the census) and 40 errors naming the
  unlisted file; with a regenerable `guest.elf` removed, 22 errors naming the step. Found on the way: the missing-case
  variant never refused for an incomplete layout. The census `lstat`s each declared folder first, so it raises
  `FileNotFoundError`, and the old `(ValueError, FileNotFoundError)` assertion accepted any refusal, including the copy's
  own absence; it now names each variant's exception. Considered and declined: the probe's `before_slice_d` transform
  reproduces the legacy configuration byte for byte from today's render, so `--regenerate` could rebuild it. That would
  mean rewriting two written-once outcome records for two cases no credit names, which leave when a window moves
  `matched_gpr_property.py`. Skipping by name costs nothing they need. Settled on `2026-11-24` (`SEMULITH-GU-0026`,
  `decision_legacy-cases-retire-with-the-next-recapture.md`): no record is rewritten, and the two cases retire with
  `P4-SYSTEM.23` b, whose window re-declares the 42 credited cases anyway.
  promotion: declined (the probe's docstrings carry the rule).

  Slice c5 (`SEMULITH-GU-0015`, evidence `target/gen-untrack/gu0015`). Measured on a scratch clone of `120b72ac` with e
  simulated and `--regenerate` run: `DIV-COMMAND: 20 tests / 0 failures / 20 errors`, every one in `setUp` copying the
  default case's `reference-config.json` (`before-clone.txt`). The default case is the legacy
  `rv64gc-signed-div-truncation-v2`, named by `matched_gpr_property.py` (44 manifests pin it). Its child script, its
  manifest history (`GROWN`, `SHED`), its historical control and its pinned counts (67 children, 76 inputs) are that
  case's, so the brief's move to a regenerable case would rewrite most of the probe. Measured instead: today's render
  without the one key P4-SYSTEM.20 slice d added reproduces that file at its pin (7609 B, `666d9373…`), and with it in
  place 18 of the 20 arms pass on the clone (`with-config-clone.txt`). Design (decision point 4): the copy builds that
  one input from tracked sources in scratch, only when it equals the case's pin. Any other absent input refuses: an
  offline one names the step, an unlisted one fails. The transform moves to `prepare_div_inputs.py` (pinned by no
  manifest), its one owner, which the capture-inputs probe now reads. The two arms whose subject is the legacy case's
  own retained declarations and receipt skip by name where its outcome record lists them. The outcome records are
  unchanged: their `unavailable` is the regeneration step's word, and c4's decision stands.

  Result (`2026-11-24`, `SEMULITH-GU-0015`): on the clone `20 tests / 0 failures / 0 errors; … ; 2 skipped (absent here)`,
  both modes (`after-clone.txt`), and every RED tuple reads its pinned count there, so the command's controls now run
  where no capture exists (`seams-clone.txt`, read by the gate's substring rule). This host holds both probes' GREEN
  lines and their ten RED tuples byte for byte, both modes (`seams-real.txt`). RED controls on the clone
  (`controls.txt`): a built configuration off its pin, 20 errors naming the difference; no outcome record vouching, 20
  errors naming the unlisted file.
  promotion: declined (the probe's docstring and `prepare_div_inputs.before_slice_d` carry the rule).

  Slice c6 (`SEMULITH-GU-0016`, evidence `target/gen-untrack/gu0016`). `probe_div_method`'s case is `rv64gc-m-forms-v8`,
  which regenerates. Its deep arms already run on a synthetic capture built in scratch, and the real capture's outputs
  are never copied. On a clone it stopped in `setUpClass` (`retained method runtime population changed`), because the
  population counted the case directory's members present. Its real-tree arm runs the method review on all 42 captures,
  and on a clone each reads `unavailable` at its absent measured record, rc=2, the reason naming it (b2;
  `method-review-clone.json`). Design: the population counts each member present, or absent here and listed by the
  case's outcome record. The real-tree arm predicts that `unavailable` reading where a case's results are absent and
  listed, and fails where they are not listed.

  Result (`2026-11-24`, `SEMULITH-GU-0016`): on a scratch clone of `d65b5072` with e simulated and `--regenerate` run,
  `DIV-METHOD: 24 tests / 0 failures / 0 errors`, both modes, and its 17 RED tuples byte for byte, so the method's
  controls run where no capture exists (`seams-clone.txt`). This host holds the same 36 (`seams-real.txt`). RED controls
  on the clone (`controls.txt`): one case's absent measured record unlisted fails that case; with no outcome record, the
  population check refuses. **Slice c closes:** on that clone the nine probes the c brief measured all exit 0, each
  naming its skips (`nine-probes.txt`), where the brief read eight failing. Found on the way: the chain sweeps a unit's
  scratch clone, and a later `cd` into it failed, so commands joined after a `;` ran in the real repository. They were
  read-only, and the repository was verified clean. Every clone command now runs through `in_clone.sh`, one guarded
  script.
  promotion: declined (the probe's docstrings carry the rule).

  Slice d (`SEMULITH-GU-0017`, evidence `target/gen-untrack/gu0017`). Two CLI tests (`run` option spellings, `--trace-walks`)
  ran the binary on `evidence/rv64gc-svade-v2/guest.elf`, which no fresh clone holds until the regeneration step runs.
  The Rust side has an ELF loader but no assembler, so the guest cannot be assembled in the test. But the verify crate
  embeds every tracked guest (`semulith_verify::guests_rv64gc::GUESTS`). Its `svade-forms` image equals that ELF's
  payload byte for byte, 510 B at `0x80000000` (`image-check.txt`). Design: the tests write that image as an ELF the
  loader reads, in the compact layout of the loader's own round-trip fixture, under Cargo's integration-test scratch
  directory, one file per test (they run in parallel). `cargo test` then needs neither `evidence/` nor the
  regeneration step. The written file is not byte-identical to the evidence ELF: `riscv_asm.py` pads the payload to
  offset 4096, and this layout puts it at 120. The program bytes and entry, which are all the loader hands to `run`,
  are equal. When `.5` generates the guest module at build time, the tests read it the same way.

  Result (`2026-11-24`, `SEMULITH-GU-0017`): `cargo test -p semulith-cli --test option_spellings`: `test result: ok. 5
  passed; 0 failed` (`cli-test.txt`). `git grep -n "evidence/" -- crates/` finds no remaining read of a capture by a test.
  Slices a to d are done; e waits for `.4`.
  promotion: declined (the test's module docs carry the rule).

  Slices: **a**, the outcome records, the negation and the never-rerun guard; **b**, the credit path and
  the reports read absence as `unavailable`, with RED controls on a scratch copy without the bytes;
  **c**, the nine probes build their own inputs and name a skip on absence; **d**, the CLI tests build
  their guest at test time. Then `.4`, whose generated reports must stop being tracked before this
  leaf ends, since a host without the bytes derives other report bytes. Last, **e**: `git rm --cached`
  of the 951 paths, the three ledger rows removed, `evidence/README.md` rewritten (fixing its "1013
  present"), the claim scope, and a fresh scratch clone that runs the gate green with every evidence leg
  `unavailable`. That gate needs its self-test pins to hold without the bytes: a RED pin that counts real-tree arms
  reads otherwise there (c1 measured `CONFIG-EFFECT`'s `declared-ignored`, 10 here and 3 on a clone), and c2 to c6 add
  their own.

  Slice e splits in two, since measuring the whole gate on a clone found one pin, not a family: **e1** that pin states
  its reading with the captures absent; **e2** the untracking itself: `git rm --cached` of the 951 paths (the files stay
  on disk), the three ledger rows removed, `evidence/README.md` rewritten for what stays tracked (44 `case.sexp`, 44
  `outcome.sexp` and the index: 89 files, 1,068,047 B; the largest `case.sexp` 58,996 B), the routes row `evidence/`,
  which counts tracked files, re-derived to that part while the input probe's `FAMILY_FILES` stays the local store's
  bound, the family decision's addendum, the claim scope, LIVE_STATUS's count, the book and model-book sentences that
  promise e, the tree for captures CI can replay (`decision_captured-evidence-stays-local.md` point 6), and a fresh
  clone that runs the whole gate, API-DOCS and PORT-WEB included, and `cargo test --all`.

  Slice e1 (`SEMULITH-GU-0030`, evidence `target/gen-untrack/gu0030`). Measured on a scratch clone of `ccadb7ca`
  (`make_clone.sh`, `pipeline.sh`; the dependency store linked in): every registered check, the universal and the
  project ones and the knowledge map, run in the clone as the driver runs them (`gate_run.sh`), less API-DOCS and
  PORT-WEB, which build only the crates (`git grep -n "evidence/" -- crates/` and `git grep -n evidence --
  'crates/*/build.rs'` are empty). As cloned, with the pages regenerated: 54 checks green (`control/summary.tsv`). Then e
  simulated in the clone (`simulate_e.sh`: the 951 paths `git rm --cached` and deleted, the three ledger rows removed,
  committed there only), `case_outcome.py --regenerate` (300 files in 44 cases, each equal to its record) and the pages
  regenerated: 53 green, PROFILE-CONSISTENCY refused (`e/summary.tsv`). Its self-test read `1576 pass / 2 fail`, the
  two misses `declared-ignored` in both modes (`clone/target/profile-consistency-selftest.log`, kept as
  `e-selftest.log`). The legs before the self-test passed, and the dossier judgement it guards, run alone, reads rc=0 and
  `__CHECKED__ 5`, byte-identical to this host's (`e-check-profiles.txt`, `real-check-profiles.txt`). So c1 to c6
  settled every other pin, and `declared-ignored` is the one that counts real arms: three synthetic arms and seven of
  the twelve real effects, whose subject is a capture. On the clone those twelve skip: `3 failures / 0 errors; … no
  capture credit; 12 skipped (absent here)`.
  Design: the pin states both readings. With the captures present it reads `10 failures / 0 errors` and no skip; with
  them absent, `3 failures / 0 errors` and `12 skipped (absent here)`. The probe's own skip suffix selects which reading
  applies, and each is exact about its state, so a store holding some effects and not others matches neither and is a
  miss. The outcome record cannot stand in for the real arm: it keeps the effect's verdict, first step and detail, not
  the alternative configuration's digest the arm compares (`evidence/rv64gc-atomic-misalign-v2/outcome.sexp:9`). The
  call stays one `tally.score(` line, so DERIVED-COUNTS' arm total does not move.

  Result (`2026-11-25`, `SEMULITH-GU-0030`): `host_reading` in `xtask/src/check_profile_consistency.rs` builds the reason;
  the CONFIG-EFFECT loop gives `declared-ignored` its absent reading, `3`, `0`, `12`. Laid over the e-simulated clone:
  `PROFILE-CONSISTENCY: ok (5 profile dossier(s) internally consistent)`, self-test `1578 pass / 0 fail`, rc=0 in 539 s
  (`e1-clone-pc.txt`, `e1-clone-selftest.log`), so with the 53 checks already green the gate passes there, API-DOCS and
  PORT-WEB aside (e2 runs them on its fresh clone). One case's effect capture put back in the clone, a partial store, reads
  `4 failures / 0 errors; … 11 skipped (absent here)`, neither reading (`red-partial-store.txt`). Three unit tests hold
  the choice (both states hold, three partial stores miss, a pin with no absent reading keeps its one), and fail 2 of 3
  with the skip guard disabled (`red-host-reading.txt`).
  promotion: declined (the function's doc comment carries the rule).

  Slice e2 (`SEMULITH-GU-0031`, evidence `target/gen-untrack/gu0031`): the untracking. The 951 paths leave the index by
  `git rm --cached` and stay on this volume as ignored storage; the ledger loses its three rows. What stays tracked under
  `evidence/` is each case's `case.sexp` and `outcome.sexp` and the index. The routes registry counts tracked files, so
  its `evidence/` row is re-derived to that part, and the input probe's bound stays the local store's
  (`decision_evidence-family-two-cases.md` addendum). The structural remedy the decision names, captures CI can replay,
  gets its own tree, `CAPTURE-REPLAY`, proposed with a brief first, opened by the next unit: TASK-ACCEPTANCE judges every
  staged tree beside a code change, and a new tree's boxes are unticked.

  Result (`2026-11-30`, `SEMULITH-GU-0031`; measured `2026-11-25`): each of the 951 files' sha256 before `git rm
  --cached`, and `shasum -a 256 -c` after, all OK (`bytes-before.sha256`): every byte stays on disk, ignored.
  `GENERATED-UNTRACKED: ok (71 generated path(s) still tracked, each owned by one of 25 ledger row(s); the ledger never
  grew across 6 version(s))`. Git tracks 89 files under `evidence/`, 1,068,047 B; the routes row moves from 1098 /
  605,552,640 health and 1101 / 692,060,160 / 4,194,304 ceilings to 92 / 5,505,024 and 95 / 6,291,456 / 65,536. The fresh
  clone (`make_e2_clone.sh`): `de59798e` cloned and the staged diff applied as a binary patch, its index tree equal to
  the staged tree, `2e26beb7` (`make-e2-clone.txt`), 89 evidence files on disk. There `--regenerate` (300 files in 44
  cases, each equal to its record), `make generated`, then the whole gate as the hook runs it, every check API-DOCS and
  PORT-WEB included: `=== all doctrines green ===`, rc=0 in 985 s (`gate.txt`, `gate-times.tsv`), and `cargo test
  --all`: 548 passed, 0 failed (`cargo-test.txt`). The result text was written after the run, docs only; the chain's
  gate judges the final tree on this host. Found on the way: three live documents sat at their byte ceilings (README.md
  4,861 of 4,864, LIVE_STATUS.md 6,144 of 6,144, `docs/TASK_TREE.md` 8,187 of 8,192), so the claim scope's clause was paid
  for by tightening five README rows, and closing `.3` shortened its index row. And on the cold clone API-DOCS took 3 s
  (`gate-times.tsv`, its docs for all five crates written at 04:10:45Z), which `XTASK.23`'s brief should weigh against
  the minute-long peak it assumed.
  promotion: declined (the decision addenda carry the rule; the TASK-ACCEPTANCE behaviour is the check's own).

- ID: `GEN-UNTRACK.4` — **the generated book and report pages leave tracking**
  Status: `done` (`2026-11-25`, `SEMULITH-GU-0029`; brief done `2026-11-24`, `SEMULITH-GU-0018`; a1 done, `SEMULITH-GU-0019`; a2 done, `SEMULITH-GU-0020`; a3 done, `SEMULITH-GU-0021`, slice a closed; b done, `SEMULITH-GU-0022`; c done, `SEMULITH-GU-0023`; d done, `SEMULITH-GU-0024`; e brief done, `SEMULITH-GU-0025`; e1 done, `SEMULITH-GU-0027`; e2 done, `SEMULITH-GU-0028`; e3 done, `SEMULITH-GU-0029`, the leaf closed)
  Goal: `docs/book/src/index.md`, the 25 unit-book materials pages, the five gate reports,
  `KNOWLEDGE_MAP.md` (the pre-commit hook stops regenerating and staging it) and
  `docs/changelog/SHARDS.sha256` are regenerated by `make book` and the gate, never tracked.

  Brief (`2026-11-24`, `SEMULITH-GU-0018`; read-only, evidence `target/gen-untrack/gu0018`). Measured on a scratch clone of
  `43fc9553` with the 33 paths untracked and deleted (`make_clone.sh`; `checks-clone.txt`; the clone needs
  `.app-data/vendor` linked for `cargo xtask`):
  - BOOK-INDEX refuses (`the generator cannot judge docs/book/src/index.md`, exit 2), KNOWLEDGE-MAP refuses (`KNOWLEDGE_MAP.md
    is missing — regenerate it`), README-ROUTING refuses (`MISSING destination file KNOWLEDGE_MAP.md`), SHARD-FREEZE
    refuses (61 lines `UNMANIFESTED docs/changelog/shard-NNNN.md`), and the materials check reads the five absent fragments
    as `DRIFT`. Each is loud; the materials check names absence as drift.
  - **Two silent passes.** GATE-REPORT reads `ok (0 generated report(s) in sync with their inputs)`: it judges the reports
    present, so none present passes. `mdbook build docs/book` exits 0 and writes an 8-byte `index.md`, because no
    `book.toml` of the seven sets `create-missing`, and mdBook's default creates a missing page. Both would publish a
    wrong book or a vacuous verdict on any host without the pages; this leaf owns both (slice a).
  - `SHARDS.sha256` is derivable (one sha256 per shard, written by `shard_history.py`), but it is also SHARD-FREEZE's
    freeze proof, judged against its committed copy through `git show`; `history_archive.py` and
    `qualify_query_consumers.py` read it too.
  - The materials pages are pulled into 8 tracked pages by 29 `{{#include}}` directives, and nothing links to them; the
    book index is linked from 2 book pages and the reports from 5 tracked pages; DOCPATHS stays green without them. A
    missing include is refused loudly: the unit books' `source-check` preprocessor stops the build (`BOOK-INCLUDES:
    DEFECT — missing include/source file …`, rc=101, `unit-book.txt`). Only a page the summary lists is created silently.
    `knowledge-map/` is this repository's own directory, not a submodule, so its generator and check are ours to change.

  Design:
  1. One documented generation step, `make generated`: the book index, every unit's materials pages, the five reports and
     the knowledge map, written into their ignored paths. `make book` runs it first; CI and the fresh-clone recipe run it
     after `case_outcome.py --regenerate`, since the reports read what that step rebuilds.
  2. The seven `book.toml` set `create-missing = false`, so a missing page fails the build instead of rendering empty.
  3. GATE-REPORT judges the reports the gates declare, not those present: an absent one refuses and names the step. The
     materials check names an absent fragment as absent, with the step, not as drift. BOOK-INDEX and KNOWLEDGE-MAP
     already refuse loudly; their messages gain the step.
  4. The pre-commit hook still regenerates `KNOWLEDGE_MAP.md` for local readers, but stops staging it.
  5. SHARD-FREEZE re-anchors on Git: each shard's bytes equal its blob at the commit that added it, and the partition
     proof derives the manifest from the shards; the two readers derive it the same way, and the manifest leaves
     tracking. Kept tracked as an authored record was rejected: Git already freezes every committed shard blob, and the
     manifest only restates it.
  Sub-slices, each lowering its ledger rows in the same commit: **a** the step, `create-missing`, and the absence-aware
  checks (nothing untracked yet); **b** the book index and the 25 materials pages (−26); **c** the five reports (−5);
  **d** the knowledge map (−1); **e** SHARD-FREEZE on Git and the manifest (−1).

  Slice a splits in three, each one safe commit: **a1** the step and `create-missing`; **a2** GATE-REPORT judges the
  declared reports; **a3** the other checks name absence and the step.

  Slice a1 (`SEMULITH-GU-0019`, evidence `target/gen-untrack/gu0019`): `scripts/regenerate_pages.py`, `make generated` (and
  `book: generated`), and `create-missing = false` in the seven `book.toml`. The step runs 13 generators in order: the index,
  the six registered units' materials pages (the paths MATERIALS-BILL judges), the four profile reports, then BREADTH, then
  the knowledge map. BREADTH reads `profiles/rv64i-lab-v0/GC-REPORT.md` and writes **ABSENT** without it, so the order is
  load-bearing. No profile declares its gates anywhere, so the step's `REPORTS` table is the declared set, which a2's check
  reads.

  Result (`2026-11-24`, `SEMULITH-GU-0019`): on this host the step exits 0 and `git status` shows no change, so it rewrites
  every tracked generated page byte for byte (`run-host.txt`). All seven books build with `create-missing = false`. On a
  scratch clone of `39910cdb` with the 32 pages deleted from its working tree (`clone_check.sh`, `clone-check.txt`): the
  main book refuses (`failed to read chapter index.md`, rc=101), where it rendered an empty index before; the step restores
  every page, 0 differing from HEAD. Found on the way: `gen_book_index.py` refused to write the index when it was absent
  (`SUMMARY.md names 'index.md' but no such chapter exists`), so a fresh clone could never generate it. Its own chapter
  may now be absent, read as empty, since the index is never scanned; BOOK-INDEX's RED arm for a missing chapter removes
  `claim-scope.md` and still refuses. BOOK-INDEX, UNIT-BOOKS, MATERIALS-BILL and GATE-REPORT pass here.
  promotion: declined (the script's docstring and the toolbox row carry it).

  Slice a2 (`SEMULITH-GU-0020`, evidence `target/gen-untrack/gu0020`): GATE-REPORT judges the reports the generation step
  declares (`regenerate_pages.py --reports`, profile, gate, path), not those present. A declared report absent here
  refuses (`ABSENT …`, naming `make generated`), and a present `G?-REPORT.md` or `docs/*-REPORT.md` that
  nothing declares refuses (`UNDECLARED …`), since a fresh clone would never have it. The self-test generates each
  declared report from its generator, which needs no report on disk, and gains two presence controls on fixed inputs.
  `REPO_REPORTS` goes, since BREADTH is declared like the rest.

  Result (`2026-11-24`, `SEMULITH-GU-0020`): this host reads `GATE-REPORT: ok (5 generated report(s) in sync with their
  inputs)` as before; `--self-test` `24 pass / 0 fail` (22 before, plus the two controls; no pin counts them). RED here,
  restored after (`red-real.txt`): `GS-REPORT.md` deleted, the check refuses `ABSENT profiles/rv64gc-lab-v0/GS-REPORT.md`,
  rc=1, where HEAD's check would have read `ok (4 …)`; a stray `GX-REPORT.md` refuses `UNDECLARED`, rc=1; after `make
  generated` and the stray removed, `ok (5 …)` rc=0, the tree status and every report equal to before. The clone is not
  used: `xtask` compiles its root in (`CARGO_MANIFEST_DIR`), so this host's binary judges this host wherever it runs.
  promotion: declined (the check's module docs carry the rule).

  Slice a3 (`SEMULITH-GU-0021`, evidence `target/gen-untrack/gu0021`): the three other checks name absence as absence,
  with the step. `gen_model_book.py --check` reports absent fragments apart from stale ones (`ABSENT — … not written here`,
  naming `make generated`), and MATERIALS-BILL files them as `ABSENT <unit>`, not `DRIFT`. `gen_book_index.py
  --check` reports an absent index as `ABSENT`, and BOOK-INDEX's `judge_generator` reads that as a defect naming the step
  (exit 1), where an unrecognised line would have read as unjudgeable (exit 2), with an arm. KNOWLEDGE-MAP's message
  names `make generated`.

  Result (`2026-11-24`, `SEMULITH-GU-0021`): here, each absence in turn, restored after (`red-real.txt`,
  `red-materials.txt`): the index → `BOOK-INDEX: FAIL — docs/book/src/index.md is absent here.`, naming `make generated`,
  rc=1; one rv64gc fragment → `ABSENT rv64gc-lab-v0: gen_model_book: ABSENT — reference-models.md not written here`,
  rc=1, with no DRIFT; the map → `KNOWLEDGE-MAP: KNOWLEDGE_MAP.md is missing`, naming `make generated`; after `make
  generated`, all three rc=0 and the tree status unchanged. BOOK-INDEX `--self-test` `15 pass / 0 fail`; the arm total
  re-derives to 1794 (`LIVE_STATUS.md`). The 25 materials fragments are regenerated: each pins `gen_model_book.py`'s
  digest, the only line that moved, as at b3. Slice a closes: on a host without the pages every check now refuses, by
  name, and names the step.
  promotion: declined (each check's message carries it).

  Slice b (`SEMULITH-GU-0022`, evidence `target/gen-untrack/gu0022`): the book index and the 25 materials pages leave the
  index (`git rm --cached`; the 26 paths were already ignored, and their working copies stay). Their two ledger rows go
  (−26), and the doctrines workflow writes what tracked sources rebuild before `make gate`: `case_outcome.py --regenerate`,
  then `make generated`. Hosted CI checks out a fresh tree, so without that step the gate would refuse at BOOK-INDEX.

  Result (`2026-11-24`, `SEMULITH-GU-0022`): here `GENERATED-UNTRACKED: ok (1029 generated path(s) still tracked, each owned
  by one of 32 ledger row(s) …)`, from 1055 and 34; BOOK-INDEX, MATERIALS-BILL, UNIT-BOOKS and KNOWLEDGE-MAP ok. On a scratch
  clone of `9532c678` with the slice applied (`clone_check.sh`, `clone-check.txt`): 26 of 26 absent, CI's two steps, then
  26 present and `git status` empty (the pages are ignored), `gen_book_index.py --check` ok, each unit's fragments match (4,
  4, 4, 4, 4 and 5), and all seven books build.
  promotion: declined (the decision record and the ledger carry it).

  Slice c (`SEMULITH-GU-0023`, evidence `target/gen-untrack/gu0023`): the four profile gate reports and BREADTH leave the
  index (−5). Measured first, here, with them untracked and regenerated: four reports byte-identical, since the dossier
  digest already excludes `*-REPORT.md`, but BREADTH changed two rows to `registered dossier; no unit gate report`. Its
  axis 3 attributed a unit's reports from the tracked files only, so untracking them would have printed a false claim
  that neither RISC-V unit has a gate report. `build_breadth` now passes the tracked files and the reports the
  generation step declares (`regenerate_pages.REPORTS`); `probe_gate_runtime_root.py` copies and checks the new import.

  Result (`2026-11-24`, `SEMULITH-GU-0023`): here, untracked and regenerated, all five equal HEAD's bytes;
  `GENERATED-UNTRACKED: ok (1024 generated path(s) still tracked, each owned by one of 30 ledger row(s) …)`; GATE-REPORT `ok (5
  …)`; `gate_report --self-test: 58 pass / 0 fail`; GATE-RUNTIME-ROOT `6 tests / 0 failures`, both modes, and its two
  mutations at their pins (5 and 4 failures); requirement status, case outcomes, credits (46 current), the dossier and
  command probes green. `gate_report.py` is pinned by the two legacy cases' manifests, as at b3; no credit names them. On
  a scratch clone of `59befadf` with the slice applied (`clone_check.sh`, `clone-check.txt`): CI's two steps regenerate
  all five, each equal to HEAD's tracked bytes, and `git status` is empty. The first chain was refused by one
  PROFILE-CONSISTENCY self-test arm unrelated to this slice: `CSR-AUTHOR-ENGINE: REFUSED — the engine did not build:` with
  an empty reason, rc=2 where the RED arm pins rc=1. Both arms pass on rerun at their pins (`csr-rerun.txt`), and
  `target/debug/semulith` was not rewritten during the gate. The probe drops the `cargo build` exit status, so a killed
  or silently failing build cannot be told apart; an XTASK leaf owns that, XTASK.21 since (`SEMULITH-XTASK-0102`).
  promotion: declined (the generator's docstring carries it).

  Slice d (`SEMULITH-GU-0024`, evidence `target/gen-untrack/gu0024`): `KNOWLEDGE_MAP.md` leaves the index (−1). The pre-commit
  hook still regenerates it before the enforcer, for local readers and so KNOWLEDGE-MAP judges a current map, but no longer
  stages it; once the map is ignored, that `git add … || true` would have failed in silence anyway. The map does not list
  itself, so untracking it changes none of its bytes (`map-diff.txt`: 0 lines).

  Result (`2026-11-24`, `SEMULITH-GU-0024`): here `GENERATED-UNTRACKED: ok (1023 generated path(s) still tracked, each owned by
  one of 29 ledger row(s) …)`, KNOWLEDGE-MAP and README-ROUTING ok, `bash -n` of the hook clean. On a scratch clone of
  `a7a9104c` with the slice applied (`clone_check.sh`, `clone-check.txt`): the map check refuses before the step
  (`KNOWLEDGE_MAP.md is missing`, naming `make generated`, rc=1); after it, rc=0, the map equal to this host's, and `git
  status` empty.
  promotion: declined (the hook's comment carries it).

  Slice e brief (`SEMULITH-GU-0025`; read-only, evidence `target/gen-untrack/gu0025`). Measured at `537e33c0`:
  `scripts/check_history_partition.py` takes the current and the previous manifest as file paths from the driver
  (`xtask/src/check_changelog_shards.rs`), which reads the tracked `SHARDS.sha256` and its committed copy through `git show`.
  The driver has 45 self-test arms (`arm-count.txt`). About ten of them judge the manifest's own form (a malformed line, a
  duplicate row, a row escaping the shard directory, an unmanifested shard), which a derived manifest cannot fail by
  construction. The freeze arms (a shard edited after its event, a committed row changed or removed, a manifested shard
  deleted) keep their meaning. `shard_history.py` writes the manifest at a shard event, and `history_archive.py` and
  `qualify_query_consumers.py` read it: 54 references across the three (`manifest-refs.txt`).
  Design: one function derives a manifest (one `sha256  path` row per shard, sorted) from the shard files, and the same
  function over a revision's tree (`git ls-tree`, `git cat-file`) derives the committed one. The driver writes both into
  its scratch directory and passes them, so the partition checker is unchanged and a committed shard whose bytes moved is
  still `MODIFIED ROW`. HEAD's blobs are the anchor, and Git keeps them immutable. The three scripts derive instead of
  reading. The arms that judge the manifest's form are re-aimed at the derivation (a shard outside the directory, a
  duplicate name) or retired by name, and the arm total is re-derived. Sub-slices: **e1** the derivation and the three
  scripts; **e2** the driver and its arms; **e3** `git rm --cached` of the manifest, its ledger row (−1), the leaf closed.

  Slice e1 (`SEMULITH-GU-0027`, evidence `target/gen-untrack/gu0027`). The brief's census missed the main reader. Searched by the
  module constant too (`git grep -n -e 'H\.MANIFEST' -e 'SHARDS' -- scripts xtask …`, 38 lines in 8 files, `census-readers.txt`),
  the live manifest is read by `history_predecessor.py`, which SHARD-FREEZE runs at every commit: its new shards are the new
  manifest rows, and it hands the staged manifest to the partition checker. Its probe builds manifests in every fixture.
  `history_archive.py` and `qualify_query_consumers.py` read only the copy sealed inside the archive or a past commit's copy,
  which stay, so neither changes. The slice: one derivation, `history_archive.live_manifest` (path to sha256 for every `*.md`
  directly under `docs/changelog/`, given the bytes of a working tree, the index or a revision's tree; a path no row can carry
  refuses) with `manifest_bytes` (its `sha256sum` rows); `shard_history.py` writes the manifest through it while it is still
  tracked (e3 ends that); `history_predecessor.py` derives each snapshot's manifest from that snapshot's own shards and hands
  both to the unchanged partition checker, so a committed shard whose staged bytes moved is `MODIFIED ROW`. Its probe drops the
  manifest from its fixtures: the digest-row test retires (a derived row cannot disagree with its shard), the duplicate-row
  test is re-aimed at a path no row can carry, and the staged-edit test now expects `MODIFIED ROW` where it expected `THAWED`.

  Result (`2026-11-24`, `SEMULITH-GU-0027`): the derivation over this host's 61 shards equals the tracked manifest byte for
  byte (`derived-vs-tracked.txt`), and the sharder's dry run reads it `already current`. With the manifest out of the index
  (`manifest_gone.py`, nothing staged), HEAD's guard refuses the commit that removes it (122 findings: 61 `UNMANIFESTED`, 61
  `REMOVED ROW`) and every later one (61); this guard accepts both (`manifest-gone.txt`). A staged edit to a committed shard
  still refuses: HEAD's guard as `THAWED`, this one as `MODIFIED ROW` against HEAD's blob, through its own `main()`
  (`red-staged-edit.txt`, `main-staged-edit.txt`). The probe: 38 tests in both modes, as before (one retired, one added: the
  derivation reads only direct `*.md` shards); the five omissions lose 16/1/2/2/1 in both modes, where they lost 17/1/2/2/1,
  the one fewer being the retired digest test (`probe-before.txt`, `probe-after.txt`). `shard_history --self-test` 12 pass,
  SHARD-FREEZE `--self-test` 44 pass, the real check `ok (429 …)`, HISTORY-ARCHIVE `ok`. The driver has 44 arms, not the
  brief's 45: DERIVED-COUNTS counts lines that start with `tally.arm(`, and `grep -c` also counted the module doc's mention.
  The predecessor decision gains an amendment. promotion: declined (the decision amendment carries it).

  Slice e2 (`SEMULITH-GU-0028`, evidence `target/gen-untrack/gu0028`): the driver derives both manifests. A front door,
  `scripts/shard_manifest.py --revision REV | --tree DIR`, prints `live_manifest` over `history_predecessor`'s bounded
  snapshot readers; a failed read refuses (exit 2), never an empty manifest. The driver writes HEAD's and the working tree's
  derivations into `target/history-check/` and passes them to the unchanged partition checker; a derivation that fails
  refuses SHARD-FREEZE (exit 2). The arms derive too: a committed state is a `before/` copy of the scratch shards. Re-aimed:
  a shard edited after the event (`THAWED` becomes `MODIFIED ROW`), a row escaping the shard directory (now a GREEN arm: a
  `*.md` outside it is not a shard), a malformed line (now a shard path no row can carry, exit 2). Retired by name, each
  impossible once rows are derived: a committed row's content changed (the edited-shard arm), a manifested shard deleted (the
  removed-shard arm), shards nothing manifests, a row for a file that does not exist, the same shard manifested twice. Added:
  the published `becb13cc`'s derivation equals the manifest recorded there (60 rows), so an empty or wrong committed
  derivation, which would make the append-only check vacuous, fails the self-test; and a revision Git cannot read refuses.
  14 such arms become 11, the driver's 44 become 41, and the project arm total 1794 becomes 1791. After e2, a stray `*.md`
  in the shard directory is no longer `UNMANIFESTED` here: it is a new shard, and the predecessor guard refuses any new
  shard without the published name and wrapper (`not a new published shard`).

  Result (`2026-11-24`, `SEMULITH-GU-0028`): the front door's HEAD derivation equals HEAD's recorded manifest and its `--tree .`
  the file on disk (62 rows); a zero revision, a dash-led one and an absent directory refuse, rc=2 (`front-door.txt`).
  SHARD-FREEZE `--self-test` 41 pass; the real check `ok (430 …)`. The state e3 makes, here with the manifest moved aside:
  the checker as HEAD's driver called it refuses with 62 `UNMANIFESTED` and 62 `REMOVED ROW` (`head-judgement.txt`), this
  driver reads `ok (430 …)`; an edited committed shard refuses `MODIFIED ROW`, rc=1; all restored (`real-runs.txt`). Each
  new arm fired RED by a mutation, restored after (`mutations.txt`): the revision derivation returning nothing misses the
  published-revision arm (rc=1) and the unreadable-revision arm; a derivation keeping a whitespace path misses the
  row-carry arm and both predecessor controls; the driver ignoring `before/` misses the edited and removed arms. One
  honest limit: the outside-page arm did not fire when the derivation took every `docs/**/*.md`, because the working
  reader never collects such pages; the published-revision arm and the predecessor controls caught that mutation.
  DERIVED-COUNTS re-derives 1791 (`LIVE_STATUS.md`). The first chain was refused by one PROFILE-CONSISTENCY arm unrelated to
  this slice: `CSR-AUTHOR-ENGINE: REFUSED — the engine did not build (exit 0 but target/debug/semulith is absent)`. Measured:
  a no-op `cargo build -p semulith-cli` replaces `target/debug/semulith` (inode 1053779035 to 1053779037, `uplift-probe.txt`),
  and over 10 such builds a poller finds it absent 2 times in 1402 polls (`uplift_race.py`, `uplift-race.txt`); the
  prefetch pool runs the probe's three invocations at once, each building, so one can check or run the engine inside a
  sibling's replacement. `XTASK.22` fixed it (`SEMULITH-XTASK-0103`). promotion: declined (the module docs and the toolbox row carry it).

  Slice e3 (`SEMULITH-GU-0029`, evidence `target/gen-untrack/gu0029`): the manifest leaves tracking. Since e2 nothing reads
  it, and only `shard_history.py` writes it. The sharder stops: its `--manifest` option and parameter go, its log says the
  manifest is derived (`scripts/shard_manifest.py --tree .` prints it), and its two manifest arms now check that no file is
  written and that the derived rows cover the new shard. The probe's sharder call drops the path and asserts no manifest.
  `git rm --cached docs/changelog/SHARDS.sha256`, the working copy deleted (regenerated byte for byte by that command), the
  ledger row −1; its ignore rule stays. The leaf closes.

  Result (`2026-11-25`, `SEMULITH-GU-0029`): before the deletion, the working copy, HEAD's tracked copy and `shard_manifest.py
  --tree .` all hash to `b115869d…` (62 rows, `regenerate.txt`). Here, untracked and deleted: `GENERATED-UNTRACKED: ok (1022 …
  28 ledger row(s) …)`, HISTORY-PREDECESSOR ok, `SHARD-FREEZE: ok (430 …)` (`checks-after.txt`). `shard_history --self-test` 12
  pass, the probe 38 tests in both modes; the pre-e3 write restored by mutation fails both new arms and the probe's sharder
  test (`red-manifest-write.txt`). On a scratch clone of `76b6a4ed` with the slice committed (`clone_check.sh`,
  `clone-check.txt`; the driver's three scripts with its arguments, since `xtask` compiles its root in): with no manifest in
  HEAD or on disk the partition reads 430 rows, rc=0; a `DEV_NOTES.md` shard event writes `shard-0429.md` and no manifest,
  the guard passes staged, and after its commit 431 rows, rc=0; that shard edited refuses `MODIFIED ROW`, rc=1; `git
  status` empty. The leaf's goal holds: every page it named is regenerated by `make generated` or derived by the gate, and
  none is tracked. promotion: declined (the sharder's docstring and the decision amendment carry it).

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
| 1 | `GEN-UNTRACK.5` | `pending` | the generated Rust modules are built from tracked inputs, brief first (.3 and .4 done) |

## Decisions

- `2026-11-23`: the rule binds here and supersedes the tracked-generated-output practice
  (`decision_generated-artifacts-are-never-tracked.md`). The repair runs ahead of feature work,
  since each feature commit until then writes more generated bytes into history.
- `2026-11-25`: the captures' structural remedy, captures that hosted CI can replay, is its own tree, `CAPTURE-REPLAY`
  (proposed, brief first), opened by the unit after `.3` e2.

## Open Questions

- None.

## Blockers

- None.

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

## Changelog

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
