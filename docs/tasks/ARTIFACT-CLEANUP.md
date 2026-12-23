# ARTIFACT-CLEANUP: generated artifacts never outlive their usefulness

## Metadata

- Tree ID: `ARTIFACT-CLEANUP`
- Status: `active`
- Roadmap lane: cross-cutting maintenance; session-directive §8 (cleanup ~every 24 h, tracked in `docs/ARTIFACT_CLEANUP.md`)
- Gate: ARTIFACT-COHORT checks bounded planning; actual cleanup still requires its separately recorded census/preflight workflow
- Created: `2026-09-26`
- Owner: repo-local workflow

## Goal

Keep generated artifacts from accumulating across sessions: roughly every 24 hours, census the
repository's artifact locations, delete only what is 100% safe (provably regenerable outputs, never
inputs), and record the run in `docs/ARTIFACT_CLEANUP.md` so the next session knows when the last
cleanup happened and what it removed.

## Non-Goals

- **Never tracked content.** Anything git tracks is out of scope by construction.
- **Never inputs, only outputs.** Dependency source data (crate test fixtures under
  `.app-data/cargo-home/`), the `.materials/` fetch cache (network-expensive to rebuild), and
  `vendor/` are inputs or caches of inputs — deleting any of them is not "cleanup", it is damage.
- **Not a space reclamation project.** The point is housekeeping and a verified procedure, not
  megabytes; a 1.3 MB regenerable evidence log can be worth more than the space it costs.

## Acceptance Criteria

1. A dated census (counts and bytes by directory) exists before any deletion, and the after-state
   is measured, not asserted.
2. Only items in the session-directive's enumerated safe scope — cargo incremental caches and
   stray `.bin`/`.log` in `target/release`, `target/debug/incremental`, `target/debug/deps` (and
   the same under the prescribed `.app-data/` build home) — are deleted, unless a later leaf
   extends the scope with per-class evidence.
3. `docs/ARTIFACT_CLEANUP.md` is overwritten with the date and a one-line summary each run; it
   never accumulates history.
4. The doctrine enforcer is green after every cleanup commit.

## Task Tree

- ID: `ARTIFACT-CLEANUP`
  Status: `active`
  Goal: bounded, evidenced artifact cleanup on a ~24 h cadence
  Children: `ARTIFACT-CLEANUP.1`, `ARTIFACT-CLEANUP.2`, `ARTIFACT-CLEANUP.3`, `ARTIFACT-CLEANUP.4`, `ARTIFACT-CLEANUP.5`, `ARTIFACT-CLEANUP.6`, `ARTIFACT-CLEANUP.7`, `ARTIFACT-CLEANUP.8`, `ARTIFACT-CLEANUP.9`, `ARTIFACT-CLEANUP.10`, `ARTIFACT-CLEANUP.11`, `ARTIFACT-CLEANUP.12`, `ARTIFACT-CLEANUP.13`, `ARTIFACT-CLEANUP.14`, `ARTIFACT-CLEANUP.15`, `ARTIFACT-CLEANUP.16`, `ARTIFACT-CLEANUP.17`, `ARTIFACT-CLEANUP.18`, `ARTIFACT-CLEANUP.19`, `ARTIFACT-CLEANUP.20`, `ARTIFACT-CLEANUP.21`, `ARTIFACT-CLEANUP.22`, `ARTIFACT-CLEANUP.23`, `ARTIFACT-CLEANUP.24`, `ARTIFACT-CLEANUP.25`, `ARTIFACT-CLEANUP.26`, `ARTIFACT-CLEANUP.27`, `ARTIFACT-CLEANUP.28`, `ARTIFACT-CLEANUP.29`, `ARTIFACT-CLEANUP.30`, `ARTIFACT-CLEANUP.31`, `ARTIFACT-CLEANUP.32`, `ARTIFACT-CLEANUP.33`, `ARTIFACT-CLEANUP.34`, `ARTIFACT-CLEANUP.35`, `ARTIFACT-CLEANUP.36`, `ARTIFACT-CLEANUP.37`, `ARTIFACT-CLEANUP.38`, `ARTIFACT-CLEANUP.39`, `ARTIFACT-CLEANUP.40`, `ARTIFACT-CLEANUP.41`, `ARTIFACT-CLEANUP.42`, `ARTIFACT-CLEANUP.43`, `ARTIFACT-CLEANUP.44`, `ARTIFACT-CLEANUP.45`, `ARTIFACT-CLEANUP.46`, `ARTIFACT-CLEANUP.47`, `ARTIFACT-CLEANUP.48`, `ARTIFACT-CLEANUP.49`, `ARTIFACT-CLEANUP.50`, `ARTIFACT-CLEANUP.51`, `ARTIFACT-CLEANUP.52`, `ARTIFACT-CLEANUP.53`, `ARTIFACT-CLEANUP.54`, `ARTIFACT-CLEANUP.55`, `ARTIFACT-CLEANUP.56`

- ID: `ARTIFACT-CLEANUP.1` — **the first cleanup, the record, and the registry row**
  Status: `done`
  Goal: run the first §8 cleanup; create `docs/ARTIFACT_CLEANUP.md` (overwrite-only record);
  register the record as a governed live surface in `doctrine/readme_routes.tsv` in the same
  commit that creates it.
  Acceptance: census recorded in this leaf; only cargo incremental `.bin` caches deleted (40
  files expected from the pre-change census); record carries the date and a one-line summary;
  registry row added; `git status` clean apart from intended files; `check_doctrines.sh` green.
  Verification: `2026-09-26` — census, classification, post-delete re-census, gate; all in the
  Verification Log below.
  Commit: `SEMULITH-AC-0050`

