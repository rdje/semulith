;; gate.sexp — rv64gc-lab-v0's evidence manifest for the CPU-SYSTEM gate (P4-SYSTEM.10 slice b).
;; Validate with:
;;   python3 scripts/check_sexp_schema.py gate.sexp schema/gate.sexp
;; Read by scripts/gate_report.py --gate GS, which VERIFIES every declaration here against the
;; tree and holds the list of kinds each axis requires; GS-REPORT.md is its derived output.

(gate (id "CPU-SYSTEM") (profile "rv64gc-lab-v0")
  (statement "The processor gate over the complete declared profile, including its environment contract (ROADMAP.md P4). The open items below were measured by the P4-SYSTEM.10 design brief's census (2026-10-06) and each is owned by a leaf of P4-SYSTEM."))

(evidence (axis G-REGRESSION) (kind directed)
  (test (file "crates/semulith-verify/src/run_rv64gc/tests.rs") (fn "every_guest_matches_its_expectations"))
  (statement "The directed corpus: every tracked guest runs on the engine and its change-observations match the expectations derived spec-side before either engine ran (EVD-05)."))
(evidence (axis G-REGRESSION) (kind external) (record "profiles/rv64gc-lab-v0/act4.sexp")
  (covers (path "crates/semulith-core/src") (sha256 "350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec"))
  (covers (path "definitions") (sha256 "bb41ed1e87971950a5a83991981edfd88c7108dba39007f5f330bbbe4892c16a"))
  (covers (path "profiles/rv64gc-lab-v0/act4") (sha256 "a01cf94e2965fcc811512672d1799b5a654ef40fb6f72774956cebba0df1fdfb"))
  (requires "tests/rv64i/I")
  (requires "tests/rv64i/M")
  (requires "tests/rv64i/Zaamo")
  (requires "tests/rv64i/Zalrsc")
  (requires "tests/rv64i/Zca")
  (requires "tests/rv64i/F")
  (requires "tests/rv64i/D")
  (requires "tests/rv64i/Zcd")
  (requires "tests/rv64i/Zicsr")
  (requires "tests/rv64i/Zicntr")
  (requires "tests/rv64i/Zifencei")
  (excludes (path "tests/rv64i/Misalign") (why "generated for MISALIGNED_LDST true, and this profile traps a misaligned data access"))
  (excludes (path "tests/rv64i/MisalignD") (why "generated for MISALIGNED_LDST true, and this profile traps a misaligned data access"))
  (excludes (path "tests/rv64i/MisalignF") (why "generated for MISALIGNED_LDST true, and this profile traps a misaligned data access"))
  (excludes (path "tests/rv64i/MisalignZca") (why "generated for MISALIGNED_LDST true, and this profile traps a misaligned data access"))
  (statement "The pinned riscv-arch-test suites I, M, Zaamo, Zalrsc, Zca, F and D (318 generated test files, 316,016 signature slots) built with the laboratory's own DUT pieces for this unit and run on this unit's model: every HTIF verdict pass, every signature equal to the Sail-derived one, spike agreeing with Sail as the control pair (P4-SYSTEM.15 slices a–c, re-measured on the version-1 engine at P4-SYSTEM.20 slice g; the F and D suites with F_SUPPORTED/D_SUPPORTED declared and each file's own TEST_FLEN, 32 or 64). External tests with Sail-derived expectations — one semantics answering twice, never a second independent semantics (EVD-04). Not run: the Misalign suites, whose tests need the framework's trap handler the DUT pieces do not instantiate — and not applicable: they are generated for MISALIGNED_LDST true, and this profile traps misaligned data accesses. Required and not yet run (P4-SYSTEM.21 slice b): Zcd, Zicsr, Zicntr and Zifencei, 13 files testing instructions the profile decodes; P4-SYSTEM.22 runs them."))
