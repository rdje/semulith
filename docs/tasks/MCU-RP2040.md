# MCU-RP2040: the first Arm processor and the first microcontroller with two cores, Raspberry Pi's RP2040, and the Pico board

## Metadata

- Tree ID: `MCU-RP2040`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the rules for boards (`BOARD-COMPOSE`), the shape of a chip as `MCU-FE310.3` built it
- Unlocks: Arm's M-profile, which most microcontrollers speak; a chip with two cores
- Created: `2026-12-30`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible
([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

Arm's Cortex-M0+ is the smallest processor of the architecture that most microcontrollers have. Its manual describes 86 encodings and a small system
part: exceptions, an interrupt controller, a timer, protection of memory. The RP2040 has two of these processors, a public data sheet of 642 pages and a
register description as data, and the Raspberry Pi Pico is a board that people have at home. Real programs for it exist in great number.

## Non-Goals

- The larger M-profile processors (Armv7-M, Armv8-M). They get trees of their own and may use this engine's parts.
- Analogue behaviour, and the debug port of the processor.

## Acceptance Criteria

- The processor runs every instruction of the architecture, and is compared with a second model that this project did not write.
- Each device of the chip has a dossier, a book and a model, with every rule checked in both directions.
- A program that was built for the Pico, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-RP2040.1` — **the processor**
  Status: `active` (`2026-12-30`)
  Goal: the Cortex-M0+: the Armv6-M instructions, exceptions, the interrupt controller, the timer and the protection of memory.
  Acceptance: the processor has an engine whose instructions are data, a dossier, a book, and a comparison with a second model.
  Slices: a the engine; b the processor as a registered unit with its dossier and its book; c the gate's report.

  Slice a (`2026-12-30`, `SEMULITH-RP-0001`; evidence target/m0/a): **the engine**, the crate `semulith-armv6m`. `definitions/arm/v6m.sexp` has the 86 encodings
  of the architecture, each with its diagram, effect and cycles; `scripts/gen_thumb.py` makes the decoder and one function of each. Written by hand
  are the arithmetic, the exceptions, the interrupt controller, the timer, the protection of memory and the special registers.

  It is held by three things that do not depend on each other. The tests have 65 functions; one of them runs every 16-bit instruction eight times against
  a second reading of the manual, which was written from the decoding tables and not from the diagrams. `scripts/compare_armv6m.py` runs random programs
  step by step on the engine and on two processors of QEMU, and gives a name to everything that QEMU has beyond this architecture. And each
  line of the crate was changed in turn, to see whether the tests notice.

  The comparison found four mistakes, the second reading none, and the changes about 30 places that no test had looked at. Three decisions
  say what the engine does where the manual leaves it open. The Cortex-M0+ differs from it in two of these places: a late arrival, and a load
  of several registers that an interrupt breaks off.

- ID: `MCU-RP2040.2` — **the devices**
  Status: `pending`
  Goal: the devices of the chip: resets, clocks, oscillators, PLLs, pins, the block that both cores share, UART, SPI, I²C, timers, PWM, DMA, the
  programmable input and output, the interface of the flash memory, and the boot program's place.
  Acceptance: each device has its rules, steps that were derived by hand from the data sheet, a positive and a negative check for each rule, and
  planted faults that are all caught.

- ID: `MCU-RP2040.3` — **the chip, composed**
  Status: `pending`
  Goal: two processors and the devices on the chip's own address map, with its clocks and its interrupt sources.
  Acceptance: both cores run, wake each other and share the chip as the data sheet says.

- ID: `MCU-RP2040.4` — **the board**
  Status: `pending`
  Goal: the Raspberry Pi Pico: the chip, its crystal, its flash memory, its light and its button.
  Acceptance: the board's own data sheet gives every connection, and its definition keeps the rules.

- ID: `MCU-RP2040.5` — **software on it**
  Status: `pending`
  Goal: programs that were made for the board, up to a small operating system.
  Acceptance: what they print and what they do at the pins is what their sources say.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-RP2040.1` | `active` | slice b: the processor as a registered unit with its dossier and its book; done: the engine |
| 2 | `MCU-RP2040.2` | `pending` | the devices, the ones of the shortest program first |

## Decisions

- `2026-12-30`: [an Arm instruction is one row of data, and a function is made of it](../decisions/decision_an-armv6m-instruction-is-one-row.md).
- `2026-12-30`: [what the manual calls UNPREDICTABLE is treated as UNDEFINED](../decisions/decision_v6m-unpredictable-is-undefined.md).
- `2026-12-30`: [what the architecture leaves to a processor, and what this one does](../decisions/decision_v6m-what-the-architecture-leaves-open.md).

## Open Questions

- Whether the chip's boot program may be used. It is Raspberry Pi's, it stands in the chip, and a program calls functions in it. Its licence has to
  be read first; otherwise its functions are written from the data sheet.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-30` | `MCU-RP2040.1` a | the crate's tests; random programs against QEMU; every line changed in turn | 65 tests pass; 13,500 programs, 15,393,049 states, 0 differences; 2,520 of 2,520 changes noticed |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-RP2040.1` a | `SEMULITH-RP-0001` | the crate `semulith-armv6m`, its definition, its generator and the comparison |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-RP2040.1` slice a (`2026-12-30`, `SEMULITH-RP-0001`):

- [x] **ROOT CAUSE (the issue)** — no Arm processor had a model: `git ls-files definitions/arm crates/semulith-armv6m` named no file.
- [x] **FIX** — `definitions/arm/v6m.sexp`, `schema/instructions.sexp`, `scripts/gen_thumb.py`, `crates/semulith-armv6m/`, `scripts/compare_armv6m.py` with `scripts/armv6m_programs.py`; `DEF-GEN` judges the generated module. `FACT-OWNERSHIP` expected registers of a unit in every crate's `definition.rs`; that pair now names the core, whose module has them.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv6m` → `test result: ok. 65 passed; 0 failed`; `GEN-THUMB --self-test: 28 pass / 0 fail`; `ARMV6M-COMPARE --self-test: 6 pass / 0 fail`; 13,500 programs compared, 0 differences.
- [x] **NO REGRESSION** — no other crate changed; `check-definition-gen --self-test` keeps every arm it had and has one more, `0 fail`.
- [x] **LOCKSTEP** — the tree and its row, three decisions, the ownership map, the tool and doctrine tables, the plan's chapter, live documents.

## Changelog

- `2026-12-30`: `.1` slice a (`SEMULITH-RP-0001`): the engine of the Cortex-M0+.
- `2026-12-30`: opened, from the user's word of that day.
