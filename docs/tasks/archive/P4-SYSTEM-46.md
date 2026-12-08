# P4-SYSTEM ordinary history — part 46

Ordinary, directly readable task history: the complete record of the closed unit `.23` b1 and its acceptance rows,
retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0440` on top of commit `8234ccc1f84bb3640ae2f8bf89663f744d29ccda`
(2 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for the record and one for the
row span; earlier closed records are in parts 13–45 and the retained live-containment records. Relative links inside the
retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving
closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.23` c, SEMULITH-P4-0440.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .23 b1 | 4121 | `cde54c09bcf37ca0eee4156c5672cee6544b668668df8f1cdfd60b45a1297547` |
| acceptance rows .23 b1 | 2215 | `40e9a3744ce999dd7d33088e484fecd2c9d75c860133f6f8d39504dea5e8d3cc` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-46.md)   # a span, by its line range
```

<a id="23-b1"></a>

### .23 b1 / SEMULITH-P4-0438: the CSR set is the pinned minimum of 38, under contract version 5, and the CSR-SET case moves with it (completed)

Feature 4 of the next five, after XTASK-0101 (evidence target/p4-system-23/b1, `plan.md`). **The model.** `state.sexp` gains
`mvendorid`, `marchid`, `mimpid` and `mconfigptr`, each with `mhartid`'s read-only-zero field, and `senvcfg` with a writable
FIOM. `menvcfg`'s `wpri_62_0` splits into `wpri_62_1` and FIOM. The profile's list and `D-CSR-SET` read 38: 31 storage owners
behind 38 names. `make sources` regenerates `state_rv64gc.rs` (`CSR_COUNT` 31, 38 elements, 146 fields), and STATE-GEN is `ok`.
`gen_state.py`'s header derives its count, and the frozen fixture's four snapshots hold their pins. `privilege.rs` does not
change: the tables express every access, and a write to 0xF11 to 0xF15 traps by the address's read-only bits. **Contract
version 5** supersedes OB-CSR-SET with OB-CSR-SET-V5 and OB-GC-ENV-RESET with OB-GC-ENV-RESET-V5 (31 owners), and
REQ-D-CSR-SET names the successor. The registry's checks follow as `CHK-CSR-SET-V5-*` and `CHK-GC-ENV-RESET-V5-*`, and the
reset boundary's table gains the five owners. **The author** gains the five, the `menvcfg` STCE-and-FIOM rule and the
`senvcfg` rule. It reproduces all 42 owned guests byte for byte (`--check-owned`). The counter-author probe's masks follow, and
GUEST-GEN gains a RED arm for `senvcfg`. **The credits.** Every case pins the state table, so 42 credits lapse (`manifest
input profiles/rv64gc-lab-v0/state.sexp: SHA256 differs`). They are removed in this commit and their requirements recorded
`planned`; they are recoverable at `b11ec8d0`. `gate.sexp` restates G-OBLIGATIONS and opens G-STATE, G-TRACE and G-PORTABILITY (whose three records cover the engine
and the guest table by digest), each owned by `.23`, and the report reads 6 of 10 axes open. The report's self-test
allows exactly the window's credit axes as unowned in its stripped copy (58 of 58). **The CSR-SET case moves in the same commit.** Under v5 the old case
binds a superseded obligation, a REQUIREMENT-STATUS finding 53 times. `csr-set.s` grows to the 38: the five reads, FIOM set
and read back in `menvcfg` and `senvcfg`, and a refused `csrrw` on each read-only identity register. That makes 213 steps
and 8 traps. Three judges agree before it is declared: the author (213 steps, 426 fetches), the lab fixture (`every_guest_matches_its_expectations` `ok`), and the pinned
Sail on the case's prepared configuration, `AGREE 213 declared steps`. `rv64gc-csr-set-v5` is declared on contract v5 with
68 properties: the 53 carried by alignment, each value held to the derivation, and 15 new. Three of the predecessor's
statements said "its reset value" for a CSR the program had already written, and the successor says what each reads. Its
prepared inputs verify four `equal`, and its 3 declarations are written. `rv64gc-csr-set-v4` leaves, listed on
`retired-cases.md` from `de59798e`, the last commit that tracked its whole capture (23 files, 266,403 B). Its three
reference files (15,926 B) go with it, and its G-TRACE row and its method row leave too. **Probes restated for the window**,
as `.20` f1 did: the effect, walk and overlay fixtures move to the successor; the policy probe reads its declaration until d
(`CSR_UNCAPTURED`); the status, dossier, case, property, method and input predictions follow. The statement trace names the 15 new witnesses (46 of 46). CSR-AUTHOR-ENGINE reads `120 write cases over 28 CSRs and 144 reserved accesses, 0 differ`, its two RED arms 6 and 144, all three pinned in PROFILE-CONSISTENCY. The author probe's reserved example moves from `mvendorid` to `mcountinhibit`, and it now also checks that `mvendorid` reads 0. `cargo test` caught two more pins the set moves: the reset boundary's cases (128 to 133) and the contract-scope check's names (the 38, under `CHK-CSR-SET-V5`). PROFILE-CONSISTENCY's derived-status arm reads the lapse count, 2, as in `.20`'s window. The book's P4
page, `ENVIRONMENT.md`, `DOSSIER.md`, three model pages and the decision record (its addendum) say so.

<a id="acceptance-rows-23-b1"></a>

## acceptance-rows-23-b1

- [x] `.23` b1 **ROOT CAUSE** — the set sat below its pinned minimum: at b11ec8d0 `git show HEAD:profiles/rv64gc-lab-v0/state.sexp | grep -c '^  (csr (id '` = 33, with no `mvendorid`, `marchid`, `mimpid`, `mconfigptr` or `senvcfg` row and FIOM inside `menvcfg`'s `wpri_62_0`; under contract v5, `requirement_status.py` read `case rv64gc-csr-set-v4 binds OB-CSR-SET to REQ-D-CSR-SET, which does not name it` 53 times (reqstatus.out, first run), so the case could not stay.
- [x] `.23` b1 **ADDRESSED** — `grep -c '^  (csr (id ' profiles/rv64gc-lab-v0/state.sexp` = 38; `STATE-GEN: ok (… sha256 c4d95c04975300a3)`; `REQUIREMENT-STATUS: ok (… 42 planned, 4 implemented, 2 not-applicable; 44 case(s), 0 credited, 1 declared, 4 of 4 credit record(s) current; 0 drift, 0 finding(s))`; `RECORD-SCHEMA: ok (42 record file(s) …)`; Sail on `rv64gc-csr-set-v5`'s prepared configuration `AGREE 213 declared steps`; `prepare_div_inputs.py --verify` four `equal`; `cargo test -p semulith-verify every_guest_matches_its_expectations` → `ok. 1 passed`; `CSR-AUTHOR-ENGINE: 120 write cases over 28 CSRs and 144 reserved accesses, 0 differ`; `STATEMENT-TRACE: rv64gc-lab-v0: 46 of 46`; `GC-CONTRACT-SCOPE: CHK-CSR-SET-V5-NEG holds (3 violating copies refused)`.
- [x] `.23` b1 **NO REGRESSION** — `derive_rv64gc_expectations.py --check-owned` → `42 guest(s) byte-identical` rc=0; `CREDIT-RECORDS: rv64gc-lab-v0: 4 credit(s), 4 current, 0 lapsed`; `DIV-POLICY-PROBE: 86 tests / 0 failures`, `DIV-CAPTURE-INPUTS: 80 tests / 0 failures`, `DIV-METHOD: 24 tests / 0 failures`, `REQUIREMENT-STATUS-PROBE: 29 tests / 0 failures`, `CONFIG-EFFECT: 14 tests / 0 failures`, `MATCHED-GPR-PROPERTY: 36 tests / 0 failures`, `MATCHED-GPR-CASE: 11 tests / 0 failures`, `REFERENCE-OVERLAY: 32 tests / 0 failures`, `WALK-TRACE: 16 tests / 0 failures`, `DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures`; `cargo test --workspace --exclude xtask --no-fail-fast` rc=0 (`301 passed` in semulith-verify); `cargo test -p xtask` `47 passed; 0 failed`; `GUEST-GEN --self-test: 417 pass / 0 fail`; `CONTRACT-FREEZE: ok (1 versioned unit(s), 6 version(s), 0 finding(s))`; `PROFILE-CONSISTENCY: ok (5 profile dossier(s) internally consistent)`.

