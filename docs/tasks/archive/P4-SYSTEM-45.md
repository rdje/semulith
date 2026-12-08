# P4-SYSTEM ordinary history — part 45

Ordinary, directly readable task history: the complete records of the closed units `.23` a and `.14` a20, and `.23`
a's acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0439` on top of
commit `c487181f44f4d17a07388cff2420d6246913a7d3` (3 contiguous spans, in source order, one anchor each). The live
tree keeps one pointer per record and one for the row span; earlier closed records are in parts 13–44 and the retained
live-containment records. Relative links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21); `.23` b3,
SEMULITH-P4-0439.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .23 a | 2061 | `4824a189191acdfe43e5ef86988276e7647bd744da281cb0aa04efb2498968c5` |
| record .14 a20 | 2764 | `0cf857186284fd67e1e5362d0fe7adbc53d930764cf0cafdf196e4e063b630a2` |
| acceptance rows .23 a | 973 | `717bd8c30799f02e27c97e91af2e5f76e665898bb14f9f5fdea70262f14b5d98` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-45.md)   # a span, by its line range
```

<a id="23-a"></a>

### .23 a / SEMULITH-P4-0436: the report holds the CSR set open, and growing it lapses 42 of the 46 credits (completed)

Feature 3 of the next five, after XTASK-0101 (evidence target/p4-system-23/a). **Before** (`GS-REPORT.before.md`). The CPU-SYSTEM report read 2 of 10 axes open, G-REGRESSION and G-RELEASE, both `.22`'s. G-OBLIGATIONS read green, 46 `implemented`, though one of those requirements, REQ-D-CSR-SET, states a CSR set below what its pinned architecture requires (`decision_the-csr-set-meets-its-pinned-minimum.md`). **The act.** `gate.sexp` gains an `open` item on G-OBLIGATIONS, owned by `P4-SYSTEM.23`, naming the five registers and the bit. An owned open item opens its axis (`.21` a), so the report now reads `incomplete`, 3 of 10 open, G-OBLIGATIONS "declared open by `P4-SYSTEM.23`". `.22`'s G-REGRESSION statement said the four suites had not run and the privileged files' applicability was unmeasured. Both have been stale since `.22` b to e, so it now says what the record lacks. **What moves, measured.** OB-CSR-SET belongs to the frozen contract v0, whose members CONTRACT-FREEZE pins by hash: the larger set is a new obligation in a contract version 5 that supersedes it. The census (`manifest-census.txt`) shows all 42 credited cases' dependency manifests pinning `state.sexp`, `profile.sexp` and `scripts/derive_rv64gc_expectations.py`; none pins `gate.sexp`, `requirements.sexp` or the contract files. A dry run (`dryrun.txt`) on an archive of HEAD under `target/tmp` read 46 current unchanged. With one byte added to its `state.sexp` it read 42 lapsed, each on `manifest input profiles/rv64gc-lab-v0/state.sexp: SHA256 differs`. The four selection credits stayed current (`CR-D-ABI-1`, `CR-D-FP-DEFER-1`, `CR-D-ROUTE-FLIP-1`, `CR-D-SCOPE-CENSUS-1`). The scratch copy was removed. **The plan** that follows is on the leaf: one change unit, then the 42 re-declared, captured and re-issued, then the recorded runs. `gate_report --self-test: 56 pass / 0 fail` on the new manifest; `CREDIT-RECORDS` 46 current. Book: the P4 chapter.

<a id="a20"></a>

### `.14` a20 — carry typed witnesses and control baselines (completed, SEMULITH-P4-0211)

Owned on cleanae248c6, brief0/untracked and actual process census OK, before edits.
Implement only optional singular gpr_witness
(step_n integer, register string) on properties and optional baseline_id on controls
in the existing reference schema/single mapper. Preserve all old mapped records;
no canonical capture, receipt/manifest implementation or qualification yet.
Read the declared first-method contract, schema facets/mapping, raw graph checks,
profile gate, shape/edge probes and GC book. Add meaningful shape/roundtrip and
relationship controls, including duplicate/unknown children and wrong baseline;
prove removed guards fail for named reasons. New fields alone never credit a
property. Keep generic graphs compatible and the blanket unqualified guard closed.
Own exact old dictionaries/protected bytes, focused checks, book/live sync and
normal COMMIT workflow. Artifact mappings and bounded evaluator follow separately.
The generic graph checks any declared witness is in the parent boundary budget
and includes gpr-change vocabulary; any declared baseline_id must resolve to a
baseline run. First-method required fields/exact value discrimination remain
future evaluator checks. Own the stale schema comment about relationship checks.
Implemented in the existing schema/mapper and graph owner. All x1..x31 spellings
pass; type/arity/unknown/duplicate/missing fields and noncanonical registers refuse.
Generic optionality remains, including a valid different baseline; exact method
requirements stay pending. Three independently omitted graph guards expose four
budget, one kind and three baseline failures, also optimized. Shape/mapper tests
pass optimized; writer omissions and removed register facet discriminate.
The old graph evaluator with the new grammar/mapper gives66/8; current74/0.
Actual old schema separately refuses each field; do not confuse the isolated
owner substitution with running the complete old pipeline. All243canonical
mapped dictionaries remain exact. Production prefix accepts valid typed fields,
refuses invalid bounds/baselines by name and retains missing-artifact/unqualified
refusal; its on-volume fixture is removed, no reference execution occurs.
Initial empty-string diagnostic expectation was corrected to the checker's exact
min-length wording; the before-schema instrument now isolates fields because one
root returns its first failure. No production validation was weakened.
Focused13/schema25/0/profile57/0/seven books/eleven rendered boundaries/literal
example and protected scope pass; derive763outer arms. No canonical/cap/status
advance. Evidence target/p4-system-14/a20. Next a21 bounded metadata-only reads.


<a id="acceptance-rows-23-a"></a>

## acceptance-rows-23-a

- [x] `.23` a **ROOT CAUSE** — G-OBLIGATIONS read green over a requirement below its pinned minimum: `grep -c 'Open axes (2 of 10): .G-REGRESSION., .G-RELEASE.' GS-REPORT.before.md` = 1, with G-OBLIGATIONS `46 implemented … green` (`target/p4-system-23/a`), while `csr-access-summary.txt` (`target/p4-system-22/f-brief`) holds the engine trapping five required CSRs.
- [x] `.23` a **ADDRESSED** — `gate_report.py rv64gc-lab-v0 --gate GS` rc=0 → `Open axes (3 of 10): G-OBLIGATIONS, G-REGRESSION, G-RELEASE`, `grep -c 'declared open by .P4-SYSTEM.23.' profiles/rv64gc-lab-v0/GS-REPORT.md` = 1; the dry run's `CREDIT-RECORDS` 46 → 4 current, 42 lapsed (`dryrun.txt`).
- [x] `.23` a **NO REGRESSION** — `gate_report --self-test: 56 pass / 0 fail` (`gate-report-selftest.out`); `CREDIT-RECORDS: rv64gc-lab-v0: 46 credit(s), 46 current, 0 lapsed` (`credits.out`); `gen_model_book.py --unit rv64gc-lab-v0` rc=0 with no file changed; the focused set before the chain.

