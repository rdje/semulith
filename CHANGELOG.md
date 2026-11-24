# CHANGELOG.md

## SEMULITH-GU-0026 (leaf GEN-UNTRACK.3, decision) — the two legacy cases retire with the next re-capture, and no outcome record is rewritten to keep them

Settled under the director's delegation: the regeneration step does not learn a transform only the two legacy cases need, since that would rewrite two written-once outcome records and let evidence move with tooling. Their 30 arms keep skipping by name on a fresh clone. They retire with `P4-SYSTEM.23` b, whose window re-declares the 42 credited cases anyway, so moving `matched_gpr_property.py`'s defaults off them costs no further credit; the skips then end at their root. `decision_legacy-cases-retire-with-the-next-recapture.md`; the obligation sits in `.23`'s leaf.

## SEMULITH-GU-0025 (leaf GEN-UNTRACK.4 slice e brief) — the shard freeze can rest on Git's blobs with its partition checker unchanged

Measured: the partition checker takes both manifests as file paths from its driver, which reads the tracked `SHARDS.sha256` and its committed copy. Design: one function derives a manifest from the shard files, or from a revision's tree; the driver passes both derivations, so a committed shard whose bytes moved still reads `MODIFIED ROW`, anchored on HEAD's immutable blobs. About ten of the driver's 45 arms judge the manifest's own form and are re-aimed or retired by name; the sharder and two archive readers derive instead of reading. Sub-slices e1 to e3.

## SEMULITH-AC-0103 (leaf ARTIFACT-CLEANUP.46) — the recurring cleanup removes 6 captured outputs; the day's build sessions are kept as unrecorded

Run at 24 h 21 min in a fresh work directory: the orphan act found no orphan directory; the strict selection approved 6 captured Cargo incremental outputs (15,781,926 B), which the guarded core removed under a fresh host census, residue 0, and kept 55 unrecorded candidates (368,749,891 B), 54 of them new since AC0102: the incremental sessions of the day's sixteen commit chains. The record is overwritten; `.47` is due 24 h on.

## SEMULITH-GU-0024 (leaf GEN-UNTRACK.4 slice d) — the knowledge map leaves tracking; the pre-commit hook regenerates it and stages nothing

`KNOWLEDGE_MAP.md` is untracked (−1; 1023 generated paths remain, 29 ledger rows). The pre-commit hook keeps regenerating it before the enforcer, so local readers and KNOWLEDGE-MAP see a current map, but no longer runs `git add` on it. Untracking changes none of the map's bytes. On a scratch clone with the slice applied, the map check refuses before `make generated`, naming it, and passes after, with the map equal to this host's.

## SEMULITH-XTASK-0102 (leaf XTASK.21) — a probe whose engine build fails says how it failed

`probe_csr_author_engine.py` printed only the build's stderr when `cargo build` failed, so a build killed by a signal refused PROFILE-CONSISTENCY's self-test with an empty reason (the first chain of `SEMULITH-GU-0023`; both arms passed on rerun). The refusal now names the signal, the exit code, or the absent binary, before any stderr; three controls drive each shape through the real `main()`, and the gate's pins hold. Maintenance: it counts as neither a feature nor an XTASK turn.

## SEMULITH-GU-0023 (leaf GEN-UNTRACK.4 slice c) — the five gate reports leave tracking, and the cross-architecture report attributes the declared reports

The four profile gate reports and BREADTH are untracked (−5; 1024 generated paths remain, 30 ledger rows). Measured first: untracked, BREADTH would have claimed that neither RISC-V unit has a gate report, since its axis 3 read reports from the tracked files only; it now reads the reports the generation step declares too. The runtime-root probe copies the new import. Here and on a scratch clone with the slice applied, all five regenerate byte-identical to the tracked versions.

## SEMULITH-GU-0022 (leaf GEN-UNTRACK.4 slice b) — the book index and the 25 materials pages leave tracking; CI writes them before the gate

The 26 generated pages are untracked (their working copies stay, ignored) and their two ledger rows go: 1029 generated paths remain tracked, owned by 32 rows. The doctrines workflow runs `case_outcome.py --regenerate` and `make generated` before `make gate`, since a fresh checkout holds none of them. On a scratch clone with the slice applied, the two steps restore all 26 pages, `git status` stays empty, every check's generator core agrees, and all seven books build.

## SEMULITH-GU-0021 (leaf GEN-UNTRACK.4 slice a3) — the materials, index and knowledge-map checks name an absent page as absent, and name the generation step

`gen_model_book.py --check` reports absent fragments apart from stale ones, and MATERIALS-BILL files them as `ABSENT`, not `DRIFT`; `gen_book_index.py --check` reports an absent index as `ABSENT`, which BOOK-INDEX reads as a defect naming `make generated` (it would have read an unknown line as unjudgeable); KNOWLEDGE-MAP names the step. Each was exercised here with its page deleted, then restored by `make generated`. The 25 materials fragments re-pin the generator's digest. Slice a closes: on a host without the generated pages, every check now refuses by name.

## SEMULITH-GU-0020 (leaf GEN-UNTRACK.4 slice a2) — GATE-REPORT judges the reports the generation step declares, so an absent one refuses instead of passing as `ok (0 …)`

`xtask/src/check_gate_report.rs` reads the declared reports from `scripts/regenerate_pages.py --reports` (profile, gate, path) instead of the `G?-REPORT.md` files present: a declared report absent here refuses, naming `make generated`, and a present report nothing declares refuses, since a fresh clone would never have it. The self-test generates each declared report from its generator and gains two presence controls. On this host the check reads `ok (5 …)` as before; with one report deleted it now refuses `ABSENT`, where it would have read `ok (4 …)`.

## SEMULITH-GU-0019 (leaf GEN-UNTRACK.4 slice a1) — `make generated` writes every generated page, and the books refuse a missing page instead of rendering it empty

`scripts/regenerate_pages.py` (`make generated`, which `make book` now runs first) runs each generated page's own generator in the order the pages read one another: the book index, the six units' materials pages, the four profile gate reports, then the cross-architecture report that reads one of them, then the knowledge map. On this host it rewrites every tracked page byte for byte. The seven `book.toml` set `create-missing = false`. On a scratch clone with the pages deleted, the main book now refuses to build, and the step restores all 32 pages identical to HEAD. Found on the way: the index generator refused to write its own absent index, so a fresh clone could never generate it; fixed.

## SEMULITH-GU-0018 (leaf GEN-UNTRACK.4 brief) — untracking the generated book and report pages exposes two silent passes; one generation step, absence-aware checks, the shard freeze on Git

Measured on a scratch clone with the 33 generated pages untracked: four checks refuse loudly, the materials check calls absence drift, and two pass silently. GATE-REPORT reads `ok (0 generated report(s) …)`, and `mdbook build` writes an empty `index.md`, since no `book.toml` sets `create-missing`. Design: `make generated` before the book and the gate, `create-missing = false`, checks that judge declared pages and name the step, the hook stops staging the knowledge map, and SHARD-FREEZE re-anchors on each shard's Git blob so the manifest can leave tracking; sub-slices a to e.

## SEMULITH-GU-0017 (leaf GEN-UNTRACK.3 slice d) — the CLI tests write the guest they run from the image the verify crate embeds, so `cargo test` reads no capture

