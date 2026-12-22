# The applicable arch-test suites: thirteen files the profile decodes are not run, and the report cannot see it

- **Type:** `decision`
- **Date:** `2026-11-15`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.21`'s brief, `SEMULITH-P4-0422`. Found while reading ahead for `.21`, an hour after version 1's acceptance (`SEMULITH-P4-0421`). The call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Does rv64gc-lab-v0's external campaign run every suite of its pinned arch-test commit that applies to the profile, does the CPU-SYSTEM report check that, and what happens to version 1's acceptance?

## What was measured

The suites at the pinned commit `e2216915` were listed read-only from the local partial clone, which holds every tree and no blob, so nothing was fetched. Re-derive the census with:
`git -C target/refs/riscv-arch-test ls-tree --name-only e2216915d9a17acc142610831d88de8b65683866 tests/rv64i/ tests/priv/`.
Each suite's files were counted with `ls-tree -r`, and applicability was measured against the composition in `encoding.sexp` and the spellings in `definitions/riscv/*.sexp`.

| Suites at the pin | Files | What the profile has | Status |
| --- | --- | --- | --- |
| `I`, `M`, `Zaamo`, `Zalrsc`, `Zca`, `F`, `D` | 318 | composes them | run: 318 of 318 (`act4.sexp`) |
| `Zcd` | 4 | decodes `c.fld`, `c.fldsp`, `c.fsd` and `c.fsdsp` (C with D) | **not run, no reason recorded** |
| `Zicsr` | 6 | decodes the six `csrr*` | **not run, no reason recorded** |
| `Zicntr` | 2 | decodes `rdcycle`, `rdtime` and `rdinstret` | **not run, no reason recorded** |
| `Zifencei` | 1 | decodes `fence.i` | **not run, no reason recorded** |
| `Misalign`, `MisalignD`, `MisalignF`, `MisalignZca` | 20 | traps misaligned data accesses | not run, for the reason recorded in the row's statement: the tests are generated for `MISALIGNED_LDST` true |
| `tests/priv`: `ExceptionsSv` and its five variants, `Sv`, `SvSm`, `Svade`, `Svbare`, `SvbareSm` | 179 | M, S and U modes, Sv39, Svade | applicable by name, **not measured per test** |
| `tests/priv`: `PMP*`, `SvPMP*`, `*Zicbo`, `Svadu*`, `Svinval*`, `Svnapot`, `Svpbmt` | 196 | no PMP, no Svadu, none of the others selected | not applicable by name |
| the other `tests/rv64i` suites (`Zb*`, `Zk*`, `Zfh*`, `Zfa*`, `Zcb*`, `Zicond`, …) | — | not selected | not applicable |

So 13 files test instructions the profile decodes, and the campaign never ran them. Up to 179 privileged files may apply as well.

## Why the gate did not see it

1. **The report counts kinds, and the requirement is the full applicable set.** `docs/EVIDENCE_AND_GATES.md` §7 asks G-REGRESSION for "Full applicable directed, external, generated, workload, and validator-mutation suites", and `RULES.md` EVD-07 says "profile releases require the full applicable gate". `scripts/gate_report.py` (`build_cpusystem`) judges every axis except G-RELEASE by the required kinds it finds evidenced. `_verify_evidence` holds a recorded row only to what it covers. Nothing compares the suites a record holds with the suites that apply: `git grep -l 'sparse_paths' -- scripts xtask/src crates` lists 3 files, the writer (`run_act4_campaign.py`), a frozen schema copy and a test fixture. That set exists only as prose in the external row's statement, which names the seven suites run and excludes the Misalign suites.
2. **The campaign grew one extension letter at a time.** `P4-SYSTEM.15` slice a ran I; slice b added M, Zaamo, Zalrsc and Zca; slice c added F and D. Nobody enumerated the sub-extension suites (Zicsr, Zicntr, Zifencei), the combination suite Zcd, or the `tests/priv` directory.
3. **An author's `open` item does not open its axis.** Probed on the real manifest with one item appended (`open` on G-REGRESSION, owned), then restored. The report still read `G-REGRESSION … 5 of 5 required kinds evidenced | green`, while also listing the item under what stands open. So nobody could have told the gate by hand either.

## The call

1. **Version 1's acceptance does not stand on these facts.** It was recorded at `88a438c7` by a gate that read `passed`, but it rested on a G-REGRESSION measure weaker than the requirement §7 states. Making a claim smaller is the safe direction, and `accepted` must not exceed what the gate requires (EVD-07, EVD-08). The gate reopens through its own mechanism. The decision record is not edited to say what the gate does not.
2. **`.21` slice a, next:** in the CPU-SYSTEM report, an owned `open` item opens its axis, with a RED control. The manifest then declares G-REGRESSION open, owned by `.22`. The release identity moves to version 2, `development`, and G-RELEASE is open, owned by `.22`. Version 1's decision remains the record of what was decided at `88a438c7`, with this finding beside it, and the claim pages say so.
3. **`.21` slice b:** the external row declares the suites the unit requires, and each excluded suite with its reason. The report holds the record's `sparse_paths` to that declaration, with a RED control on a record of fewer suites. That is `.21`'s own goal. The declaration lives in `gate.sexp`: the dossier moves for version 2 anyway, so it lapses nothing extra.
4. **`.22`, version 2:** run Zcd, Zicsr, Zicntr and Zifencei. Each slice measures the DUT pieces it needs, since the Misalign suites show a suite can need the framework's trap handler. Measure each of the 179 privileged files against the profile, and run it or exclude it with a reason. Then record the campaign again and make version 2's release decision.
5. **Version 0's acceptance at `194437d6` had the same gap,** and its record gets this note.

**Carried (2026-11-15, `.21` slice a, `SEMULITH-P4-0423`):** an owned `open` item opens its axis in the CPU-SYSTEM report (a self-test arm, RED before the rule and against a mutant without it). The manifest opens G-REGRESSION and G-RELEASE, owned by `.22`, at identity version 2, and the report reads `incomplete`, 2 of 10 open.

**Carried (2026-11-15, `.21` slice b, `SEMULITH-P4-0424`):** the external row states `requires` and `excludes` (`schema/gate.sexp`), and the report holds an ACT4 record to every `requires` (two self-test arms, RED before the rule and against a mutant without it). rv64gc's row requires eleven suites and excludes the four Misalign suites, and reads `**no** — the record holds no tests/rv64i/Zcd`. rv64i's requires I and excludes Misalign, and still verifies.

**Carried (2026-11-16, `.22`'s brief, `SEMULITH-P4-0427`):** each privileged file names its translation scheme. 50 of the 179 are Sv32, which SXLEN=64 does not define, and 72 are Sv48 or Sv57, which the profile does not select. So 57 can apply by name: 53 Sv39 files and 4 that name no scheme. Each file's test-config header (`REQUIRED_EXTENSIONS` and params) decides the rest. The privileged suites need S and U declared, and the framework then boots every test in U-mode, so the version-2 record re-runs every suite under one config.

**Carried (2026-11-16, `.22` slice b, `SEMULITH-P4-0429`):** `scripts/probe_act4_applicability.py` judges every test file at the pin by its own test-config header against the unit's tracked facts. Of 530 files, 386 apply to rv64gc: the 331 `tests/rv64i` files outside Misalign, and 55 privileged files in 11 suites. Two of the 57 privileged files that apply by name are marked `NORUN` by the suite: they are big-endian `mstatus.SBE` tests. For rv64i, the 51 I files apply. Both units' recorded `requires` and `excludes` agree with the probe. The privileged suites are what rv64gc's row does not yet require.

**Corrected (2026-12-22, `.22` slice f4, `SEMULITH-P4-0446`):** 391 files apply, not 386. The probe judged every test file in the sparse clone, not at the pin, so a suite nobody had chosen was never judged. `Zmmul` was one: 5 files, and `RVI-M` 11.1.3 says "M implies Zmmul". They run and are recorded. The table above missed them too: `Zmmul` is not among its "not selected" suites by name. Slice g holds the row to every suite at the pin.

**Carried (2026-12-22, `.22` slice g, `SEMULITH-P4-0447`):** the report no longer relies on what a row names. `materials/act4-suites.sexp` lists all 83 RV64 suites at the pin, 1,098 files, with the extensions and params each file's own header asks for. The report judges every one against the unit's tracked facts, offline. It refuses a row that does not require a suite with an applicable file, one that requires a suite with none, and a record that ran fewer or more files of a suite than apply. An `excludes` does not cover a suite that applies: what has not run is an `open` item. rv64gc owes 391 files in 23 suites and rv64i 51 in one, and both rows hold. An extension whose implied names nobody has reviewed (`B`, for one) refuses, since an implied name is how `Zmmul` was missed.

- **Why the inventory is tracked.** It is a measurement of an upstream tree the repository does not hold: writing it again takes the network and the pinned clone, so it stands with the run records (`decision_run-records-are-the-tracked-outcomes.md`). `probe_act4_applicability.py --check-inventory` compares it with the clone, and the clone's pin never moves by a script.
- **The `materials/` bound.** The family stood at its ceiling of 12 files. It goes to 16, health 14 files and 196,608 B; the byte ceilings stay. The family holds 13 files and 191,528 B.

## What this does not settle

- Whether the 13 run green. Answered by `.22` c to e, then f3 (2026-12-22, `SEMULITH-P4-0445`): all 13 pass three-way and are recorded, under a configuration header generated from the unit's facts.
- Which of the 179 privileged files apply. Answered by `.22` slice b (55), and all 55 pass three-way since f4 (2026-12-22, `SEMULITH-P4-0446`).
- The scalar unit. `rv64i-lab-v0` composes no extension, so I is its only applicable `tests/rv64i` suite. It has no privileged modes to test.

## How to apply

- Enumerate a unit's external campaign from its pin's suite list, checked against the composition, not from the extension letters. The report does it since slice g; a new pin starts with `probe_act4_applicability.py --inventory`.
- An author's `open` item is evidence that its axis is open.
