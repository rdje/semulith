# CHANGELOG shard — SEMULITH-P4-0431 … SEMULITH-XTASK-0099

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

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

