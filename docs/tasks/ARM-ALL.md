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
  floating-point unit of the M4; d, the unit of the Cortex-M4; e, the M3 and the M7, which adds double precision, caches and close memory.
  Acceptance: the comparison with QEMU for each of the three, and a unit with its own book for the M4.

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
| 2 | `ARM-ALL.2` | `active` | the Cortex-M4 is in work, and the micro:bit needs it |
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

## Commit Log

| Leaf | Commit | Carries |
| --- | --- | --- |
| `ARM-ALL` | `SEMULITH-ARM-0001` | the tree, its decision, the page in the book, six requests |

## Changelog

- `2026-12-29`: tree created (`SEMULITH-ARM-0001`).
