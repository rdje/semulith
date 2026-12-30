# MCU-AVR: the AVR processor of eight bits, the microcontroller ATmega328P, and the Arduino UNO

## Metadata

- Tree ID: `MCU-AVR`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the rules for boards (`BOARD-COMPOSE`), the shape of a chip as `MCU-FE310.3` built it, the generator of `MCU-RP2040.1`
- Unlocks: a processor of eight bits with two memories, the first one here; the many boards with an AVR
- Created: `2026-12-30`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible
([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

The Arduino UNO R3 is the board with which many people begin. Its microcontroller, Microchip's ATmega328P, has an AVR processor: registers of eight
bits, and a program memory and a data memory apart from each other. Most of its instructions take one cycle. The data sheet has 662 pages and the
manual of the instructions 166. Both are public.

## Non-Goals

- The AVR cores of the XMEGA and of the smallest chips. Their instructions differ, and they get rows of their own when a chip needs them.
- The second microcontroller of the board, which only carries USB to the serial port, as long as no document of it is held.
- Analogue behaviour, and the debug wire.

## Acceptance Criteria

- The processor runs every instruction that the ATmega328P has, and is compared with a second model that this project did not write.
- Each device of the chip has a dossier, a book and a model, with every rule checked in both directions.
- A program that was built for the UNO, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-AVR.1` — **the processor**
  Status: `active` (`2026-12-30`)
  Goal: the AVRe+ core of the ATmega328P: its instructions, flags, stack, interrupts, sleep, and the time of each instruction.
  Acceptance: the processor has an engine whose instructions are data, a dossier, a book, and a comparison with a second model.
  Slices: a the engine; b programs as text, with an assembler that shares what it can with the one for Arm; c the processor as a registered unit
  with its dossier and its book; d the gate's report.

  Slice a (`2026-12-30`, `SEMULITH-AV-0001`; evidence target/avr/1a): **the engine**, the crate `semulith-avr`. `definitions/avr/avre-plus.sexp` has the 86
  encodings of the core, each with the manual's opcode, its effect, its flags as they are printed and its cycles, and the 45 other names that the
  manual gives to some of them. `scripts/gen_avr.py` makes the decoder and one function of each row. Written by hand are the registers, which also have
  addresses among the data, the stack, interrupts, sleep and a step.

  The generator for Arm's rows and this one share `scripts/instruction_rows.py`, and the Armv6-M module is byte for byte what it was.

  Three things hold it. The tests have 41 functions: each arithmetic instruction runs with every pair of values against a second formula, and
  each instruction with every register, bit and distance that it can name. `scripts/compare_avr.py` runs random programs on the engine and on QEMU's
  Arduino UNO, state by state. And each line of the crate was changed in turn, to see whether the tests notice.

  That last run showed what the tests had not looked at: at first they used few registers, and a mistake in the number of one could have passed. The
  comparison found no mistake in the engine. It found six things that QEMU 11.1.1 does otherwise, which the tool's own text names.

- ID: `MCU-AVR.2` — **the devices**
  Status: `pending`
  Goal: the devices of the chip: ports, external interrupts, three timers, serial port, SPI, two-wire interface, converter, comparator, watchdog,
  EEPROM, the program memory that writes itself, and the clock with its ways to sleep.
  Acceptance: each device has its rules, steps that were derived by hand from the data sheet, a positive and a negative check for each rule, and
  planted faults that are all caught.

- ID: `MCU-AVR.3` — **the chip, composed**
  Status: `pending`
  Goal: the processor and the devices on the chip's own address map, with its fuses, its clock and its interrupt vectors.
  Acceptance: programs run from the reset on, and each interrupt comes at its own vector, in the order of the data sheet.

- ID: `MCU-AVR.4` — **the board**
  Status: `pending`
  Goal: the Arduino UNO R3: the chip, its clock of 16 MHz, its lights, its reset button and its serial port.
  Acceptance: the board's schematics give every connection, and its definition keeps the rules.

- ID: `MCU-AVR.5` — **software on it**
  Status: `pending`
  Goal: programs that were made for the board.
  Acceptance: what they print and what they do at the pins is what their sources say.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-AVR.1` | `active` | slice b: programs as text; done: the engine |
| 2 | `MCU-AVR.2` | `pending` | the devices, the ones of the shortest program first |

## Decisions

- `2026-12-30`: [an AVR instruction is one row too, with words of its own](../decisions/decision_an-avr-instruction-is-one-row-too.md).
- `2026-12-30`: [what the AVR manual leaves open, and what the model does](../decisions/decision_avr-what-the-manual-leaves-open.md).

## Open Questions

- The UNO's boot program and the program of its USB microcontroller are not in the document collection. Their licences have to be read before either
  is used; a program can also be placed into the memory directly.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-30` | `MCU-AVR.1` a | the crate's tests; random programs against QEMU; every line changed in turn | 41 tests pass; 150 programs, 254,301 states, 0 differences; 2,940 of 2,940 changes noticed |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-AVR.1` a | `SEMULITH-AV-0001` | the crate `semulith-avr`, its definition, its generator and the comparison |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-AVR.1` slice a (`2026-12-30`, `SEMULITH-AV-0001`):

- [x] **ROOT CAUSE (the issue)** — no processor of eight bits had a model: `git ls-files definitions/avr crates/semulith-avr` named no file.
- [x] **FIX** — `definitions/avr/avre-plus.sexp`, `schema/instructions-avr.sexp`, `scripts/gen_avr.py` with `scripts/instruction_rows.py`, `crates/semulith-avr/`, `scripts/compare_avr.py`; `DEF-GEN` judges the generated module, and its functions for a processor's rows now take the processor.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-avr` → `test result: ok. 41 passed; 0 failed`; `GEN-AVR --self-test: 24 pass / 0 fail`; `AVR-COMPARE --self-test: 46 pass / 0 fail`; 150 programs compared, 0 differences.
- [x] **NO REGRESSION** — `python3 scripts/gen_thumb.py --check` rc=0: the Armv6-M module is unchanged by the shared base; `GEN-THUMB --self-test: 28 pass / 0 fail`; `check-definition-gen --self-test` keeps every arm it had and has one more, `0 fail`.
- [x] **LOCKSTEP** — the tree and its row, two decisions, the ownership map, the tool and doctrine tables, the plan's chapter, live documents.

## Changelog

- `2026-12-30`: `.1` slice a (`SEMULITH-AV-0001`): the engine of the AVR.
- `2026-12-30`: opened, from the user's word of `2026-12-25`.