(evidence (axis G-REGRESSION) (kind validator-mutation)
  (test (file "crates/semulith-verify/src/mutate_rv64gc/tests.rs") (fn "every_designated_mutant_is_detected_by_the_corpus"))
  (statement "The validator-mutation campaign over the complete profile's tables (P4-SYSTEM.15 slice d, EVD-09): 30 designated wrong behaviours across I, M, A, F, D, C, Zicsr and the privileged architecture, each a copy of the generated table with one row changed (a sibling's effect, Nop, the row removed, or one of the two replay controls), run under every one of the 168 tracked guests and compared with the production trace in the corpus rule's own vocabulary. All 30 are detected by at least one guest. Slice d found two the corpus could not tell apart — fle.d exercised only where <= and = agree, c.sub only where - and ^ agree — and pinned them; slice e closed both with one discriminating instruction each (d-compare's fle.d 1.0 <= 2.0, c-alu's c.sub 0 - 3), and the pin is empty: a new gap fails the test. The comparison rule has no suppression knob to misuse (EVD-09's second half is the base profile's mutate suite arm)."))
(evidence (axis G-REGRESSION) (kind generated)
  (test (file "crates/semulith-core/src/fp/tests.rs") (fn "every_spec_side_fixture_holds"))
  (statement "The generated numeric fixtures: the seeded spec-side cases from scripts/gen_fp_vectors.py, each result and flag set derived by the exact-rational authority, held by the model layer (P4-SYSTEM.7)."))
(evidence (axis G-REGRESSION) (kind generated)
  (test (file "crates/semulith-verify/src/m_vectors/tests.rs") (fn "every_generated_vector_holds_through_the_engine"))
  (statement "The generated M vectors: every M instruction over edge and seeded operands, the expected rd from scripts/gen_m_vectors.py's exact-integer reference (RVI-M §11.1, Table 1 by name), run through the engine's decode, guard and operators (P4-SYSTEM.11); the table gated by M-VECTORS."))
;; G-TRACE lists every credited case, its record read from evidence/, with no dossier copy (decision_dossier-copies-retire-at-the-next-window.md; P4-SYSTEM.14 a49-3).
;; In the CSR set's window (P4-SYSTEM.23 slice c) it lists the M case, kept until slice e; the 40 others left with their cases,
;; and slice e restores them under their successors, which d captured (the 38-CSR successor joins at e too).
;; Version 1's window (P4-SYSTEM.20 f3) restored each row under its case's successor and its re-issued credit.
(evidence (axis G-TRACE) (kind experiment) (experiment "rv64gc-m-forms-v8")
  (statement "The M case: 33 instructions, 25 finite witnesses (the 13 M forms and the 12 Table 1 cells), a wrong-quotient control observed diverging at step 12. Its measured record and matched-gpr-v1 verification graph are read from evidence/rv64gc-m-forms-v8/: baseline, byte-identical repeat, every input and observation pinned. Evidence only while CR-GC-M-6 (REQ-GC-M) is current (P4-SYSTEM.14 a49-3). Finite evidence, not proof."))
(evidence (axis G-REPLAY) (kind determinism)
  (test (file "crates/semulith-verify/src/run_rv64gc/tests.rs") (fn "every_guest_re_executes_identically_from_cold_reset"))
  (statement "Every guest re-executes identically from cold reset: the run is a function of the definition and the program."))
(evidence (axis G-REPLAY) (kind snapshot)
  (test (file "crates/semulith-verify/src/snapshot_rv64gc/tests.rs") (fn "every_gc_guest_resumes_through_json_with_identical_steps_state_memory_and_fetches"))
  (statement "Every tracked guest is split at three boundaries through JSON snapshots; continued steps, fetch totals, complete final CPU state and memory equal uninterrupted execution, with the same typed laboratory refusals. Reservation/wait effects, TLB slots/FIFO and corrupted/foreign/missing-state refusals have additional controls. This is laboratory snapshot evidence, not board/device or independent ISA validation."))