- ID: `ARTIFACT-CLEANUP.2` — **the sanctioned-watcher exemption, data-owned**
  Status: `done`
  Goal: the director ruled (`2026-09-27`) that CHIPDOC's ChipdocWatcher — which holds an open
  handle on `materials/catalog.sexp` by design — "will stay there. It shouldn't bother you. Do
  not worry about it from now on." Encode the ruling so the handoff census stops crying wolf:
  a sanctioned-exemptions registry the check reads as data, with the detection itself untouched
  (the pattern-free census stays; only director-ruled standing processes are exempt).
  Acceptance: `check_no_background_jobs.sh` prints `handoff: OK` with the watcher running; the
  discrimination control shows the same process flags the moment its row is absent; an agent
  may propose a row but only the director's ruling lands one.
  Design (recorded before code, `2026-09-27`): the census header refutes list-matching as
  DETECTION ("a census built from a list of things you thought of cannot see the thing you did
  not") — so the exemption is shaped as a RULING, not a vocabulary: `doctrine/sanctioned_processes.tsv`
  carries executable-substring / ruling / date; the check excludes matching command lines from
  both arms (a sanctioned watcher holds repo handles AND names repo paths by design); the
  header records why a sanctioned list is principled where a detection list is not (auditable,
  reversible, director-owned). Tracked-content gates are unaffected — the exemption covers the
  handoff census only.
  Verification: `2026-09-27` — the real check prints `handoff: OK` with PID 36462 alive; the
  control probe (row absent) flags the same process again. Both directions in the log below.
  Commit: `SEMILITH-AC-0051`
  `promotion: declined (the propose-vs-dispose discipline is stated in the registry header).`

- ID: `ARTIFACT-CLEANUP.3` — **the 2026-10-08 recurring cleanup**
  Status: `done` (`2026-10-08`, `SEMULITH-AC-0060`)
  Goal: remove only untracked cargo incremental `.bin` outputs; retain dependency fixtures
  and diagnostic/reference evidence logs. The 2026-10-06 record is more than 24 hours old.
  Acceptance: a before/after count and byte census, no tracked-file deletion, updated latest
  record, green doctrine gate, committed handoff before resuming `P4-SYSTEM.12`.
  Pre-delete census: Python `Path.rglob` over `target` and `.app-data`, excluding symlinks,
  checked against `git ls-files -z`: 84 files / 295,197,153 B in
  `target/debug/incremental`; 18 / 68,850,571 B in the wasm32 incremental directory;
  no incremental bins under `.app-data`. No stray bins/logs in `target/release` or
  `target/debug/deps`. Retain 126 diagnostic logs (1,130,473 B), 62 reference logs
  (2,096,498 B), and seven dependency-source fixtures (1,056 B).

- ID: `ARTIFACT-CLEANUP.4` — **the 2026-10-09 recurring cleanup**
  Status: `done` (`2026-10-09`, `SEMULITH-AC-0061`)
  Goal: census and remove only untracked cargo incremental `.bin` outputs after the
  dated 2026-10-08 run; preserve reference/diagnostic logs and dependency inputs.
  Acceptance: enumerate counts/bytes and tracked/symlink exclusions before deletion;
  remove exactly the reviewed candidates, prove residue zero, overwrite the latest
  record, pass the doctrine gate and commit before returning to `P4-SYSTEM.12`.

- ID: `ARTIFACT-CLEANUP.5` — **the 2026-10-10 recurring cleanup**
  Status: `done` (`2026-10-10`, `SEMULITH-AC-0062`)
  Goal: the prior run is2026-10-09 17:21:23UTC; perform this recurring run at
  approximately24hours, on clean214a524 with brief0/actual census rc=0. Read
  standing safe-scope/exclusions, current artifact record and book task-tree
  workflow before changes. Census target/.app-data with no symlink traversal
  or nested repository inspection; select only project-local untracked cargo
  incremental .bin outputs. Preserve diagnostic/reference logs, crate-source
  fixtures, all dependency inputs and tracked files. Save path/count/byte/hash
  identities before deletion, revalidate all candidates, delete exactly them,
  then prove selected residue0 and retained inputs/evidence hashes exact.
  Acceptance: before/after evidence, overwrite-only latest record, task/index/
  live/book synchronization, focused doc gates/six books and committed clean
  handoff before P4-SYSTEM.14 a7. No running build during deletion.
  Evidence: target/artifact-cleanup-0062; all scratch on repository volume.

Result: completed2026-10-10T17:22:34.381524+00:00; exact saved204paths/978509475B
revalidated by size/device/inode/mtime/SHA and all-candidate safety preflight,
then unlinked. Twelve cargo incremental roots (84debug/18wasm and102scratch);
repeat census and every saved path show residue0. Release/deps stray bins/logs0.
Retain6192diagnostic logs/7913221B,62reference logs/2097132B and7dependency
source fixtures/1056B:6261files/10011409B, all SHA/bytes exact. Both target and
.app-data are real directories on the repository device; skip symlinks and
three nested repositories, no writes across any Git/volume boundary. Actual
pre-delete process census rc=0/handoff: OK; no active build. Latest record
has one entry. Focused9/six books/verify rc=0; all code/profile/catalog/frozen/
registry/history/LIVE exact. P4 13/18/CPU incomplete7axes unchanged.
promotion: declined (standing safe-scope procedure and measured exclusions remain in this recurring tree).
Next P4-SYSTEM.14 a7/0198, canonical reference rows and their generated consequences.

- ID: `ARTIFACT-CLEANUP.6` — **the 2026-10-11 recurring cleanup**
  Status: `done` (`2026-10-11`, `SEMULITH-AC-0063`)
  Goal: prior run2026-10-10T17:22:34.381524+00:00 is over24h old. Owned
  after clean b335c74, all14 committed hashes/modes/brief0 verified, full hooks
  green and unrestricted repaired handoff census rc=0. Finish/commit before
  returning to P4; no running build or other project-owned job during deletion.
  Read standing exclusions, prior .5 procedure/helpers, latest record and current
  book before this ownership. Select only untracked known cargo incremental
  dep-graph/query-cache/work-products .bin outputs on this repository device.
  Walk target/.app-data without symlink or nested-Git traversal; retain every
  diagnostic/reference log, dependency fixture/input and unknown stray class.
  Save relative-path/count/size/device/inode/mtime/SHA identities and retained
  hashes before deletion; revalidate the complete cohort before unlinking any.
  Explicit runtime conditions survive Python optimization. Re-census immediately
  after deletion: exact saved paths absent, selected residue0, retained hashes
  and counts unchanged. Later builds may regenerate caches and verification
  may update diagnostic logs; cleanup claims refer to this measured event.
  Own all cleanup scratch under target/artifact-cleanup-0063. No other Git repo
  or submodule implementation writes/inspection. All tracked code/data/modes/
  Gitlinks stay exact, apart from owned live/task/book/history documentation.
  Overwrite the single latest record, including a named include anchor, and
  include it directly in current book cleanup teaching; keep the same rules,
  shrink source within fixed caps. Book normal/print must show the exact latest
  receipt. Own tree/index/MEM/DEV/CH sync, whole-oldest sharding if necessary,
  complete predecessor task/head/source inverses, history/scope checks, focused
  documentation gates, seven books/fresh+actual navigation and full COMMIT.
  Also own durable logging of the observed scaffold-copy risk in P4's proposed
  priority1 a42j: the public updater still lists the locally repaired census as
  replaceable. No implementation pivot here; bounded public reproduction and
  retention fix follow this cleanup, then ordinary-part guard assessment.
  promotion: declined (existing safe-output/ownership/history/containment rules).
  Evidence: target/artifact-cleanup-0063. No full CI or push for this housekeeping.

  Final verification: focused.sh rc=0,12gates/sharder12/seven books;3212fresh+
  actual hyperlinks and exact latest normal/print receipt. history.py/verify.py
  rc=0 normal/O; all100old entries and full heads/task/index/book inverses exact,
  1372other files bytes/modes and Gitlinks unchanged. Book -51B, family524225/
  524288; task family95files/2326192B, largest127265; all fixed caps unchanged.
  Whole oldest DEV1817B/one entry to0272 (2050B/SHA256
  90852c46b07d4bcfd9ec81bae7c51be31b3f67a0356ee9680017fd6a88fb0803);
  CH690B/one to0273 (927B/SHA256
  ae8e00998430260ba84a69b5ab02e287b19ac4bacf8a4d84cb8e6251c647783a).
  65live+210sealed275logical shards; original/published/moved receipt edits
  with updated digests jointly refuse, permanent guards retained.
  Result: completed2026-10-11T18:24:49.098493+00:00. Exact24 untracked caches/
  155683881B removed: target/debug/incremental6/78086999B; C-engine6/46660980B;
  C-guest-image12/30935902B. All-candidate preflight then each saved relative
  path/device/inode/size/mtime/SHA rechecked before unlink. Immediate selected
  residue0, all9225retained files/128863947B byte/hash-exact:9156diagnostic logs/
  126765759B,62reference logs/2097132B,7source bins/1056B. No release/deps strays;
  four nested Git roots skipped, no symlink traversal or foreign-volume writes.
  Explicit conditions hold normal/O; changed candidate SHA and plan totals
  each refuse before deletion in both modes. Actual unrestricted pre-delete
  census rc=0/handoff: OK. Diagnostics remain evidence, including six large
  reserve/debit negative-control logs; later gates may rewrite diagnostic logs
  or regenerate caches, so this receipt describes the immediate cleanup event.
  Latest one-entry record included in book normal/print; book source shrinks.
  Focused12/sharder12/seven books, history/source/scope checks and full COMMIT
  verify the unit; detailed receipts below. No Rust/CPU/canonical/LIVE change.
  Next P4-SYSTEM.14 a42j/0245, bounded scaffold-retention reproduction/repair.

- ID: `ARTIFACT-CLEANUP.7` — **the 2026-10-16 recurring cleanup**
  Status: `done` (`2026-10-16`, `SEMULITH-AC-0064`)
  Goal: latest run2026-10-11T18:24:49Z is over24h old. Begin from clean
  d3d2904 after LC0038 normal hooks, exact committed bytes/modes/brief0 and
  unrestricted handoff census rc=0. Finish this maintenance commit before
  LC0039 D77 repair; no build or other project-owned job during deletion.
  Apply the standing .6 safe-cohort procedure: census target/.app-data without
  symlink, nested-Git or foreign-device traversal; delete only untracked known
  Cargo incremental dep-graph/query-cache/work-products .bin outputs. Retain
  every diagnostic/reference log, qualification capture, dependency fixture,
  source/input and unknown stray class. Save complete relative path, bytes,
  device/inode/mtime/SHA identities; preflight the entire cohort and retained
  data before any unlink, recheck each candidate immediately, then re-census
  for selected residue0 and exact retained counts/bytes/hashes. Conditions must
  survive Python optimization; damaged identity/totals must refuse pre-delete.
  Own scratch at target/artifact-cleanup-0064, latest single-entry record,
  tree/index/MEM/CH/DEV and whole-oldest history sharding if needed. The existing
  named latest-record include must show the exact new receipt in normal/print
  book output; no book source growth, fixed capacities unchanged. Preserve all
  original task/index/head bytes through explicit inverses, every unrelated
  tracked identity/mode and opaque Gitlink. Run focused12/sharder12/seven books,
  history/source/cap/rendered checks, normal COMMIT and unrestricted host census.
  Later gates can regenerate caches/update diagnostic logs; cleanup receipts
  describe the immediate measured event. No CPU/LIVE/adoption change or push.
  promotion: declined (standing safe-output/ownership/history rules).

  Result: cleanup.py --plan/--check/--delete rc=0: completed
  2026-10-16T21:24:43.629148+00:00;18saved paths/77596881B removed,
  selected residue0 immediately. Six C-engine caches/46660983B and twelve
  C-guest-image caches/30935898B; all10701retained files/131474223B exact
  bytes/SHA. Four nested Git roots skipped, release/deps strays0; no symlink,
  foreign-volume, tracked-input or other-repository deletion. Complete cohort
  identity preflight followed by each saved path/device/inode/mtime/size/SHA
  recheck before unlink. Actual unrestricted pre-delete census rc=0/handoff: OK.
  Changed candidate SHA and changed totals each refuse before deletion normal/O.
  External README/containment policy package still matches reviewed21f4d3d;
  claim-verification source SHA9f99df25 remains the locally imported body.
  Existing book latest-record include carries this event; original teaching
  and all unrelated code/data/modes/Gitlinks remain unchanged. Focused12,
  sharder12/seven books, exact normal/print receipt, whole history/source/cap
  verification and normal COMMIT close the unit. Next LC0039 D77 repair.

- ID: `ARTIFACT-CLEANUP.8` — **the 2026-10-17 recurring cleanup**
  Status: `done` (`2026-10-17`, `SEMULITH-AC-0065`)
  Goal: latest2026-10-16T21:24:43Z is over24h old. Own from clean cb39c69,
  LC0048 normal hooks/brief0 verified, before cleanup scratch or deletion.
  Use the existing .7 safe-cohort helper with only its owned output root changed
  to target/artifact-cleanup-0065. Census target/.app-data without symlink,
  nested-Git or foreign-device traversal. Delete only untracked known Cargo
  incremental dep-graph/query-cache/work-products bins, after complete saved
  path/device/inode/mtime/size/SHA and retained-data preflight. Recheck each
  candidate immediately before unlink; prove immediate residue0 and retained
  count/bytes/SHA exact. Preserve every diagnostic/reference log, dependency
  fixture/input, native capture and unknown stray class. No source/cache-input
  deletion or other-repository write. Test damaged identity/totals normal/O.
  Run host census before deletion and verify no active build or cache handle.
  LC0047's known app reads AGENTS.md only; if still present, record its separate
  handoff blocker without terminating/exempting it. Read-only app handles cannot
  use the selected incremental caches; do not misreport handoff as green.
  Own LC0047 app-release witness in LIVE-CONTAINMENT, overwrite-only latest
  receipt, book's existing direct include, tree/index/
  MEM/CH/DEV sync and whole-oldest sharding if needed. Preserve all predecessor
  source/history/modes/Gitlinks and fixed caps; focused gates/seven books,
  rendered receipt/inverses and normal COMMIT before returning to terminal D79
  capture. No Rust behavior, LIVE_STATUS, full CI or push change.
  promotion: declined (standing safe-output/locality/ownership contracts).

  Result: completed2026-10-17T22:50:22Z;18saved caches/77596894B removed,
  immediate selected residue0. Six C-engine caches/46660990B and twelve
  C-guest-image caches/30935904B. All14220retained files/131741041B size/SHA
  exact; four nested Git roots skipped, release/deps strays0. Whole-cohort and
  per-path identities revalidated before unlink; no tracked/input deletion.
  Four damaged identity/totals controls refuse normal/O; both complete positive
  preflights pass. An early census correctly refused while this slice's check
  child still ran; after all checks joined, repeated actual census rc=0/handoff:
  OK preceded deletion. No permission/exemption or other-app termination.
  LC0047 app handles are no longer observed after cb39c69; record this release
  witness in LIVE-CONTAINMENT and clear the stale resume blocker. This is an
  observed census boundary, not a claim about the app's internal state.
  External policy source hashes remain unchanged since the reviewed .7 check;
  claim-verification source still matches the exact imported body. The existing
  book include renders the latest receipt normal/print; source teaching stays
  byte-exact. Focused13/seven books/source/history checks and normal COMMIT
  qualify this housekeeping. Later hooks may regenerate caches or update logs;
  this receipt describes the immediate measured event. LIVE_STATUS unchanged.

- ID: `ARTIFACT-CLEANUP.9` — **the 2026-10-18 UTC recurring cleanup**
  Status: `done` (`2026-10-18` UTC, `SEMULITH-AC-0066`)
  Goal: latest2026-10-17T22:50:22Z is over24h old. Begin from clean9274231,
  completed P4-0269 with exact message/files/brief0 and actual host census OK.
  Use the standing .8 safe-cohort helper with only its owned output root changed
  to target/artifact-cleanup-0066. Census target/.app-data without symlink,
  nested-Git or foreign-volume traversal; remove only known untracked Cargo
  incremental dep-graph/query-cache/work-products bins. Preserve all inputs,
  source fixtures, diagnostics/reference/capture evidence and unknown classes.
  Save/revalidate whole-cohort and per-file identities/hashes, test damaged
  identity/totals refusals normal/O, join every check, then require an actual
  green pre-delete census. Delete exactly the saved cohort, prove immediate
  residue0 and retained byte/hash equality. Own latest single-entry receipt,
  task/index/MEM/CH/DEV sync, whole-entry sharding if needed, existing book
  direct-include rendering, focused checks/seven books and normal COMMIT.
  Fixed caps/LIVE/CPU/code/opaque Gitlinks unchanged; no full CI or push.
  Return to P4-SYSTEM.14 shared read allowance, then final canonical driver.
  promotion: declined (standing safe-cohort/locality/history contracts).

  Result: completed2026-10-18T23:00:27.051789Z. Exactly177 caches/674371444B
  removed after complete cohort/per-path identity+SHA preflight and actual host
  census OK; selected residue0 immediately. Retained16764files/145405416B exact
  bytes/SHA; four nested Git roots skipped,0strays, no input or tracked deletion.
  Normal/O positive preflights green; four damaged identity/totals checks refuse
  before deletion. Counts come from the saved plan/result; a preliminary progress
  misstatement was corrected before deletion. Later gates may regenerate caches
  or update diagnostics; this receipt describes the immediate measured event.
  Latest one-entry record is included directly in the book; source stays exact.
  Focused13/seven books and verify.py normal/O pass:1545other files/1Gitlink/
  92old entries exact, full task/index/head inverses, latest normal/print receipt.
  Fixed caps/LIVE/book teaching unchanged; normal COMMIT closes the unit;
  resume P4-SYSTEM.14 shared manifest/evaluation allowance before canonical driver.

- ID: `ARTIFACT-CLEANUP.10` — **the 2026-10-19 UTC recurring cleanup**
  Status: `done` (`2026-10-19` UTC, `SEMULITH-AC-0067`)
  Goal: prior2026-10-18T23:00:27Z is over24h old. Own from clean59e210a,
  P4-0283 normal hooks/exact20 files/brief0/actual host census verified.
  Read standing scope, .9 helper, task/book/latest record before this ownership.
  Reuse .9 helper with only owned output root target/artifact-cleanup-0067.
  Census target/.app-data without following symlinks, nested Git roots or other
  devices. Delete only known untracked Cargo incremental dep-graph/query-cache/
  work-products bins. Preserve every input, source fixture, retained capture,
  reference/diagnostic log and unknown class. Save path/device/inode/mtime/size/
  SHA identities and complete retained counts/hashes; require whole-cohort and
  per-path preflight, six normal/O positive/damaged checks and joined jobs plus
  actual pre-delete host census before unlink. Prove immediate residue0 and
  retained count/bytes/hash equality; later gates may regenerate/update outputs.
  Own latest one-entry receipt, tree/index/MEM/DEV/CH, existing book direct
  include/rendering, whole-history/source inverses, focused checks/seven books
  and normal COMMIT. Keep every fixed cap, unrelated code/data/mode/Gitlink and
  LIVE/CPU/board/replay state. No other repository write or full CI/push.
  Return to P4-SYSTEM.14 full source/risk/feature policy and status integration;
  preserve original capture. Promotion declined: existing safe-cohort doctrine.

  Result: completed2026-10-19T23:07:45.637459Z; exactly18 saved caches/78250724B removed.
  Six normal/O preflights: four damaged identity/totals plans refuse before
  deletion; both intact plans pass. Exact original plan restored, all jobs joined
  and actual pre-delete host census OK before whole-cohort/per-path revalidation.
  Immediate selected residue0;18121 retained files/152718645B size/SHA exact.
  Four nested Git roots skipped/0strays; no tracked/input or other-volume write.
  QA: early controls ran before plan completion and refused missing plan; join
  census before restart, no deletion then. Prior helper is byte-exact apart from
  owned output root. Latest normal/print receipt and focused13/seven books/source-history proof pass.
  Later builds may regenerate caches/update logs; this is the immediate event.

### Priority1 activity — make cleanup instruments durable
  Status: `done` (`2026-10-20` UTC; closed by `ARTIFACT-CLEANUP.14`, `SEMULITH-AC-0080`)
  Children: `ARTIFACT-CLEANUP.11`, `ARTIFACT-CLEANUP.12`, `ARTIFACT-CLEANUP.13`, `ARTIFACT-CLEANUP.14`, `ARTIFACT-CLEANUP.15`, `ARTIFACT-CLEANUP.16`, `ARTIFACT-CLEANUP.17`, `ARTIFACT-CLEANUP.18`, `ARTIFACT-CLEANUP.19`, `ARTIFACT-CLEANUP.20`, `ARTIFACT-CLEANUP.21`, `ARTIFACT-CLEANUP.22`
  Goal: fix the verified workflow defect before returning to P4 policy/status.
  Reproduce: git ls-files --error-unmatch target/artifact-cleanup-0067/cleanup.py
  rc=1; tracked scripts/*cleanup* census empty; cache-name search in scripts/
  .githooks/docs/toolbox has no canonical implementation. The reused5815B helper
  SHA0396e669f9b798f010dcbe67b5f3462497afbcff478d353c7d989b9b2bd307e9
  and its normal/O controls live only in ignored target. Fresh checkout cannot
  execute the documented protocol. Root cause: recurring scratch copies were
  reused without promoting first-class instruments under TOOLBOX.md lines13/31.
  Own from clean568234a, AC0067 exact8 files/normal hooks/brief0/actual census OK.
  Read public cleanup/task/claim/locality/book/toolbox/gate interfaces before code.
  Add a tracked bounded same-volume safe-cohort tool and fixture controls; retain
  complete cohort/per-file preflight, no symlink/nested-Git/foreign-device walks,
  untracked known Cargo incremental class only, and unknown/input preservation.
  Malformed/stale plans must refuse before deletion; preserve distinct failures
  and measured partial outcomes. Separate read-only planning/checking from an
  explicit delete action. Tests use owned on-volume fixtures; no new real cleanup
  event is needed. Register public usage/toolbox/book and appropriate focused/CI
  checks, normal/O discriminating controls and cold copied-runtime validation.
  Preserve old event/receipts: AC0067 was run with its original helper, not a later
  implementation. Keep producer37/native3/canonical capture/statuses/fixed caps
  exact; no submodule or other-repository write. Own all activity under
  target/artifact-cleanup-0068, scope/history/retention/live docs and normal COMMIT.
  Split safe subunits if interface review requires it, commit each before next.
  promotion: declined (existing tools-first/reproducibility policy; repairs adoption).

  Owned defect D1 (reproduced2026-10-20): legacy release incremental caches
  are both selected and stray. reproduce-release.py rc=0: one owned fixture
  selected=stray=1; --delete unlinks it, then raises post-delete census differs,
  with no result receipt. safe() admits release/incremental, while census()
  records every release descendant as stray; the post-check expects that list
  unchanged. Fix classification disjointness and preserve explicit partial
  outcomes. Actual AC0067 contained only debug caches; its event stays unchanged.

- ID: `ARTIFACT-CLEANUP.11` — **tracked bounded planning and checking**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0068`)
  Goal: AC0068 first safe slice: scripts/artifact_cleanup.py read-only cache
  planning/checking plus an owned plan output, tracked fixture probe and gate.
  Explicit bounded counts/bytes/depth/path/JSON/Git reads; one repository volume,
  descriptor traversal, no symlink or nested-Git inspection; complete tracked-file
  inventory from public Git with exact runtime-root match, no parent fallback.
  Snapshot file identities/digests and disjoint selected/retained populations;
  release-cache D1 must discriminate. Strict immutable plan decoding and source
  identity, pre/post-state checking, exclusive repository-relative plan output.
  No cache deletion API or command in this slice. CI uses on-volume owned fixtures
  only; normal/O positives/guard omissions/cold copied CLI. Register one focused
  artifact-cohort gate, toolbox and shared book/CLI teaching; derive live counts.
  Preserve all old producer/capture bytes and original task/history/caps; normal
  COMMIT before .12. Output target/artifact-cleanup-0068, no real cleanup event.
  Public task_source.py accepts direct numeric leaves only; initial .11.1/.11.2
  refused foreign leaf before judgment. Use direct .11/.12 without weakening it.
  Owned D2: volume-open-before.log rc=0 measured one unnecessary directory open
  for a declared simulated foreign-device scope, before identity refusal. WHERE:
  OwnedRoot.directory checks device only after os.open/fstat. Repair .11 now:
  reject before.st_dev before opening, retain after-open race/identity checks;
  add a discriminating copied-fixture control. No real foreign data was read.
  Stopped only this pending commit and its descendants before publication,
  terminal143; HEAD remains568234a. Reverify current leaf before normal COMMIT.
  Fixed:26 tests normal/O pass; all22 outcomes exact. Each device-order guard
  omission loses one assertion/0 errors. Positive fixtures perform no foreign
  directory open or public query; retain later race/device checks too.
  Same D2 at public Git: git-volume-before.log rc=0 measured one metadata
  query despite a known foreign-device .git marker. Add marker-device check
  before public Git queries; preserve later indirect metadata-path validation.
  Own the additional copied fixture and guard omission in this same leaf.
  Final source-bound real narrow plan/check:6 candidates/46717788B matched;
  all six file facts are exact from the earlier default-cohort observation.

- ID: `ARTIFACT-CLEANUP.12` — **retain and replay the historical cleanup instrument**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0069`)
  Goal: AC0069 from clean847be8c/brief0/host census OK. Retain the original5815B
  AC0067 helper byte-exact as passive input under scripts/; authenticate
  SHA0396e669f9b798f010dcbe67b5f3462497afbcff478d353c7d989b9b2bd307e9.
  Track a bounded descriptor reader and replay copies only in newly owned
  on-volume fixtures, mocking only public Git root/inventory reads. Reproduce
  successful debug cleanup and release-D1 deletion/failed post-check/no receipt.
  No real project cache deletion or new event. Normal/O pin/shape/locality
  refusals and cold copied CLI from valid parent cwd; focused gate and truthful
  book/help. Partition artifact toolbox rows without loss or raised ceilings.
  Preserve native3/producer37/capture, old events and complete source/history.
  Normal COMMIT before .13; output target/artifact-cleanup-0069.
  promotion: declined (repairs existing first-class-tools/claim policy).

- ID: `ARTIFACT-CLEANUP.13` — **bounded recoverable attempt journal**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0070`)
  Goal: AC0070 from clean e9b4532/brief0/actual host census OK. Establish a bounded
  one-shot intent/outcome journal before connecting any cache mutation. Bind the
  published immutable plan and current recorder/actor source identities; anchored
  same-volume/non-Git exclusive creation and per-append parent/file validation.
  Canonical closed framed records, bounded counts/bytes, durable intents before
  reported unlink returns, explicit terminal status, and no overwrite/reuse.
  Reader retains partial-prefix/pending-intent uncertainty, rejects corruption
  and reports recorded observations only; no current-state or actor attestation.
  Cover torn/failed writes, fsync/close failures, source/plan/path changes and
  both modes/cold CLI in owned on-volume fixtures. No cache unlink API or actual
  cleanup event in this slice. Sync focused gate/toolbox/shared book/live docs,
  preserve original source/history/caps, normal COMMIT before .15 core/.14 CLI.
  Output target/artifact-cleanup-0070.
  Owned durability finding: Apple fsync(2) documents drive-buffer loss/reordering
  after ordinary fsync on power failure. Normal file/directory fsync succeeds on
  owned fixtures; F_FULLFSYNC succeeds for write/read file descriptors too.
  Add ordered plan/journal/parent synchronization and Darwin F_FULLFSYNC, refuse
  unsupported/failed barriers. Do not claim hardware/power-failure attestation.
  Evidence fullsync.json; primary Apple manual linked in shared usage.
  Book capacity: move only the complete cleanup teaching fragment into the
  bounded artifact-toolbox part, rebase its two includes explicitly, and include
  that anchor from the book. Preserve whole text/examples; add journal teaching
  there through its shared CLI usage. No cap increase or unbounded neighbor.
  promotion: declined (implements existing durable-source/partial-outcome policy).

- ID: `ARTIFACT-CLEANUP.14` — **bind host census and publish operator workflow**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0080`)
  Goal: after .16 guarded core, bind explicit caller quiescence and a fresh bounded
  invocation of the public host-census workflow before cache mutation. Preserve
  UID, exemptions and observation limits; census remains outside the doctrine.
  Add supported delete/inspect CLI, truthful partial/error outcomes and recovery
  examples. Test failed/unavailable process/identity observations, interruption
  and cold copied runtime in owned fixtures; no real cleanup event needed.
  Sync help/book/toolbox/live docs, focused checks and normal COMMIT; close the
  priority1 durable-instrument activity, then return to full P4 policy/status.

  Result (`2026-10-20` UTC, `SEMULITH-AC-0080`): artifact_cleanup_operator.py is
  the single deleting command. `--delete` runs the public handoff census as a
  bounded child (same user, sanctioned exemptions and limits, 60 s, 1 MiB) and
  proceeds only on exit 0 with the `handoff: OK` verdict; exit 1 refuses, and
  exit 2, timeout, empty, oversized or verdict-less output refuse as unavailable.
  Then the guarded core runs and one JSON receipt names disposition, stage,
  counts, failure and journal; `--inspect` reports plan, selection and journal
  without a census. Recovery is documented: never reuse a work directory. The
  priority1 activity closes; every cleanup event from .24 on runs through it.

- ID: `ARTIFACT-CLEANUP.15` — **bounded per-file output-provenance records**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0071`)
  Goal: AC0071 from clean7f732ab/brief0/host census OK. Establish closed bounded
  per-file output-provenance records/reader first: successful public build,
  recorder/producer source pins, exact before/after facts, fixed output roots.
  Unknown or unchanged unowned input cannot gain authority from cache names.
  Fresh anchored current-source/file matching reports only recorded generation;
  no loaded-code attestation. Cover malformed/stale/forged-scope/alias/source
  refusals and normal/O omissions in owned copies. No mutation API or planner
  reclassification yet: .17 binds actual builds and selection; .16 core/.14 CLI
  follow. Preserve historical plans/journals, producer37/native3/capture/caps.
  Sync gate/toolbox/shared teaching/live records; normal COMMIT per slice.
  Output target/artifact-cleanup-0071; P1 stays open until .17 integration verified.
  Owned D3: root-mapping-before.log23 tests/1 failure/0 errors shows a renamed
  fixture root can borrow its old descriptor. WHERE load() compared only path
  spelling. Add pathname/device/inode guards before/after reads and return;
  restore fixture mapping before close. No real project path was renamed.
  QA D4: task-root-before.json finds lost old nodes after a leaf-local offset
  was reused for the document prefix. Restore the saved predecessor prefix and
  retain new leaf spans; verify old node/history inverses. Truncated work was
  never committed; no source history is lost.
  Owned D5: profile-binding-before.log25 tests/1 failure/0 errors accepts a
  release output for the fixed host cargo-test command. Restrict to debug and
  add a discriminating profile guard; cross-target outputs remain unclaimed.
  promotion: declined (implements existing output-only/input-preservation policy).
  Public-interface observation: cargo-contract.json (Cargo1.95.0) dry-run/dev
  lists both a cache-shaped toy and an input under target/debug/input-fixtures;
  all five fixture inputs remain byte-exact. Cargo metadata/root/profile scope
  cannot establish per-file generation. Require changed/new output observations
  from a bound successful build; unknown/unchanged unowned inputs stay retained.
  promotion: declined (implements existing output-only/input-preservation policy).
  Owned P1 input-ownership finding: input-candidate.log rc=0 shows a retained
  fixture under target/retained-fixture-inputs/debug/incremental selected solely
  by basename/path; no Cargo build-output provenance exists. candidate() checks
  name/prefix/incremental/link/tracked metadata, not regenerable ownership.
  Resolve before exposing cache mutation: bind declared published build-output
  roots/ownership and protect input/evidence/fixture namespaces; test omissions.
  Metadata-only planning/journal has deleted no such input; .15 owns the fix
  at highest priority for deletion readiness. No submodule implementation use.

- ID: `ARTIFACT-CLEANUP.16` — **anchored guarded deletion and journal integration**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0079`)
  Goal: after .17 bound output ownership, add whole-cohort/per-file SHA/identity/tracked
  and same-volume/non-Git parent revalidation immediately before each unlink.
  Connect durable intent/outcome records; retained/residue post-checks and known
  partial failure/uncertain window. Cover D1/staleness/aliases/parent changes,
  output errors and interruption in owned fixtures only. No supported operator
  mutation until .14 host binding; no real cleanup merely for testing. Normal COMMIT.
  Owned D14 (priority3, from AC0078): a stale verdict names no member; two real
  selections went stale on one growing run log inside the census scope and only
  an ad-hoc plan diff showed it. Make check_plan report the first differing member
  and count, with a control, before .16's unlink path relies on stale verdicts.

  Result (`2026-10-20` UTC, `SEMULITH-AC-0079`): artifact_cleanup_guarded.py is
  the only unlink path: its preflight re-decides the strict selection and must
  match the saved one; a version-2 journal binds the selection digest and the
  approved indices; each file is revalidated through its parent descriptor
  (identity, digest, single link, tracked state) immediately before unlink with
  the intent flushed first and absence required after; the after-state must
  equal the plan minus the approved files. D14 fixed: stale verdicts name the
  first differing member. Only --dry-run is public; the operator act is .14.

- ID: `ARTIFACT-CLEANUP.17` — **bind real build observations and plan selection**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0078`)
  Goal: use .15 records around bound public Cargo invocations; preserve exact
  existing output paths and protect unchanged unowned inputs. Bind actual
  source/root/command/return facts, bounded atomic merge/publication and current
  cohort selection; historical plans remain readable but grant no new mutation
  authority. Exercise actual owned builds, malformed/stale receipts, source and
  output changes, interruptions and cold CLI. Verify P1 fixed before .16 core.

  Result (`2026-10-20` UTC, `SEMULITH-AC-0078`): strict selection lands as
  artifact_cleanup_selection.py: re-census the plan, intersect its candidates
  with captured current authority, publish selection.json exclusively beside
  the plan. Owned D12 (a failed build records nothing but retires rows whose
  files rustc garbage-collected) and D13 (a ctime-only change from rustc
  hard-link seeding is not a changed output), both measured at b18971e in
  target/artifact-cleanup-0078 before the fix. P1 closed: a cache-named input
  is never approved. .16 binds plan, selection and journal before any unlink.

- ID: `ARTIFACT-CLEANUP.18`
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0072`)
  Goal: AC0072: recover template capacity; move guidance intact to a bounded guide,
  align six evidence labels/flat IDs. Verify docs/gates/books and normal COMMIT.
  Issue: template lacks REPRODUCE; reader rejects guide’s .2.1 (workflow-before.json).
  promotion: declined (repairs existing workflow/containment policy).

- ID: `ARTIFACT-CLEANUP.19`
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0073`)
  Goal: Retain completed ledger before .17; full predecessor/history/live graph.

- ID: `ARTIFACT-CLEANUP.20` — **bind public Cargo command and storage roots**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0074`)
  Goal: AC0074 from clean7804bc4. First safe .17 slice: give both existing
  C producers the exact public command required by .15: relative manifest,
  explicit unchanged target/build roots, offline host debug test/filter. Bind
  runtime root and validate source/input/output/store/temp ancestors before
  launch; isolate ambient Cargo/Rust build overrides. Bound both captured pipes
  and elapsed time, terminate/join the owned process group on interruption or
  failed observations. Keep producer result semantics and all existing outputs.
  Do not publish provenance or change current candidate selection yet; .21 owns
  before/after capture and atomic publication, then .17 selects strictly.
  Verify actual public builds, seeded unchanged cache-shaped inputs, both
  modes, omission controls and cold copied runtime with a real owned Cargo
  fixture. Shared book/toolbox/help/live/history synchronization and normal
  COMMIT; preserve old evidence/events/native3 and all fixed caps.
  Evidence: target/artifact-cleanup-0074; all project scratch on this volume.
  Policy review: fsmgen public package diff21f4d3d..HEAD is empty for README,
  doctrine and adoption guide; pgen claim source SHA9f99df25 still unchanged.
  promotion: declined (implements standing storage/explicit-command contracts).

- ID: `ARTIFACT-CLEANUP.21` — **observe and atomically publish bound build outputs**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0076`)
  Goal: after .20 command/runtime boundary, bind successful actual builds to
  exact anchored before/after file facts and recorder/producer identities.
  Serialize current-ledger merge/publication and preserve old ledger on build,
  source, observation or pre-publication failure. Bound records/bytes and test
  stale/alias/interruption/partial publication/cold runtime before .17 selection.
  Unchanged unowned inputs receive no authority; no cleanup mutation/event.

  Owned D11 (priority3, fixed by .22 documentation sync): COMMIT.md line85
  calls the full-suite book leg "both books". Reproduce with grep -n in
  COMMIT.md/Makefile: Makefile52-54 builds docs/book and every registered
  docs/models/*/book.toml; the current actual make book log has7 builds.
  Replace the stale cardinality with the stable project-and-unit-books
  contract. No suite or push policy changes; verify against the public target.

  Result (`2026-10-20` UTC, `SEMULITH-AC-0076`): `capture` surrounds each bound
  build with an anchored census of the producer's debug/incremental caches;
  only a new file or a changed digest becomes a v2 row carrying recorder,
  producer, runner and census pins, all rechecked at publication. Publication
  refuses a held lock, merges (same path replaced, this producer's absent rows
  retired, every other row kept as it was), writes a unique temporary, applies
  F_FULLFSYNC, renames it over the ledger and reads it back. A nonzero build,
  failed version query, changed source or write error publishes nothing and
  keeps the previous ledger exact; a partial temporary is retained as evidence.
  Both producers publish; `run` stays the bare boundary. Actual engine and
  guest runs published the first real v2 ledger. Evidence: target/artifact-cleanup-0076.

- ID: `ARTIFACT-CLEANUP.22` — **bind support sources without rewriting legacy records**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0075`)
  Goal: AC0075 after43f07ab normal hooks, exact17 committed files, brief0 and
  actual host census OK. The .20 command boundary adds two relevant sources:
  artifact_cargo.py and the artifact_cleanup.py census. Extend the closed
  record codec with a versioned, bounded support-source tuple before .21
  publication. Preserve v1 decode/re-encode bytes and historical read-only
  matching; strict captured-observation matching must reject unbound v1 rows
  and require both current support identities for v2. Unknown/duplicate/malformed
  support names and stale support code must refuse authority. No actual capture,
  publication, candidate reclassification or cache deletion in this leaf.
  Cover normal/O, old controls plus targeted omission controls, and cold copied
  readers; sync shared book/help/toolbox and normal COMMIT. Keep all prior
  task/history/evidence bytes and fixed caps. Resolve the already owned D11
  book wording in this leaf's documentation sync; make book's target is authority.
  Evidence: target/artifact-cleanup-0075. Then .21 capture/publication, .17 strict
  selection, .16 core and .14 host workflow; cleanup input-ownership P1 stays open.
  promotion: declined (implements existing source-identity/backward-read contracts).

  Handoff instruction (`2026-10-20`): the director requested the next
  handoff-ready checkpoint. Finish .22's existing normal commit workflow,
  clear the brief and verify clean Git/no jobs, then stop. .21 stays unstarted;
  MEMORY.md records the stopped PNT state and selected resume action.
  PNT resumed `2026-10-20` on the director's instruction; .21 followed.

- ID: `ARTIFACT-CLEANUP.23` — **retire the next completed-checklist suffix**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0077`)
  Goal: own the live-narrative rollover before ordinary growth stops at 90% of
  the 16,384 B health target (the reader warns at 75%): seal the completed
  .19–.22 checklists and their log rows into a second finite ledger terminal
  under the .19 descriptor contract, keep the whole graph live and verify both
  publishing views. Becomes the frontier when the warning fires or when .17,
  .16 or .14 need the capacity; it adds no cleanup authority.