The two `semulith-cli` tests that ran the binary on `evidence/rv64gc-svade-v2/guest.elf` now write that guest themselves, from the `svade-forms` image `semulith_verify::guests_rv64gc` embeds (equal to the ELF's payload, 510 B at `0x80000000`), as an ELF the loader reads, under Cargo's integration-test scratch directory. A fresh clone runs `cargo test` without the regeneration step. Slices a to d of `GEN-UNTRACK.3` are done; e follows `.4`.

## SEMULITH-GU-0016 (leaf GEN-UNTRACK.3 slice c6) — the method probe counts its runtime by declaration, and slice c closes with all nine probes green on a fresh clone

`probe_div_method.py` counts its runtime population by each member present or listed by the case's outcome record, since the capture's outputs it never copies are absent on a fresh clone; its real-tree arm predicts the method review's `unavailable` reading, exit 2, at a case's absent measured record where the record lists it. On a scratch clone with the captures untracked: 24 tests, 0 failures, and every RED tuple at its count, where it stopped in `setUpClass`; on this host its line and seams are unchanged. On that clone the nine probes the c brief measured now all exit 0, each naming its skips.

## SEMULITH-GU-0015 (leaf GEN-UNTRACK.3 slice c5) — the command probe builds the legacy configuration in scratch, checked against its pin, so its controls run on a fresh clone

`probe_div_command.py` copies the tools' default case, a legacy case whose `reference-config.json` no step rebuilds. Where that file is absent, the copy builds it from tracked sources (today's render without the key P4-SYSTEM.20 slice d added) and uses it only when it equals the case's pin; any other absence refuses by name. The transform moves to `prepare_div_inputs.py`, its one owner. The two arms whose subject is that case's own retained declarations and receipt skip by name. On a scratch clone with the captures untracked: 20 tests, 0 failures, 2 skipped, every RED tuple at its count, where it read 20 errors; on this host both probes' lines and seams are unchanged.

## SEMULITH-GU-0014 (leaf GEN-UNTRACK.3 slice c4) — the capture-inputs probe skips the two legacy classes by name and judges every other case on a fresh clone