(evidence (axis G-REPLAY) (kind replay-bundle)
  (test (file "crates/semulith-verify/src/replay_rv64gc/tests.rs") (fn "every_gc_guest_bundle_roundtrips_and_replays_all_recorded_receipts"))
  (statement "Every tracked guest records and replays a self-contained JSON bundle: complete CPU/memory/fault-policy input, explicit no-external-event policy, trace, fetch/model-error receipts and a digest of the complete final checkpoint. Additional controls discriminate trace fields, aggregate/final receipts, foreign identities, invalid states and bounds; four system cases use the real CLI. This demonstrates laboratory reproducibility, not independent ISA correctness or board/device replay."))

(evidence (axis G-REPLAY) (kind reduction)
  (test (file "crates/semulith-verify/src/reduce_rv64gc/tests.rs") (fn "both_controls_reduce_and_replay_the_exact_original_paired_difference"))
  (statement "Both declared full-profile control models reduce with the exact original paired-step difference retained, then replay the deterministic search and both complete reduced-run receipts from self-contained JSON. Mixed 16/32-bit images, a trailing data byte, typed faults, capped search, single-chunk minimality witnesses and damaged record controls have additional tests; both models and capped records use the real CLI. This is bounded laboratory reproducibility, not independent ISA correctness or board/device replay."))

(evidence (axis G-REGRESSION) (kind workload) (record "profiles/rv64gc-lab-v0/workload.sexp")
  (covers (path "crates/semulith-core/src") (sha256 "350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec"))
  (covers (path "definitions") (sha256 "bb41ed1e87971950a5a83991981edfd88c7108dba39007f5f330bbbe4892c16a"))
  (covers (path "profiles/rv64gc-lab-v0/workload") (sha256 "0dd528bc205d12b61184c630e8295f46affc910b0b85a6643e53ec55301e6b51"))
  (statement "The workload suite (P4-SYSTEM.15 slices f and g): four compiled, self-checking, freestanding C workloads under profiles/rv64gc-lab-v0/workload/ — integer (M through 64- and 32-bit multiply, divide and remainder), memory, calls and float — built by the pinned toolchain and run three ways, each judged against its Sail-derived signature (4 pass / 0 fail; spike against Sail as the control pair); re-measured on the version-1 engine at P4-SYSTEM.20 slice g. Compiled programs with Sail-derived expectations: one semantics answering twice, never a second independent semantics (EVD-04). Declared in slice g, once the M case's capture no longer pinned the report generator current (P4-SYSTEM.14 a44-2b)."))
(evidence (axis G-PORTABILITY) (kind aarch64) (record "profiles/rv64gc-lab-v0/portability.sexp")
  (covers (path "crates/semulith-core/src") (sha256 "350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec"))
  (covers (path "definitions") (sha256 "bb41ed1e87971950a5a83991981edfd88c7108dba39007f5f330bbbe4892c16a"))
  (covers (path "crates/semulith-verify/src/guests_rv64gc.rs") (sha256 "71cfe2a0b9edcd950c1197ee5e1dd72f15390027a6d65dd6a314797a2fc0ac6b"))
  (statement "P4-SYSTEM.17 slice a, re-measured at P4-SYSTEM.18 slice a and on the version-1 engine at P4-SYSTEM.20 slice g: the native leg on this host (cargo test --all) and the fixture digest manifest over the unit's 210 guests; the record is frozen from the run's own logs and digests by scripts/check_portability.sh --profile rv64gc-lab-v0 --record, re-derivable on any host (the legs report that host)."))
