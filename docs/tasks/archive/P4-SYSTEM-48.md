# P4-SYSTEM ordinary history — part 48

Ordinary, directly readable task history: the complete records of the closed units `.23` c and `.23` d and their
acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0442` on top of commit
`9964e697fe896f2af2d62e850c8ba337e94e7085` (4 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for each record
and one for each row span; earlier closed records are in parts 13–47 and the retained live-containment records. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.23` e, SEMULITH-P4-0442.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .23 d | 3699 | `2c213732d7cb8e5ae494dace7554b88baee2b5b5b30f46efe94aef2e37824dce` |
| record .23 c | 2515 | `07d7179b6eb8c9d7da3c4086f9ee6665cb983ffb0d19669b11efd7a2ecd0ae84` |
| acceptance rows .23 c | 1248 | `9ca7a737f7df2de0eb0df80bc2b477ede95759289f1ad63eff8d8b3ef309d38e` |
| acceptance rows .23 d | 1947 | `fac82e7523d319f6b4f5cc517deae050ea7adce1f0a329aae78c472a66037c7b` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-48.md)   # a span, by its line range
```

<a id="23-d"></a>

### .23 d / SEMULITH-P4-0441: the 42 captured once each, and a declared case regenerates from its pins (completed)

Feature, per the design above (evidence `target/p4-system-23/d`). **The captures:** each of the 42 once, from c's commit
`d79080c1`, through `scripts/capture_guarded.py` on the real tree, in 109 s at load 6.0 to 7.8: every baseline and repeat
`AGREE`, every control `DIVERGE` at its predeclared witness, every capture complete (43 of 43 with `rv64gc-m-forms-v8`'s).
Against the predecessors read back from `de59798e`, the 41 renewed cases' traces, streams, guests, expectations and
configurations are byte-identical, each stderr once its id is renamed (533 files); the 410 that differ are the
declarations, receipts, results and records, which name the new id. **Measured again under the successors' names:** the
12 configuration effects and `rv64gc-walk-implicit-v3`'s page-table comparison. Eleven effect traces and both walk files
equal their predecessors'; `rv64gc-csr-set-v5`'s, whose guest grew at b1, shows the same first difference (step 34,
`mcycle`). The references page shows that record (213 instructions, 19,634 B) and names the ZICNTR and SSTC successors, whose
records equal the ones it printed; its SVADE examples and the status page's SSTC census are e's, measured again there. The 42 outcome records are written last. **The fresh-clone gap c found, closed:** `case_outcome.py
--regenerate` rebuilt recorded cases only, so a clone made between a declaration and its capture held none of a declared
case's inputs. It now rebuilds a declared case's four prepared inputs, each held to its declaration's pin, then its three
declarations, which the capture derives again. On a scratch clone of c's tree it wrote 294 files in 42 of 42 declared
cases, each equal to this host's, and the input probe went from 68 errors to 0. **Found while rehearsing, and fixed:**
since b1 the step stopped at the first recorded case whose pins the window moved: on a fresh clone of b3's commit it
wrote 4 files of some 300 and refused (`head-regenerate.out`), and at d's it would stop at `rv64gc-m-forms-v8`. A
differing class is still never written and a credited case still refuses; an uncredited one is now named `STALE` and the
rest goes on, as a host holding its bytes reads it invalidated, not failed: d's tree without its bytes rebuilds 298 files
in 43 cases, each equal to this host's, v8 stale. The policy review's `--every-retained` and two probes still refuse that
stale case there; it leaves at e and no push falls in the window, and the general reading is recorded on `GEN-UNTRACK.13`
for its fresh-clone verification. Eight mutations join PROFILE-CONSISTENCY's case-outcome arm (the arm total, which counts arm lines, stays 1818). **The probes leave the capture window:** the
effect table holds the 12 successors' effects again (`declared-ignored` 3 to 10; 12 skipped where captures are absent),
the status rows read every case pending, the input envelope is `1 + 43 * 23` with no uncaptured slot, the dossier's
real-tree list names the 43, and the command probe's default is a current captured case: a declaration without a
control is refused on a copy, and the legacy build of an absent configuration is gone. **Found:** comments written at c
placed `rv64gc-m-forms-v8`'s exit and the successors' method rows at d. A method row names its capture commit, so they
come at e, as `.20` f3 did; corrected in the method review, the policy probe, the gate file, the book and memory.
**Rehearsed** on a clone of the staged c tree before c's commit (`rehearsal/`): 42 of 42 in 115 s, the same census.
**Room:** the closed `.23` b3 record and rows move verbatim to archive part 47.

<a id="23-c"></a>

### .23 c / SEMULITH-P4-0440: the other 41 cases declared one id on, and 40 predecessors and the two legacy cases leave (completed)

Feature, per the design above (evidence `target/p4-system-23/c`). **Declared:** the 41 one id on under
`rv64gc-lab-env-v5` (`renew.out`): the authority moved in none, the prepared pins in none, and the 15 overlays and
alternatives follow their cases; `rv64gc-csr-set-v5`'s three declarations are written again, since the defaults' files
are pinned. **Retired:** 40 predecessors and the two legacy cases, 7,686,576 B, and the 40 reference files named for
them, 193,715 B, each on `retired-cases.md` (64 earlier holders re-pointed; the read-back test reads 110 cases and 102
files); their 40 G-TRACE rows left with them, saved for slice e. The window holds 43 cases, 42 declared. **Probes
restated** (14), as `.20` f1 did: the default fixtures move to `rv64gc-m-forms-v9`, a 25-claim case where the legacy one had
one claim, so five PROFILE-CONSISTENCY pins move with reasons (`context-copy` 7 to 49, `actual-statement` 2 to 13,
`actual-program` 1 to 14, `context-freeze` 7 to 17: a mutated value now fails every binding that reads it;
`declared-ignored` 10 to 3: no effect is retained until f). **Found and fixed:** the retention probe's frozen runtime
copied four generated files from the legacy case's directory, so `make generated` refused once it left; the four are now
built from tracked sources and held to the reviewed bytes (all four equal), and their copy rows leave. The command probe's
`bad-raw` control appended the legacy count `(instructions 27)`, which for the new default is a conflicting field refused
elsewhere, so the `planned-schema` seam went unseen; it duplicates the case's own count now (HEAD's probe, run in a
scratch worktree, named that test as the seam's one failure). **Found, owned by d:** a fresh clone rebuilds a case's
prepared inputs only through its outcome record, so between a declaration and its capture (b1 to d here, `.20` f1 to f2
before) a declared case's inputs are absent there and the input probes refuse; d's captures close it for this window, and
d teaches the regeneration step to write a declared case's inputs from its pins. **Rehearsed** on a clone of the staged
tree (`rehearse.sh`): 42 of 42 captured in 139 s; every trace, stream, guest and expectation of the 41 equals its
predecessor's at `de59798e` (each stderr with its id renamed), and the declarations, receipts and results differ by the id
and the moved inputs' digests.

<a id="acceptance-rows-23-c"></a>

## acceptance-rows-23-c

- [x] `.23` c **ROOT CAUSE** — b1 moved the state table every case pins: `grep -c 9e679b9f3cc652a3 dependencies.sexp` is 1 in each predecessor's manifest (the table at `b11ec8d0`) and 0 in each successor's, which pins `c4d95c04975300a3`; and the tools' defaults named two cases no credit names (`git show 8234ccc1:scripts/matched_gpr_property.py`, `CASE_ID` and `M_FORMS_CASE_ID`).
- [x] `.23` c **ADDRESSED** — `REQUIREMENT-STATUS: ok (… 43 case(s), 0 credited, 42 declared, 4 of 4 credit record(s) current; 0 drift, 0 finding(s))`; each successor's manifest pins `state.sexp` at `c4d95c04975300a3`; `RECORD-SCHEMA: ok`; `STATEMENT-TRACE: … 46 of 46`; `CREDIT-RECORDS: … 4 current`; `DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors` (110 cases and 102 files read back from history); `FIXTURE-COPIES: 11 fixture(s) written, each equal to its pin`.
- [x] `.23` c **NO REGRESSION** — the restated probes rc=0 and every mutation arm of the eleven checked against its pin, 0 miss (`MATCHED-GPR-PROPERTY` 38, `DIV-POLICY-PROBE` 55, `DIV-METHOD` 17, `DIV-COMMAND` 9, `MATCHED-GPR-PROPERTY-EVALUATION` 16, `MATCHED-GPR-UNIT-EVALUATION` 26 …, in normal and `-O`); `gate_report --self-test: 58 pass / 0 fail`; GS 6 of 10 open, as before.

<a id="acceptance-rows-23-d"></a>

## acceptance-rows-23-d

- [x] `.23` d **ROOT CAUSE** — c declared the 42 and captured none: at `d79080c1`, `ls evidence/*/verification.json | wc -l` = 1 (`rv64gc-m-forms-v8`'s; target/p4-system-23/d/red-real.out); on a fresh clone of `8234ccc1` `case_outcome.py --regenerate` → `REFUSED: evidence/rv64gc-alu-imm-v3/planned-experiment.sexp: the regenerated bytes differ from the record` after 4 files (rehearsal/head-regenerate.out); and on a clone without the declared cases' bytes, `case_outcome.py --regenerate` → `regenerated 0 file(s) in 0 of 1 recorded case(s)`, `--case rv64gc-m-forms-v9` → `REFUSED: … holds no outcome record`, the input probe `80 tests / 1 failures / 68 errors` (target/p4-system-23/d/rehearsal/red-*.out).
- [x] `.23` d **ADDRESSED** — `grep -c 'capture rc=0' target/p4-system-23/d/capture.log` = 42; `grep -c 'AGREE, AGREE, DIVERGE and complete: 43 of 43' target/p4-system-23/d/verdicts.txt` = 1; `grep -c 'total: 533 equal' target/p4-system-23/d/compare.txt` = 1; `grep -c '^same as' target/p4-system-23/d/effects-compare.txt` = 13; `CASE-OUTCOME: 43 record(s): 930 file(s) current, 0 unavailable; 0 declared case(s) not captured; 0 finding(s)`; the regeneration on a clone of c's tree `294 file(s) in 42 of 42 declared case(s)` and `DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors` (rehearsal/green-*.out); on d's tree without its bytes `regenerated 298 file(s) in 43 of 43 recorded case(s)` … `1 class(es) stale in uncredited case(s)`, rc 0 (rehearsal/fresh-regenerate.out); `CASE-OUTCOME-CONTROLS: 32 tests / 0 failures / 0 errors`.
- [x] `.23` d **NO REGRESSION** — `grep -vc 'rc=0' target/p4-system-23/d/probes-final.txt` = 0 over 18 probes; every arm of the touched probes against its pin, `grep -c ' miss$' target/p4-system-23/d/arms.log` = 13 and `grep -c MISS target/p4-system-23/d/arms.log` = 0; `cargo test -p xtask` `47 passed; 0 failed`; `REQUIREMENT-STATUS: ok (… 43 case(s), 0 credited, 0 declared …)`.

