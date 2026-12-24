# P4-SYSTEM ordinary history — part 54

Ordinary, directly readable task history: the complete bodies of the closed leaves `.15` and `.23`, retained verbatim from
`docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0450` on top of commit
`12b99218b4a341062f9e152dedda67211851a737` (2 contiguous spans, in source order, one anchor each). The live tree keeps each leaf's ID, its status and
one pointer; earlier closed records are in parts 13–53 and the retained live-containment records. Relative links inside the
retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed
records verbatim into an ordinary archive part is the task family's standing mechanism (decision_containment-reset,
2026-10-21); `.25` b, SEMULITH-P4-0450.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| leaf .15 | 15366 | `33ca9594d58a6b841e158edc34efaebe5911d0186da1949bd5e9753368a17b44` |
| leaf .23 | 11843 | `b0a7eac8399dc6b5463b070e75f4197df2e6174ed5f76f862954cafa9d6403cd` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-54.md)   # a span, by its line range
```

<a id="leaf-15"></a>

- ID: `P4-SYSTEM.15` — **regression over the complete profile** — `G-REGRESSION`
  Status: `done` (`2026-10-29`, `SEMULITH-P4-0317`: G-REGRESSION green, 5 of 5 kinds; opened by `.10`'s design brief
  `2026-10-06`, `SEMULITH-P4-0068`; execution began `2026-10-26` as feature 2 of 5 under
  `decision_alternate-port-and-features.md`)
  Goal: the validator-mutation suite over the unit's tables, and an external directed suite run
  against it.
  Slice a (`2026-10-26`): the pinned riscv-arch-test RV64I suite (`P2-SCALAR.5`'s campaign, 51 generated
  tests) run against this unit's model through `scripts/run_act4_campaign.py --profile rv64gc-lab-v0`,
  with the unit's own DUT pieces under `profiles/rv64gc-lab-v0/act4/`, recorded as `act4.sexp` and
  declared as the `external` evidence kind; slices b–d: the M/A/F/D/C suites, the validator-mutation
  campaign over the two wrong full-table GC models, a workload suite.
  Slice a result (`2026-10-26`, `SEMULITH-P4-0298`; owned on clean 4b0b680a; evidence target/p4-system-15/a):
  `scripts/run_act4_campaign.py` takes `--profile UNIT` (rv64i stays its default, every existing command line and
  the rv64i record unchanged): the unit's model through `semulith run --profile=UNIT`, Sail through the unit's
  materialized override, spike with the unit's ISA and privilege strings (`rv64gc`, `msu`), the record at
  `profiles/UNIT/act4.sexp`. The GC unit's DUT pieces are rv64i's three files with headers that say why the same
  minimal configuration is honest under the I suite (its bodies carry no CSR, fence.i or FP instruction; an
  undeclared feature compiles its framework machinery out and claims nothing about the model). **A defect owned
  mid-slice:** the first GC run refused with `no store crossings parsed` — `semulith run` accepted
  `--trace-stores` with `--profile=rv64gc-lab-v0` and silently ignored it (the GC branch returned before the
  store-trace block). The GC run now records every successful data store at the environment boundary through a
  recording environment (the pattern the GC run loop already uses to count fetches) and prints it in the one
  spelling the campaign's extractor reads; measured: the same test on both models gives byte-identical store
  traces (17,018 lines). The campaign: 51 test files, 17,017 signature slots, `51 pass / 0 fail`, every HTIF verdict
  pass, every signature equal to the Sail-derived one, spike agreeing with Sail (the control pair), in 45 s;
  the record `profiles/rv64gc-lab-v0/act4.sexp` (`ca64f00f54d55f2d…`) passes RECORD-SCHEMA rule 13 (its counts re-derived
  from its rows). gate.sexp declares it as the G-REGRESSION `external` evidence and the open row now names what
  remains (the M/A/F/D/C suites, a workload suite, the validator-mutation campaign): the GS report reads
  `G-REGRESSION … 3 of 5 required kinds evidenced — open: `workload`, `validator-mutation` | **incomplete**; external `profiles/rv64gc-lab-v0/act4.sexp` verified `yes``. External tests with Sail-derived expectations — one semantics answering twice, never a second
  independent semantics (EVD-04); the RV64I suite exercises the base, not M/A/F/D/C.
  Slice b result (`2026-10-26`, `SEMULITH-P4-0299`; owned on clean 75ad6943; evidence target/p4-system-15/b):
  the same pin's M, Zaamo, Zalrsc and Zca suites join the campaign. The sparse clone gained their paths at the
  unchanged commit (`fetch_act4.sh` adds them to an older clone and counts each suite at the pin: M 13, Zaamo 18,
  Zalrsc 4, Zca 32); the runner takes `--suites` (default `I`, so rv64i's command lines and 51-row record are
  unchanged), finds a test in its suite directory by its file stem's prefix, lists every sparse path it ran in
  the record's `suite` block and refuses a `--record` short of any selected suite; the record schema's test-file
  pattern admits `<Suite>-<mnemonic>-<nn>.S` (the token-facet probe's closed inventory refused the new
  pattern until it had a reviewed example — `Zaamo-amoadd.d-00.S` — and the gate's facet mutation counts
  hold). Each suite declares its own march (`rv64im_zicsr_zifencei`,
  `…_zaamo`, `…_zalrsc`, `…_zca`; the pinned LLVM 21 clang accepts all four) and the environment needs no
  feature macro for them. The campaign: 118 test files, 39,568 signature slots, `118 pass / 0 fail`, every HTIF
  verdict pass, every signature equal to the Sail-derived one, spike agreeing with Sail, in 105 s; the record
  (`fe71c5c629f9a09d…`) passes RECORD-SCHEMA rule 13; the GS report keeps G-REGRESSION at `3 of 5 required kinds evidenced — open: workload, validator-mutation`. Not run, each
  with its reason in the evidence statement: F and D (their own DUT configuration with `TEST_FLEN 64`), the two
  Misalign suites (the pinned environment instantiates no trap handler without `STANDARD_SM_SUPPORTED`, and the
  profile traps a misaligned data access — a trapping test would hang; they need DUT pieces that declare the
  trap path, their own slice).
  Slice c result (`2026-10-27`, `SEMULITH-P4-0300`; owned on clean a5211959; evidence target/p4-system-15/c):
  the same pin's F and D suites join the campaign (acquired at the unchanged commit: F 84, D 116 files; `fetch_act4.sh`
  counts them). The environment reads two things the integer suites never needed: `F_SUPPORTED`/`D_SUPPORTED` from
  the unit's `rvtest_config.h` (it sets `mstatus.FS` before a test and selects `fsw`/`fsd` for the FP signature
  macros — the profile implements F and D, D-GC-COMPOSITION, so declaring them is honest) and `TEST_FLEN` per file
  (the width a test was written for, baked into its data layout and signature stride: 64 for D, 32 otherwise — the
  runner's `TEST_FLEN` table). Each suite declares its own march (`rv64if_zicsr_zifencei`, `rv64ifd_zicsr_zifencei`).
  Measured first that the declaration changes no integer test: the 118 I, M, Zaamo, Zalrsc and Zca rows of the
  new record equal slice b's (compare_rows.py: 117 byte for byte, the last one but for the closing parenthesis). The campaign: 318 test files, 316,016 signature
  slots (F 137,313, D 139,135), `318 pass / 0 fail`, every HTIF verdict pass, every signature equal to the Sail-derived one,
  spike agreeing with Sail, in 510 s; the record (`610658cc3025ceac…`) passes RECORD-SCHEMA rule 13; the GS report keeps
  G-REGRESSION at `3 of 5 required kinds evidenced — open: `workload`, `validator-mutation``. Still not run, with its reason in the evidence statement: the two Misalign suites
  (no trap handler without `STANDARD_SM_SUPPORTED`; the profile traps a misaligned data access).
  Slice d result (`2026-10-27`, `SEMULITH-P4-0301`; owned on clean 42eebb78; evidence target/p4-system-15/d):
  the validator-mutation campaign over the complete profile's tables (EVD-09), `crates/semulith-verify/src/
  mutate_rv64gc.rs`. Every mutant is DATA the one evaluator consumes: the generated `definition_rv64gc` table
  with one row changed — a sibling row's effect (`EffectOf`, operand lists checked equal), `Nop`, the row removed
  (`Remove`), or one of the two replay controls (`model_rv64gc::Model`). Thirty designated wrong behaviours over
  I, M, A, F, D, C, Zicsr and the privileged architecture; the detector is the corpus rule's own vocabulary
  (per-step pc, mode, x-register changes, the run's failure): a guest whose trace under the mutant differs from
  its production trace. The census (168 guests × 30 mutants, 4 s): 28 detected — `mret-nop` by 70 guests,
  `zext-addi` 61, `csrrw-as-csrrs` 56, `c-j-nop` 18, `ecall-nop` 16, `fmv-x-d-nop` 11, `fmv-x-w-nop` 10, the
  rest by 1–6, FP mutants through the guests that move FP results, classes, comparisons or conversions into x
  registers — and **two not**, the campaign's finding: `fle-d-as-feq` (d-compare exercises `fle.d` once, with
  2.0 against 1.0, where ≤ and = both answer 0) and `c-sub-as-xor` (c-alu exercises `c.sub` once, subtracting 1
  from a minuend whose bit 0 is set, where − and ^ agree). Both are pinned as `KNOWN_GAPS`: a third gap fails
  the test, and so does a gap a new guest closes until the pin moves — slice e owns closing them (two guests
  or two added instructions with spec-derived expectations). gate.sexp declares the test as the
  `validator-mutation` evidence; the GS report moves G-REGRESSION to `4 of 5 required kinds evidenced — open:
  `workload``. The comparison rule has no suppression knob to misuse — EVD-09's second half stays the base
  profile's mutate arm. `run_rv64gc::run_guest_over` is `pub(crate)` for the campaign (its one new seam).
  Slice e result (`2026-10-27`, `SEMULITH-P4-0302`; owned on clean 3b16d1e9; evidence target/p4-system-15/e): the two
  gaps closed with one discriminating instruction each. d-compare gains `fle.d x21, f1, f2` (1.0 ≤ 2.0 answers 1 where
  feq.d answers 0); the step is the expectation tool's own derivation of the extended source, appended to the tracked
  record in the record's style (instructions 36, fetches 72), and `derive_rv64gc_expectations.py --check-owned` reads
  the 42 owned records byte-identical. c-alu's staged definition (`stage_gc_c_corpus.py`) gains `c.li x11, 3; c.sub x8,
  x11` (0 − 3 = −3 where xor gives 3), budget 18, hand checkpoints x8 = −3 and x11 = 3; the staging tool re-derived
  its record (28 guests, 37 forms, 433 declared boundaries, 714 parcels). The fixture is regenerated (168 guests); the
  census reads 30 of 30 detected — `fle-d-as-feq` by d-compare at step 35, `c-sub-as-xor` by c-alu at step 17 — and
  the campaign's pin is empty (a new gap fails the test). gate.sexp's validator-mutation statement names the gaps and
  their closing; the GS report keeps G-REGRESSION at `4 of 5 required kinds evidenced — open: `workload``.
  Slice f result (`2026-10-27`, `SEMULITH-P4-0303`; owned on clean d0f37d83; evidence target/p4-system-15/f): the
  workload suite, the last open G-REGRESSION kind. Four compiled, self-checking, freestanding C workloads under
  `profiles/rv64gc-lab-v0/workload/` — `wl-integer` (M through 64- and 32-bit multiply, divide and remainder: 211
  instructions, 111 compressed, mul/mulh/mulhu/div/divuw/divw/remu in the ELF), `wl-memory` (insertion sort, a
  bitwise CRC32, a packed-struct width tour, a pointer chase: 357 / 136), `wl-float` (F and D with exactly
  representable operands — fmadd.d, fsqrt.d, fdiv.d, fmul.s, flt/feq, fcvt both ways, fclass.d, moves between
  files: 173 / 81) and `wl-calls` (Ackermann, recursive Fibonacci, a dispatch table, a nine-argument chain: 207 /
  109) — built by the pinned toolchain at -O2 for rv64gc on the laboratory's HTIF and signature conventions
  (`wl-start.S`, the workload's own `wl-link.ld`: the ACT4 script's stack reservation is a location-counter bump
  ld.lld does not honour for the next output section, so code and stack shared bytes). Every expected value is
  derived from the C abstract machine in `scripts/derive_workload_constants.py` (arbitrary-precision integers,
  IEEE binary64/binary32 through struct) and checked against the sources before every build — the first
  derivation of `wl-memory`'s struct tour was typed by hand and wrong, caught by both references failing the same
  check (the control pair agreeing on the fail): the checker exists because of it. Operands pass through an
  opaque barrier so the ELF carries the operations the source names (at -O2 clang had folded `mulhu_tour` away).
  `scripts/run_workload_campaign.py` runs them three-way through the ACT4 runner's measured helpers and records
  `profiles/rv64gc-lab-v0/workload.sexp` (schema `schema/workload.sexp`; RECORD-SCHEMA rule 15 re-derives its
  counts and closes its vocabulary, six new self-test arms): 4 workloads, 32 signature slots, `4 pass / 0 fail`,
  every HTIF verdict pass, every signature equal to the Sail-derived one, spike agreeing with Sail, in 91 s; the
  runner's five controls green. **Not yet declared in gate.sexp — a finding owned by slice g:** declaring the kind
  made the GS report generator's own self-test miss (its not-applicable control appends a `workload` form to a copy
  of the REAL manifest and expects the kind count to rise, true only while the kind is open), and the six-line fix
  to `scripts/gate_report.py` lapsed credit `CR-GC-M-1`: the credited M case's retained dependency manifest pins
  the generator among its 60 inputs (`manifest input scripts/gate_report.py: SHA256 differs` — REQ-GC-M fell back
  to `planned`). The generator is reverted byte for byte; the open row states the record exists and why it is not
  declared; the GS report stays `4 of 5 required kinds evidenced — open: `workload`` (5 of 10 axes open). Slice g:
  re-capture the M case against the changed generator, or a ruling that report generators are not measurement
  inputs (then a re-pin procedure) — raised to the director. Carded (`a-report-generator-pinned-as-a-measurement-
  input.md`). Also found: the pinned Misalign suites are generated for `MISALIGNED_LDST: true` and are not
  applicable to a profile that traps misaligned data accesses (the open row says so).
  Slice e-b (`2026-10-28`, `SEMULITH-P4-0311`; on clean 1199c775; evidence target/p4-system-15/e-b): the granted push's
  boundary refused — `make ci` red at its `check` leg, `cargo fmt --all -- --check` failing on the two files slice e wrote
  (`crates/semulith-verify/src/mutate_rv64gc.rs` and its `tests.rs`, last touched by d0f37d83); nothing was sent. Root cause:
  neither the commit gate nor the focused set runs rustfmt or clippy over the workspace (`grep -ciE 'fmt|clippy'` over the
  focused set's 28 entries and the project registry = 0), so a crate edited outside xtask can drift until the push boundary,
  360 commits later. Fixed by formatting only: the token difference is 33 trailing commas and one pair of closure braces (a
  token diff of before and after), neither file pinned by a retained manifest; `make check` then green (fmt, clippy at
  deny-warnings, `cargo test --all` 510 passed, 0 failed). ROUTING EVIDENCE for the prevention, which is XTASK's (the focused
  set lives in `xtask/src/main.rs`): measured above — rustfmt is in no commit-time check — and its cost, `cargo fmt --all --
  --check` under a second; the focused set gains it as `XTASK.10`, the way `XTASK.7` added API-DOCS.
  Slice g result (`2026-10-29`, `SEMULITH-P4-0317`; evidence target/p4-system-15/g): the workload kind declared —
  `(evidence (axis G-REGRESSION) (kind workload) (record "profiles/rv64gc-lab-v0/workload.sexp"))` in place of the open
  row, the Misalign applicability note moved onto the external row; GS: `G-REGRESSION … 5 of 5 required kinds evidenced
  … green`, `Open axes (4 of 10)`. Unblocked by `.14` a44-2b: no current capture pins the report generator (the M case
  is invalidated until v4, which a44-4 captures after this slice, so v4 pins the final generator). The generator's
  not-applicable control no longer assumes the kind is open in the real manifest: it first removes every live
  (G-REGRESSION, workload) evidence form at its parsed span (`S.forms_with_spans`), then asserts +1 against that bare
  copy (`gate_report --self-test: 24 pass / 0 fail` before and after the declaration). The leaf is done.
  Acceptance: every mutation class detected on the rv64gc corpus; the external suite's verdicts
  recorded per test.

<a id="leaf-23"></a>

- ID: `P4-SYSTEM.23` — **the CSR set the pinned architecture requires**
  Status: `done` (`2026-12-10`, `SEMULITH-P4-0436` to `0444`; opened `2026-11-16` by `.22`'s f brief, `SEMULITH-P4-0433`;
  `decision_the-csr-set-meets-its-pinned-minimum.md`)
  Defect: `D-CSR-SET`'s committed minimum of 33 omits `mvendorid`, `marchid` and `mimpid`, each of which "must be readable in any implementation", and `mconfigptr`, which "must be implemented". It also omits `senvcfg`, which a hart with S-mode has. And the state table makes `menvcfg.FIOM` WPRI, where the chapter allows read-only zero only without S-mode or with `satp.MODE` always Bare (`RVP-MACHINE` §2.1.1.2 to §2.1.1.4, §2.1.1.17, §2.1.1.18; `RVP-SUPERVISOR` §11.1.1.10). **Reproduce:** `python3 -B target/p4-system-22/f-brief/measure_csr_access.py`: the engine traps each read where Sail and spike answer. `measure_fiom.py`: after writing 1, `menvcfg` reads 0 on the engine and 1 on both references. **Impact:** a guest reading these registers traps on the lab where a conforming hart answers, and SBI 2.0's base extension, the P6 firmware contract (`D-SBI`), returns the three ID registers to the kernel. Under the ACT4 privileged config, the framework's boot takes a trap the reference does not, and the signature hides it.
  Goal: the set is 38. The four ID and configuration registers are read-only and read 0, and a write to one traps. `senvcfg` holds a writable FIOM, with its other bits WPRI, and so does `menvcfg`. The engine, the state table, the expectations author and the pinned reference agree on each access.
  Acceptance: a tracked probe holds the engine and Sail to each access, reads and writes, with a RED control (the engine's trap today). `mcountinhibit`, the 58 performance monitor registers and `tselect` stay out by the architecture's own optionality, and the reference row names Sail's `mcountinhibit` and `tselect` as residuals.
  Order: before `.22` f3 and h. Slice a measures what moves with the set first: the contract obligation OB-CSR-SET and whether it needs a new contract version, the CSR-SET case and its credit, the author's reserved list (`probe_csr_author_engine.py` names `senvcfg` and `mconfigptr`), and the manifest's open item, owned by this leaf, so the report cannot read `passed` without it.
  Slice a (`2026-11-16`, `SEMULITH-P4-0436`): the manifest opens G-OBLIGATIONS, owned by `.23`, and the report reads 3 of 10 axes open. **Measured, what moves:** OB-CSR-SET is a member of the frozen contract v0, pinned by hash, so the larger set is a new obligation in a contract version 5 that supersedes it, as v1, v2 and v4 did. All 42 credited cases' dependency manifests pin `state.sexp`, `profile.sexp` and the expectations author, and none pins `gate.sexp` or the contract files. A dry run on an archive of HEAD that changes `state.sexp` by one byte lapses 42 of the 46 credits and leaves the 4 selection credits current. **So the rest of `.23` is a window like version 1's:** b, the change: the state table, `D-CSR-SET`, REQ-D-CSR-SET, contract v5, the engine, the author's reserved list and a tracked probe holding engine and Sail to each access. Then the 42 credits are declared again under new ids, captured once each and re-issued, as `.20` f1 to f3 did. Then the recorded runs measured on the new engine. Then the item closes.
  Obligation (`2026-11-24`, `SEMULITH-GU-0026`, `decision_legacy-cases-retire-with-the-next-recapture.md`): slice b's window,
  which re-declares the 42 credited cases, also moves `matched_gpr_property.py`'s defaults off the two legacy cases
  and retires them under the superseded-cases rule, with the probe arms that name them.
  Slice b brief (`2026-12-07`, `SEMULITH-P4-0437`, evidence `target/p4-system-23/b-brief`): the map of what moves. The
  state table holds the 33 rows (`profiles/rv64gc-lab-v0/state.sexp:63-646`), duplicated in `profile.sexp:27`. FIOM sits
  inside `menvcfg`'s `wpri_62_0`, and `mhartid`'s read-only-zero field is the pattern for the four ID and configuration
  registers. The engine's tables are generated (`state_rv64gc.rs` by `gen_state.py`: 26 storage owners, 33 elements),
  and its access logic is `privilege.rs` (`permitted`, `csr_read`, `csr_write`, `write_legalized`). A write to 0xF11 to
  0xF15 already traps by the address's read-only bits. Hand-written counts break with the set:
  `contract_boundary_rv64gc/reset.rs:83` and OB-GC-ENV-RESET's `csr_owners 26`. The expectations author
  (`derive_rv64gc_expectations.py`) codes its CSR knowledge by hand: initial values, reads, the `menvcfg` write rule and
  the address map. `probe_csr_author_engine.py`'s reserved list holds `senvcfg` and `mconfigptr`. OB-CSR-SET is a member
  of frozen v0, checked by `CHK-CSR-SET-POS/NEG`. No tracked probe compares the engine with Sail per CSR; the `.22` f
  brief's prototypes run the engine, Sail and spike from binaries present here. The CSR-SET case cannot be renewed
  unchanged as `.20`'s were: its declaration names all 33 and 53 witnesses, so its guest gains the new ones. Plan, in
  the shape of `.20`'s window: b1 retires the 42 credits the change lapses (their requirements `planned`, each
  recoverable at that commit), so no gate ever reads a lapsed credit. b2 is the model: the five rows and FIOM in the
  state table and the profile, `D-CSR-SET` at 38, the regenerated module, `privilege.rs`, the author and its reserved
  list, and contract v5, with OB-CSR-SET superseded for the 38 (and OB-GC-ENV-RESET with it if the owner count moves),
  REQ-D-CSR-SET re-pointed and the hand-written counts. b3 is the tracked probe, holding the engine and Sail to each
  access of the 38 and of the reserved CSRs, reads and writes, in PROFILE-CONSISTENCY's seam; b1's engine is its RED
  control. Then c declares the 42 cases again under new ids and retires the two legacy cases, moving
  `matched_gpr_property.py`'s defaults; d captures each once; e re-issues the credits; f re-measures the recorded runs.
  `mcountinhibit`, the 58 performance-monitor registers and `tselect` stay out, and the reference row names Sail's
  `mcountinhibit` and `tselect` as residuals. The live file had reached 128,172 of its 131,072 bytes, so the closed
  `.22` f brief, f1 and f2 records and rows move verbatim to `archive/P4-SYSTEM-44.md`.
  Slice b1 design, settled `2026-12-07` before its code (evidence `target/p4-system-23/b1`, `plan.md`): the brief's b1
  and b2 merge, as `.20` a did. The 42 credits are retired in the commit that lapses them, each with its lapse reason,
  because retiring current credits early would record a reason that is not yet true. The pinned chapters fix each row.
  `mvendorid` (0xF11) is a 32-bit read-only register and `marchid` (0xF12) an MXLEN-bit one; both, and `mimpid` (0xF13),
  "must be readable in any implementation" and may read 0 (RVP-MACHINE §2.1.1.2 to §2.1.1.4). `mconfigptr` (0xF15) "must
  be implemented" and may be zero (§2.1.1.17). Each gets `mhartid`'s read-only-zero field, and a write traps by the
  address's read-only bits. `menvcfg.FIOM` (bit 0) becomes writable, since the chapter allows read-only zero only
  without S-mode or with `satp.MODE` always Bare (§2.1.1.18). `senvcfg` (0x10A, SXLEN-bit, RVP-SUPERVISOR §11.1.1.10)
  holds a writable FIOM, with its other bits WPRI, the extensions they serve being absent. The state table, the
  profile's list and `D-CSR-SET` read 38. The engine's tables are regenerated, and `privilege.rs` changes only where the
  tables cannot express an access. The author gains the five, the `menvcfg` rule and the `senvcfg` rule, and its
  reserved list drops `senvcfg` and `mconfigptr`. Contract v5 supersedes OB-CSR-SET with OB-CSR-SET-V5 for the 38, and
  OB-GC-ENV-RESET with its own V5 if the owner count moves, REQ-D-CSR-SET naming OB-CSR-SET-V5 (RECORD-SCHEMA's rule 16
  refuses a requirement that names a superseded obligation; a historical mirror resolves only a statement),
  `CHK-CSR-SET-POS/NEG` and the reset boundary's counts. The credits that lapse are removed and their requirements
  recorded `planned`, and the probes that predict the real tree are re-predicted. Measured on the working tree, the plan
  grows by one case: once v5 supersedes OB-CSR-SET, RECORD-SCHEMA's rule 16 refuses a requirement naming it and
  REQUIREMENT-STATUS reports `case rv64gc-csr-set-v4 binds OB-CSR-SET to REQ-D-CSR-SET, which does not name it` 53
  times, so the unit that lands v5 cannot keep the CSR-SET case unchanged. The call: b1 also grows `csr-set.s` to the 38
  (the five reads, a refused write on a read-only identity register, and FIOM set and read back through menvcfg and
  senvcfg), judges it three ways (the author, the lab fixture, Sail) before declaring, and declares `rv64gc-csr-set-v5`
  on contract v5 while the predecessor leaves listed on `retired-cases.md`
  (decision_a-predecessor-leaves-when-its-successor-is-declared.md); retiring the case without a successor would strand
  the review tools' and probes' CSR-SET arms. The other 41 keep their declarations until c renews them.
  Slice b3 design, settled `2026-12-08` before its code (evidence `target/p4-system-23/b3`, `measure.py`): the probe is
  `scripts/probe_csr_engine_sail.py`, in PROFILE-CONSISTENCY beside CSR-AUTHOR-ENGINE. One guest per CSR and mode, the
  38 and the author probe's ten reserved, from M, S and U: the reset value read, then zero, all ones and the two
  alternating patterns written and read back, each access under a handler that returns by `mret`. Each trace is read as
  one outcome per access, so a trap on one side cannot shift the rest. The measurement found 13 differences beyond the
  five b1 fixed, none a defect: WARL choices (`mstatus.MPP`'s reserved 2, the counter-enable HPM bits), WLRL codes
  (`mcause`, `scause`), `mie`'s M-level enables, Zicntr disabled in the matched configuration (five counters), and
  `mcountinhibit` and `tselect`. The probe names each with its latitude, and a named access that agrees fails as stale.
  Gate controls: two through Sail's published keys (`vendorid` 1; `medeleg` bit 0 not delegatable), two through the
  list. `writable_fiom` false is no control: Sail refuses it with Sv39, b1's rule. The engine-side RED is b1's parent,
  built once from `b11ec8d0` in a heavy slot. Where the pinned Sail is absent (hosted CI), every arm reads its skip.
  Slice c design, settled `2026-12-08` before its code (evidence `target/p4-system-23/c`, `plan.md`): every declaration
  pins `matched_gpr_property.py`, `capture_div.py` and `review_div_capture.py`, so the tools' defaults move first and the
  declarations follow. `CASE_ID` and `M_FORMS_CASE_ID` name `rv64gc-m-forms-v9`, the credited M case's successor, and the
  two legacy cases retire, as decided (`decision_legacy-cases-retire-with-the-next-recapture.md`). The 41 are declared one
  id on under contract v5, the authority read fresh, the prepared pins re-derived, overlays and alternatives following;
  `rv64gc-csr-set-v5` is declared again in place. 40 predecessors leave with their effect and walk files, listed from
  `de59798e`; `rv64gc-m-forms-v8`, the method and policy reviews' captured default, stays until its successor is captured,
  as `.20` f1 kept `rv64gc-m-forms-v7`. The probes are restated for the window.
  Slice d design, settled `2026-12-08` before its code (evidence `target/p4-system-23/d`, `plan.md`): each of the 42
  is captured once from c's commit through the guarded capture, then the 12 configuration effects and the walk are
  measured again and the outcome records written last. A clone made between a declaration and its capture holds none
  of a declared case's inputs, so the regeneration step rebuilds them from the declaration's pins. The probes leave the
  capture window. The credits and the method review's rows, which name this commit, are e's.