(evidence (axis G-PORTABILITY) (kind x86-64) (record "profiles/rv64gc-lab-v0/portability.sexp")
  (covers (path "crates/semulith-core/src") (sha256 "350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec"))
  (covers (path "definitions") (sha256 "bb41ed1e87971950a5a83991981edfd88c7108dba39007f5f330bbbe4892c16a"))
  (covers (path "crates/semulith-verify/src/guests_rv64gc.rs") (sha256 "71cfe2a0b9edcd950c1197ee5e1dd72f15390027a6d65dd6a314797a2fc0ac6b"))
  (statement "P4-SYSTEM.17 slice a, re-measured at P4-SYSTEM.18 slice a and on the version-1 engine at P4-SYSTEM.20 slice g: the same suites and the same manifest under x86-64 — Rosetta 2 translation on this host, byte-identical to the native digest (the native x86-64 leg is the hosted run's, the next row); the record is frozen from the run's own logs and digests by scripts/check_portability.sh --profile rv64gc-lab-v0 --record, re-derivable on any host (the legs report that host)."))
(evidence (axis G-PORTABILITY) (kind x86-64) (record "profiles/rv64gc-lab-v0/hosted-matrix.sexp")
  (covers (path "crates/semulith-core/src") (sha256 "350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec"))
  (covers (path "definitions") (sha256 "bb41ed1e87971950a5a83991981edfd88c7108dba39007f5f330bbbe4892c16a"))
  (covers (path "crates/semulith-verify/src/guests_rv64gc.rs") (sha256 "71cfe2a0b9edcd950c1197ee5e1dd72f15390027a6d65dd6a314797a2fc0ac6b"))
  (statement "The hosted portability run 43659032609 on commit becb13cc8ea0: `cargo test --all` natively on ubuntu-latest (x86_64) and macos-latest (arm64), 542 tests passed on each, and the digest manifest over the unit's 210 guests byte-identical on both and equal to this host's record; Miri and big-endian powerpc64 green in the same run. Frozen from the run's own files by scripts/hosted_matrix.py --record."))
(evidence (axis G-PORTABILITY) (kind miri) (record "profiles/rv64gc-lab-v0/portability.sexp")
  (covers (path "crates/semulith-core/src") (sha256 "350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec"))
  (covers (path "definitions") (sha256 "bb41ed1e87971950a5a83991981edfd88c7108dba39007f5f330bbbe4892c16a"))
  (statement "P4-SYSTEM.17 slice a, re-measured at P4-SYSTEM.18 slice a and on the version-1 engine at P4-SYSTEM.20 slice g: the pinned nightly's Miri over semulith-core, natively and on big-endian powerpc64 (the cross-endian leg); the record is frozen from the run's own logs and digests by scripts/check_portability.sh --profile rv64gc-lab-v0 --record, re-derivable on any host (the legs report that host)."))
;; G-RELEASE: the named release decision, held to this unit, this version and this dossier's digest, and `accepted`
;; to the report (decision_a-release-decision-is-held-to-the-report.md; P4-SYSTEM.18 slice c2b). Version 0's decision
;; (decision_release-rv64gc-lab-v0.md) stands at commit 194437d6; this row names version 1's (P4-SYSTEM.20 slice h), which
;; stands at commit 88a438c7. The limits below are what version 1 is NOT evidence for, and they hold for version 2; the
;; report lists them.
(evidence (axis G-RELEASE) (kind decision) (record "docs/decisions/decision_release-rv64gc-lab-v0-version-1.md")
  (statement "The release decision for version 1: accepted, as finite evidence within the declared limits, pinned to the dossier's digest and verified by this report at every commit."))
