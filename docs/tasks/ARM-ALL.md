# ARM-ALL: every Arm processor, all families

## Metadata

- Tree ID: `ARM-ALL`
- Status: `active`
- Roadmap lane: breadth of processors (`ROADMAP.md` §1, the row "Beyond RV64")
- Gate: none of its own; each processor has the gate of its unit
- Depends on: nothing. The first architecture is the work of `MCU-RP2040.1`
- Unlocks: boards with an Arm chip, from the micro:bit to the Raspberry Pi 5
- Created: `2026-12-29`
- Owner: repo-local workflow

## Goal

The director, on `2026-12-29`: "SEMULITH needs to support all Arm CPUs, I mean all families, no exceptions".

A program built for any Arm processor runs here on a model of that processor, and what the model does was compared with an independent judge.

## What there is

- Arm has sold hundreds of processors, and they share few architectures. An architecture says what a program sees. A processor adds the choices that the
  architecture leaves open, registers of its own, and its timing. So there is one engine for each architecture, and a processor is that engine with options.
- The manual of every architecture from Armv4 on is held: Armv4 to Armv6, Armv6-M, Armv7-M, Armv8-M, Armv7-A with Armv7-R, both states of Armv8-R, and the
  A-profile from Armv8 to Armv9.
- The manuals of 55 single processors are held, most of them since `2026-12-29`, on the six requests of this tree (`materials/requests.sexp`, with the answers).
  Not to be had from Arm: the Cortex-M35P, the Neoverse V2, the ARM1026EJ-S, and any processor before the ARM7DI. The book's page names what is missing.
- QEMU 11.1.1 is a judge for many of them: from the ARM926 and the SA-1100 to the Cortex-A76, the Cortex-A710 and the Neoverse V1, and of the small ones the
  Cortex-M0, M3, M4, M7, M33 and M55.

## Non-Goals

- No cycle-exact pipelines. A model counts the cycles that a manual states.
- No processor whose behaviour is guessed. Without its manual a processor may follow its architecture, and its page then says what is missing.
- No family is left out in silence. One that cannot be done yet stays in the table with its reason.

## Acceptance Criteria

- Each row of the table in the book's page "Every Arm processor" is done, or names what it waits for.
- Each engine was compared with an independent judge over random programs, exceptions included, without an unexplained difference.
- Planted mistakes show that the tests of each engine notice them.

## Task Tree

- ID: `ARM-ALL`
  Status: `active`
  Goal: every Arm processor, all families.
  Children: `ARM-ALL.1`, `ARM-ALL.2`, `ARM-ALL.3`, `ARM-ALL.4`, `ARM-ALL.5`, `ARM-ALL.6`, `ARM-ALL.7`, `ARM-ALL.8`, `ARM-ALL.9`

- ID: `ARM-ALL.1` — **Armv6-M: Cortex-M0, M0+ and M1**
  Status: `active`
  Goal: the engine `semulith-armv6m` and its unit for the Cortex-M0+. The work is `MCU-RP2040.1`. Then the options of the M0 and the M1, each with a comparison.
  Acceptance: `MCU-RP2040.1` is done; the M0 and the M1 have a row in the book.

