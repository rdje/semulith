# CHANGELOG shard — SEMULITH-P4-0448 … SEMULITH-P4-0443

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P4-0448 (leaf P4-SYSTEM.22 slice h) — version 2 of rv64gc-lab-v0 is experimental, and `experimental` closes no gate

Version 2 has its release decision: experimental, pinned to its dossier. Nine of ten axes are green. The tenth waits for a native x86-64 host to run the engine that `P4-SYSTEM.23` grew, which takes a push (`P4-SYSTEM.25`). Recording it showed that the gate report read `passed` for an experimental decision whenever the other axes were green. It now reads `incomplete`, and only an accepted version closes `CPU-SYSTEM`.

## SEMULITH-P4-0447 (leaf P4-SYSTEM.22 slice g) — the gate report judges every arch-test suite at the pin

A unit's external campaign used to be held to the suites its own row named, which is how the five `Zmmul` files were missed. The report now reads a tracked inventory of all 83 RV64 suites at the pinned commit and judges each test file's stated requirements against the unit's facts. A suite that applies and is not required, or not run in full, opens the axis by name. Both processors' rows hold: 391 files for rv64gc, 51 for rv64i.

## SEMULITH-P4-0446 (leaf P4-SYSTEM.22 slice f4) — the 55 privileged arch-test files pass, and the external campaign is complete

Every arch-test file that applies to rv64gc now runs on semulith, Sail and spike and is recorded: 391 files in 23 suites, 324,577 signature slots, all passing. Five of them are the `Zmmul` suite, which M implies and no earlier list had named. `G-REGRESSION` closes; version 2's release decision is the last open axis. Sail runs the privileged suites with `satp`'s Bare mode declared, which its profile configuration wrongly denies (`P4-SYSTEM.24` corrects it at the next contract window). In 6 files spike names a misaligned atomic's fault by the other cause the architecture allows; the runner accepts exactly that, and the record names each file and count.

## SEMULITH-P4-0445 (leaf P4-SYSTEM.22 slice f3) — the arch-test configuration is generated, and every unprivileged suite is recorded under it

The arch-test framework compiles its tests from a header describing the device, and a missing line silently weakens a test on every model at once. `scripts/gen_act4_config.py` now writes that header from each unit's tracked facts, one rule per macro, and the campaign refuses a stale header or a macro with no rule. Under it the framework's own boot runs and tests start in U-mode: all 331 unprivileged files that apply to rv64gc pass on semulith, Sail and spike (318,162 signature slots), Zcd, Zicsr, Zicntr and Zifencei recorded for the first time, and rv64i's 51 pass again. Files run in parallel, and a `semulith run` no longer keeps 2 GiB resident: its allocator now asks the system for zeroed pages.

## SEMULITH-AC-0111 (leaf ARTIFACT-CLEANUP.53) — the recurring cleanup: 34 orphan session directories and 6 approved outputs removed

Run at 2026-12-22T13:28–13:45Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0111` (mode 700), 303.5 h after the last run: no commit landed between 2026-12-10 and 2026-12-22, and the census then needed AC-0110's exemption. The orphan act removed 34 directories (5,241 files, 1,365,396,246 B), untouched since before the last act; the guarded core removed the 6 approved outputs (16,180,108 B); residue 0. 85 unrecorded candidates (398,918,280 B) stay: 72 are the portability runs' of 2026-12-09 and 2026-12-10. A first strict plan was made before the orphan act by mistake and discarded unused before anything was deleted. The scratch repositories under `target/` are the 4 known keepers and `P4-SYSTEM.22`'s mirror. `.55` is next, due 24 h after this run.

## SEMULITH-AC-0110 (leaf ARTIFACT-CLEANUP.54) — the harness's own file watcher is exempt from the handoff census

Claude Code 2.1.355 starts a `git fsmonitor--daemon` for each session's repository, which holds the checkout's directory open, so the handoff census could never read `handoff: OK` and the overdue cleanup could not run. On the director's ruling of 2026-12-22 the daemon is one row of `doctrine/sanctioned_processes.tsv`, matched on its exact flags; any other fsmonitor daemon still counts, which a new probe arm holds. Evidence: `target/artifact-cleanup/AC0110`.

## SEMULITH-P4-0444 (leaf P4-SYSTEM.23 slice f2) — rv64i's portability measured again, and the CSR-set leaf closes

rv64i's four portability legs ran again on the grown engine (1 h 42 min): native arm64 and x86-64 under Rosetta with a byte-identical manifest over the 49 guests, Miri and big-endian powerpc64, all green. Its gate rows cover the grown engine again and its report reads `G-PORTABILITY` green. `P4-SYSTEM.23` closes: the CSR set is the pinned minimum of 38 under contract v5, the 42 cases credited again, and every recorded run the change lapsed measured again, the hosted matrix aside, which needs a push.

## SEMULITH-XTASK-0109 (leaf XTASK.13 slice p) — the method probe judges a frozen copy

`probe_div_method.py` built its controls from the live default case's 106 reviewed files, so any damaged live definition, profile file or schema refused the whole probe: 0 tests ran in each of six damaged clones. Its template is now the frozen copy the retention and command probes already use, its inputs built inside the copy and its method review pointed at the frozen case; the one control that edited a declaration does it inside the copy too. In the same damaged clones all 23 synthetic controls pass and only the real-tree arm, live by design, reports the damage. Live reads fell from 160 to 140, all of them that arm's; both probes' mutation arms match the driver's lines, plain and optimized.

## SEMULITH-P4-0443 (leaf P4-SYSTEM.23 slice f1) — the recorded runs measured again on the grown engine

The CSR set's growth and the hart's new observer moved `crates/semulith-core/src`, so every recorded run that covers it had stopped counting as evidence. Run again on today's engine: the arch-test campaigns (318 of 318 files for rv64gc, 51 of 51 for rv64i), the four compiled workloads, and rv64gc's four portability legs (native arm64, x86-64 under Rosetta with a byte-identical manifest, Miri, big-endian powerpc64), 1 h 44 min in all, every one passing as before. The gate rows cover the grown engine again and rv64gc's `G-PORTABILITY` closes: 2 of 10 axes open, `G-REGRESSION` and `G-RELEASE`, both `.22`'s. rv64i's portability record is next (f2); the hosted matrix waits for a push.