(limit (statement "Finite evidence on named inputs: the model agrees with the pinned reference on the declared observations of the programs the evidence names, and no more (`EVD-01`). Each credit's own limits stand."))
(limit (statement "One hart. No board, no boot, no multicore and no weak-memory exploration: the profile declares one hart, and multicore is `MC-MULTICORE`'s."))
(limit (statement "One reference. The cases are matched against `sail-riscv` 0.14, whose lineage is unexamined, and the arch-test suites and workloads carry Sail-derived expectations with spike as the control pair: agreement, not independent confirmation (`EVD-04`)."))
(limit (statement "Past the reference, and uncredited: `wfi`'s stall and the fetches it withholds, and faults injected at a chosen suboperation. A reader who holds that those must be witnessed reads `REQ-GC-PRIV-INSNS` and `REQ-GC-PARTIAL-PROGRESS` as `partial`."))
(limit (statement "The ABI statement holds for what the pinned compiler builds. The retained assembly guests and the arch-test suites are tagged soft-float on purpose, because they make no calls across the ABI."))
(limit (statement "Device regions are a contract held by fixtures. Contract version 4 admits declared device regions, and its checks realize them over a fixture's FIFO-shaped register and a census of every read the 210 guests make; the laboratory declares no region, and no board composes this processor yet (`P5-BOARD.13`)."))
(limit (statement "No interrupt source: MSIP, MTIP and MEIP read zero (`OB-GC-ENV-INTERRUPT-SOURCES-V2`), and every retained reference configuration turns the machine interrupts off, so `mie`'s machine bits are compared with no reference (`decision_csr-write-three-producers.md`). A board with a timer or an interrupt controller needs a later version that names its sources, once `P6-LINUX` selects its firmware."))
(limit (statement "The native x86-64 leg is one hosted run, 43659032609, on a commit whose engine, definitions and guests match this dossier's; between pushes, Rosetta translation on an arm64 host carries it."))
(limit (statement "Not a conformance or compatibility claim: nothing here is certified by RISC-V International, and nothing is claimed about any physical implementation."))

;; What version 2's window holds open, each owned (P4-SYSTEM.21 slice a; decision_the-applicable-arch-test-suites.md). Version 1
;; was accepted at commit 88a438c7 on a G-REGRESSION measure that counted kinds, and the pinned arch-test commit holds suites
;; the profile decodes and the campaign never ran. The decision above is version 1's, so it does not stand for version 2.
(open (axis G-REGRESSION) (owner "P4-SYSTEM.22")
  (statement "The campaign record holds neither the Zcd, Zicsr, Zicntr and Zifencei suites, 13 files that now pass three-way but are not recorded, nor the 55 privileged files that apply to the profile by their headers, which need the privileged DUT configuration (decision_the-applicable-arch-test-suites.md)."))
(open (axis G-RELEASE) (owner "P4-SYSTEM.22")
  (statement "Version 2 has no release decision yet."))
;; P4-SYSTEM.23 (decision_the-csr-set-meets-its-pinned-minimum.md): the profile's CSR set is below its pinned architecture's
;; minimum, so the requirement it is credited against states less than the architecture requires.
(open (axis G-OBLIGATIONS) (owner "P4-SYSTEM.23")
  (statement "42 requirements read planned: their credits were retired at P4-SYSTEM.23 b1, when the CSR set grew to its pinned minimum of 38 (contract version 5), because every case pins state.sexp. Slices c to e declare, capture and re-issue them; the four with nothing to run stand implemented (decision_the-csr-set-meets-its-pinned-minimum.md)."))
(open (axis G-STATE) (owner "P4-SYSTEM.23")
  (statement "The four state requirements read planned: their credits were retired with the 38 others at P4-SYSTEM.23 b1. Slice c declared and d captured their cases again, and e re-issues them."))
(open (axis G-PORTABILITY) (owner "P4-SYSTEM.23")
  (statement "The three portability records cover crates/semulith-core/src and the generated guest table by digest, and P4-SYSTEM.23 b1 moved both: the state module grew to 38 CSRs and the CSR-SET guest to 213 steps. Slice f measures the native x86-64 and AArch64 runs and the Miri plan again on the grown set."))
(open (axis G-TRACE) (owner "P4-SYSTEM.23")
  (statement "No matched case is credited while P4-SYSTEM.23 moves the CSR set: b1 declared the CSR-SET successor rv64gc-csr-set-v5 and its predecessor left with its G-TRACE row; slice c declared the other 41 again under new ids, and 40 predecessors left with their rows, the M case's staying until its successor is credited; d captured all 42 once, and e re-issues their credits, restores the 41 rows under the successors and moves the M case's to its successor."))
