# MCU-RP2350: Raspberry Pi's RP2350, its two RISC-V processors, and the Pico 2

## Metadata

- Tree ID: `MCU-RP2350`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the engine for every RISC-V hart (`MCU-FE310.1`), the devices of the RP2040 (`MCU-RP2040.2`), the rules for boards (`BOARD-COMPOSE`)
- Unlocks: a second board on which small RISC-V systems can run; a chip whose program chooses its processor
- Created: `2026-12-31`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible, and boards that ARCHOGEN can
run on ([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

The RP2350 is the microcontroller of the Raspberry Pi Pico 2. It has two Cortex-M33 and two Hazard3, a RISC-V processor of 32 bits whose design is open, and
520 KB of memory. A program is built for one kind of processor. The RISC-V side comes first: its engine exists, and many of the chip's devices are the
RP2040's, which have models.

## Non-Goals

- The two Cortex-M33, until Armv8-M has an engine (`ARM-ALL`).
- The security of the boot process: signatures, keys and the glitch detectors.
- The time that an instruction or an access takes on the real chip, and analogue behaviour.

## Acceptance Criteria

- The processor has a dossier and an engine, and is compared with a second model on programs of its own.
- Each device has its rules, a positive and a negative check for each rule, and planted faults that are all caught.
- A program that was built for the Pico 2's RISC-V side, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-RP2350.1` — **the processor**
  Status: `active` (`2026-12-31`)
  Goal: the Hazard3 as the chip has it: its instructions, control registers, memory protection, interrupts, and its known faults.
  Acceptance: the core has a dossier, a book and an engine, and is compared with a second model on programs of its own.
  Slices: a the processor as a registered unit; b its interrupt controller Xh3irq with priorities, `msleep`, block and unblock, `pmpcfgm0`, and the
  breakpoints; c the public architecture tests as a recorded campaign; d the gate's report.

  Slice a (`2026-12-31`, `SEMULITH-PT-0001`; evidence target/hazard3): **the processor as a registered unit**, `hazard3-lab-v0`: 147 instructions, 44 of them of 16 bits, the
  control registers of the data sheet, eight free and three fixed regions of protected memory, and the chip's errata E6 and E7.

  The engine is the one of the other two RISC-V processors. New in it are operators for bits and for lists of registers in the language of the
  definitions, six files of standard instructions for any hart of 32 bits, and six constants with which a hart says where it differs.

  38 guests have 2,966 steps. The second reading, `scripts/derive_hazard3_expectations.py`, shares its frame with the E31's, which is a base class now. Its
  records agree with the engine at every step, and with Sail and Spike where they can be this chip. 1,441 lines of the new instructions gave the same bytes as
  LLVM's assembler. 181 changes were made to the engine's new lines, one at a time: 125 are noticed by its tests, 44 change nothing, each with its reason in a list, and 12 do not compile.

  It found one mistake: the model asked for the second half of an instruction whose fetch it then refused.

  Slice b (`2026-12-31`, `SEMULITH-PT-0002`; evidence target/hazard3/b): **the core's own interrupt controller**, Xh3irq, with 52 lines and 16 priorities, and
  the registers `pmpcfgm0` and `msleep`.

  The controller is `crates/semulith-core/src/xh3irq.rs`. Its registers are windows into arrays, and the operand of the instruction that reads one chooses the
  window, so the whole instruction is one access there. `mip.MEIP` is what the controller says, and a hart without one compiles to what it was.

  Six new guests, 44 in all with 3,418 steps. No simulator that this project holds has these parts, so the second reading alone judges them. It and the engine
  agreed at every step at the first run. 266 changes were made to the engine's new lines, one at a time: 253 are noticed by its tests, 4 change nothing, each with its reason in a list, and 9 do not compile.

  The data sheet leaves two points open: which window a clear means, and which priority an update without an interrupt sets (`D-IRQ-WINDOW`, `D-IRQ-NONE`).

- ID: `MCU-RP2350.2` — **the devices**
  Status: `pending`
  Goal: the devices of the chip. Those that the RP2040 has too are compared register by register first, and share the model where they are the same.
  Acceptance: as for the devices of the RP2040.

- ID: `MCU-RP2350.3` — **the chip, composed**
  Status: `pending`
  Goal: both processors and the devices on the chip's own address map, with its boot memory and its reset.
  Acceptance: programs run from the reset on, on one core and on two.

- ID: `MCU-RP2350.4` — **the board**
  Status: `pending`
  Goal: the Raspberry Pi Pico 2: the chip, its flash memory, its crystal, its light and its button.
  Acceptance: the board's schematics give every connection, and its definition keeps the rules.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-RP2350.1` | `active` | slice c: `h3.block` and `h3.unblock`, the breakpoints; done: a and b |
| 2 | `MCU-RP2350.2` | `pending` | the devices: first a census against the RP2040's, which have models |

## Decisions

- `2026-12-31`: [a chip's known faults are part of its model](../decisions/decision_a-chips-known-faults-are-its-model.md).

## Open Questions

- The program in the chip's boot memory is public, and its licence has to be read before it is used. Until then a program can be placed into the memory
  directly.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-31` | `MCU-RP2350.1` a | the guests on the engine, on Sail and on Spike; the crate's tests; changed lines | 38 guests, 2,966 steps, 0 findings; 2,454 tests pass |
| `2026-12-31` | `MCU-RP2350.1` b | the guests on the engine; the crate's tests; changed lines | 44 guests, 3,418 steps, 0 findings; 2,475 tests pass |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-RP2350.1` a | `SEMULITH-PT-0001` | the unit `hazard3-lab-v0`, its definition, dossier, book, guests and second reading |
| `MCU-RP2350.1` b | `SEMULITH-PT-0002` | `xh3irq.rs`, the form `interrupt_controller` of `csr-others.sexp`, six guests, the second reading's controller, the unit's records and book |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-RP2350.1` slice a (`2026-12-31`, `SEMULITH-PT-0001`):

- [x] **ROOT CAUSE (the issue)** — the RP2350's RISC-V processor had no model: `git ls-files profiles | grep -c hazard3` → `0`.
- [x] **FIX** — `profiles/hazard3-lab-v0/`, `definitions/riscv/rv32-zba` to `rv32-zcmp`, `definitions/hazard3/`, the operators in `scripts/gen_definition.py` and `crates/semulith-core/src/bits.rs`, `impl Hart for Hazard3`, `scripts/derive_hazard3_expectations.py`, `scripts/run_hazard3_smoke.py`, `--profile hazard3-lab-v0`.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/run_hazard3_smoke.py` → `38 guest(s), 0 finding(s)`; `cargo test --workspace` → `test result: ok` from each of 36 test programs, 2,454 passed; 0 failed.
- [x] **NO REGRESSION** — `python3 -B scripts/run_e31_smoke.py` → `30 guest(s), 0 finding(s)`; `python3 -B scripts/derive_e31_expectations.py --check` rc=0: the E31's records are what they were after its author became a base class.
- [x] **LOCKSTEP** — the tree and its row, a decision, the ownership map, the toolbox, the models' list, the plan's chapter, the unit's book, live documents.

`MCU-RP2350.1` slice b (`2026-12-31`, `SEMULITH-PT-0002`):

- [x] **ROOT CAUSE (the issue)** — a program with interrupts of the RP2350 stopped at its first access to `meiea`: `git show HEAD:profiles/hazard3-lab-v0/guests/csr-absent.s | grep -c 0xbe` → `3`, each an illegal instruction.
- [x] **FIX** — `crates/semulith-core/src/xh3irq.rs`, its hooks in `privilege.rs`, `interrupts.rs` and `exec_rv64gc.rs`, `pmp.rs`, `Inputs::external_lines`, `scripts/gen_state.py`, `schema/csr-others.sexp`, `scripts/derive_hazard3_expectations.py`, six guests.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/run_hazard3_smoke.py` → `44 guest(s), 0 finding(s)`; `cargo test --workspace` → `test result: ok` from each of 36 test programs, 2,475 passed; 0 failed.
- [x] **NO REGRESSION** — `python3 -B scripts/run_e31_smoke.py` → `30 guest(s), 0 finding(s)`; `python3 -B scripts/derive_e31_expectations.py --check` rc=0.
- [x] **LOCKSTEP** — the tree and its row, the models' list, the plan's chapter, the unit's dossier and book, live documents.

## Changelog

- `2026-12-31`: `.1` slice b (`SEMULITH-PT-0002`): the core's own interrupt controller.
- `2026-12-31`: `.1` slice a (`SEMULITH-PT-0001`): the Hazard3 as a registered unit.
- `2026-12-31`: opened, from the user's word of `2026-12-25`.