`probe_div_capture_inputs.py`: a case class whose prepared input is absent here and recorded as not rebuildable offline (the two legacy cases' `reference-config.json`) skips every arm by name; an absent offline input, or one no record lists, refuses naming the step. The arms that copy every case copy the inputs present; the family-refusal arm moves to two regenerable cases, gains a control and names each refusal's own exception and reason; the census asserts every declared slot present or vouched absent. On a scratch clone with the captures untracked: 80 tests, 0 failures, 30 skipped, where it read 1 failure and 39 errors; on this host its line and seam are unchanged. Found on the way: the missing-case variant always refused through `FileNotFoundError`, which the old assertion accepted along with any other refusal.

## SEMULITH-GU-0013 (leaf GEN-UNTRACK.3 slice c3) — the dossier probe's mirror builds its own capture, so the qualification controls run where no capture exists

`probe_dossier_qualification.py`'s mirror no longer copies the legacy case's captured files: it builds a complete synthetic capture from tracked sources (the case's declaration, the frozen record's binding) and re-pins the frozen record `CR-GC-M-1`'s pins to it, as it re-pinned the policy pin since a49-1; the fixture file is untouched. Its real-tree arm skips, by name, a measured record absent here that its outcome record lists. On a scratch clone with the captures untracked: 6 tests, 0 failures, 44 skipped, and its three seams RED, where it read 6 errors; on this host its line and seams are unchanged. Recorded as an addendum to `decision_captured-evidence-stays-local.md`.

## SEMULITH-GU-0012 (leaf GEN-UNTRACK.3 slice c2b) — the status tool reads a captured case with no receipt here as `unavailable`, bound by what it declares, never `declared`

`requirement_status.py` reads a case whose receipt is absent here and whose outcome record lists it as captured: `unavailable`, bound by its planned record or, where that is absent too, by its declaration (`case.sexp`, whose binding equals the planned record's for all 44 cases), and counted as captured with no receipt here. On a scratch clone with the captures untracked the status line reads `44 case(s), 42 credited, 0 declared, 44 captured with no receipt here`, where it read `42 case(s) … 42 declared`, and the two legacy cases stay named. Its probe's real-tree arm predicts from presence; two tests and two RED seams, the gate's GREEN pin at 29 tests. This host's line is unchanged.

## SEMULITH-GU-0011 (leaf GEN-UNTRACK.3 slice c2a) — the policy and case-declaration probes predict an absent capture from its outcome record

`probe_div_policy.py`'s real-tree arm predicts a case whose results are absent here from its tracked outcome record: `unavailable`, with the five legs that read the capture unavailable, and `risk-method` too where the case declares a second method and an adversarial case, the record's words quoted and its credit unavailable here; never `satisfied`. `probe_matched_gpr_case.py` skips a legacy planned record absent here, naming it, and fails an absent one that regenerates offline. On a scratch clone with the captures untracked both probes read 0 failures (they read 43 and 1); on this host their lines and 62 RED tuples are unchanged. Found on the way: on that clone `requirement_status.py` reads 42 captured cases as `declared` and drops the two legacy cases unnamed; c2b owns it.

## SEMULITH-GU-0010 (leaf GEN-UNTRACK.3 slice c1) — the configuration-effect probe renders its stand-in trace from the prepared expectation, and names each absent effect it skips

`probe_config_effect.py`'s stand-in reference writes a trace rendered from the case's prepared baseline expectation, never a captured trace; its retained-effects arm skips an effect whose bytes are absent here and vouched for by an outcome record, naming each file, fails one no record lists, and counts the skips in its summary line. On a scratch clone with the captures untracked it reads 14 tests, 0 failures, 12 skipped (absent here), where it read 7 failures and 1 error; on this host its GREEN line and 12 RED tuples are unchanged. Found on the way: the oversized-trace arm wrote a 906 MB file each run; it now stops just past the 4 MiB bound (peak 939 MB to 37 MB).

## SEMULITH-GU-0009 (leaf GEN-UNTRACK.3 slice c brief) — on a fresh clone eight of the nine evidence probes fail, for four reasons; each arm will build its inputs or name its skip

Measured on a scratch clone with the captures untracked and regenerated: a stand-in that replays a captured trace, real-tree predictions of `satisfied`, the two legacy cases' unreproducible files used as subjects, and runtimes that copy and count a case's files. Design: build from tracked sources, skip by name where captured or legacy bytes are absent (this host's summary lines unchanged), predict `unavailable` from presence, and move a probe off a legacy case it uses only as a subject; six sub-slices.

## SEMULITH-GU-0008 (leaf GEN-UNTRACK.3 slice b3) — the GS report and the model book read a credit whose capture is absent here as credited, and say so

`gate_report.py` counts a case whose credit is `unavailable` with its sources checked as G-TRACE evidence, labelled `(unavailable here: its outcome record vouches)`; `gen_model_book.py` reads it `credited, … (unavailable here)` and takes a case with an outcome record as captured. On a scratch clone without the captures the GS verdict now reads this host's (3 open axes, G-TRACE green) and the cases page no longer reads every case `declared`; on this host both outputs are unchanged, and the 25 materials fragments re-pin the generator's digest.

## SEMULITH-GU-0007 (leaf GEN-UNTRACK.3 slice b2) — the policy review reads a vouched absent capture as `unavailable`, and never hides a failure behind it

`review_div_policy.py` reads a case whose receipt and measured record are absent, listed by its outcome record and where the finite method stopped, as `unavailable`: each leg that needs the capture quotes the record, the others are measured on the files present, a failing present part stays `pending`, and an absent offline file refuses naming `--regenerate`. On a scratch clone with the captures untracked, PROFILE-CONSISTENCY's `--every-retained` run reads 42 `unavailable`, 0 findings, rc=0; this host reads as before. The method review names a missing prepared input's path. Found on the way: two policy seams read RED through an assert, not their test (`XTASK.20` owns the 12 other probes).

## SEMULITH-GU-0006 (leaf GEN-UNTRACK.3 slice b1) — one step rebuilds what tracked sources can, and an absent capture reads `unavailable`, never `lapsed`

`case_outcome.py --regenerate` rebuilds each absent offline file through its own tool and writes it only when it equals its record. A case credit whose results are absent and vouched for by its outcome record reads `unavailable`, and credits a requirement only when its declarations were checked here; otherwise it is a finding naming the step. A simulated fresh clone: 42 drift before the step, none after; this host is unchanged.

## SEMULITH-GU-0005 (leaf GEN-UNTRACK.3 slice b brief) — on a fresh clone 42 credits lapse; an `unavailable` credit will credit only with its sources checked

Measured on a scratch clone with the captures untracked: 42 of 46 credits lapse, 42 statuses drift, the policy and method reviews exit 2, the model book and the GS report drift. Regenerating the offline cases' inputs and declarations leaves each credit missing only its results. Design: `case_outcome.py --regenerate`, a third credit disposition `unavailable`, which credits a requirement only when its declarations were checked here; sub-slices b1 to b3.

## SEMULITH-GU-0004 (leaf GEN-UNTRACK.3 slice a) — each captured case keeps a tracked outcome record, and a recorded case is never captured again

`schema/case-outcome.sexp` and `scripts/case_outcome.py`: 44 records hold each run's verdict, the re-derived effect and walk outcomes, and every one of 951 files' size, digest and measured replay (300 offline, 615 reference-binary, 36 unavailable); `--check` re-derives them at every commit through PROFILE-CONSISTENCY, and absence reads `unavailable`. The four capture tools refuse a recorded case; the input census declares the 23rd slot, so the family cap now holds 47 cases until slice e.

## SEMULITH-GU-0003 (leaf GEN-UNTRACK.3 brief) — captured evidence stays local; the record holds a concise outcome per case

Read-only census: 951 capture files, read at every commit by PROFILE-CONSISTENCY (three tools, nine probes), GATE-REPORT and MATERIALS-BILL, and by two CLI tests; the 42 case credits pin results that only a pinned macOS Sail binary produced and that do not regenerate byte for byte. Design: bytes stay in place, ignored; a tracked `outcome.sexp` per case; absent reads `unavailable`; slices a to e, `.4` before e.

## SEMULITH-GU-0002 (leaf GEN-UNTRACK.2) — `GENERATED-UNTRACKED`: a forced addition of a generated path is refused by name, at commit and in CI

The 44th project doctrine judges the index against the repository's own ignore rules: every tracked generated path falls under a repair-ledger row whose count is exactly what git decides, and the ledger never grows across its history; fourteen self-test arms; fired RED on a copy of the real index.

## SEMULITH-GU-0001 (leaf GEN-UNTRACK.1) — generated artifacts leave Git: the rule adopted, 1,055 tracked outputs declared and owned

The director's rule of 2026-11-18 adopted in `CLAUDE.md`, `COMMIT.md`, a decision and a book page; census 1,188 generated of 3,312 tracked files; 34 ignore rules declare 1,055 of them, each rule a row of the shrink-only `doctrine/generated_repair_ledger.tsv` owned by `.3` to `.8`.

## SEMULITH-AC-0102 (leaf ARTIFACT-CLEANUP.45) — the recurring cleanup

At 7 d 13 h, on a clean tree with `handoff: OK`: the orphan act removed 5 incremental directories (387,729,055 B), the guarded core the 6 approved files (15,781,925 B), residue 0; 13 unrecorded kept; scratch repositories the 4 known keepers; `.46` opened.

## SEMULITH-P4-0436 (leaf P4-SYSTEM.23 slice a) — the report holds the CSR set open, and growing it lapses 42 of the 46 credits

The manifest opens G-OBLIGATIONS, owned by `.23`, so CPU-SYSTEM reads 3 of 10 axes open; `.22`'s stale G-REGRESSION statement says what the record lacks. Measured: OB-CSR-SET is pinned in frozen contract v0 (the set needs a contract v5), every credited case pins `state.sexp`, and a dry run changing it lapses 42 of 46 credits, so `.23` is a re-capture window like version 1's.

## SEMULITH-P4-0435 (leaf P4-SYSTEM.22 slice f2) — the runner compares every trap, absorbed ones included, with Sail's

Each ACT4 experiment compares semulith's stores to the framework's `rvtest_trap_count` with Sail's, so a trap the M handler absorbs outside the signature still has to agree; under the f brief's candidate config `I-add-00` now fails by name (35 stores against 34, the `senvcfg` trap), and under the tracked config one file of each of the 11 suites agrees; the closed `.22` c to e records moved to archive part 43.

## SEMULITH-P4-0434 (leaf P4-SYSTEM.22 slice f1) — the runner and the report read privileged files, and the runner runs only the files that apply

A file's suite is its stem up to the first `-` or `_`; privileged suites live under `tests/priv/`, `${XLEN}` in MARCH resolves to the unit's XLEN, and `--all`/`--record` take each suite's applicable files from the slice-b judge (`--list` prints them): the 11 unprivileged suites list their old globs, the privileged ones the judge's 55, all of which build; `gate_report.py` reads a privileged row's suite by the same rule.

## SEMULITH-P4-0433 (leaf P4-SYSTEM.22 f brief) — the privileged boot passes three-way and hides a trap, and the CSR set is below its pinned minimum

A candidate privileged config passes three files three-way, but the engine traps the boot's `senvcfg` write where Sail does not, and the framework absorbs that outside the signature. Measuring each access found five required registers and `menvcfg.FIOM` missing from `D-CSR-SET`; new leaf `.23` owns the fix (`decision_the-csr-set-meets-its-pinned-minimum.md`), a fall-through artifact in the 2026-11-14 record is corrected, f splits into f1 to f4, and the closed `.22` records moved to archive part 42.

## SEMULITH-XTASK-0101 (leaf XTASK.13 slice n) — the capture-retention probe builds its runtime from a frozen copy

`probe_div_capture_retention.py` read 50 live files into its controls' runtimes; that data is now a frozen copy (515,872 B from 40518d3b, each file named `.frozen` so no tree-wide scanner judges it) beside the live tool, live reads 50 → 25, the rest traced to `probe_div_command.py`'s helper, the next slice.

## SEMULITH-P4-0432 (leaf P4-SYSTEM.22 slice e) — Zicntr runs three-way and agrees, under its own reference configuration

Neither reference implemented Zicntr as invoked (Sail trap loop at the first `cycle` read, spike faulting); the Zicntr suite now carries its own reference configuration, the counters case's Sail overlay (its pinned config, byte for byte) and spike `rv64gc_zicntr`, and both files pass three-way; every other suite unchanged; a workload-runner regression caught and fixed before commit.

## SEMULITH-P4-0431 (leaf P4-SYSTEM.22 slice d) — Zicsr runs three-way and agrees, on fflags

The runner's `SUITES` gains Zicsr; all 6 files pass on sail, spike and semulith with every signature agreeing, on `fflags`, the test CSR the framework picks under `F_SUPPORTED` (223 `fsflags`, 111 `frflags` in one ELF).

## SEMULITH-P4-0430 (leaf P4-SYSTEM.22 slice c) — Zcd and Zifencei run three-way and agree, with no macro of their own

The runner's `SUITES` gains Zcd (at `TEST_FLEN` 64) and Zifencei; all 5 files pass on sail, spike and semulith with every signature agreeing, under the unchanged M-mode config; the closed `.21` and `.20` h records moved to archive part 41.

## SEMULITH-P4-0429 (leaf P4-SYSTEM.22 slice b) — by header, 386 of the 530 arch-test files apply to rv64gc, 55 of them privileged

`scripts/probe_act4_applicability.py` judges each test file's own test-config header against the unit's tracked facts (profile, satp's MODE set, the reference override), refusing any name, param or line it cannot judge; rv64gc 386 of 530, rv64i 51, both rows' declarations confirmed; `--self-test` 22 arms, three mutants caught; toolbox rows for it and `fetch_act4.sh`.

## SEMULITH-LC-0058 (leaf LIVE-CONTAINMENT.5) — toolbox rows state the question and the invocation, and no count

Every row of `docs/toolbox/` lost the counts its tool prints and its port history (81,628 → 79,605 B); the family's bounds were re-derived from the measured rows (aggregate ceiling 80 → 128 KiB, health 40 → 96 KiB, per-part 16 KiB kept), with ten extra p90 rows passing under the new bounds and refused under the old.

## SEMULITH-AC-0101 (leaf ARTIFACT-CLEANUP.44) — the recurring cleanup

At 24 h, on a clean tree with `handoff: OK`: the orphan act removed 68 incremental directories (1,244,604,284 B), the guarded core the 6 approved files (15,781,929 B), residue 0; 43 unrecorded kept; scratch repositories the 4 known keepers; `.45` opened.

## SEMULITH-P4-0428 (leaf P4-SYSTEM.22 slice a) — the ACT4 clone holds exactly its declared suites, each counted, and nothing can push from it

`fetch_act4.sh` declares 26 suites with their counts at the pin (adding Zcd, Zicsr, Zicntr, Zifencei, MisalignD, MisalignF and the 11 privileged directories, and the two Misalign directories the clone held undeclared), refuses any other sparse path, and guards push with an unresolvable push URL and `pushInsteadOf` on every network prefix, proved offline on each run; `--self-test` 14 arms, three mutants caught.

## SEMULITH-P4-0427 (leaf P4-SYSTEM.22 brief) — 57 of the 179 privileged files can apply, and the privileged config boots every test in U-mode

Read-only, before the fetch: 122 of the 179 privileged arch-test files test Sv32, Sv48 or Sv57, which the profile does not have; each file's header is its contract; declaring S and U moves every test to U-mode, so the version-2 record re-runs every suite under one config; slices a to h planned.

## SEMULITH-P4-0426 (leaf P4-SYSTEM.22, decision) — a dependency clone the project's own script creates is project data

The ACT4 sparse clone under `target/refs` is a cache this project created, so its own fetch script may extend it, only at the pin, never pushing, never committing; `.22`'s fetch slice makes the no-push bound mechanical.

## SEMULITH-P4-0425 (leaf P4-SYSTEM.22, open question) — extending the ACT4 clone is the director's call

Running the four missing arch-test suites means extending the project's sparse clone under `target/refs/`, itself a git repository; the question is recorded on `.22`, and its brief measures read-only until it is ruled.

## SEMULITH-XTASK-0100 (leaf XTASK.13 slice m) — the policy review's blocked finding names the method's reason

A blocked policy measurement now carries the finite method's own reason, so PROFILE-CONSISTENCY's failure names the input whose pin refuses in one command; the probe gains a seam that restores the old line, and the driver runs it.

## SEMULITH-P4-0424 (leaf P4-SYSTEM.21 slice b) — an ACT4 row states the suites it requires, and the report holds the record to them

A gate manifest's external row now lists the campaign suites its unit requires and each exclusion with its reason, and a recorded campaign missing a required suite is no evidence. rv64gc's row requires eleven suites, so it reads that the record holds no Zcd until version 2 runs the four; rv64i's requires I, and the netboard's pin follows its dossier.

## SEMULITH-P4-0423 (leaf P4-SYSTEM.21 slice a) — an owned open item opens its axis, and the report reads version 2's window

The CPU-SYSTEM report no longer reads an axis green beside the manifest's own open item on it. The manifest opens G-REGRESSION, for the 13 unrun arch-test files, and G-RELEASE, for version 2's decision, both owned by `.22`; the report reads `incomplete`, 2 of 10 open, and version 1 stays accepted at `88a438c7`, qualified.

## SEMULITH-P4-0422 (leaf P4-SYSTEM.21 brief) — thirteen arch-test files the profile decodes are not run, and the report cannot see it

The pinned arch-test commit holds Zcd, Zicsr, Zicntr and Zifencei suites, 13 files the profile decodes, which the campaign never ran; the report judges G-REGRESSION by kinds, and an owned open item does not open its axis. Version 1's acceptance does not stand on these facts: the next slice reopens the gate for version 2, and `.22` runs the suites.

## SEMULITH-P4-0421 (leaf P4-SYSTEM.20 slice h) — rv64gc-lab-v0 version 1 is accepted, and CPU-SYSTEM reads passed again

Version 1's release decision pins the dossier's digest, and the report verifies it: 10 of 10 axes. The limits now name device regions held by a fixture and the missing interrupt sources; version 0's decision stays the record of version 0 at 194437d6, and the board's re-base onto the accepted processor is unblocked.

## SEMULITH-P4-0420 (leaf P4-SYSTEM.21 opened) — an ACT4 record is held to its own counts, not to the suites its unit requires

The slice g brief showed that a well-formed external-suite record covering one suite of seven passes every check while the gate's statement claims all seven. The re-run instruction no longer leads there, but nothing yet holds a record to the suites its unit requires; the leaf owns that, after the release decision.

## SEMULITH-P5-0021 (leaf P5-BOARD.14) — the platform generator takes a relative board directory

Run by hand with a relative board directory, the platform generator crashed with a traceback while checking the processor pin. It now resolves its directories first, as the board generator does; the relative and absolute runs write the same manifest, and the tracked one was regenerated because it names its generator's digest.

## SEMULITH-P4-0419 (leaf P4-SYSTEM.20 slice g2) — both units' recorded runs held to the version-1 engine; only the release decision stays open

The external suites, the workloads, the local portability legs and the hosted run were measured again on the version-1 engine for both units, and every one gave the result it gave before. Their evidence rows now name the new engine, so the system gate holds a single open axis: version 1's release decision, the next slice. The unit books say what the new runs showed.

## SEMULITH-P4-0418 (leaf P4-SYSTEM.20 slice g1) — the ACT4 record's re-run line runs what it holds, and the report reads an empty composition

Following the external-suite record's own re-run instruction would have measured one suite of seven for the larger unit; the record now writes the full command. The gate report tool crashed on the scalar unit's empty extension list, which its schema allows, and now reads it as none. Both fixes come with controls that fail on the old behaviour, and every tracked report is unchanged.

## SEMULITH-P4-0417 (leaf P4-SYSTEM.20, slice g brief) — the recorded runs re-measured on a clone: nothing moved but the engine's digest

Every lapsed record of both units was measured again on a throwaway copy: the external suites, the workloads, the local portability legs and the hosted run of the director's push all give the same results as before, and with the new engine's digest in their rows only the release decision stays open. Two tools need fixing first: the suite campaign's own re-run line leaves out the suites, and the report tool crashes on a gate a unit does not carry.

## SEMULITH-XTASK-0099 (leaf XTASK.19 closed) — hosted CI green again, on the pinned Rust

After the director's one push, all three hosted workflows passed on the pushed commit: the Rust checks, the doctrine gate, and the portability matrix with both native hosts agreeing and Miri. The runners built with exactly the Rust release this host uses. The leaf is closed; later pushes wait for the regular cadence.

## SEMULITH-AC-0100 (leaf ARTIFACT-CLEANUP.42) — the recurring cleanup, and this session's own scratch removed

The daily cleanup ran through the supported acts: three orphan cache directories and six captured cache files went, nothing else. The cache population it leaves alone grew with the day's rebuilds, measured and explained, and two pieces of this session's own scratch, a throwaway crate's build and thirty small fixture repositories, were removed by hand. The next cleanup is due a day from now.

## SEMULITH-XTASK-0098 (leaf XTASK.19 slice b) — the Rust toolchain is pinned to 1.95.0, locally and in every workflow

Hosted CI no longer installs whatever Rust released that day: the toolchain file and all three workflows name 1.95.0, the exact build every local check already used, and a new check, `TOOLCHAIN-PIN`, refuses a commit that floats again or lets a workflow name another release. Moving to a newer Rust is now a unit of its own. The push that turns hosted CI green is next.

## SEMULITH-LC-0057 (leaf LIVE-CONTAINMENT.6) — the decisions index continues in parts, and every record is listed exactly once

The decisions index had 23 bytes left, so the next record could not be listed. It now continues in parts under `docs/decisions/index/`, which `INDEX.md` names; the second part holds the later half of the rows and every new one, with room for about seventy. The memory check reads every part and now also fails a record listed twice or a part nobody is sent to. The changelog was sharded to make room for this entry.

## SEMULITH-XTASK-0097 (leaf XTASK.19 slice a2) — the CLI's tests run the binary Cargo names for them

The hosted portability run failed too: Rust 1.100.0's cargo moved test executables, and ten CLI tests looked for the binary two directories above their own. They now run the path Cargo gives them, so all 539 tests pass on 1.100.0, as before on this host's 1.95.0. Closed checklists moved to an archive part to make room.

## SEMULITH-XTASK-0096 (leaf XTASK.19 slice a) — the four loops Rust 1.100.0's clippy flags iterate their arrays

The DSP crate's three register loops and one test loop now iterate what they index, so the newest clippy passes over the whole workspace, and the same check on the old files still fails with exactly the four errors. Nothing moved: this host's tests pass and the DSP runner prints byte-identical dumps on all six guests. Pinning the toolchain is the next slice.

## SEMULITH-XTASK-0095 (leaf XTASK.19) — the director's grant of the one push that turns hosted CI green, recorded

The director granted one push, after the toolchain fix lands, to turn hosted CI green, and cautioned that exceptional pushes must stay truly exceptional and never stand in for the 300-commit cadence. Both are recorded in the leaf in their words, so the push carries exactly that reason and nothing else.

## SEMULITH-XTASK-0094 (leaf XTASK.19 opened) — the toolchain floats, so a Rust release turned hosted CI red

The approved push went out, and the hosted Rust check failed though the full local suite had passed twice: every workflow installs that day's stable Rust, and 1.100.0, released five days ago, flags four loops in the DSP crate that this host's 1.95.0 accepts. Reproduced exactly here, on an on-volume toolchain. The leaf fixes the loops and pins one toolchain for local and hosted builds; the push that turns CI green is the director's.

## SEMULITH-XTASK-0093 (leaf XTASK.13 slice l) — the retained Sail identity probe judges a frozen copy

The probe that checks the published Sail descriptor now reads a frozen copy of the descriptor, its parent dossier and their schema, so damage to a live file no longer breaks the probe; the live files stay held by the real check, where the method review refuses a damaged descriptor and the policy review fails on every case. Measuring that showed the policy line does not say which file, which the next slice fixes.

## SEMULITH-P4-0416 (leaf P4-SYSTEM.20 slice f3) — the 42 credits re-issued, and the last two predecessors leave

Version 1's 42 case-backed credits are back, each against its case captured again under a new id, so every requirement but the two not applicable reads implemented and the live report leaves only the recorded runs and version 1's own decision open. The last two predecessors left the tree, listed. The book's examples were run again on the new cases, and two counts it had stated wrong since version 0 now read what the tools print.

## SEMULITH-P4-0415 (leaf P4-SYSTEM.20 slice f2) — the 42 captured exactly once each, and no behaviour moved

Each of the 42 re-declared cases was captured once through the capture guard: every trace, output, guest and expectation is byte-identical to its predecessor's, and so are the twelve configuration effects and the page-table comparison measured again under the new names. Nothing is credited yet; the next unit re-issues the credits. The task file's closed records for slices a to d moved to an archive part.

## SEMULITH-P4-0414 (leaf P4-SYSTEM.20 slice f1) — the 42 declared under new ids, and 40 predecessors leave in the same commit

The 42 cases version 1's window lapsed are declared again under new ids and contract version 4, and 40 of their predecessors leave the tree in the same commit, each listed on the retired-cases page and read back from history on every run. Two stay until their successors are captured, because a tool reads what they captured. A rehearsal captured all 42 with every trace, output, guest and expectation byte-identical to its predecessor's. The walk tool now says why a process failed, and four book pages that showed version 0's numbers as current say so.

## SEMULITH-P4-0413 (leaf P4-SYSTEM.20, slice f brief) — one batch, and each predecessor leaves in the unit that declares its successor

Rehearsed on two throwaway clones: the 42 cases re-declared under new ids and contract version 4, each captured once, and every trace, output, guest and expectation byte-identical to its predecessor's; with the credits re-issued, the report leaves only slices g and h open. Keeping the old cases until the new credits are current would hold 86 cases and break two bounds; retiring each in the commit that declares its successor holds 45. Slice f runs as three units.

## SEMULITH-P4-0412 (leaf P4-SYSTEM.20 slice e) — the atomic read crosses as its own kind, and contract version 4 admits device regions

LR and the AMOs now read through a boundary request of their own, answered exactly as a load is, so every guest observes what it did before. Contract version 4 lets a board declare device regions: a region answers loads and stores of its declared widths and refuses atomic reads, SC's permission check, fetches and page-table walks without side effect, and a new CPU guarantee says the hart reads at most once per explicit read. A census over every step of the 210 guests realizes it, and a device fixture shows each refusal becoming the right access fault.

## SEMULITH-P4-0411 (leaf P4-SYSTEM.20 slice e brief, correction) — AtomicLoad and contract version 4 land as one unit

The event-delivery rule lists the boundary's request kinds and the atomics checks assert load sequences, so the new kind could not enter without contract version 4 in the same commit; the brief's two-step split was withdrawn before the work began.

## SEMULITH-P4-0410 (leaf P4-SYSTEM.20, slice e brief) — the hart reads once, and an atomic read needs its own boundary kind

Measured over every step of the 210 guests: the hart issues a data read only for an explicit read instruction, at most once, and never for SC. But LR and AMOs read with an ordinary load request, so a device could not refuse an atomic access before its side-effecting read. The boundary gains an atomic read kind (e1), and contract version 4 admits device regions with the read-once guarantee (e2).

## SEMULITH-P4-0409 (leaf P4-SYSTEM.20 slice d) — the profile override selects the misaligned AMO for every case

The profile judges a misaligned AMO before translation, under the access fault; two cases selected that in overlays of their own, and every other case ran on the reference's default. The override now selects it, the two overlays are gone, and over the 44 cases the two configurations are byte-identical while the other 42 change by that one setting. No credit lapses; ten retained configuration effects that compared against the old override are now predicted stale until their cases are captured again.

## SEMULITH-XTASK-0092 (leaf XTASK.13 slice k) — the experiment-graph probe judges a frozen copy, not the live dossier

The first of PROFILE-CONSISTENCY's fragile probes: its three scope arms read a 8.4 KB frozen subset of the rv64gc dossier instead of the live one, so a damaged dossier no longer breaks the doctrine's self-test. Measured in copies: before, a deleted or garbled dossier file failed the probe; after, it reads 74/0 in every state, with the same counts and mutations. The XTASK turn after five feature units.

## SEMULITH-P4-0408 (leaf P4-SYSTEM.20 slice c) — the state table's medeleg narrows to 0xb3ff, and the engine moves

`medeleg` keeps a delegation bit only for causes the hart can deliver, as every retained configuration already said; the engine's state and definition mirrors regenerate, its tests pass, and the author and the engine still agree on every CSR. The recorded test runs that cover the engine now cover another, in both units, so `G-REGRESSION` and `G-PORTABILITY` read open until slice g runs them again. The report's own self-test no longer depends on the real unit's runs being current.

## SEMULITH-P4-0407 (leaf P4-SYSTEM.20 slice b2) — the author derives the reserved trap for what the profile leaves out

A CSR the state table does not declare, and a SYSTEM word the encoding does not decode, are reserved, and the laboratory traps a reserved instruction; the author now derives that trap instead of refusing, while still refusing what the profile has and it cannot derive. The probe compares 146 such accesses on both producers, none differing, with a control that restores the refusal. No guest's observations moved.

## SEMULITH-P4-0406 (leaf P4-SYSTEM.20, slice b2 brief) — what the author derives outside the profile, and what it keeps refusing

Measured: for 12 CSRs outside the state table and 8 SYSTEM words outside the encoding, the engine and the reference both trap, and the author refused all 20. The chapter calls such an access reserved, and the laboratory's `D-RESERVED-DECODE` makes a reserved instruction trap; so the author will derive that trap, while still refusing what the profile has and it cannot derive.

## SEMULITH-P4-0405 (leaf P4-SYSTEM.20 slice b1) — the expectations author writes medeleg, mtvec and stvec by the state table, and a probe holds it to the engine

The author stored `medeleg` whole and took the trap-vector MODE from bit 0 of any value. It now writes the three by the state table's fields with the engine's own rule. A new probe writes every CSR the author handles with chosen patterns on both the author and the engine: 9 of 100 cases differed before, none after, and `PROFILE-CONSISTENCY` runs it with a control that restores the old rule. No guest's observations moved.

## SEMULITH-P4-0404 (leaf P4-SYSTEM.20 slice a2) — a board's processor version is held to the unit's identity

The processor pin is unit, version and dossier digest, and the platform generator checked the unit and the digest but never the version. It now holds the version to the unit's `identity.sexp` and refuses a unit with none; two RED arms prove both. The closed `.15` to `.19` records and rows moved verbatim to archive part 38, which takes the P4 tree from 128,577 to 96,808 B.

## SEMULITH-P4-0403 (leaf P4-SYSTEM.20 slice a) — the version label leaves the pinned file, and the 42 credits it lapses are retired

`identity.sexp` in every profile now holds the version and status, which no case pins; `profile.sexp` and its schema lose them, and the report reads the identity. rv64gc is version 1, in development. The 42 case credits the move lapsed are retired (recoverable at a88b01a0) and their requirements read `planned`, so `CPU-SYSTEM` reads `incomplete` with four owned open axes until slice f; version 0 stays verifiable at `194437d6`. The report's decision controls no longer depend on the real unit's credits.

## SEMULITH-P4-0402 (leaf P4-SYSTEM.20, slice a brief) — a lapsed credit is a gate finding, so the slice that lapses one retires it

Measured on a clone: one comment line in `profile.sexp` makes the requirement-status derivation refuse, 42 drift and 42 findings, on every commit. The window's slices a to f therefore retire what they lapse, as a49-1 did, and slice f re-issues the 46 credits that stand at `194437d6`. The release identity becomes `identity.sexp` in every profile, since three have no `gate.sexp`.

## SEMULITH-AC-0099 (leaf ARTIFACT-CLEANUP.43) — the cleanup tools' usage text, which the book shows, says what is true today

Four usage blocks the book includes said that work finished on 2026-10-20 was pending and copied self-test counts the driver no longer held (100 outcomes where it measures 168); the toolbox and the doctrine row had the same drift. They now state the present and name the driver for the counts. Measured: editing a pinned source leaves selection approving 0 until the next capture, then 6 again.

## SEMULITH-AC-0098 (leaf ARTIFACT-CLEANUP.38) — the cleanup tree's completed checklists retire into a third ledger generation

The live narrative stood at 14,616 B, 129 B under the point where ordinary growth stops. Generation 3 retains df8f4043's live tree whole and its exact 15,120 B suffix, the chain re-derives generation 2's descriptor, and the live narrative is 2,814 B. The probe's latest-predecessor leaf count is re-pinned from 23 to 42, as `.23` re-pinned it from 19.

## SEMULITH-AC-0097 (leaf ARTIFACT-CLEANUP.41) — the fourteenth recurring cleanup

At 93 h, on a clean tree: the orphan act removed 21 directories (496,149,522 B), then 67 candidates planned and 6 captured Cargo incremental outputs (15,766,338 B) removed, residue 0. The 4 scratch repositories under `target/` are all known keepers: no landed unit left a clone.

## SEMULITH-XTASK-0091 (leaf XTASK.18) — the chain accepts a colon after the work-unit number, and says what it wants

`cargo xtask commit-unit` refused `SEMULITH-LC-0056: …`, which the commit-msg hook accepts, and its refusal gave no reason. It now accepts a space or a colon after the number, and a refusal prints the shape it wants and the first line it got. The XTASK turn after five feature units.

## SEMULITH-P4-0401 (leaf P4-SYSTEM.20) — the next pinned window is version 1: what each item lapses, and the label that should not

Measured on a throwaway clone: the expectations author, the state table and `profile.sexp` each lapse 42 of 46 credits; the override and the contract lapse none; the state table also moves the engine. The version label sits in a file every case pins, so the window first moves it out. Eight slices; version 1's hosted run needs a push. A stale goal clause I had written is corrected.

## SEMULITH-P5-0020 (leaf P5-BOARD.13) — a board on the accepted processor needs a processor contract that admits devices

Measured before composing: `rv64gc-lab-v0`'s effective contract has 10 environment assumptions, and `OB-GC-ENV-DATA-ACCESS` admits only main memory, with no MMIO. No board with a device composes version 0. The call: the device-region supersession rides in the next pinned window (`P4-SYSTEM.20`), and the netboard re-bases onto that version rather than a second board. `.13` is blocked on it.

## SEMULITH-P4-0400 (leaf P4-SYSTEM.19 slice a) — the scalar unit's recorded runs are held to what they cover, and measured again

The CPU-LAB report now reads `rv64i-lab-v0`'s recorded runs from a `gate.sexp`, each held to what it covers by the verifier the CPU-SYSTEM report uses. Portability re-measured on all four legs (`3fbc498e…` over 49 guests, as both hosted hosts gave), the hosted run recorded, and the ACT4 campaign of 2026-09-30, read as stale by name, run again: 51 pass. The netboard re-pinned deliberately; `.20` owns the next pinned window.

## SEMULITH-P4-0399 (leaf P4-SYSTEM.18 slice c2b) — rv64gc-lab-v0 version 0 is accepted, and CPU-SYSTEM reads passed

The release decision is recorded: `accepted` for version 0, pinned to the dossier's digest, with eight capability limits in `gate.sexp`; the report verifies it and reads `passed`, 10 of 10 axes. The dossier's stale sentences were corrected before the digest was taken. README's claim scope and the book's claim page say what is and is not claimed. The netboard composes the scalar unit, so `P5-BOARD.13` owns a board on the accepted processor.

## SEMULITH-P4-0398 (leaf P4-SYSTEM.18 slice c2a) — the terms of what the release ships and relies on are recorded, and OQ-1 closes

The dossier said its terms were due at the first release candidate, and three cited sources read `unrecorded`. Read from each document: the psABI and the SBI are CC BY 4.0; the FU540-C000 manual is CC BY-NC-ND 4.0, so it is cited, never redistributed. All 30 retained excerpts are named by a retention record. OQ-1 closes by census.

## SEMULITH-LC-0056 (leaf LIVE-CONTAINMENT.4) — the changelog sharded, and the leaf's frontier status corrected

The 17 oldest entries moved verbatim into `docs/changelog/shard-0425.md`: the head went from 64,229 B to under 49,152 B of its 65,536 B ceiling. `LIVE-CONTAINMENT`'s frontier row said `.4` was `pending` where the leaf and the index say `active`. `XTASK.18` opened: the chain refused this unit's first subject, which the hook accepts.

## SEMULITH-XTASK-0090 (leaf XTASK.16) — a check runs when its driver changes, and the chain runs the tests

The gate could answer six heavy checks from their last green run on a commit that changed only their own drivers, because no declared input named `xtask/`. Now a check skips only when every staged path is ledger documentation. All 42 doctrines pass unskipped on the tree. The focused set runs `cargo test --all`, which nothing ran at a commit before.

## SEMULITH-XTASK-0089 (leaf XTASK.15) — the commit chain and its sweep are tracked

`cargo xtask commit-unit <dir>` lands a unit: it reads the message first, runs the focused set, commits under the hooks, empties the message and sweeps the unit's scratch. Before, both were untracked shell files under `target/`. Its git ignores a hook's repository variables, shown on a decoy repository.

## SEMULITH-P4-0397 (leaf P4-SYSTEM.18 slice c1) — a release decision is held to the unit, the dossier and the report

A decision row used to need only a tracked file. Now the record pins the unit, the version and the dossier's digest, and `accepted` stands only over nine green axes, a native x86-64 record and a declared limit. No decision is recorded yet; on a clone with the real dossier the report reads `passed`.

## SEMULITH-P4-0396 (leaf P4-SYSTEM.18 slice b) — the hosted run is a record, and the report shows the native x86-64 leg

Run 42418631491 on the pushed tree: x86-64 and arm64 hardware each pass 519 tests and give the same digest over 210 guests, equal to this host's. `scripts/hosted_matrix.py` freezes it into the dossier, tied to the tree. Found on the way: the scalar unit's portability record is stale (`P4-SYSTEM.19`), and the record's "suites" were tests.

## SEMULITH-AC-0096 (leaf ARTIFACT-CLEANUP.40) — the thirteenth recurring cleanup

At 61 h, on a clean tree: the orphan act removed 17 directories (576,723,648 B), then 139 candidates planned and 6 captured Cargo incremental outputs (15,766,339 B) removed, residue 0. Outside the plan, 21 scratch clones that landed units had left (524,516 KiB) are gone and the sweep that missed them is fixed; `XTASK.15` will track it.

## SEMULITH-P4-0395 (leaf P4-SYSTEM.18) — what the director said, and D79 needs no `sudo`

The director's words of 2026-11-07 are on the record: technical questions are the engineer's to settle, and the one push is allowed as an exception. D79's capture of 2026-10-17 is intact, so it needs no `sudo`.

## SEMULITH-P4-0394 (leaf P4-SYSTEM.18) — the release decision comes before the next pinned window

No item on the window's list changes a claim any credit makes, so each goes into the capability limits by name and the window follows as its own version. The director may reverse the order. What remains is a hosted run, which needs a push the director approves, and then the named decision.

## SEMULITH-P4-0393 (leaf P4-SYSTEM.18 slice a) — a recorded row states what it covers, and portability re-measured

`G-PORTABILITY` read green on a record of 168 guests with 210 in the tree. Each row with a recorded verdict now states what it covers and stops being evidence when that moves. Portability was re-measured over the 210: all four legs green, the x86-64 manifest byte-identical.

## SEMULITH-XTASK-0088 (leaf XTASK.13 slice j) — UNIT-BOOKS' probes judge a fixture of their own

The navigation probe's command-line tests ran the real tool, so a damaged real registry read as a probe that failed. They now run a copy inside the fixture, and the same damage fails by its own name.

## SEMULITH-P4-0392 (P4-SYSTEM.14 a51-14) — the four with nothing to run credited, and `G-OBLIGATIONS` closes

Each on a selection's record: 46 `implemented`, 2 `not-applicable`, none `planned`. `CPU-SYSTEM` reads 1 of 10 axes open, `G-RELEASE`, and a closed axis grants no release.

## SEMULITH-P4-0391 (P4-SYSTEM.14 a51-13) — the four with nothing to run measured once each

Each record taken once: all 25 facts read their declared value, and all 11 runs exited 0 and repeated byte for byte. Nothing is credited yet.

## SEMULITH-P4-0390 (P4-SYSTEM.14 a51-12) — the four with nothing to run declared, each fact with its expected value

`REQ-D-ABI`, `REQ-D-FP-DEFER`, `REQ-D-ROUTE-FLIP` and `REQ-D-SCOPE-CENSUS`, declared before anything runs. Measuring found all 44 retained guests are tagged soft-float, on purpose, so the ABI statement holds for what the compiler builds, and the record names that as a limit.

## SEMULITH-P4-0389 (P4-SYSTEM.14 a51-11) — track 4's tool: a credit may name a selection's record

Four requirements have nothing to run. A credit may now name a selection's record in place of a case: facts declared before anything runs, one measurement retained, and each read reading the facts again. Nothing is credited yet.

## SEMULITH-AC-0095 (leaf ARTIFACT-CLEANUP.39) — the twelfth recurring cleanup

At 24 h, on a clean tree: the orphan act removed 1 directory (62,595,188 B), then 169 candidates planned and 6 captured Cargo incremental outputs (15,766,339 B) removed, residue 0.

## SEMULITH-P4-0388 (P4-SYSTEM.14 a51-10) — the four with no switch credited

`REQ-D-ENDIAN`, `REQ-D-FENCE`, `REQ-D-WALK-IMPLICIT` and `REQ-GC-PARTIAL-PROGRESS` at 11 of 11 legs, each on a declared disposition because the pinned reference offers nothing to select otherwise: 42 `implemented`, 4 `planned`, 2 `not-applicable`.

## SEMULITH-XTASK-0087 (leaf XTASK.13 slice i) — RECORD-SCHEMA judges a frozen copy, and a damaged real schema is named

The controls read the real grammars, so damage read as a check that cannot discriminate. They now read a frozen copy, and a real step before the judge names each real facet and document that fails. Measuring also found a JSON schema that is not JSON crashed the judge into an empty report: it now refuses, naming the file.

## SEMULITH-P4-0387 (P4-SYSTEM.14 a51-9) — the four with no switch captured exactly once each, and the walks compared

Each once, each control where declared, the walk record retained: all 42 compared files byte-identical to the rehearsal, no finding.

## SEMULITH-P4-0386 (P4-SYSTEM.14 a51-8) — the four with no switch declared, each with its disposition, and a call corrected

`REQ-D-ENDIAN`, `REQ-D-FENCE`, `REQ-D-WALK-IMPLICIT` and `REQ-GC-PARTIAL-PROGRESS` get real cases, rehearsed at 11 of 11 legs. Each has a declared disposition and keeps the category its source gives it: a51-0's move to `source-specific` was wrong, and the mirror rule caught it.

## SEMULITH-P4-0385 (P4-SYSTEM.14 a51-7) — track 3's tools: a declared disposition is a row the review reads, and a walk's reads are compared

The policy's `source-specific` row now reads a declared record, which must name the case's own control. `semulith run --trace-walks` and `scripts/measure_walk_trace.py` compare what a walk reads on both producers. `credits.sexp` went from 63,828 B to 54,439 B, with one repeated sentence moved to its header.

## SEMULITH-P4-0384 (P4-SYSTEM.14 a51-6) — the two with a switch credited

`REQ-D-NO-H` and `REQ-D-NO-PMP` at 11 of 11 legs, each measured against a hart that has what the profile excludes: 38 `implemented`, 8 `planned`, 2 `not-applicable`.

## SEMULITH-P4-0383 (P4-SYSTEM.14 a51-5) — the two with a switch captured exactly once each, each effect at a witness

Each once, each control where declared, each effect retained: all 22 compared files byte-identical to the rehearsal, no finding.

## SEMULITH-XTASK-0086 (leaf XTASK.13 slice h) — CONTRACT-FREEZE judges a frozen unit, and a lost contract is named

Measuring first found the self-test was the only thing catching a deleted contract: the judge alone read `ok (0 versioned unit(s))`. The judge now names it, and the controls read a small frozen unit, so a damaged real contract fails by its own name.

## SEMULITH-P4-0382 (P4-SYSTEM.14 a51-4) — the two with a switch of the last 17 declared

`REQ-D-NO-H` and `REQ-D-NO-PMP` get real cases, rehearsed at 11 of 11 legs: a hart with H differs at `misa`, and a hart with 16 PMP entries at a load at S's privilege. The alternative gains `pmp_count`.

## SEMULITH-P4-0381 (P4-SYSTEM.14 a51-3) — the first six of the last 17 credited

Six credits at 11 of 11 legs each: 36 `implemented`, 10 `planned`, 2 `not-applicable`. `REQ-GC-PRIV-INSNS`, which the route expected to end `partial`, reads `implemented`, with what stays out named.

## SEMULITH-P4-0380 (P4-SYSTEM.14 a51-2) — the first six of the last 17 captured exactly once each, through the tracked guard

Each once, each control where declared, all 60 compared files byte-identical to the rehearsal: no finding. The first real use of `scripts/capture_guarded.py`.

## SEMULITH-P4-0379 (P4-SYSTEM.14 a51-1) — the first six of the last 17 declared, and the reference's wfi turned on

Six cases, 68 witnesses, each statement traced clause by clause and rehearsed on a clone: 11 of 11 legs each. The override's `wfi_is_nop` had been hiding the reference's `wfi`; with it off, all 345 steps of the privileged forms agree, including `wfi` refused under `TW`.

## SEMULITH-P4-0378 (P4-SYSTEM.14 a51-0) — the last 17 called, and measuring the reference overturned the route's reading of them

Each of the 17 now has a route. The pinned binary has switches and traces the route assumed it lacked, so most get real cases, not arguments. `REQ-D-SBI` moved out of the CPU's scope to `P6-LINUX.2`: 30 `implemented`, 2 `not-applicable`, 16 `planned`.

## SEMULITH-XTASK-0085 (leaf XTASK.13 slice g) — EXERCISE-COVERAGE judges frozen fragments, so a damaged real one names itself

A deleted or broken definition fragment used to make the check refuse as non-discriminating, pointing into its own scratch copy. Its controls now read frozen copies, so the real check fails by the fragment's own name, on all five damaged states measured.

## SEMULITH-P4-0377 (P4-SYSTEM.14 a50-c2) — the capture guard is a tracked tool, and it held on a real run

`scripts/capture_guarded.py` replaces a script that lived under `target/`: 22 tests, 17 mutations caught, and seven real captures on a clone byte-identical to the retained ones. `probe_config_effect.py` now reads all ten retained effects, not three.

## SEMULITH-P4-0376 (P4-SYSTEM.14 a50-c1) — the CLI reads what its usage says

`semulith run x.elf --steps 3` now works, as the usage always said: `--name VALUE` and `--name=VALUE` are one request for every value option, a missing value is refused by name, and a test holds the option list to the parsers and the usage.

## SEMULITH-P4-0375 (P4-SYSTEM.14 a50-4) — the seven credited, each measured against what selects otherwise

Seven credits at 11 of 11 legs each, every selection shown to change something at a declared witness: 30 `implemented`, 17 `planned`, 1 `not-applicable`. All 17 left end at a ruling. `G-TRACE` lists all 30.

## SEMULITH-P4-0374 (P4-SYSTEM.14 a50-3) — the seven captured exactly once each, the guard's load limit measured, and a CSR write census

Each of the seven once, each control where declared, each effect retained: all 77 compared files match the rehearsal, no finding. The capture guard's load limit moved from 8 to 32 on 0 refusals in 210 rehearsed captures at load 15 to 73. A census of CSR writes found a defect in the pinned expectations author on `medeleg`, `mtvec` and `stvec`, which no retained expectation reaches and the next window fixes.

## SEMULITH-P4-0373 (P4-SYSTEM.14 a50-2) — the seven with a real switch, declared, and what writing them found

Seven cases, 149 witnesses, each statement traced clause by clause and rehearsed end to end on a clone: 11 of 11 legs each. The work found a setting the pinned override lacks: a misaligned AMO judged before translation, which no guest had exercised. Two cases select it themselves, and the override moves with the next window.

## SEMULITH-P4-0372 (P4-SYSTEM.14 a50-1) — a case may declare what selects otherwise, and its effect is measured against that

For a requirement whose selection is already the profile override there was nothing to compare it with. A case can now state the other choice, in a closed vocabulary measured against the pinned binary, and the same guest runs under it. No case declares one yet, and no credit moved.

## SEMULITH-P4-0371 (P4-SYSTEM.14 a49-4) — the superseded cases leave the tree, listed, and the list reads back from history

23 directories and 16 overlay and effect files are out, 3.8 MB; `evidence/` holds 25 cases and 23 credits stay current. A new book page lists all of them and a test reads each row back from history. The book's runnable examples, which had drifted at a49-3, name today's cases with re-measured numbers. The window that carries fetch faults closes.

## SEMULITH-XTASK-0084 (leaf XTASK.13 slice f) — MATERIALS-BILL's controls judge frozen dossiers, and a lost board definition is named

A deleted dossier file, device source or board definition, or an edited bill, used to make the doctrine refuse itself with no name, and now fails by its unit's name. The self-test reads 29 frozen files, 245,396 B, and two tracebacks became refusals.

## SEMULITH-XTASK-0083 (leaf XTASK.14) — a killed gate cannot block a cleanup: printable prefetch keys

The prefetch named its record files with control characters, so a gate that died left names the artifact census refuses, and one killed gate blocked every later cleanup. Keys are percent-encoded now, on both sides, and a new arm holds the two equal. Over a whole self-test: 0 misses.

## SEMULITH-AC-0094 (leaf ARTIFACT-CLEANUP.37) — the eleventh recurring cleanup, and a defect its census found

At 24 h, on a clean tree: the orphan act found 0, then 133 candidates planned and 6 captured Cargo incremental outputs (15,766,340 B) removed by the guarded core, residue 0. The first plan refused: a gate that died left self-test files named with control characters, so any killed gate could block every later cleanup. That residue is removed, and printable record keys are next, `XTASK.8`'s.

## SEMULITH-P4-0370 (leaf P4-SYSTEM.14 a49-3) — 23 credits under eleven legs, G-STATE and G-TRACE restored, and Batch II-b implemented

The 19 re-issued and REQ-GC-ATOMICS, REQ-GC-C, REQ-GC-F and REQ-GC-D new, each case 11 of 11 legs: 23 implemented, 24 planned, 2 of 10 axes open. REQ-GC-C witnesses its second-parcel fetch fault.

## SEMULITH-P4-0369 (leaf P4-SYSTEM.14 a49-2) — the window's 23 cases captured exactly once each, and no behaviour moved

Each once from the declaration commit, each control where declared. All 153 files compared with the 17 unchanged predecessors are byte-identical, every compared file matches its rehearsal, and the three effect traces match theirs: no finding.

## SEMULITH-P4-0368 (leaf P4-SYSTEM.14 a49-1) — the window opens: a case carries a fetch fault, the review reads every clause, and 23 cases declared on it

A wordless boundary may now be a fetch fault. An eleventh review leg holds every clause of a requirement's statement to a witness or a stated limit, and it found five clauses the ten legs had passed. All 19 credits are retired until a49-3, and 23 cases are declared, F and D with up to 93 witnesses. Self-test arms that named real cases now judge a stub, so no later window breaks them.