- ID: `ARM-ALL.2` — **Armv7-M: Cortex-M3, M4 and M7**
  Status: `active`
  Goal: the engine `semulith-armv7m`. Slices: a, the whole-number instructions, exceptions, protection; b, the instructions for signal processing; c, the
  floating-point unit of the M4; d, programs as text; e, the unit of the Cortex-M4; f, the M3 and the M7, which adds double precision, caches and close memory.
  Acceptance: the comparison with QEMU for each of the three, and a unit with its own book for the M4.

  Slice a (`2026-12-30`, `SEMULITH-ARM-0002`; evidence target/cm4/a): **the engine for whole numbers**, the crate `semulith-armv7m`. `definitions/arm/v7m/` has
  266 encodings, each with its diagram, effect and cycles, and `scripts/gen_thumb2.py` makes the decoder and one function of each. It takes its base from
  the generator of Armv6-M. Written by hand are the arithmetic, both stacks and both levels of privilege, the exceptions with their priorities and
  faults, the protection of memory, the addresses of single bits, and the system registers. The timer is that of Armv6-M.

  Four things hold it. The tests have 96 functions, and one of them runs the instructions against a second reading of the manual, which was written
  from its decoding tables and not from the diagrams. `scripts/compare_armv7m.py` runs random programs state by state on the engine and on QEMU's
  Cortex-M4, exceptions, faults and privilege included. All encodings were compared bit by bit with the manual's diagrams. And the lines
  of the crate were changed one at a time, to see whether the tests notice.

  What these found: one wrong bit in an encoding, stores relative to the program counter that the manual calls undefined, the order in which a generated
  function reads and writes, two halves that were exchanged, a missing bit of the exception's number, a bit of the timer after a reset (wrong in the
  engine of Armv6-M too), `FAULTMASK`, which `MSR` could not clear, and two gaps in the table of coprocessor instructions (A5-30): the manual calls them
  undefined, and the engine reported a missing coprocessor. The programs of slice c showed that one, before this slice was in the repository. The later manual of the processor corrected its time for `MLA` and `MLS`.

  The definition is a folder of three files, for one file of it may have 64 KiB: `decision_definitions-family-rederivation`.

  Not here yet: the other instructions for signal processing (b), floating point (c), programs as text (d), the unit with its dossier and book (e). The registers for
  tracing, among them the cycle counter, read as zero.

  Slice b (`2026-12-30`, `SEMULITH-ARM-0003`; evidence target/cm4/b): **the instructions for signal processing**. 66 encodings came to `definitions/arm/v7m/`, so
  that all 69 of the DSP extension are there. Two registers are added or subtracted by halves or bytes in 36 ways, products of halves are added up, sums
  stop at the largest number, and the flags GE choose bytes. A processor without the extension, like the Cortex-M3, finds each of them undefined.

  The second reading of the manual has them too, written from its decoding tables with whole numbers, and it agreed with the definition at once. All
  encodings were compared with the manual's diagrams. The random programs for QEMU now clear the flag Q often: once set it stays, and before that
  change a wrong Q could have been hidden by an earlier one.

  Slice c (`2026-12-30`, `SEMULITH-ARM-0004`; evidence target/cm4/c): **the floating-point unit**. 53 encodings came to `definitions/arm/v7m/`, which now has all 385 of
  the Cortex-M4. `src/float.rs` has the arithmetic of single precision with whole numbers only: four ways of rounding, small numbers kept or made zero, and
  the six flags. `src/fpu.rs` has the registers, who may use them, and how those of an interrupted program are saved: at once, or late, when the
  exception's program first uses the unit.

  The arithmetic has a judge that is no model: this computer's own Arm processor. `examples/judge_float.rs` gives both the same operands, and 25 million
  cases gave the same results and flags. The tests keep fingerprints of that processor's answers, so they hold on every computer. The second reading of the
  manual has the instructions too. For everything around them there are the random programs against QEMU, with S0 to S31 and FPSCR in every state.

  What these found in the first version: a return has to ask with the rights of the program that goes on; what FPCCR has noted, and not the priority of now,
  decides whether the protection unit is asked when registers are saved late; and that their place is noted even if the frame could not be written.
  A longer run then found an encoding for which the engine reported a missing coprocessor and the manual says undefined; slice a has the repair.

  What QEMU does otherwise than the manual with the unit is named in `scripts/compare_armv7m.py`, and the programs keep away from them.

  Slice d (`2026-12-30`, `SEMULITH-ARM-0005`; evidence target/cm4/d): **programs as text**. `src/asm.rs` is an assembler for the Cortex-M3 and M4, on the base that the ones
  for the Cortex-M0+ and the AVR share, and `text_of` is its inverse. Both read the syntax and the diagram of a row, so they know the instructions that the
  processor has and no other. It follows an IT block: each instruction there carries its condition, and the assembler refuses a wrong one. It takes the short
  form where there is one, as the usual assemblers do.

  The shared base asks a language for the length of an instruction together with its address and with what is known so far, because here that decides
  which form is taken.

  LLVM's assembler read 175,735 of the texts and made the same instruction of each. It refuses 15,997 others: what the manual calls unpredictable,
  and conditions for which it has no text. None is different. Two mistakes came out this way: `TBH` has its shift in the manual, and a product takes the short form
  with its operands the other way round too.

  Slice e (`2026-12-30`, `SEMULITH-ARM-0006`; evidence target/cm4/e): **the processor is a unit**, `cortex-m4-lab-v0`: Arm's Cortex-M4 with its floating-point unit and the options that the
  nRF52833 has. Its dossier has 82 rules, of which the manuals leave 21 open, and 6 things that the processor expects of its surroundings. 27 programs with
  1,272 steps are its guests. The record of each was worked out by hand from Arm's manuals before the program ran, and names everything that a step changes.
  All 385 encodings run, and each of the 293 names that a program can write.

  Where the engine and a record differed, the record was wrong each time. The unit's book names the four kinds of mistake.

  Mistakes were planted in the tests as well. Three were not noticed at first: no guest reached for the addresses of single bits, which this chip does not have,
  and the test that names idle instructions looked neither behind an IT nor at an instruction that only ever faults. A step and a stricter test closed that.

  Known to differ from the chip, and in the book: an interrupt does not break off a list of registers or a division, nor does it overtake the beginning of another one.

