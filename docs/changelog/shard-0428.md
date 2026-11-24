# CHANGELOG shard — SEMULITH-P4-0400 … SEMULITH-P4-0368

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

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

