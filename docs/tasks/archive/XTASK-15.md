# XTASK ordinary history — part 15

Ordinary, directly readable task history: the records of the finished slices o, p and q of `XTASK.13`, and slice q's acceptance rows,
retained verbatim from `docs/tasks/XTASK.md` as staged for `SEMULITH-XTASK-0114`. The live tree keeps one pointer line for each. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving
closed records verbatim into an ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| slice paragraphs XTASK.13 q to o (source order) | 8999 | `da0992c74d7ca84eee1d19e68fbb4daae8023079182d60ef2e5b1af0906ab3ac` |
| acceptance rows of XTASK.13 slice q | 1051 | `1c99003fe9ad9f1dd10caa51587c427bbf6e1a82d9c3372f46b4df70fb809f61` |

<a id="slice-paragraphs-13o-to-13q"></a>

  Slice q (`2026-12-23`, `SEMULITH-XTASK-0110`; evidence target/xtask/xt0110): `probe_div_capture_review.py` and `probe_div_authorities.py` judge the frozen copy too. The 5:1 turn, after `P4-SYSTEM.23` f2 and `.22` f3 to h. **What measuring found.** `live_reads.py` counted 15 live reads in each, the same 15 files: the 13 authority views, the default case's declaration and its schema. Slice n's frozen copy already held 14 of them; its own case, `rv64gc-signed-div-truncation-v2`, stands in for the fifteenth, so no fixture was added. **The change.** The authorities probe takes each control's runtime from the frozen copy and names the frozen case to its child and to `capture_div.py --case`. The capture review runs in process, so its class setup points the four modules that resolve the views from their own root (`capture_div`, `matched_gpr_case`, `record_catalog`, `effective_contract`) at the copy. The first draft moved only the first two; the recount still showed 3 live reads, the registry and two contract parts, which is how the other two were found. The authorities probe's closing line now says `frozen views`, and the driver's two pins follow. **Measured in clones** (`damage.log`, `owner.log`), each probe's failures and errors before and after, and who still names the damage:

  | Damaged live state | Before: review; authorities | After, both | Still named by |
  | --- | --- | --- | --- |
  | none | `rc=0`; `rc=0` | `rc=0` | — |
  | the profile's `references.sexp` garbled | 6; 24 | `rc=0` | `probe_div_command.py` |
  | the profile's `contract.sexp` garbled | 6; 23 | `rc=0` | `probe_div_command.py` |
  | `REQ-GC-M`'s risk changed | 6; 7 | `rc=0` | `probe_div_command.py` |
  | `schema/references.sexp` deleted | 6; 19 | `rc=0` | `probe_div_command.py` |
  | the default case's `case.sexp` deleted | 12; 0 tests run | `rc=0` | `probe_div_command.py`, `probe_div_capture_inputs.py` |

  **Its first chain was refused** by PROFILE-CONSISTENCY's own controls, not by the slice: under load macOS answered EPERM to the capture guard's real spawn probe (`target/xtask/xt0110/re/refused-selftest.log`). `host_ready` holds and asks again on that answer; the test asked once. It now asks up to 20 times, and a probe that never succeeds or fails otherwise still fails it (`decision_capture-guard-measured-at-load.md`).

  Live reads after: 0 and 0 (`after-live-*.json`). Same 33 and 19 tests, and every seam at the driver's count, plain and `-O` (52 of 52, `mutations.log`). Next at the 5:1 turn, by live reads: `probe_matched_gpr_property.py` (36), `probe_matched_gpr_property_evaluation.py` (38), `probe_div_capture_inputs.py` (256), `probe_div_policy.py` (620); `probe_m_statement_retention.py` read none unstable (`plan.md`).
  Slice p (`2026-12-10`, `SEMULITH-XTASK-0109`; on clean 61621ebb; evidence target/xtask/xt0109): `probe_div_method.py`'s synthetic controls judge the frozen copy too. The 5:1 turn, after `LAB-BENCH.2` a to d and `P4-SYSTEM.23` f1. **What measuring found.** `live_reads.py` counted 160 live reads, a floor, since 104 child processes are not traced (`live-reads-before.json`): the template authenticated the live default case's 106 reviewed files, a population the probe pinned, and copied them; one control re-read the copy's declaration against the live `schema/matched-case.sexp`. In clones of 61621ebb each of six damaged live states refused the probe whole (table). **The change.** The template is slice n's frozen copy as slice o's builder makes it, its four prepared inputs built inside the copy, plus the method's two modules beyond `code.txt`; the copy's method review takes the frozen case `rv64gc-signed-div-truncation-v2` as its retained case (`RETAINED_CASE_ID` rewritten, singular, before the synthetic capture; its measured pins after, as before), and the population guard counts the copy's own 90 files. The control that withdraws the declaration's control id does it in a child rooted at the copy (`withdraw_control`), as `declare_control` writes one. The real-tree arm, the 42 cases' manifests against the method, stays live by design. Same 24 tests and the same mutation losses, so the driver does not change. **Measured in clones** (`before-*.txt`, `after-*.txt`):

  | Damaged live state | Before | After |
  | --- | --- | --- |
  | none | `rc=0` 24 / 0 | `rc=0` 24 / 0 |
  | `state.sexp` garbled | 0 tests run | the real-tree arm's 42 subtests error |
  | `definitions/riscv/m.sexp` deleted | 0 tests run | the real-tree arm's 42 subtests fail |
  | the profile's `references.sexp` garbled | 0 tests run | the real-tree arm's 42 subtests fail |
  | the default case's `guest.elf` deleted | 0 tests run | the real-tree arm fails on that case alone |
  | `schema/references.sexp` deleted | 0 tests run | the real-tree arm's 42 subtests fail |
  | `schema/matched-case.sexp` garbled | 0 tests run | the real-tree arm's 42 subtests error |

  In process the class setup and the 23 synthetic controls open no live file (`attribute-method.txt`); the 140 live reads left are the real-tree arm's, and 49 frozen files are read (`live-reads-after.json`). Both probes' GREEN arms and every seam match the driver's lines, plain and `-O` (46 of 46, `mutations.log`).
  Slice o (`2026-12-09`, `SEMULITH-XTASK-0108`; on clean 2a6fd39c; evidence target/xtask/xt0108): `probe_div_command.py`'s synthetic controls judge the frozen copy slice n made, and the copy builds its own inputs. The 5:1 turn, after `P4-SYSTEM.23` b1, b3, c, d and e. **What measuring found.** `live_reads.py` counted 50 live reads, a floor, since 24 child processes are not traced (`live-reads-before.json`): every runtime copied the default case's 87 reviewed files from the live tree, and `synthesize_reference` authored the guest through modules rooted there. In clones of 2a6fd39c each of six damaged live states refused the probe whole (table). **Found, and owned here.** Since `P4-SYSTEM.23` c the retention probe built its four prepared inputs with the live preparer over the live tree, so a garbled `state.sexp` or a deleted `m.sexp` again refused all 12 of its controls, undoing slice n. Its frozen copy had never held the guest's expectation, the profile override or the override's schema, which that preparer read live. And the case reader validates a copy's declaration against the live `schema/matched-case.sexp`, so `declare_control` read it in every control of both probes. **The change.** One builder, in `probe_div_command.py` beside the helpers three probes already share: a runtime is the frozen data and the live code (`code.txt`); the four prepared inputs are built by the copy's own preparer in a root of the frozen data and held to the reviewed bytes, `build/` holding what only the preparer reads (the override and its schema frozen from 40518d3b, the expectation a generated copy `make sources` writes at its pin); `synthesize_reference` authors, and `declare_control` declares, inside the copy. 18 of the 20 controls run on the frozen case `rv64gc-signed-div-truncation-v2`, which the child now names (its offline evaluation had defaulted to the tools' default case). Two stay the live tree's by design, named: the default case's retained declarations against their regeneration, and its retained capture. The retention probe uses the builder. Same 20 and 12 tests and the same mutation losses, so the driver does not change. **Measured in clones** (`before-summary.txt`, `after-summary.txt`; the command probe, then the retention probe):

  | Damaged live state | Before | After |
  | --- | --- | --- |
  | none | `rc=0` 20 / 0; `rc=0` 12 / 0 | `rc=0` 20 / 0; `rc=0` 12 / 0 |
  | `state.sexp` garbled | 0 tests run; 0 tests run | the two live arms error; `rc=0` 12 / 0 |
  | `definitions/riscv/m.sexp` deleted | 0 tests run; 0 tests run | the two live arms error; `rc=0` 12 / 0 |
  | the profile's `references.sexp` garbled | 0 tests run; `rc=0` 12 / 0 | the two live arms error; `rc=0` 12 / 0 |
  | the default case's `guest.elf` deleted | 20 errors; `rc=0` 12 / 0 | the two live arms error, naming the regeneration step; `rc=0` 12 / 0 |
  | `schema/references.sexp` deleted | 0 tests run; `rc=0` 12 / 0 | the two live arms error; `rc=0` 12 / 0 |
  | `schema/matched-case.sexp` garbled | 0 tests run; 0 tests run | the two live arms error; `rc=0` 12 / 0 |

  In process the 18 synthetic controls and the retention probe's 12 open no live file (`attribute-*.txt`); the 50 live reads left are the two live arms', the default case's reviewed package. With `state.sexp` garbled those arms read `canonical GC assembler context is unavailable or invalid`, without the file's name: `matched_gpr_image.py` raises it `from None`, and every case's manifest pins that module, so it is recorded here, not changed. Book: `capture-plan.md` and `canonical-division.md` said 19 tests a mode, true until a43b-2b (2026-11-02); they say 20 and name the frozen copy. Next at the 5:1 turn: `probe_div_method.py`, whose runtime is still a live copy of the default case.

<a id="acceptance-rows-13q"></a>

- [x] slice q **ROOT CAUSE** — both probes copied or opened the live dossier: `python3 -B scripts/live_reads.py scripts/probe_div_authorities.py` → 15 live reads, the same 15 for `probe_div_capture_review.py` (`target/xtask/xt0110/live-div_*.json`); `grep -c '^before .* rc=1' target/xtask/xt0110/damage.log` = 10, both probes in all five damaged states.
- [x] slice q **ADDRESSED** — `grep -c '^after .* rc=0' target/xtask/xt0110/damage.log` = 12: both probes pass in the undamaged clone and in the same five damaged ones; `after-live-div_*.json`: 0 live reads each; `owner.log`: `probe_div_command.py` `rc=1` in each of the five, so a damaged live file is still named.
- [x] slice q **NO REGRESSION** — `tail -1 target/xtask/xt0110/mutations.log` → `52 of 52 match`: every seam of both probes at the driver's pinned count, plain and `-O`; `DIV-CAPTURE-REVIEW: 33 tests / 0 failures / 0 errors` and `DIV-AUTHORITIES: 19 tests / 0 failures / 0 errors`, plain and `-O`; `PROFILE-CONSISTENCY: ok (5 profile dossier(s) internally consistent)`.