- ID: `ARM-ALL.3` — **Armv8-M: Cortex-M23, M33, M35P, M52, M55 and M85**
  Status: `pending`
  Goal: first the M23 and the M33 without, then with the Security Extension; then the vector instructions (Helium) of the M52, M55 and M85.
  Acceptance: the comparison with QEMU's Cortex-M33 and M55.

- ID: `ARM-ALL.4` — **Armv8-A and Armv9-A in the 64-bit state: Cortex-A, Cortex-X and Neoverse**
  Status: `pending`
  Goal: a new engine for A64. Slices: the instructions for whole numbers; floating point and Advanced SIMD; exception levels and system registers; translation
  of addresses; the generic timer and the interrupt controller; the Cortex-A76 as the first processor; then what later versions add, SVE and SME among it.
  Acceptance: Linux boots to a shell on a board with a Cortex-A76.

- ID: `ARM-ALL.5` — **Armv7-A and Armv7-R: Cortex-A5 to A17, Cortex-R4 to R8**
  Status: `pending`
  Goal: the instruction sets A32 and T32 in full, floating point and Advanced SIMD, both kinds of memory system; the Cortex-A8 first. The same engine is the
  32-bit state of those Armv8-A processors that have one.
  Acceptance: Linux boots to a shell on a board with a Cortex-A8; the comparison with QEMU's Cortex-R5.

- ID: `ARM-ALL.6` — **Armv4 to Armv6: ARM7, ARM9, ARM10, ARM11 and StrongARM**
  Status: `pending`
  Goal: the engine of `.5` with the differences of its manual's appendices; the ARM926 first, because QEMU can judge it.
  Acceptance: the comparison with QEMU's ARM926 and ARM1176.

- ID: `ARM-ALL.7` — **Armv8-R: Cortex-R52 and R82**
  Status: `pending`
  Goal: the R52 on the engine of `.5`, the R82 on that of `.4`, each with its memory protection at two levels.
  Acceptance: the comparison with QEMU's Cortex-R52.

- ID: `ARM-ALL.8` — **before Armv4: ARM1 to ARM6 and their relatives**
  Status: `pending`
  Goal: the first processors, with addresses of 26 bits.
  Acceptance: set when the leaf begins. The ARM7DI can run in both ways, with 26 and with 32 address bits, and its data sheet is held.

- ID: `ARM-ALL.9` — **the processors one by one**
  Status: `pending`
  Goal: the table of all names in the book: architecture, options, manual, judge, state. SecurCore and the processors that other companies built under
  Arm's architecture belong to it. Each name is checked against its manual when its turn comes.
  Acceptance: no name without a state.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `ARM-ALL.1` | `active` | built and tested; it lands with the steps of `MCU-RP2040` |
| 2 | `ARM-ALL.2` | `active` | slice f: the M3 and the M7, which adds double precision, caches and close memory; done: the engine of the Cortex-M4, programs as text, its unit with a book |
| 3 | `ARM-ALL.3` | `pending` | completes the Cortex-M family |

## Decisions

- `2026-12-29`: one engine for each architecture, a processor is an engine with options; first the Cortex-M family, then the 64-bit processors, then Armv7-A and
  Armv7-R, then the rest (`docs/decisions/decision_every-arm-processor.md`).

## Open Questions

- Whether A32 with T32 and Armv7-M share one definition of their common instructions. Their encodings are the same, and their system sides are not.
- Which second judge there is for A64 beside QEMU.

## Blockers

- `.8`: no manual of the ARM1 to ARM6 was found.

## Verification Log