- ID: `ARTIFACT-CLEANUP.24` — **the first recurring cleanup through the supported act**
  Status: `done` (`2026-10-20` UTC, `SEMULITH-AC-0081`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is more than 24 h old (after
  2026-10-20T23:07Z), run the four acts in one fresh work directory under
  target/artifact-cleanup with the run log inside it: plan, strict select,
  `--delete` (fresh host census, guarded core, receipt), `--inspect`. Only
  approved captured outputs may go; unrecorded candidates, inputs and logs stay
  byte-exact. Overwrite the one-entry record with the receipt's counts, keep the
  work directory as evidence, sync tree/index/MEM/DEV/CH and normal COMMIT.

  Result (`2026-10-20T22:11Z`, `SEMULITH-AC-0081`): run at 23 h under the
  "roughly 24 h" cadence, after cfca1c2 with a clean tree and `handoff: OK`,
  in target/artifact-cleanup/AC0081 with run.log inside it. Plan: 19 candidates
  (78,250,756 B), 18,724 retained files (153,136,400 B). Strict selection: 6
  approved (15,766,463 B, the latest captured engine/guest/core sessions), 13
  unrecorded (the .13 smoke-input fixture and sessions left by failed mutation
  builds). The act's fresh census returned `handoff: OK`; the guarded core
  removed exactly the 6, residue 0, journal `recorded-complete` at `verified`;
  `--inspect` confirms plan, selection and journal with current pins. The
  one-entry record is overwritten. No unrecorded candidate, input or log moved.

- ID: `ARTIFACT-CLEANUP.25` — **the next recurring cleanup**
  Status: `done` (`2026-10-22` UTC, `SEMULITH-AC-0082`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-21T22:11Z), repeat the four acts in a fresh work directory with the
  log inside it; overwrite the record from the receipt; sync and normal COMMIT.

  Result (`2026-10-22T08:12Z`, `SEMULITH-AC-0082`): run at 34 h — the slot
  fell inside a 46-minute gate run and the a42as unit the director had just
  picked — after 39e7016 with a clean tree and `handoff: OK`, in
  target/artifact-cleanup/AC0082 with run.log inside it (08:07:38Z to
  08:12:32Z). Plan: 73 candidates (296,851,352 B), 18,995 retained files
  (153,566,281 B). Strict selection: 6 approved (15,766,472 B, the latest
  captured engine/guest/core sessions), 67 unrecorded (281,084,880 B: the
  sessions the pre-commit gate's mutation builds leave behind, which capture
  never records). The act's fresh census returned `handoff: OK`; the guarded
  core removed exactly the 6, residue 0, journal `recorded-complete` at
  `verified`; `--inspect` confirms plan, selection and journal with current
  pins. The one-entry record is overwritten. Finding: the unrecorded population
  grew from 13 sessions (62,484,293 B) to 67 (281,084,880 B) in 34 h — three
  commits through the gate, each running the mutation builds — so the gate now
  leaves about 90 MB of never-captured incremental caches per commit behind;
  an Open Question below. promotion: declined (routine recurrence; the .24 entry
  carries the procedure and the finding is recorded here).

- ID: `ARTIFACT-CLEANUP.26` — **the next recurring cleanup**
  Status: `done` (`2026-10-23` UTC, `SEMULITH-AC-0083`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-23T08:12Z), repeat the four acts in a fresh work directory with the
  log inside it; overwrite the record from the receipt; sync and normal COMMIT.

  Result (`2026-10-23T10:15Z`, `SEMULITH-AC-0083`): run at 26 h, after 6336c62
  with a clean tree and `handoff: OK`, in target/artifact-cleanup/AC0083 with
  run.log inside it (10:10:09Z to 10:15:09Z). The first launch wrote nothing:
  the run script appends its log inside the work directory before the plan act
  creates it, so the directory is made first (mode 700, as the tool's own
  creation; the plan act accepts an existing directory). Plan: 73 candidates
  (296,851,336 B), 19,342 retained files (153,838,837 B). Strict selection: 6
  approved (15,766,468 B, the latest captured engine/guest/core sessions), 67
  unrecorded (281,084,868 B). The act's fresh census returned `handoff: OK`;
  the guarded core removed exactly the 6, residue 0, journal
  `recorded-complete` at `verified`; `--inspect` confirms plan, selection and
  journal. The one-entry record is overwritten. Finding: the unrecorded
  population held at 67 sessions (281,084,868 B, 12 B less) across 26 h and
  nine gated commits plus five refused gate runs, so the mutation builds reuse
  a fixed set of sessions rather than adding about 90 MB per commit as .25
  feared; the Open Question below is updated. promotion: declined (routine
  recurrence; the .24 entry carries the procedure).

- ID: `ARTIFACT-CLEANUP.27` — **the next recurring cleanup**
  Status: `done` (`2026-10-26` UTC, `SEMULITH-AC-0084`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-24T10:15Z), create the fresh work directory, repeat the four acts
  with the log inside it; overwrite the record from the receipt; sync and
  normal COMMIT.

  Result (`2026-10-26T08:50Z`, `SEMULITH-AC-0084`): run at 70 h (the session
  was away for the weekend), after ddb4d25b with a clean tree and `handoff:
  OK`, in target/artifact-cleanup/AC0084 (made first, mode 700) with run.log
  inside it (08:45:03Z to 08:50:21Z). Plan: 253 candidates (786,490,888 B),
  20,071 retained files (154,698,634 B). Strict selection: 6 approved
  (15,766,335 B, the latest captured engine/guest/core sessions), 247
  unrecorded (770,724,553 B). The act's fresh census returned `handoff: OK`;
  the guarded core removed exactly the 6, residue 0, journal
  `recorded-complete` at `verified`; `--inspect` confirms plan, selection and
  journal. The one-entry record is overwritten. Finding (the open question's
  trigger has fired): the unrecorded population grew from 67 files
  (281,084,868 B) to 247 files (770,724,553 B) across 18 gated commits. A
  census of the plan against AC0083's (target/artifact-cleanup/AC0084,
  census in the leaf's reply of 2026-10-26): 252 files added, 72 gone; 83
  incremental sessions, every one in a crate-hash directory that holds no
  live session — so a successful build of the same crate configuration, which
  would garbage-collect them, never follows; 198 files under target/debug, 36
  under the wasm32 target, 18 under target/p4-system-12; by crate dsp56300 54,
  core 42, verify 36, the CLI 30, xtask 30, the four rv64gc binaries 12 each;
  by hour, 10-23 21h to 10-24 07h UTC, the window of the XTASK slices' gated
  commits and their before/after measurements (which build the workspace with
  altered sources or flags, each a configuration no later build repeats). Not
  deleted here: strict selection leaves what the ledger does not record, by
  the scope decision. The deferral is over; the options are listed in the Open
  Question for the director. promotion: declined (routine recurrence; the .24
  entry carries the procedure).

- ID: `ARTIFACT-CLEANUP.28` — **the next recurring cleanup**
  Status: `done` (`2026-10-27` UTC, `SEMULITH-AC-0085`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-27T08:50Z), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0084.

  Result (`2026-10-27T09:33Z`, `SEMULITH-AC-0085`): run at 25 h, after f67eaa43 with a clean tree and
  `handoff: OK` (deferred past the rv64gc portability legs, which built under target/
  until 09:59 local), in target/artifact-cleanup/AC0085 (made first, mode 700) with run.log
  inside it (2026-10-27T09:28Z to 2026-10-27T09:33Z). Plan: 349 candidates (1,135,162,995 B), 21,991 retained files
  (266,514,643 B). Strict selection: 6 approved (15,766,334 B), 343 unrecorded (1,119,396,661 B).
  The act's fresh census returned `handoff: OK`; the guarded core removed exactly the
  6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and
  journal. The one-entry record is overwritten. Re-census against AC0084: the unrecorded
  population moved from 247 files (770,724,553 B) to 343 (1,119,396,661 B); the ruling on
  `.29` stands open, so nothing outside the recorded classes is touched. promotion:
  declined (routine recurrence; the .24 entry carries the procedure).
  Finding (§9, carded `a-name-one-tool-writes-is-a-path-another-tool-refuses.md`): the plan act refused twice
  (`unsafe relative path`; 73 s and 86 s walks) on 4460 names under target/xtask/xt0017 carrying U+001F/U+001E —
  the XTASK.8 slice-c prefetch records (rest/rec12 and rest/rec24, 2228 files each) and 4 control-shadow files.
  My first census grouped the offenders by a three-component prefix and acted on its one example (4 files removed,
  second refusal); the second listed the population per directory. Both populations were archived whole to
  target/xtask/xt0017/{shadow-record,rest}.tar (4 and 4,459 entries, counted against the files before anything
  was removed) and removed; the census then found 0 such names and the acts ran. Open design item for this
  tree: a refusal that names the path, or quarantines an unrepresentable entry and plans the rest.

- ID: `ARTIFACT-CLEANUP.29` — **the recorded class "orphan incremental session"**
  Status: `done` (`2026-11-05` UTC, `SEMULITH-AC-0093`; class C, ruling 4 of 2026-10-28)
  Goal: execute ruling 2 of `decision_orphan-incremental-sessions.md` — strict selection gains the
  class, approved as a group and recorded beside `approved`/`unrecorded` as `orphan`; the guarded core
  and the operator carry it; probe arms fired RED; then a cleanup act removes the backlog. Design:
  target/artifact-cleanup/AC29/design.md.
  Finding before implementation (`2026-10-26`, measured on the live tree, `SEMULITH-XTASK-0013`): the
  class as recorded has no structural discriminator. A census of the four cargo roots (target/debug, the
  wasm32 target, the two PRODUCERS roots) finds 106 crate-hash directories, every one holding only
  session directories and one zero-byte `.lock` per session; the directories built 2 h earlier and the
  400–700 h-old ones have the same shape (two finished sessions, two locks), because rustc keeps the
  previous and the current session and collects only within a directory. Definition (2), "every regular
  file under D is a plan candidate", therefore holds for the live directories too: the class approves the
  current configuration's caches, and a daily cleanup is followed by one full rebuild. The plan's
  `.bin`-only scope covers 64 % of the bytes under those roots (`.bin` 786,755,579 B in 252 files; `.o`
  381,613,191 B in 10,471 files; `.rmeta` 60,305,342 B in 66; total 1,228,674,112 B): removing an orphan
  session's `.bin` files leaves its work products and directory skeleton forever, and rustc starts fresh
  silently on a missing dep-graph. Options for the ruling: (A) implement the class as recorded — ~787 MB
  now, the live caches daily, ~442 MB of skeletons kept forever, the smallest change; (B) widen the class
  to whole sessions (every regular file under an orphan session directory, then the emptied directories)
  — the full 1.23 GB and every future orphan, a widening of the directive's enumerated scope to record;
  (C) B restricted to directories with no session younger than the last recorded cleanup act — keeps the
  live caches between daily cleanups, an age rule anchored to the record. The workflow holds ruling 2
  under the delegation; the scope widening in B and C is new, so it is raised, not taken.

  Result (`2026-11-05T10:24Z`, `SEMULITH-AC-0093`; on clean d8cb9a11): class C, granted by ruling 4 of 2026-10-28, carried out. `scripts/artifact_cleanup_orphans.py` is its own act and not a branch of strict selection, as the 2026-10-26 decision had said it would be: the strict tools record cache-named files only, and every past act's journal authenticates that shape, so widening them would have touched four tools and their history to hold a class with a different rule. A crate-hash directory directly under a cargo `incremental` directory in `target/` is an orphan when it has cargo's shape, nothing in it, directories included, changed since the last recorded act, and everything is a regular file or directory on the repository's device, untracked. The whole directory goes, `.o`, `.rmeta`, locks and directories too: the 442 MB the `.bin`-only option would have stranded. Rule 2 is the class's safety: a configuration the gates still build keeps its caches. `--delete` needs a fresh green host census and re-decides each directory immediately before it goes, keeping and naming any that moved. **Controls:** `scripts/probe_artifact_cleanup_orphans.py`, 12 tests, seven guard omissions each RED by exactly one test, in both modes, in ARTIFACT-COHORT (`168 pass / 0 fail`). **The act on the real tree** (target/artifact-cleanup/AC29-act): plan 114 directories, 10,925 files, 1,049,630,763 B, under seven cargo roots; **removed 114, 1,049,630,763 B, residue 0, kept none**; 21 younger directories kept their 1.0 GB; `cargo build -p xtask` afterwards recompiled nothing. **The census did its job on me first:** the first `--delete`, piped through `tee` into the work directory, refused with "1 project-owned process STILL RUNNING", because `tee` held a repository file; nothing was removed, and the docstring now says to redirect instead. `.37` runs this act before its four. promotion: declined (the operator's own rule; the docstring carries it).

- ID: `ARTIFACT-CLEANUP.30` — **the next recurring cleanup**
  Status: `done` (`2026-10-28` UTC, `SEMULITH-AC-0086`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-28T09:33Z), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0085.

  Result (`2026-10-28T09:49Z`, `SEMULITH-AC-0086`): run at 24 h, after 3c0137c9 with a clean tree and
  `handoff: OK` (no build and no commit gate running), in target/artifact-cleanup/AC0086
  (made first, mode 700) with run.log inside it (2026-10-28T09:42Z to 2026-10-28T09:49Z). Plan: 790 candidates
  (3,710,391,883 B), 23,413 retained files (289,834,502 B). Strict selection: 6 approved
  (15,766,337 B), 784 unrecorded (3,694,625,546 B). The act's fresh census returned
  `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal
  `complete`/`verified`; `--inspect` confirms plan, selection and journal. The one-entry record is
  overwritten. Re-census against AC0085: the unrecorded population moved from 343 files
  (1,119,396,661 B) to 784 (3,694,625,546 B); the ruling on `.29` stands open, so nothing
  outside the recorded classes is touched. promotion: declined (routine recurrence; the
  .24 entry carries the procedure).
  Finding — ROUTING EVIDENCE first (target/artifact-cleanup/AC0086-census.txt): 534 of the 784
  are new since AC0085 and 93 are gone; 450 of them (2,295,034,299 B, 414 new) sit in 40 draft-crate
  target directories under target/xtask/*/draft-target (3,602,726,912 B whole, each a cargo target
  with `CACHEDIR.TAG`) — the XTASK.6 slices' disposable builds, which rule 1 of
  `decision_orphan-incremental-sessions.md` says the unit removes and those units did not; the other
  334 (1,399,591,247 B) are the shared target's own orphan sessions the `.29` ruling covers. Removing
  the 40 is the XTASK units' own obligation (leaf `XTASK.9`), not this act's: the act stays inside
  its recorded classes.

- ID: `ARTIFACT-CLEANUP.31` — **the next recurring cleanup**
  Status: `done` (`2026-10-29` UTC, `SEMULITH-AC-0089`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-29T09:49Z), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0086.

  Result (`2026-10-29T11:07Z`, `SEMULITH-AC-0089`): run at 25 h, after 538de165 with a clean tree and
  `handoff: OK` (no build and no commit gate of this repository running), in
  target/artifact-cleanup/AC0089 (made first, mode 700)
  with run.log inside it (2026-10-29T10:55Z to 2026-10-29T11:07Z). Plan: 334 candidates (1,384,235,876 B), 25,066 retained
  files (268,945,232 B). Strict selection: 6 approved (15,766,338 B), 328 unrecorded
  (1,368,469,538 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly
  the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and
  journal. The one-entry record is overwritten. Re-census against AC0086: the unrecorded population
  moved from 784 files (3,694,625,546 B) to 328 (1,368,469,538 B) — the 450 in the XTASK draft crates'
  target directories are gone (`XTASK.9` removed its own scratch, a8d4d526), and what remains is the
  shared target's orphan incremental sessions (334 at AC0086, 1,399,591,247 B), the class ruling 4
  of 2026-10-28 granted to `.29` (class C, record-anchored), whose implementation is pending; the act
  stays inside its recorded classes. promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.32` — **the cohort's Cargo controls hold on the hosted Linux runner**
  Status: `done` (`2026-10-28` UTC, `SEMULITH-AC-0087`; on clean bf4fc468; evidence target/artifact-cleanup/AC0087)
  Goal: the hosted doctrines run of the granted push (b917d1ba, run 40713852259, the first since 2026-10-08) refused
  `ARTIFACT-COHORT --self-test: 146 pass / 4 fail`; the gate must hold on Linux as here.
  Result: two causes. `stop-zombie` (XTASK.8's own control, measured on macOS only): Linux signals a zombie leader's
  group and returns 0, so dropping the EPERM tolerance went undetected there (both RED arms rc=0); the test now also
  injects the EPERM macOS returns, so the tolerance is exercised on every host. The cold-copy build found no incremental
  output (both GREEN arms) under the runner's rustc 1.99.1 — not the compiler: the probe passes under 1.99.1 here. The
  wrapper stripped every `CARGO_*` variable but never bound incremental compilation, so a cargo config above the checkout
  can switch it off; simulated (an outer `build.incremental = false`), the old wrapper fails with the hosted assertion
  verbatim and the new one passes. `environment()` binds `CARGO_INCREMENTAL=1`, a twelfth RED seam
  (`incremental-binding`) holds it, and the assertion lists what the build root holds, so a different hosted cause names
  itself. Hosted confirmation waits for the next push. Noted: `rust-toolchain.toml` floats on `stable` — the runner had
  1.99.1, this host 1.95.0.

- ID: `ARTIFACT-CLEANUP.33` — **the other trees' stale nested build targets removed (ruling 4, part 2, corrected)**
  Status: `done` (`2026-10-28` UTC, `SEMULITH-AC-0088`; on clean 17d25849; evidence target/artifact-cleanup/AC0088)
  Goal: ruling 4's second part — the nested cargo targets older units left under `target/` removed once, each validated.
  Result: the census behind the ruling was wrong. Of the 18 roots (24,135,434,240 B) listed after AC0086, three are live:
  `target/p4-system-12/c-engine-build` and `c-guest-image-build` are the cargo cohort's producer roots
  (`artifact_output_provenance.PRODUCERS`, 22.6 GB, managed by the recurring act) and `target/refs/dsp56300-build` is
  `scripts/run_dsp56300_smoke.py`'s build directory; they stay. The 15 stale ones — `target/linkedspec`, `target/miri` (the
  portability instrument moved to `target/portability/miri-target`; its one mention is that comment), `target/miri.stale-*`,
  and old P4-SYSTEM.7, .11 and .13 probe targets — each a cargo target (`CACHEDIR.TAG`) with no tooling reference
  (`git grep -l` over scripts, xtask, Makefile, .cargo, .github, crates), were removed: 968,441,856 B (removed.tsv); the
  three live roots untouched. Ruling 4's record and `XTASK.9`'s leaf are corrected.

- ID: `ARTIFACT-CLEANUP.34` — **the next recurring cleanup**
  Status: `done` (`2026-11-02` UTC, `SEMULITH-AC-0090`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-10-30T11:07Z), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0089.

  Result (`2026-11-02T06:58Z`, `SEMULITH-AC-0090`): run at 92 h, after 7f1b8059 with a clean tree. The handoff census
  first refused twice on a user disk monitor's read-only scans of the checkout (`du -kxd3`, then `find … -size +50M`,
  both children of DiskWatch.app, PID 30194, up 2 d 15 h — not project work, so not killed); the act started at the
  first `handoff: OK`, in target/artifact-cleanup/AC0090 (made first, mode 700) with run.log inside it (2026-11-02T06:50Z to
  2026-11-02T06:58Z). Plan: 334 candidates (1,384,309,862 B), 25,175 retained files (269,002,853 B). Strict selection: 6 approved
  (15,766,338 B), 328 unrecorded (1,368,543,524 B). The act's fresh census returned `handoff: OK`; the guarded core
  removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0089 (AC0090/recensus.json): of AC0089's 328 unrecorded,
  292 remain and 36 are gone; 36 are new (277,386,821 B). The population is stable: 36 were replaced one-for-one by the rebuilds of the gated commits since (18 under target/debug, 6 under each producer root, 6 under the wasm32 target), the byte total moved by 73,986 B, and every file still sits under the eight cargo incremental roots AC0089 found — the shared target's orphan sessions that `.29`'s ruled class C will remove. The act stays inside its recorded classes.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.35` — **the next recurring cleanup**
  Status: `done` (`2026-11-03` UTC, `SEMULITH-AC-0091`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-03T06:58Z), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0090.

  Result (`2026-11-03T21:49Z`, `SEMULITH-AC-0091`): run at 39 h, after 5812e75a with a clean tree and `handoff: OK` (no build and no commit gate of this
  repository running), in target/artifact-cleanup/AC0091 (made first, mode 700) with run.log inside it (2026-11-03T21:41Z to
  2026-11-03T21:49Z). Plan: 334 candidates (1,384,551,958 B), 25,436 retained files (269,178,042 B). Strict selection: 6 approved
  (15,766,335 B), 328 unrecorded (1,368,785,623 B). The act's fresh census returned `handoff: OK`; the guarded core
  removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0090 (AC0091/recensus.json): of AC0090's 328 unrecorded,
  289 remain and 39 are gone; 39 are new (300,943,344 B). The population is stable: 39 were replaced one-for-one by the rebuilds of the gated commits since (21 under target/debug, 6 under each producer root, 6 under the wasm32 target), the byte total moved by 242,099 B, and every file still sits under the eight cargo incremental roots AC0089 found — the shared target's orphan sessions that `.29`'s ruled class C will remove. The act stays inside its recorded classes.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.36` — **the next recurring cleanup**
  Status: `done` (`2026-11-05` UTC, `SEMULITH-AC-0092`)
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-04T21:49Z), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0091.

  Result (`2026-11-05T00:16Z`, `SEMULITH-AC-0092`): run at 26 h, after 86a35987 with a clean tree and `handoff: OK` (no build and no commit gate of this
  repository running), in target/artifact-cleanup/AC0092 (made first, mode 700) with run.log inside it (2026-11-05T00:08Z to
  2026-11-05T00:16Z). Plan: 334 candidates (1,387,437,593 B), 26,002 retained files (271,389,159 B). Strict selection: 6 approved
  (15,766,335 B), 328 unrecorded (1,371,671,258 B). The act's fresh census returned `handoff: OK`; the guarded core
  removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0091 (AC0092/recensus.json): of AC0091's 328 unrecorded,
  208 remain and 120 are gone; 120 are new (745,798,386 B). The population is stable: 120 were replaced one-for-one by the rebuilds of the gated commits since (90 under target/debug, 6 under each producer root, 18 under the wasm32 target), the byte total moved by 2,885,635 B, and every file still sits under the eight cargo incremental roots AC0089 found — the shared target's orphan sessions that `.29`'s ruled class C will remove. The act stays inside its recorded classes.
  Also removed (§15, §12), outside the plan: a stray `Volumes/SSD/…` tree in the repository root, 42 empty directories and 0 files or links, 0 tracked (AC0092/stray-volumes.txt), left on 2026-10-27 by XTASK.6 slice 6p's scratch `red.sh`, whose first run doubled the fixture path (`$PWD/$F` with an absolute `F`; target/xtask/xt0024/NOTES.md) so its draft binary made its scratch root inside the repository. `find -depth -type d -empty -delete` can only remove empty directories; residue none. No tracked tool produces it: `git grep XT_DRAFT_ROOT -- xtask` finds nothing, and `xtask/src/harness.rs` `scratch` joins under the repository root it is given.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.37` — **the next recurring cleanup**
  Status: `done` (`2026-11-06` UTC, `SEMULITH-AC-0094`)
  Since `.29` it runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-05T10:24Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0092.

  Result (`2026-11-06T10:47Z`, `SEMULITH-AC-0094`): run at 24 h, after 05d78b8c with a clean tree and `handoff: OK`, in target/artifact-cleanup/AC0094 (made first, mode 700) with run.log inside it (2026-11-06T10:38Z to 2026-11-06T10:47Z). The orphan act first: 0 orphan directories, 0 removed, residue 0. Plan: 133 candidates (840,099,708 B), 27,020 retained files (271,964,437 B). Strict selection: 6 approved (15,766,340 B), 127 unrecorded (824,333,368 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0092 (AC0094/recensus.json): of AC0092's 328 unrecorded, 1 remains and 327 are gone, class C having removed the orphan directories at AC0093; 126 are new (824,333,343 B), the rebuilds of the gated commits since. The act stays inside its recorded classes.
  **A defect found, and its owner.** The first plan refused, `unsafe relative path`, and removed nothing (AC0094-refused/run.log): `target/doctrine-selftest/prefetch.14560-…`, 1,843 files, left by a gate that died on 2026-11-05, names its files with U+001F and U+001E, and the census rightly refuses control characters. So any gate killed at the wrong moment can block every later cleanup. **Removed, outside the plan (§15):** that directory and three other self-test scratch directories of dead processes, 1,880 files, 5,772,459 B, none tracked, each process checked gone and `handoff: OK` first (AC0094-refused/stale-selftest-dirs.txt). The fix is `XTASK.8`'s to own, since its prefetch writes those names: printable record keys, next.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.38` — **the owned rollover of the live ledger**
  Status: `done` (`2026-11-13` UTC, `SEMULITH-AC-0098`)
  Goal: the live ledger reads 14,616 B against the 14,745 B its rollover percentage allows (`scripts/artifact_task_history.py`), so the next leaf with an acceptance checklist refuses: `.29`'s was cut to fit. Publish a third generation (`scripts/artifact_task_history_preservation.py`), as `.19` and `.23` did, before that leaf.
  Found: 2026-11-05, `CLEANUP-TASK-PRESERVATION: REFUSED — cleanup live narrative requires owned rollover before ordinary growth`, at `.29`'s first draft.

- ID: `ARTIFACT-CLEANUP.39` — **the next recurring cleanup**
  Status: `done` (`2026-11-07` UTC, `SEMULITH-AC-0095`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-06T10:47Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0094.

  Result (`2026-11-07T11:06Z`, `SEMULITH-AC-0095`): run at 24 h, after 605b49cd with a clean tree and `handoff: OK`, in target/artifact-cleanup/AC0095 (made first, mode 700) with run.log inside it (2026-11-07T10:55Z to 2026-11-07T11:06Z). The orphan act first: 1 orphan directory, 332 files, 62,595,188 B, of the `xtask` crate; removed, residue 0. Plan: 169 candidates (850,863,110 B), 27,745 retained files (272,360,459 B). Strict selection: 6 approved (15,766,339 B), 163 unrecorded (835,096,771 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0094 (AC0095/recensus.json): of AC0094's 127 unrecorded, 1 remains and 126 are gone; 162 are new (835,096,746 B), the rebuilds of the gated commits since, under the same four roots. The act stays inside its recorded classes.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.40` — **the next recurring cleanup**
  Status: `done` (`2026-11-09` UTC, `SEMULITH-AC-0096`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-07T11:06Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0095.

  Result (`2026-11-09T23:59Z`, `SEMULITH-AC-0096`): run at 61 h, no unit having landed between the push of 2026-11-07 and this one, after 12347bc5 with a clean tree and `handoff: OK`, in target/artifact-cleanup/AC0096 (made first, mode 700) with run.log inside it (2026-11-09T23:52Z to 2026-11-09T23:59Z). The orphan act first: 17 orphan directories, 1,867 files, 576,723,648 B, 12 under `target/debug`, 2 under the wasm32 target and 3 in a rehearsal clone's own target; removed, residue 0. Plan: 139 candidates (757,215,770 B), 28,166 retained files (279,487,590 B). Strict selection: 6 approved (15,766,339 B), 133 unrecorded (741,449,431 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0095 (AC0096/recensus.json): of AC0095's 163 unrecorded, 22 remain and 141 are gone; 111 are new (665,468,657 B). Three roots are new, 48 files (257,935,345 B): `target/x86_64-apple-darwin/debug` and the two Miri targets under `target/portability/miri-target`, written on 2026-11-07 between 16:58Z and 19:04Z by `P4-SYSTEM.18` slice a's Rosetta and Miri legs. They are live sessions of builds that every portability measurement repeats, the same kind as the rest, so the act stays inside its recorded classes.
  **A defect found, and fixed (§15).** 21 scratch clone repositories of 13 landed units sat beside their outputs, 524,516 KiB by `du -sk`: 11 under `target/p4-system-14` (9 rehearsal clones named `tree`, and a43e-c1's two), `xt0084`'s before and after trees, and 8 `red/` fixtures of `xt0018` and `xt0019`. `XTASK.9`'s rule removes a unit's clones when it lands, but its sweep looked only inside `red-*`. **Removed, outside the plan:** exactly the 21, each validated again first (under `target/`, no symlink, its own `.git`, named by no tracked file), after a fresh `handoff: OK`; residue 0, and every output beside them kept (AC0096/stale-clones.tsv, stale-clones-removed.json). The three reference sources under `target/refs` stay. So does `target/tmp/xt0013-fixture/z`, whose broken `.git` resolves to this repository. **The sweep** now removes any directory one or two levels down that is its own repository. On a scratch layout of four such directories the old sweep removed 2 and the new one 4, and both kept a broken `.git`, a symlink and every file (AC0096/sweep-control.log). The sweep and the commit chain are untracked files under `target/`, so this fix exists on this disk only; `XTASK.15` tracks them.
  promotion: declined (the structural fix is `XTASK.15`'s).

- ID: `ARTIFACT-CLEANUP.41` — **the next recurring cleanup**
  Status: `done` (`2026-11-13` UTC, `SEMULITH-AC-0097`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-09T23:59Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0096, and census the scratch repositories under `target/` beside it.

  Result (`2026-11-13T20:58Z`, `SEMULITH-AC-0097`): run at 93 h, no unit having landed since 2026-11-10T12:48Z, after 8bd0c8df with a clean tree and `handoff: OK`, in target/artifact-cleanup/AC0097 (made first, mode 700) with run.log inside it (2026-11-13T20:51Z to 2026-11-13T20:58Z). The orphan act first: 21 orphan directories, 2,928 files, 496,149,522 B, 11 under the Rosetta target `target/x86_64-apple-darwin/debug`, 8 under `target/debug` and one under each Miri target; removed, residue 0. Plan: 67 candidates (500,583,833 B), 28,523 retained files (280,904,384 B). Strict selection: 6 approved (15,766,338 B), 61 unrecorded (484,817,495 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0096 (AC0097/recensus.json): of AC0096's 133 unrecorded, 10 remain and 123 are gone; 51 are new (412,272,873 B), under the same eight roots and no other, so the act stays inside its recorded classes.
  Scratch repositories under `target/` (AC0097/scratch-repos.tsv, `scratch_repos_census.py`): 4, 230,080 KiB, every one a known keeper: the three reference sources under `target/refs`, clean, and `target/tmp/xt0013-fixture/z`, whose broken `.git` resolves to this repository. None is a landed unit's clone, so `XTASK.15`'s sweep holds. The census's first pass ran a plain `git status` in each reference clone, which rewrote only its `.git/index` stat cache (the worktrees unchanged, `dirty` 0); the census now passes `--no-optional-locks`, and its second pass left all three untouched.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.42` — **the next recurring cleanup**
  Status: `done` (`2026-11-15` UTC, `SEMULITH-AC-0100`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-13T20:58Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0097, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-11-15T00:45Z`, `SEMULITH-AC-0100`): run at 28 h, after `becb13cc` with a clean tree and `handoff: OK`, while the hosted runs of the push `SEMULITH-PUSH-0008` were in progress (they run on the service, not here), in target/artifact-cleanup/AC0100 (made first, mode 700) with run.log inside it (2026-11-15T00:38:13Z to 00:45:21Z). The orphan act first: 3 orphan directories, 357 files, 162,741,311 B; removed, residue 0. Plan: 394 candidates (1,384,766,531 B), 29,358 retained files (282,908,989 B). Strict selection: 6 approved (15,781,931 B), 388 unrecorded (1,368,984,600 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0097 (AC0100/recensus.py, recensus.json): of AC0097's 61 unrecorded, 1 remains and 60 are gone; 387 are new (1,368,984,575 B), 333 of them under `target/debug` (1,086,370,486 B). Measured, not assumed: those 333 files are 111 incremental sessions in 67 crate-hash directories of 10 crates, every session dated 2026-11-14, the day `XTASK.19` rebuilt the DSP crate and five CLI test crates in several configurations and `make ci` ran twice. Ordinary sessions of the recorded classes, under the same roots as before, plus one root not seen before: `target/xtask/xt0097-draft/crate/target/debug` (12 files), the build of a throwaway crate this session used to try the `TOOLCHAIN-PIN` module outside the workspace. That crate is this session's own scratch, so it was removed (20,568 KiB) after `cargo xtask sweep-scratch` left it: the sweep takes build directories directly under an evidence directory, and this one sat a level deeper.
  Scratch repositories under `target/` (AC0100/scratch-repos.tsv): the first pass found 34, of which 30 were `git init` fixtures of `LIVE-CONTAINMENT.6`'s controls (`target/live-containment/lc0057/run-*/fixtures/`), this session's own scratch that the commit chain's sweep does not take, because it removes clones and these are not. Each fixture's verdict stays beside it as a `.out` file, so the 30 repositories were removed; the second pass found the 4 known keepers: the three reference sources under `target/refs`, clean, and `target/tmp/xt0013-fixture/z`.
  promotion: declined (routine recurrence; the two scratch leftovers were this session's own, and a unit's fixtures are its own to remove).

- ID: `ARTIFACT-CLEANUP.43` — **the cleanup tools' usage text, which the book shows, says what is true today**
  Status: `done` (`2026-11-13` UTC, `SEMULITH-AC-0099`; found `2026-11-13` by `.41`, `SEMULITH-AC-0097`)
  Goal: `docs/book/src/working/task-trees.md` includes the workflow anchor of `docs/toolbox/artifacts.md`, which includes the usage blocks of `scripts/artifact_cleanup.py`, `scripts/artifact_cleanup_journal.py`, `scripts/artifact_output_provenance.py` and `scripts/artifact_cargo.py`. All four say that work `.14`, `.16` and `.17` finished on 2026-10-20 is still pending. Two copy self-test counts the driver no longer holds (the planner 26 for 27, the journal 26 for 29, a gate total of 100), and numbers lost their space where the blocks were first written (`adds26`, `fits16MiB`, 7f732abe). The toolbox page has the same drift: its cohort row reads 146 outcomes where the driver measures 168 and leaves out the orphan act, its Cargo row reads 23 tests and ten omissions for 24 and twelve, and its operator row calls that act the only deleting command, which stopped being true at `.29`. State the present; drop the copied counts, since `xtask/src/check_artifact_cleanup.rs` holds each suite to its exact count and prints the total (the direction `LIVE-CONTAINMENT.5` owns for the whole family); restore the spaces. Two of the four files are supporting sources every captured record pins (`SUPPORTING_OBJECTS`), so measure that the next selection still approves.

  Result (`2026-11-13`, `SEMULITH-AC-0099`): the four blocks state who plans, who selects and the two acts that delete, each under a fresh host census, and name the driver for the counts; Of 21 glued numbers, 14 are re-spaced, each bound read against its constant first, and 7 left with their sentences. The toolbox's cohort and Cargo rows lose their counts and its operator row says what that act deletes; the ARTIFACT-COHORT row of `docs/doctrines/governance.md` had the same drift (`146 overall`, the operator act "the single deleting command", the guarded core "the only unlink path"), now corrected, with the orphan act named. The toolbox family went from 81,910 to 81,628 B, room `LIVE-CONTAINMENT.5` lacked. **Measured, the pins:** a captured record pins its recorder, its producer and both support sources, and this unit edits three of them. With the edits and no new capture, a plan and selection approve 0 of 67 (AC0099/select-before). Restoring only the two support sources still gives 0, since the recorder is pinned too (select-control). Restoring all three gives 6 (select-control-2). After one guest-image capture under the edits it is 6 again (15,766,336 B, select-after-capture), so selection fails safe and recovers at the next gate. Nothing was deleted: plan and select never remove. **Noted, not a defect:** `c-engine-build`'s 6 unrecorded files are the last mutated build of the engine probe's RED arms, which record nothing. They are bounded, replaced at each gate, and outside rule 1 of `decision_orphan-incremental-sessions.md`, which governs the shared target directory. A disposable directory per arm would cost a cold engine build each.
  promotion: declined (the family-wide count removal is `LIVE-CONTAINMENT.5`'s).

- ID: `ARTIFACT-CLEANUP.44` — **the next recurring cleanup**
  Status: `done` (`2026-11-16` UTC, `SEMULITH-AC-0101`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-15T00:45Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0100, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-11-16T01:09Z`, `SEMULITH-AC-0101`): run at 24 h 16 min, after `9388002f` with a clean tree and `handoff: OK`, in target/artifact-cleanup/AC0101 (made first, mode 700) with run.log inside it (2026-11-16T01:01:12Z to 01:09:23Z). The orphan act first: 68 orphan directories, 4,304 files, 1,244,604,284 B: 63 under `target/debug` and 5 under `target/wasm32-unknown-unknown/debug`, looked at before the delete; removed, residue 0. Plan: 49 candidates (358,264,140 B), 29,905 retained files (284,964,334 B). Strict selection: 6 approved (15,781,929 B), 43 unrecorded (342,482,211 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0, journal `complete`/`verified`; `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0100 (AC0101/recensus.py, recensus.json): of AC0100's 388 unrecorded, 16 remain and 372 are gone (1,228,526,901 B), most of them the 333 `target/debug` files of 2026-11-14's 111 sessions, which later builds superseded and the orphan act took. 27 are new (202,024,512 B), under roots seen before: `target/debug` 12, `target/wasm32-unknown-unknown/debug` 3, and the two probe builds of `target/p4-system-12` 6 each; no root is new.
  Scratch repositories under `target/` (AC0101/scratch-repos.tsv): the 4 known keepers, the three reference sources under `target/refs`, clean, and `target/tmp/xt0013-fixture/z`. The ACT4 clone's newest file is from `P4-SYSTEM.22` slice a (2026-11-16T00:32Z), which extended it. This session's own scratch was already gone: the fetch script's self-test removes its directory, and the guard trial was removed before the self-test ran.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.45` — **the next recurring cleanup**
  Status: `done` (`2026-11-23` UTC, `SEMULITH-AC-0102`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-16T01:09Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0101, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-11-23T14:59Z`, `SEMULITH-AC-0102`): run at 7 d 13 h, since no session ran between 2026-11-16 and today. It ran after `d554661e` on a clean tree with `handoff: OK`, in target/artifact-cleanup/AC0102 (made first, mode 700), with run.log inside it (2026-11-23T14:51:43Z to 14:59:56Z). The orphan act ran first and found 5 orphan directories, 1,392 files, 387,729,055 B. All five are `xtask` incremental sessions, 4 under `target/debug` and 1 under `target/wasm32-unknown-unknown/debug`. They were looked at before the delete, then removed, residue 0. Plan: 19 candidates (78,425,191 B), 30,279 retained files (285,681,098 B). Strict selection: 6 approved (15,781,925 B), 13 unrecorded (62,643,266 B). The act's fresh census returned `handoff: OK`. The guarded core removed exactly the 6, residue 0, journal `complete`/`verified`, and `--inspect` confirms plan, selection and journal.
  The one-entry record is overwritten. Re-census against AC0101 (AC0102/recensus.py, recensus.json): of AC0101's 43 unrecorded, 1 remains and 42 are gone (342,482,186 B): 24 under `target/debug`, 6 under the wasm target, and the two probe builds of `target/p4-system-12`, 6 each. 12 are new (62,643,241 B), all in those two probe builds, 6 each, the RED-arm residue `.43` noted. No root is new.
  Scratch repositories under `target/` (AC0102/scratch_repos.py, scratch-repos.tsv): the same 4 known keepers. The three reference sources under `target/refs` are clean, the ACT4 clone's newest file is still from 2026-11-16T00:32Z, and the fourth is `target/tmp/xt0013-fixture/z`.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.46` — **the next recurring cleanup**
  Status: `done` (`2026-11-24` UTC, `SEMULITH-AC-0103`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-23T14:59Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0102, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-11-24T15:20Z`, `SEMULITH-AC-0103`): run at 24 h 21 min, after `51e08150` on a clean tree with `handoff: OK`, in
  target/artifact-cleanup/AC0103 (made first, mode 700), with run.log inside it (2026-11-24T15:13:18Z to 15:20:56Z; `run.sh`).
  The orphan act found no orphan directory (0 files). Plan: 61 candidates (384,531,817 B), 31,094 retained files. Strict
  selection: 6 approved (15,781,926 B), 55 unrecorded (368,749,891 B). The act's fresh census returned `handoff: OK`; the
  guarded core removed exactly the 6, residue 0; `--inspect` confirms the plan, selection and journal. The one-entry record is
  overwritten. Re-census against AC0102 (`recensus.py`, `recensus.json`): of AC0102's 13 unrecorded, 12 are gone (62,643,241
  B) and 1 remains; 54 are new (368,749,866 B): 36 under `target/debug`, 6 under the wasm target and 6 in each of
  `target/p4-system-12`'s two probe builds. They are the incremental sessions the day's sixteen commit chains left, and
  AC0101 held the same roots. Scratch repositories under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the same 4 known
  keepers; no scratch clone of the day's units remains, each swept by its chain.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.47` — **the next recurring cleanup**
  Status: `done` (`2026-11-30` UTC, `SEMULITH-AC-0104`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-24T15:20Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0103, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-11-30T09:22Z`, `SEMULITH-AC-0104`): run 5 d 18 h after the last, past its due time (the session paused from
  2026-11-25 to 2026-11-30), after `37c62da6` on a clean tree with `handoff: OK`, in target/artifact-cleanup/AC0104 (made
  first, mode 700), with run.log inside it (2026-11-30T09:14:12Z to 09:22:29Z; `run.sh`). The orphan act found 3 orphan
  directories and removed them, 120 files (20,286,962 B), residue 0: two `option_spellings` sessions and one `xtask` session
  under `target/debug/incremental`, the builds of RED measurements that no later build repeats. Plan: 49 candidates
  (366,907,342 B), 31,421 retained files. Strict selection: 6 approved (15,781,928 B), 43 unrecorded (351,125,414 B). The
  act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0; `--inspect` confirms the
  plan, selection and journal. The one-entry record is overwritten. Re-census against AC0103 (`recensus.py`,
  `recensus.json`): of AC0103's 55 unrecorded, 54 are gone (368,749,866 B) and 1 remains; 42 are new (351,125,389 B): 24
  under `target/debug`, 6 under the wasm target and 6 in each of `target/p4-system-12`'s two probe builds, and no root
  not seen before. Scratch repositories under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the same 4 known
  keepers; the scratch clones of GU-0030 and GU-0031 were swept by their chains.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.48` — **the next recurring cleanup**
  Status: `done` (`2026-12-01` UTC, `SEMULITH-AC-0105`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-11-30T09:22Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0104, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-12-01T11:13Z`, `SEMULITH-AC-0105`): run at 25 h 41 min, after `f25e9610` on a clean tree with `handoff: OK`,
  in target/artifact-cleanup/AC0105 (made first, mode 700), with run.log inside it (2026-12-01T11:03:47Z to 11:13:35Z). The
  steps of `run.sh` ran by hand in three calls, in its order, so the orphan plan and the approved list were read before each
  delete. The orphan act found no orphan directory (0 files). Plan: 163 candidates (732,332,170 B), 32,055 retained files
  (289,011,956 B). Strict selection: 6 approved (15,781,930 B), the `target/p4-system-12` probe build's recorded outputs as
  at every run; 157 unrecorded (716,550,240 B). The act's fresh census returned `handoff: OK`; the guarded core removed
  exactly the 6, residue 0; `--inspect` confirms the plan, selection and journal. The one-entry record is overwritten.
  Re-census against AC0104 (`recensus.py`, `recensus.json`): of AC0104's 43 unrecorded, 42 are gone (351,125,389 B) and 1
  remains; 156 are new (716,550,215 B): 114 under `target/debug` (`xtask`, the workspace crates, their build scripts,
  `option_spellings`), 15 under the wasm target, 12 in `target/p4-system-12`'s two probe builds, and 15 (919,180 B) under
  three roots not seen before, `target/upstream/rustdoc-search-index/work/shape-1.95.0-{bin,dep,flags}/target/debug`, the
  builds of the `RUST-001` reproduction (`UPSTREAM-TRACK`, `SEMULITH-UT-0056`). The growth from 43 is the 18 commits since
  AC0104, the GEN-UNTRACK chains and that reproduction among them; with no orphan directory, every new candidate sits in a
  crate directory holding a session younger than AC0104, which class C keeps as a live cache until a later build
  supersedes it. Scratch repositories under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the same 4 known keepers.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.49` — **the next recurring cleanup**
  Status: `done` (`2026-12-02` UTC, `SEMULITH-AC-0106`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-01T11:13Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0105, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-12-02T12:03Z`, `SEMULITH-AC-0106`): run at 24 h 42 min, after `f6f81548` on a clean tree with `handoff:
  OK`, in target/artifact-cleanup/AC0106 (made first, mode 700), with run.log inside it (2026-12-02T11:55:09Z to
  12:03:00Z); `run.sh` ran its steps in order, each redirected to the log. The orphan act planned and removed 36 orphan
  directories (2,098 files, 460,431,829 B), residue 0: 30 superseded sessions under `target/debug/incremental` (the
  workspace crates and their build scripts), 3 under the wasm target, 3 under `target/upstream/rustdoc-search-index`
  (the `RUST-001` reproduction's builds). Plan: 49 candidates (376,786,531 B), 32,383 retained files (289,605,164 B).
  Strict selection: 6 approved (15,781,930 B), the `target/p4-system-12` probe build's recorded outputs as at every run;
  43 unrecorded (361,004,601 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6,
  residue 0; `--inspect` confirms the journal's binding. The one-entry record is overwritten. Re-census against AC0105
  (`recensus.py`, `recensus.json`): of AC0105's 157 unrecorded, 156 are gone (716,550,215 B) and 1 remains; 42 are new
  (361,004,576 B): 24 under `target/debug`, 6 in each of `target/p4-system-12`'s two probe builds, 6 under the wasm
  target; no root not seen before. The drop from 157 is the orphan act: the sessions the GEN-UNTRACK chains and the
  clone verifications superseded. Scratch repositories under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the
  same 4 known keepers. promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.50` — **the next recurring cleanup**
  Status: `done` (`2026-12-07` UTC, `SEMULITH-AC-0107`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-02T12:03Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0106, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-12-07T10:35Z`, `SEMULITH-AC-0107`): run at 118 h 32 min, not 24 h: this session was suspended from about
  2026-12-02T22:00Z to 2026-12-07T07:46Z, and the run waited for `SEMULITH-GU-0058` to land (`2051ebff`). It ran on a
  clean tree with `handoff: OK`, in target/artifact-cleanup/AC0107 (made first, mode 700), with run.log inside it
  (2026-12-07T10:24:56Z to 10:35:14Z); `run.sh` ran its steps in order, each redirected to the log. The orphan act
  planned and removed 5 orphan directories (1,448 files, 419,772,965 B), residue 0: 4 superseded `xtask` sessions under
  `target/debug/incremental` and 1 under the wasm target. Plan: 19 candidates (78,425,200 B), 32,592 retained files
  (289,956,244 B). Strict selection: 6 approved (15,781,928 B), the `target/p4-system-12` probe build's recorded outputs
  as at every run; 13 unrecorded (62,643,272 B). The act's fresh census returned `handoff: OK`; the guarded core removed
  exactly the 6, residue 0; `--inspect` confirms the journal's binding. The one-entry record is overwritten. Re-census
  against AC0106 (`recensus.py`, `recensus.json`): of AC0106's 43 unrecorded, 42 are gone (361,004,576 B) and 1 remains;
  12 are new (62,643,247 B), 6 in each of `target/p4-system-12`'s two probe builds; no root not seen before. Scratch
  repositories under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the same 4 known keepers. The acts are Python
  only, no Cargo or rustc, so they could share the host with ReasonBraid's compiler-free window. promotion: declined
  (routine recurrence).

- ID: `ARTIFACT-CLEANUP.51` — **the next recurring cleanup**
  Status: `done` (`2026-12-08` UTC, `SEMULITH-AC-0108`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-07T10:35Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0107, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-12-08T20:42Z`, `SEMULITH-AC-0108`): run at 34 h, not 24 h: it waited for a slot on the shared host, after
  `SEMULITH-P4-0440` landed (`d79080c1`). It ran on a clean tree with `handoff: OK`, in target/artifact-cleanup/AC0108
  (made first, mode 700), with run.log inside it (2026-12-08T20:33:26Z to 20:41:54Z); `run.sh` ran its steps in order,
  each redirected to the log. The orphan act planned and removed 0 directories. Plan: 166 candidates (892,877,514 B),
  33,068 retained files (290,606,613 B). Strict selection: 6 approved (15,809,970 B), the `target/p4-system-12` probe
  build's recorded outputs as at every run; 160 unrecorded (877,067,544 B). The act's fresh census returned `handoff:
  OK`; the guarded core removed exactly the 6, residue 0; `--inspect` confirms the journal's binding. The one-entry
  record is overwritten. Re-census against AC0107 (`recensus.py`, `recensus.json`): of AC0107's 13 unrecorded, 12 are
  gone (62,643,247 B) and 1 remains; 159 are new (877,067,519 B): 132 under `target/debug` (666,937,547 B) and 15 under
  the wasm target (147,405,883 B), roots AC0107 held none in, and 6 in each of `target/p4-system-12`'s two probe builds.
  They are the day's Cargo sessions, not yet superseded, so no orphan act may take them. Scratch repositories under
  `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the 4 known keepers and `target/p4-system-23/d/tree`, the clone
  `P4-SYSTEM.23` d and e are rehearsed on, kept until e lands. promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.52` — **the next recurring cleanup**
  Status: `done` (`2026-12-09` UTC, `SEMULITH-AC-0109`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-08T20:42Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0108, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

  Result (`2026-12-09T22:14Z`, `SEMULITH-AC-0109`): run at 25.5 h: it waited for a slot on the shared host, after
  `SEMULITH-LB-0007` landed (`03db2224`). It ran on a clean tree with `handoff: OK`, in target/artifact-cleanup/AC0109
  (made first, mode 700), with run.log inside it (2026-12-09T22:05:50Z to 22:14:05Z); `run.sh` ran its steps in order,
  each redirected to the log. The orphan act planned and removed 0 directories. Plan: 223 candidates (1,116,872,530 B),
  33,369 retained files (291,213,336 B). Strict selection: 6 approved (16,180,103 B), the `target/p4-system-12` probe
  build's recorded outputs as at every run; 217 unrecorded (1,100,692,427 B). The act's fresh census returned `handoff:
  OK`; the guarded core removed exactly the 6, residue 0; `--inspect` confirms the journal's binding. The one-entry
  record is overwritten. Re-census against AC0108 (`recensus.py`, `recensus.json`): of AC0108's 160 unrecorded, 141 are
  gone (805,107,488 B: 117 under `target/debug`, 12 under the wasm target, 6 in each `target/p4-system-12` probe build)
  and 19 remain (15 under `target/debug`, 3 under the wasm target, 1 in `target/artifact-cleanup-0070`'s smoke inputs);
  198 are new (1,028,732,371 B: 165 under `target/debug`, 21 under the wasm target, 6 in each probe build), under no root
  AC0108 lacked. They are the day's Cargo sessions, not yet superseded, so no orphan act may take them. Scratch
  repositories under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the 4 known keepers; `P4-SYSTEM.23`'s
  rehearsal clone is gone, as planned once e landed. promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.53` — **the next recurring cleanup**
  Status: `done` (`2026-12-22`, `SEMULITH-AC-0111`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts, each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-09T22:14Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0109, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).
  Result (`2026-12-22T13:45Z`, `SEMULITH-AC-0111`): run 303.5 h after the last one. No commit landed between 2026-12-10
  and 2026-12-22, and on 2026-12-22 the harness's file watcher first kept the handoff census from passing (`.54`). It ran
  on a clean tree at `64a87bad` with `handoff: OK`, in target/artifact-cleanup/AC0111 (made first, mode 700), with run.log
  inside it (2026-12-22T13:28:32Z to 13:45:44Z). **A slip, before anything was deleted:** the first pass planned and
  selected before the orphan act had removed its directories, so its plan still listed their files. Both documents were
  discarded unused, the log says so, and `run.sh` then ran in the prescribed order from the orphan plan already made.
  The orphan act planned and removed 34 directories (5,241 files, 1,365,396,246 B: 30 under `target/debug`, 4 under the
  wasm target), residue 0, none kept back; their newest file was of 2026-12-09T18:45Z, before the anchor. Nothing was
  rebuilt there since, so some may be the current configurations' caches: they cost one fresh rebuild, as the
  class's decision accepts. Plan: 91 candidates (415,098,388 B), 33,522 retained files (291,751,226 B). Strict selection:
  6 approved (16,180,108 B), the `target/p4-system-12` probe build's recorded outputs as at every run; 85 unrecorded
  (398,918,280 B). The act's fresh census returned `handoff: OK`; the guarded core removed exactly the 6, residue 0;
  `--inspect` confirms the journal's binding. Re-census against AC0109 (`recensus.py`, `recensus.json`): of its 217
  unrecorded, 216 are gone (1,100,692,402 B: 204 with the orphan directories, 6 in each `target/p4-system-12` probe
  build) and 1 remains, in `target/artifact-cleanup-0070`'s smoke inputs. 84 are new (398,918,255 B): 48 under
  `target/x86_64-apple-darwin` and 24 under `target/portability`'s Miri targets, the portability legs of
  `SEMULITH-P4-0443` and `0444`, under roots AC0109 did not hold; and 6 in each probe build. Scratch repositories
  under `target/` (`scratch_repos.py`, `scratch-repos.tsv`): the 4 known keepers and `target/p4-system-22/f3/mirror`,
  where `P4-SYSTEM.22`'s f3 and f4 are prepared; it goes once both land. promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.54` — **the harness's own file watcher, sanctioned by ruling**
  Status: `done` (`2026-12-22`, `SEMULITH-AC-0110`)
  Defect: since Claude Code 2.1.355 each session starts its own `git fsmonitor--daemon run` for the repository, which holds
  the checkout's directory open for change events, so `check_no_background_jobs.sh` could not print `handoff: OK` while any
  session ran. **Reproduce:** start a session, run the check: rc=1, naming the daemon. **Impact:** the cleanup act, whose
  fresh census must pass, could not run (`.53`, 12 days overdue), and no handoff could be confirmed.
  Goal: the director's ruling (`2026-12-22`, "go ahead", on the proposal) encoded as one row of
  `doctrine/sanctioned_processes.tsv`, matched on the daemon's exact harness flags, so any other fsmonitor daemon counts.
  Record (evidence `target/artifact-cleanup/AC0110`): the daemon is a child of the session's `claude` process, its output
  goes to `/dev/null`, and `lsof` shows directory handles only, no file of the tree open for writing. All 12 such
  processes on the host carry the same flags, which the row names. The check's detection does not change. In
  `probe_handoff_census.py` the exemption arms now run over every sanctioned row, where they read only the first, and a new
  arm holds git's own daemon, and one with other flags, to be counted. promotion: declined (the registry's header states
  the propose-and-rule discipline).

- ID: `ARTIFACT-CLEANUP.55` — **the next recurring cleanup**
  Status: `done` (`2026-12-23`, `SEMULITH-AC-0112`)
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts (delete the orphans before the strict plan is made), each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-22T13:45Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0111, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).
  Result (`2026-12-23T15:41Z`, `SEMULITH-AC-0112`): run 26 h after the last one, after the push `SEMULITH-PUSH-0011`, which had to have the
  tree to itself. On a clean tree at `d2cb39e0` with `handoff: OK`, in target/artifact-cleanup/AC0112 (made first, mode 700),
  run.log inside it (2026-12-23T15:28:54Z to 15:41:57Z), in the prescribed order. The orphan act removed 22 directories
  (1,872 files, 423,413,900 B: 16 under `target/x86_64-apple-darwin`, 6 under `target/portability`'s Miri targets), residue
  0, none kept back. Plan: 118 candidates (676,945,057 B), 33,833 retained files. Strict selection: 6 approved
  (16,180,102 B), 112 unrecorded (660,764,955 B). The guarded core removed exactly the 6 under a fresh census, residue 0;
  `--inspect` confirms the journal's binding. Re-census against AC0111 (`recensus.json`): of its 85 unrecorded, 84 are gone
  (72 with the orphan directories, 12 in the two `target/p4-system-12` probe builds) and 1 remains. 111 are new: 87 under
  `target/debug` and 12 under the wasm target, today's builds of the current source, and 12 in the probe builds.
  Scratch repositories (`scratch-repos.tsv`): the three reference clones and `target/tmp/xt0013-fixture/z` stay, and
  `target/gen-untrack/gu0068/clone`, where `P5-BOARD.13` is drafted. Three of this session's own were removed after a
  comparison with `d2cb39e0`: `target/push/oldbash/clone` and `mut` (`P4-SYSTEM.25` a, landed) and
  `target/p4-system-22/g/mirror` (landed); they held landed files, older versions of them and test output only.
  promotion: declined (routine recurrence).

- ID: `ARTIFACT-CLEANUP.56` — **the next recurring cleanup**
  Status: `pending`
  First: this file is within 1 KB of its ceiling, so closed leaves move to an archive part before the record is written.
  Runs `scripts/artifact_cleanup_orphans.py --plan` and `--delete` in the fresh work directory before the four acts (delete the orphans before the strict plan is made), each redirected to its log and never piped, and reports `orphan` beside `approved` and `unrecorded`.
  Goal: when `docs/ARTIFACT_CLEANUP.md` is about 24 h old (after
  2026-12-23T15:41Z + 24 h), create the fresh work directory (mode 700), repeat the
  four acts with the log inside it; overwrite the record from the receipt;
  sync and normal COMMIT. Re-census the unrecorded population against AC0112, and census the scratch repositories under `target/` beside it (`git --no-optional-locks`).

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `ARTIFACT-CLEANUP.56` | `pending` | the next recurring cleanup, due 24 h after `2026-12-23T15:41Z` |

## Decisions

- `2026-09-26`: scope is the directive's enumerated cargo scope and nothing else without
  per-class evidence. The `.app-data/cargo-home/**/tests/data/*.bin` files are crate **source**
  fixtures (inputs), not artifacts — deleting them would be damage wearing a cleanup's clothes.

## Open Questions

- Do `target/refs/*.log` (spike build logs, smoke guest outputs) join the deletion scope? They
  are regenerable but are evidence trails of the last reference run; at 1.3 MB they cost nothing.
  Deferred until their size or staleness makes them a question again.

- Does the pre-commit gate's mutation-build residue need its own disposition? AC0082 found 67
  unrecorded cache-named sessions (281,084,880 B) against 13 (62,484,293 B) at AC0081, 34 h and
  three gated commits earlier: capture never records them, strict selection rightly leaves them,
  and rustc garbage-collects them only on a successful build of the same session — which the
  mutation copies never get. Either the gate's mutation runs build into a disposable session
  directory, or the ledger gains a recorded class for them. Deferred until a cleanup finds them
  still growing; nothing here is an input. AC0083 (2026-10-23, .26): still 67 sessions
  (281,084,868 B) after nine more gated commits — a stable set, not growth; deferral stands.
  AC0084 (2026-10-26, .27): 247 files / 83 orphan sessions (770,724,553 B) after 18 gated
  commits — growth, so the deferral ends. The sessions come from builds of the workspace under
  altered sources or flags (the gate's mutation copies, and the XTASK slices' RED measurements),
  each a crate configuration no later successful build repeats, so rustc never collects them.
  For the director, three options: (a) the gate's mutation builds and the measurement runs use a
  disposable target directory that the act removes whole; (b) the ledger gains a recorded class
  "orphan incremental session: a crate-hash directory with no live session", so strict
  selection can approve them; (c) a size cap on the unrecorded population, beyond which (a) or
  (b) is required. Nothing is deleted outside the act; the act's scope is the decision above.

## Blockers

- ~~`ARTIFACT-CLEANUP.29`: a ruling between options A, B and C.~~ Ruled 2026-10-28, class C; carried out by `.29` (`SEMULITH-AC-0093`).

<!-- ARTIFACT-CLEANUP-LEDGER: 6c4c63b00a543d0237b133b633d0507642000e5921c10f0612c7817065ea120d -->
Completed checklists/logs: [exact ledger](../artifact-cleanup-history/ledger-41c3b96507b947a6685700790b685fbe78ad22cc2006e5a5c7830216a8e4224b.md).
The [whole predecessor](../artifact-cleanup-history/predecessor-2f81f5afcadd1651711cbbda24ed4fcc9b4f76e12941b8d55eee7febf877d898.md) and
[retention contract](../artifact-cleanup-history/README.md) remain directly readable.
<!-- /ARTIFACT-CLEANUP-LEDGER -->

## Acceptance Checklist (leaf ARTIFACT-CLEANUP.54)

- [x] **REPRODUCE / ISSUE** — `bash scripts/check_no_background_jobs.sh` rc=1, `handoff: 1 project-owned process(es) STILL
  RUNNING`, naming `git … fsmonitor--daemon run` (`target/artifact-cleanup/AC0110/before.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `ps -o ppid=` walks from the daemon to the session's own `claude` process; `lsof -p` shows
  the checkout held as a directory (`5r DIR`), which the census counts as project work: `check_no_background_jobs.sh` rc=1.
- [x] **FIX** — one row in `doctrine/sanctioned_processes.tsv` on the director's word, matched on the exact harness flags; the
  probe's exemption arms cover every row, and one arm holds every other fsmonitor daemon to be counted.
- [x] **ADDRESSED (verified)** — the same command with the same daemon alive rc=0, `handoff: OK` (`after.txt`).
- [x] **NO REGRESSION** — `HANDOFF-CENSUS: 27 tests / 0 failures / 0 errors`, plain and `-O`, rc=0; each of the four mutations
  rc=1; a row cut to `fsmonitor--daemon run` alone fails the new arm (`1 test, 2 failing subtests`, `probe-broad.out`).
- [x] **LOCKSTEP** — tree, MEMORY, CHANGELOG; no book page describes the registry's rows.

## Acceptance Checklist (leaf ARTIFACT-CLEANUP.43)

- [x] **REPRODUCE / ISSUE** — `grep -n 'toolbox/artifacts.md:workflow' docs/book/src/working/task-trees.md` →
  `67:{{#include ../../../toolbox/artifacts.md:workflow}}`, whose anchor includes four usage blocks;
  `git show HEAD:scripts/artifact_cleanup.py | grep -c 'pending .ARTIFACT-CLEANUP.14.'` → 1, and line 60 →
  `Journal coverage adds26 tests`; `bash scripts/check_artifact_cleanup.sh --self-test` →
  `ARTIFACT-COHORT --self-test: 168 pass / 0 fail` against the toolbox's 146 and the usage text's 100.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n '"27 tests / 0 failures\|"29 tests / 0 failures\|"24 tests / 0 failures' xtask/src/check_artifact_cleanup.rs`
  → lines 95, 137, 212: the driver holds the counts, and the usage blocks, the toolbox and the doctrine
  row kept copies (26, 26, 23) that no gate re-derives (DERIVED-COUNTS reads `hot_live` rows only). The
  pending sentences were written before `.14`, `.16` and `.17` landed and never revisited; the glued
  numbers date from 7f732abe (`git log -G'adds ?26'`).
- [x] **FIX** — the four usage blocks state the present and point to the driver; 14 glued numbers re-spaced, 7 removed with their sentences; the
  toolbox's cohort, Cargo and operator rows and the doctrine row corrected, counts removed.
- [x] **ADDRESSED (verified)** — `mdbook build docs/book` rc=0; in `working/task-trees.html`,
  `grep -c` gives 0 for `adds26`, `fits16MiB`, `gate to100` and `pending <code>ARTIFACT-CLEANUP.14`, and 1
  for `Two supported acts delete`; selection 0 → 6 approved across select-before, select-control-2 and
  select-after-capture (AC0099), after `output provenance: recorded 6 of 12 observed outputs`.
- [x] **NO REGRESSION** — `bash scripts/check_artifact_cleanup.sh --self-test` →
  `ARTIFACT-COHORT --self-test: 168 pass / 0 fail` after the edits, as before; the four scripts parse;
  `python3 -B scripts/artifact_cleanup.py --help` prints the new block.
- [x] **LOCKSTEP** — book, toolbox, doctrine row, tree, MEMORY, CHANGELOG.

## Acceptance Checklist (leaf ARTIFACT-CLEANUP.38)

- [x] **REPRODUCE / ISSUE** — `python3 scripts/artifact_task_history.py` at df8f4043:
  `CLEANUP-TASK-HISTORY: … 2 generations; 14616 live narrative bytes; warning: owned rollover due`.
  90% of 16,384 B is 14,745 B, so any checklist over 129 B would refuse.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n "rollover_percent'\]" scripts/artifact_task_history.py`
  → `310:    require(len(ledger) * 100 < row['narrative_health_bytes'] * row['rollover_percent'],`, in
  `validate_live`. The completed checklists of `.14`, `.16`, `.17`, `.23`, `.29`, `.32` and `.33`, and the logs, sit after the
  pointer, and only an owned generation moves them.
- [x] **FIX** — generation 3 (target/artifact-cleanup/AC0098/author_generation3.py, every contract asserted
  first): df8f4043's live tree whole (101,717 B / 1,214 lines) and its exact suffix from generation 2's
  pointer at offset 86,597 (15,120 B / 176 lines); `predecessor_pointer` 6776eca3… re-derives generation 2's
  descriptor; the reader's third capture and pin 6c4c63b0…; the live prefix unchanged except this status
  and the frontier. The probe pins the latest predecessor's leaf count, which a generation moves by design:
  its first run failed `AssertionError: 42 != 23`, and `.23` had re-pinned the same line from 19. A regex
  count of `- ID:` lines gives 42 here and 23 for generation 2; re-pinned to 42.
- [x] **ADDRESSED (verified)** — `python3 scripts/artifact_task_history.py`: `3 generations; … within
  health target`; `python3 scripts/artifact_task_history_preservation.py` on the staged tree:
  `CLEANUP-TASK-PRESERVATION: exact generation transition/source/prefix`.
- [x] **NO REGRESSION** — `python3 -B scripts/probe_artifact_task_history.py`: `Ran 45 tests` `OK`, plain
  and `-O`; `bash scripts/check_task_history.sh --self-test`: `TASK-HISTORY --self-test: 52 pass / 0 fail`,
  as at generation 2; `bash scripts/check_readme_routes.sh` rc=0.
- [x] **LOCKSTEP** — `doctrine/readme_routes.tsv` row re-derived to the frozen terminal, 8 files /
  311,132 B, largest 101,717 B (it read `OVER CEILING … 194295 aggregate bytes > 192801` before); the
  front page names generation 3; tree, MEMORY, CHANGELOG.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-13` UTC | `.38` | TASK-HISTORY self-test; the reader; the publisher's transition | generation 3 exact; the chain re-derives the superseded descriptor; live narrative reset |

## Commit Log

`SEMULITH-AC-0098 (leaf ARTIFACT-CLEANUP.38): retire the completed-checklist suffix into a third ledger generation` — chain-verified transition.

## Changelog

- `2026-12-23` UTC: .55 done (`SEMULITH-AC-0112`): the orphan act and the four acts, 26 h after the last run. 22 orphan directories (423,413,900 B) and 6 approved files removed; 112 unrecorded kept.
- `2026-12-22` UTC: .53 done (`SEMULITH-AC-0111`): the orphan act and the four acts, 303.5 h after the last run. 34 orphan directories removed (1,365,396,246 B) and 6 approved files; 85 unrecorded kept, 72 of them the portability runs'; the scratch repositories are the 4 known keepers and `P4-SYSTEM.22`'s mirror.
- `2026-12-22` UTC: .54 done (`SEMULITH-AC-0110`): Claude Code's own fsmonitor daemon is exempt from the handoff census on the director's ruling, matched on its exact flags.
- `2026-12-09` UTC: .52 done (`SEMULITH-AC-0109`): the orphan act and the four acts, 25.5 h after the last run (it waited for a host slot). No orphan directory; 6 approved files removed; 217 unrecorded kept, the day's Cargo sessions; the scratch repositories are the 4 known keepers.
- `2026-12-08` UTC: .51 done (`SEMULITH-AC-0108`): the orphan act and the four acts, 34 h after the last run (it waited for a host slot). No orphan directory; 6 approved files removed; 160 unrecorded kept, the day's Cargo sessions; the scratch repositories are the 4 known keepers and `P4-SYSTEM.23`'s rehearsal clone.
- `2026-12-07` UTC: .50 done (`SEMULITH-AC-0107`): the orphan act and the four acts, 118 h after the last run (a session suspension). 5 orphan directories removed (419,772,965 B: superseded `xtask` sessions) and 6 approved files; the scratch repositories are the 4 known keepers.
- `2026-12-02` UTC: .49 done (`SEMULITH-AC-0106`): the orphan act and the four acts. 36 orphan directories removed (460,431,829 B: superseded sessions of the workspace crates, the wasm target and the `RUST-001` reproduction) and 6 approved files; the scratch repositories are the 4 known keepers.
- `2026-11-23` UTC: .45 done (`SEMULITH-AC-0102`): the orphan act and the four acts. 5 orphan directories removed (`xtask` sessions) and 6 approved files removed; the scratch repositories are the 4 known keepers; .46 opened.
- `2026-11-16` UTC: .44 done (`SEMULITH-AC-0101`) — the orphan act and the four acts; 68 orphan directories removed (the 2026-11-14 sessions later builds superseded), 6 approved removed; scratch repositories the 4 known keepers; .45 opened.
- `2026-11-15` UTC: .42 done (`SEMULITH-AC-0100`) — the orphan act and the four acts; 6 approved removed, 3 orphan directories removed; this session's own scratch (a throwaway crate's build, 30 fixture repositories) removed; .44 opened.
- `2026-11-13` UTC: .38 verified; third ledger generation retained, live narrative reset. No cleanup authority changed.
