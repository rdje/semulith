# P4-SYSTEM ordinary history — part 52

Ordinary, directly readable task history: the complete record of the closed unit `.22` f4 and its
acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0447` on top of commit
`a35b2f9a57f90814898b94ac1fd1f55974bc9800` (2 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for each record
and one for each row span; earlier closed records are in parts 13–51 and the retained live-containment records. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.22` g, SEMULITH-P4-0447.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .22 f4 | 2649 | `e89229fb8610a412ae73863a10c702ddbc2d1a1c7f9096bb3c31498b2885fb16` |
| acceptance rows .22 f4 | 846 | `3801913f18df5e8421d544e86fb920a3494cc48ff043762fa33e04c8be82a6b2` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-52.md)   # a span, by its line range
```

<a id="22-f4"></a>

### .22 f4 / SEMULITH-P4-0446: the 55 privileged files run three-way, and the external campaign holds every applicable file (completed)

Feature 3 of 5 after XTASK-0109 (evidence `target/p4-system-22/f3`, `f4-trial.log` and the recorded run's log). **Measured:**
391 of 391 files in 23 suites (324,577 slots, 116 s), semulith's signature and trap counts equal Sail's in every one.
**A suite nobody had named.** The first run held 386 files, the probe's own total. But the probe reads the sparse clone, so
it only ever judged suites someone had already chosen. A census of all 83 suites at the pin found `Zmmul` (5 files) in no
`requires`, no `excludes` and no document, while `RVI-M` 11.1.3 says "M implies Zmmul". The probe, the clone, the runner and the gate row
take it now, and the 386 earlier rows are byte-identical. No other suite's required extensions follow from the unit's. That was read by
hand, 17 suites by name alone because their files are not in the clone; slice g makes the report check every suite.
**As f3 left it, 47 of the 55 passed.** Two `satp_access` files failed against Sail alone: the matched override says `Svbare`
is not supported, while `state.sexp` declares MODE 0, so Sail ignored each Bare write. The privileged suites now carry an
overlay that declares it. The base override is wrong too and stays until `.24`, because the 42 credited cases were captured
under it. In the other 6 only the control pair differed, in the cause of a misaligned atomic: spike reports address-misaligned
(4, 6), Sail and semulith an access fault (5, 7), and the architecture allows both (`D-ATOMIC-MISALIGN`). **The latitude is
narrow:** a cause is read as Sail's only for that pair, with the trap record's mode, epc and tval equal and tval misaligned;
seven arms hold it, six of them differences that stay mismatches. The record's note names the 6 files and their 18 causes, so
`agree` never hides one. **The schema** refused a privileged file's name; its pattern now takes `<Suite>_<what>-<nn>.S`.
**Found by the prechecks and fixed:** `gate_report.py --covers-at` left a folder's generated files out silently, so for
`definitions` it gave a digest no record holds; it refuses by name now. Its own control read `definitions` whenever `schema`
had changed, and would have failed any commit that changes `schema`. The token inventory had no place for a pattern only the frozen
copy still states (`RETIRED`). The record passed the family's per-part ceiling, raised once by decision
(`decision_profiles-part-ceiling-for-the-complete-campaign.md`).
**Room:** the closed `.22` f3 record and rows move verbatim to `archive/P4-SYSTEM-51.md`.

<a id="acceptance-rows-22-f4"></a>

## acceptance-rows-22-f4

- [x] `.22` f4 **ROOT CAUSE** — before: GS `the campaign record does not hold the 55 privileged files`; through f3's runner 47 of 55 pass, 2 fail on Sail's `Svbare`, 6 on the control pair's misaligned-atomic cause; `schema/act4.sexp` refused `Svbare_Svbare_Smode-00.S`.
- [x] `.22` f4 **ADDRESSED** — `run_act4_campaign: recorded profiles/rv64gc-lab-v0/act4.sexp (391 test rows)`, `391 pass / 0 fail`; GS `Open axes (1 of 10)`, `G-REGRESSION` green with 23 suites required.
- [x] `.22` f4 **NO REGRESSION** — `run_act4_campaign --self-test: 33 pass / 0 fail`, six differences near the latitude each still a mismatch; `probe_schema_token_facets` 8 of 8, the frozen copy's old pattern kept beside the new one; the 331 unprivileged rows as f3 recorded them; `probe_act4_applicability --self-test: 23 pass / 0 fail`, `Zmmul` refused without M.

