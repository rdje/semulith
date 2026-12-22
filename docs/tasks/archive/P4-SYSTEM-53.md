# P4-SYSTEM ordinary history — part 53

Ordinary, directly readable task history: the complete record of the closed unit `.22` g and its
acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0448` on top of commit
`6119843894ade81a3c803ce2df9a24e78bb532d9` (2 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for each record
and one for each row span; earlier closed records are in parts 13–52 and the retained live-containment records. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.22` h, SEMULITH-P4-0448.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .22 g | 1090 | `a27c9a2ba27fa2f50faf9d973446b18ebb345edf3c629091a614650e49b918d1` |
| acceptance rows .22 g | 842 | `d142da0ec8ac553a7f1db16194efe0d9d465d0f97b04adc7e9308462a2697e36` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-53.md)   # a span, by its line range
```

<a id="22-g"></a>

### .22 g / SEMULITH-P4-0447: the report judges every suite at the pin, not the ones a row names (completed)

Feature 4 of 5 after XTASK-0109 (evidence `target/p4-system-22/g`). **Root cause of the `Zmmul` miss:** the row was held to the
suites it named, and the probe read the clone's sparse paths, so both only ever saw suites someone had already chosen.
**Now** the probe reads all 1,098 test files at the pin from the clone's objects (`fetch_act4.sh` fetches the 17 suites it did not
hold, without checking them out) and writes `materials/act4-suites.sexp`: 83 suites, 151 distinct headers, 14,584 B. The
report judges each against the unit's facts, offline. **Damaged on purpose, each refused by name:** `Zmmul` left out, `Zmmul`
excluded with a reason, a sixth file at the pin, a suite that does not apply required, another pin, and a composed `B`,
whose implied names nobody has reviewed. The PMP suites needed four new params: with no PMP entry none applies.
**Room:** the closed `.22` f4 record and rows move verbatim to `archive/P4-SYSTEM-52.md`; `materials/` may hold 16 files.

<a id="acceptance-rows-22-g"></a>

## acceptance-rows-22-g

- [x] `.22` g **ROOT CAUSE** — before, `gate_report.py --gate GS --stdout` over a row without `tests/rv64i/Zmmul` read `| yes |`, `59 pass / 0 fail`, though its 5 files apply: `_suites_why` compared the record with the row's own `requires`, and the probe read the clone's sparse paths, `total 535 391 144` of 1,098.
- [x] `.22` g **ADDRESSED** — `gate_report --self-test: 60 pass / 0 fail`; the same row reads `**no** — 5 file(s) of tests/rv64i/Zmmul apply to the unit by their headers, and the row does not require it`; `materials/act4-suites.sexp lists 83 suites, 1098 files, 151 distinct headers`; both units' real rows read `| yes |`.
- [x] `.22` g **NO REGRESSION** — `probe_act4_applicability --self-test: 30 pass / 0 fail`, `run_act4_campaign --self-test: 33 pass / 0 fail`; `--list` names the same 391 files the record holds.