| Date | Leaf | Command | Result |
| --- | --- | --- | --- |
| `2026-12-29` | `ARM-ALL` | `python3 scripts/find_docs.py --vendor arm` in the corpus; `qemu-system-aarch64 -cpu help` | the manuals and the judges named above |
| `2026-12-30` | `ARM-ALL.2` a | the crate's tests; random programs against QEMU; lines changed in turn | 96 tests pass; 3,000 programs, 11,810,129 states, 0 differences; 8,798 of 8,798 changes noticed |
| `2026-12-30` | `ARM-ALL.2` b | the crate's tests; random programs against QEMU; the new lines changed in turn | 101 tests pass; 2,000 programs, 10,380,639 states, 0 differences; 2,496 of 2,496 changes noticed |
| `2026-12-30` | `ARM-ALL.2` c | the crate's tests; the arithmetic beside a real processor; random programs against QEMU; the new lines changed in turn | 134 tests pass; 25 million cases and 3,600 programs with 17,401,498 states, 0 differences; 2,979 of 2,979 changes noticed |
| `2026-12-30` | `ARM-ALL.2` d | the tests of the four crates; the text of the instructions to LLVM's assembler; every line of the assembler changed in turn | 146 tests pass; 175,735 instructions the same as LLVM's, 0 different; 804 of 804 changes noticed |
| `2026-12-30` | `ARM-ALL.2` e | the guests against their records; mistakes planted in the tests and the records; changes of the engine that only the guests judge; new random programs against QEMU | 154 tests pass; 39 of 39 mistakes caught; 1,477 of 2,311 changes of the engine noticed by the guests alone; 2,000 programs and 10,197,745 states, 0 differences |

## Commit Log

| Leaf | Commit | Carries |
| --- | --- | --- |
| `ARM-ALL` | `SEMULITH-ARM-0001` | the tree, its decision, the page in the book, six requests |
| `ARM-ALL.2` a | `SEMULITH-ARM-0002` | the crate `semulith-armv7m`, its definition, its generator and the comparison |
| `ARM-ALL.2` b | `SEMULITH-ARM-0003` | the DSP extension of Armv7-M |
| `ARM-ALL.2` c | `SEMULITH-ARM-0004` | the floating-point unit of the Cortex-M4 and the judge of its arithmetic |
| `ARM-ALL.2` d | `SEMULITH-ARM-0005` | the assembler for Armv7-M, its inverse and its comparison |
| `ARM-ALL.2` e | `SEMULITH-ARM-0006` | `profiles/cortex-m4-lab-v0/`, `docs/models/cortex-m4-lab-v0/`, and the guests' test |

`ARM-ALL.2` slice a (`2026-12-30`, `SEMULITH-ARM-0002`):

