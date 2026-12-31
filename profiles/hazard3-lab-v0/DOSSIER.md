# DOSSIER — `hazard3-lab-v0` (EXPERIMENTAL)

The **Hazard3**, the RISC-V processor of Raspberry Pi's RP2350 microcontroller: one hart of 32 bits, RV32IMAC with bit manipulation and more short
instructions, machine mode and user mode. The chip has two of them beside two Arm processors, and a program chooses. It is the first part of the
[`MCU-RP2350`](../../docs/tasks/MCU-RP2350.md) tree, whose goal is the Raspberry Pi Pico 2.

> **Claim scope.** EXPERIMENTAL. This is one processor alone, without the chip's memories, timer, interrupt controller and devices. It says what a
> program can observe, step by step. It says nothing of time on hardware.

## The sources

The chip's data sheet (`RP2350-DS`, 2025-07-29) has a chapter on the processor, 3.8. It lists the extensions, describes the core's own instructions and
gives every control register with its value after a reset. For the rest it refers to the RISC-V specifications. This project has the ratified publication
of 2026-01-20 pinned, and fourteen of its pages are sources of this unit ([`sources.sexp`](sources.sexp)). Its machine chapter is version 1.13 and the
chip follows 1.12; the rules used here are in both (`D-PRIV-REVISION`).

## The processor

| What | Value |
| --- | --- |
| Instructions | 147, of which 44 have 16 bits: RV32IMAC, Zicsr, Zifencei, Zba, Zbb, Zbs, Zbkb, Zcb, Zcmp, and two of the core's own |
| Registers | 32 of 32 bits, and a program counter |
| Modes | machine and user. No supervisor mode, no address translation, no delegation |
| Memory protection | eight regions that software sets and three that are fixed, each a power of two of 32 bytes or more |
| Counters | cycles and completed instructions with 64 bits; both stand still after a reset |
| Interrupts | external, software and timer, in that order; one handler or a table of them |
| Interrupt controller | the core's own: 52 lines, each with one of 16 priorities, behind the external interrupt |

The registers are in [`state.sexp`](state.sexp), and those that are fixed or the upper half of another in [`csr-others.sexp`](csr-others.sexp).

## What is particular about it

[`profile.sexp`](profile.sexp) has 22 decisions with their reasons. These are the ones that a program notices:

| Decision | The unit's answer |
| --- | --- |
| `D-PMP` | the rights to read and to execute stand in each other's place, as in the chip (erratum RP2350-E6), and one instruction is fetched as a whole |
| `D-USER-INTERRUPTS` | user mode is interrupted only if `MIE` is set, as in the chip (erratum RP2350-E7) |
| `D-LISTS` | an instruction that stores or loads several registers does it one by one, and what was done before a refused access stays |
| `D-COUNTERS` | `mcountinhibit` starts at 5, so a program that measures has to let the counters run first |
| `D-TVAL` | `mtval` is always zero |
| `D-NO-TIME-CSR` | there is no `time` register |
| `D-WFI` | user mode has `wfi`, unless `mstatus.TW` is set |
| `D-MEPC-BIT-1`, `D-NO-NA4`, `D-MIP-READ-ONLY` | three places where the data sheet's tables and its text do not agree |

`D-NOT-YET` is a gap and not a choice: the breakpoints are not modelled, and `h3.block` and `h3.unblock` do nothing. A program that uses a register of the
breakpoints gets an illegal instruction.

## The interrupt controller

Its six registers are windows into arrays, and the instruction that reads one also names the window. So a register of the controller is no row of `state.sexp`:
[`csr-others.sexp`](csr-others.sexp) names them, and `crates/semulith-core/src/xh3irq.rs` has their rules. The machine around the processor drives the 52 lines,
and a program can force each of them by itself. Two decisions belong to it, `D-IRQ-WINDOW` and `D-IRQ-NONE`.

## The definition and the engine

The instructions of the base are the E31's, `definitions/riscv/rv32*.sem.sexp`. New are `rv32-zba`, `rv32-zbb`, `rv32-zbs`, `rv32-zbkb`, `rv32-zcb` and
`rv32-zcmp`, which any 32-bit processor can use, and `definitions/hazard3/` for the core's own two. The one engine of this project runs all three RISC-V
processors. `semulith run FILE.elf --profile hazard3-lab-v0` runs a program.

## The evidence

- **44 guests** in [`guests/`](guests/), 3,418 steps together. `scripts/derive_hazard3_expectations.py` derives what each step must do. It is a second
  reading of the documents, with its own decoder and its own rules, and reads nothing of the model. The engine does the same at every step.
- **Two simulators that others wrote**, Sail and Spike, run the same guests. `scripts/run_hazard3_smoke.py` compares each step. Where one goes another way,
  the script names the reason; a difference without a reason is a finding, and there is none.
- **86 requirements** ([`requirements.sexp`](requirements.sexp)) cover each instruction and each decision, and [`interactions.sexp`](interactions.sexp) names the guests for
  each pair of ten concerns.

The author of the second reading wrote the data of the engine too, so both can share a mistake about the text. The simulators are the answer to that, and they
do not cover what is particular about this chip: the exchanged rights, the fixed values, the counters that stand still, and the interrupt controller.

## Status

Its book is [`docs/models/hazard3-lab-v0/`](../../docs/models/hazard3-lab-v0/src/introduction.md). Open are the parts that `D-NOT-YET` names, a gate's report and a release
decision.
