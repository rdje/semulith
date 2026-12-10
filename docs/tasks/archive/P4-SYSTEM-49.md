# P4-SYSTEM ordinary history — part 49

Ordinary, directly readable task history: the complete record of the closed unit `.23` e and its
acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0444` on top of commit
`bae03887d95e436c2c187fcfaaf9886e766eaf8d` (2 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for each record
and one for each row span; earlier closed records are in parts 13–48 and the retained live-containment records. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.23` f2, SEMULITH-P4-0444.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .23 e | 2226 | `fb3f28bad513ce9d919de7682994d219e8ead4a7e0839a92167cfb8d5abef6ca` |
| acceptance rows .23 e | 1395 | `b325b99b540b88642e02a4a3af76e1483c8005a657761066b59808f4d94d7f18` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-49.md)   # a span, by its line range
```

<a id="23-e"></a>

### .23 e / SEMULITH-P4-0442: the 42 credits re-issued, and the last predecessor leaves (completed)

Feature, per the design above (evidence `target/p4-system-23/e`). **The credits:** the 42 b1 retired, re-issued from
their last text at `b11ec8d0`, each one id on and naming its successor; measured and receipt pins re-derived from d's
captures, policy pins re-read. `CR-D-CSR-SET-5` binds `OB-CSR-SET-V5` and states its own limitation (68 witnesses: each
of the 38 CSRs once, the FIOM bit in `menvcfg` and `senvcfg`, four alias pairs, FS Dirty with SD, the refused writes
and accesses in M, S and U). REQUIREMENT-STATUS reads 46 implemented and 2 not applicable, 46 of 46 credit records
current. **The reviews:** the method review's default is `rv64gc-m-forms-v9` with its own pins, its 42 rows naming c's
and d's commits; `rv64gc-m-forms-v8`, the last predecessor, leaves, listed on retired-cases.md from `de59798e`. Equal to
the rehearsal on the real tree: the 42 method reviews (each successor authenticates 4,207 B more than its predecessor,
CSR-SET 58,218 B more), the read-limit boundaries, the policy review's 42 lines. **The gate:** the 42 G-TRACE rows
return under the successors and the new ids, each statement checked against its case (only CSR-SET's moved: 213 steps,
68 witnesses, the control at 186); G-STATE, G-TRACE and G-OBLIGATIONS close: 3 of 10 open. **The probes** return to
their credited predictions, ported from `b11ec8d0`; PROFILE-CONSISTENCY's derived-status arm reads 37 again. **The
book:** the window notes go and the examples are measured again on the successors, each output unchanged (SVADE's alternative census and its walk's first PTE read, SSTC's census, 210 guests each). **Found:** the claim-scope
page named two open axes since `.23` a, when the report read 3 and from b1 6, and no check reads that sentence; at d
five book commands still named cases that had left the tree (two method examples, the SVADE census and walk, the SSTC
census), each measured again on its successor at e; two sentences c's callouts covered are true again. **Room:** the closed `.23` c and d records and rows move verbatim to `archive/P4-SYSTEM-48.md`,
the CHANGELOG head's 8 oldest entries to `shard-0433`.

<a id="acceptance-rows-23-e"></a>

## acceptance-rows-23-e

- [x] `.23` e **ROOT CAUSE** — at d's commit `9964e697`: `CREDIT-RECORDS: rv64gc-lab-v0: 4 credit(s), 4 current`; `REQUIREMENT-STATUS: ok (… 42 planned, 4 implemented, 2 not-applicable; 43 case(s), 0 credited, 0 declared, 4 of 4 credit record(s) current)`; GS `Open axes (6 of 10)`; claim-scope.md named 2 open; `STALE-COMMANDS: 5 live command(s) name an absent case` (`target/p4-system-23/e/red-*.out`).
- [x] `.23` e **ADDRESSED** — `CREDIT-RECORDS: rv64gc-lab-v0: 46 credit(s), 46 current`; `REQUIREMENT-STATUS: ok (… 46 implemented, 2 not-applicable; 42 case(s), 42 credited, 0 declared, 46 of 46 credit record(s) current)`; GS `Open axes (3 of 10): G-REGRESSION, G-PORTABILITY, G-RELEASE`; `grep -c '11 of 11 legs satisfied; credited by' target/p4-system-23/e/policy-every-real.out` = 42; `STALE-COMMANDS: 0 live command(s) name an absent case`; a fresh clone of the staged tree: `46 implemented, 2 not-applicable; 42 case(s), 42 credited, 0 declared, 42 captured with no receipt here, 4 of 46 credit record(s) current, 42 unavailable here; 0 drift, 0 finding(s`, and the three GEN-UNTRACK.13 consumers `rc=0` (`target/p4-system-23/e/fresh-*.out`, `fresh-check.log`).
- [x] `.23` e **NO REGRESSION** — `grep -vc 'rc=0' target/p4-system-23/e/probes-final.txt` = 0 over 18 probes; arms `grep -c MISS target/p4-system-23/e/arms.log` = 0; `cargo test -p xtask` `47 passed; 0 failed`.