- [x] **ROOT CAUSE (the issue)** — no processor of Armv7-M had a model: `git ls-files crates/semulith-armv7m` named no file.
- [x] **FIX** — `definitions/arm/v7m/`, `schema/instructions-armv7m.sexp`, `scripts/gen_thumb2.py`, `crates/semulith-armv7m/`, `scripts/compare_armv7m.py`; `DEF-GEN` judges the generated module. The new crate uses the timer of `semulith-armv6m`; bit 2 of its control register now reads 1 from the reset on where there is no reference clock.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv7m` → `test result: ok. 96 passed; 0 failed`; `GEN-THUMB2 --self-test: 23 pass / 0 fail`; `ARMV7M-COMPARE --self-test: 8 pass / 0 fail`; 3,000 programs compared, 0 differences.
- [x] **NO REGRESSION** — `python3 scripts/gen_thumb.py --check` and `scripts/gen_avr.py --check` rc=0: both modules are byte for byte what they were; `GEN-THUMB --self-test: 28 pass / 0 fail`, `GEN-AVR --self-test: 24 pass / 0 fail`; `check-definition-gen --self-test` keeps every arm it had and has one more, `0 fail`.
- [x] **LOCKSTEP** — the tree and its row, the decision, the ownership map, the tool and doctrine tables, the book's page of the Arm processors and the reference of the crates, live documents.

`ARM-ALL.2` slice b (`2026-12-30`, `SEMULITH-ARM-0003`):

- [x] **ROOT CAUSE (the issue)** — `rg -c "extension dsp" definitions/arm/v7m/` gave 3 of the 69 encodings of the extension; the others were undefined.
- [x] **FIX** — 66 rows and 9 rules in `definitions/arm/v7m/`, their words in `schema/instructions-armv7m.sexp` and `scripts/gen_thumb2.py`, eleven functions in `crates/semulith-armv7m/src/arith.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv7m` → `test result: ok. 101 passed; 0 failed`; `GEN-THUMB2 --self-test: 24 pass / 0 fail`; 2,000 programs compared, 0 differences.
- [x] **NO REGRESSION** — every test of slice a passes unchanged; `python3 scripts/gen_thumb.py --check` rc=0.
- [x] **LOCKSTEP** — the tree and its row, the book's page of the Arm processors, live documents.

`ARM-ALL.2` slice c (`2026-12-30`, `SEMULITH-ARM-0004`):

- [x] **ROOT CAUSE (the issue)** — `rg -c "extension fp" definitions/arm/v7m/` gave 0: each instruction for the unit was a fault, as on a processor without it.
- [x] **FIX** — 53 rows in `definitions/arm/v7m/`, their words in `schema/instructions-armv7m.sexp` and `scripts/gen_thumb2.py`, `crates/semulith-armv7m/src/{float,fpu}.rs`, both kinds of frame in `src/exceptions.rs`, six registers in `src/system.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv7m` → `test result: ok. 134 passed; 0 failed`; `judge_float`: 25 million cases, 0 differ; `ARMV7M-COMPARE --self-test: 20 pass / 0 fail`; 3,600 programs compared, 0 differences.
- [x] **NO REGRESSION** — every test of slices a and b passes; `python3 scripts/gen_thumb.py --check` rc=0: the Cortex-M0+ is byte for byte what it was; `GEN-THUMB --self-test: 28 pass / 0 fail`, `GEN-THUMB2 --self-test: 24 pass / 0 fail`.
- [x] **LOCKSTEP** — the tree and its row, the decision, the crate table, the tool table, the book's page of the Arm processors and the reference of the crates, live documents.

`ARM-ALL.2` slice d (`2026-12-30`, `SEMULITH-ARM-0005`):

- [x] **ROOT CAUSE (the issue)** — no program for the Cortex-M4 could be written without a compiler from outside: `git ls-files crates/semulith-armv7m/src/asm.rs` named no file.
- [x] **FIX** — `crates/semulith-armv7m/src/asm.rs` with `examples/thumb2_text.rs`; `Language::length_at` in `crates/semulith-asm/src/lib.rs`; `scripts/compare_thumb2_text.py`, and in `scripts/compare_text.py` a label for each text, so that an answer cannot belong to another one.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv7m` → `test result: ok. 146 passed; 0 failed`; `ARMV7M-TEXT --self-test: 22 pass / 0 fail`; 175,735 instructions and four programs the same as LLVM's.
- [x] **NO REGRESSION** — `cargo test -p semulith-asm -p semulith-avr -p semulith-armv6m` → `test result: ok. 6 passed; 0 failed`, `test result: ok. 48 passed; 0 failed` and `test result: ok. 81 passed; 0 failed`; 67,034 instructions of the AVR and 112,593 of Armv6-M the same as LLVM's, as many as before.
- [x] **LOCKSTEP** — the tree and its row, the crate table, the tool table, the book's page of the Arm processors and the reference of the crates, live documents.

`ARM-ALL.2` slice e (`2026-12-30`, `SEMULITH-ARM-0006`):

- [x] **ROOT CAUSE (the issue)** — the processor had an engine and no dossier: `git ls-files profiles/cortex-m4-lab-v0 docs/models/cortex-m4-lab-v0` named no file.
- [x] **FIX** — `profiles/cortex-m4-lab-v0/`, `docs/models/cortex-m4-lab-v0/`, `crates/semulith-armv7m/src/guests.rs` with `guests/checks.rs`; three manuals adopted in the materials catalogue; the rows of the unit in the registers.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv7m` → `test result: ok. 154 passed; 0 failed`, with 1,272 steps and 176 checks; `python3 -B target/cm4/e/faults.py` → 39 planted mistakes, 39 caught.
- [x] **NO REGRESSION** — 293 of 293 forms of the new unit are exercised; the engine is not changed, and 2,000 random programs do the same on QEMU, 0 differences, rc=0.
- [x] **LOCKSTEP** — the tree and its row, README, the architecture's table, the tool table, the list of models, the book's page about Arm, live documents.

## Changelog

- `2026-12-30`: `.2` slice e (`SEMULITH-ARM-0006`): the Cortex-M4 as a unit.
- `2026-12-30`: `.2` slice d (`SEMULITH-ARM-0005`): programs for the Cortex-M4 as text.
- `2026-12-30`: `.2` slice c (`SEMULITH-ARM-0004`): the floating-point unit of the Cortex-M4.
- `2026-12-30`: `.2` slice b (`SEMULITH-ARM-0003`): the instructions for signal processing.
- `2026-12-30`: `.2` slice a (`SEMULITH-ARM-0002`): the engine of Armv7-M for whole numbers.
- `2026-12-29`: tree created (`SEMULITH-ARM-0001`).
