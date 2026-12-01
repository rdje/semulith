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
  Status: `active` (brief done `2026-12-01`, `SEMULITH-GU-0038`; slice a brief `SEMULITH-GU-0039` and a1 `SEMULITH-GU-0040`
  done `2026-12-01`; a2 brief `SEMULITH-GU-0041` and a2 measurement `SEMULITH-GU-0042` done `2026-12-01`, the brief's
  choice replaced; a2 done `2026-12-01`, `SEMULITH-GU-0043`; b done `2026-12-01`, `SEMULITH-GU-0044`; next c)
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

- ID: `GEN-UNTRACK.8` — **run receipts and records**
  Status: `pending`
  Goal: the campaign records (`act4.sexp`, `workload.sexp`), hosted-matrix and portability
  receipts, selection records, the compiled ABI objects and the 42 owned rv64gc expectations become
  concise tracked outcomes or regenerated outputs.
  Note (`.6` brief, `SEMULITH-GU-0035`): `act4.sexp`, `hosted-matrix.sexp` and `portability.sexp` of `rv64i-lab-v0` are
  among the files `gate_report.dossier_digest` hashes (every tracked file there but the reports). Untracking them moves
  that digest, so `netboard-lab-v0`'s `dossier-sha256` pin goes stale and `gen_platform.py`, inside `make sources` after
  `.6`, refuses. The slice that untracks them re-pins the board in the same commit, or settles first whether the digest
  covers generated records at all.

- ID: `GEN-UNTRACK.9` — **self-test fixtures that are copies of generated files**
  Status: `pending`
  Goal: the 75 fixture files under `scripts/fixtures/` that are generator outputs or frozen copies of
  them are produced at self-test time from tracked fixture inputs.

- ID: `GEN-UNTRACK.10` — **derived indexes, navigation stubs, and the files the census could not classify**
  Status: `pending`
  Goal: the four history descriptors, the 16 navigation stubs, and the 13 unclassified files
  (among them `profiles/rv64i-lab-v0/baseline.sexp`, the upstream issue evidence and
  `docs/push-approvals.md`) are each settled as authored or generated, and handled. It also settles the evidence a
  `verified` upstream issue carries: `UPSTREAM-INDEX` requires a tracked `(repro …)` capture inside the subtree, and
  `RUST-001` (`UPSTREAM-TRACK.5`, 2026-11-30) keeps its captured runs untracked until then.

- ID: `GEN-UNTRACK.11` — **the unpublished range is inspected before any push**
  Status: `pending`
  Goal: the pre-push boundary inspects the range it would publish for generated blobs and records
  the result. A range that carries them is the director's call, not a silent push.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `GEN-UNTRACK.7` | `active` | c: untrack the 10 fragments and 30 excerpts, drop their two ledger rows; a fresh clone acquires, builds, tests and gates (b done 2026-12-01, `SEMULITH-GU-0044`) |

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

## Acceptance Checklists (leaves GEN-UNTRACK.5 and GEN-UNTRACK.6)

[Retained verbatim](archive/GEN-UNTRACK-2.md#acceptance-checklists-gen-untrack-5-to-6).

## Acceptance Checklists (leaves GEN-UNTRACK.1 to GEN-UNTRACK.4)

[Retained verbatim](archive/GEN-UNTRACK-1.md#acceptance-checklists-gen-untrack-1-to-4).

## Changelog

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
