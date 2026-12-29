# DOSSIER — `e31-lab-v0` (EXPERIMENTAL)

SiFive's **E31**, the processor of the FE310-G002 microcontroller: one RISC-V hart of 32 bits, RV32IMAC, with machine mode and user mode. It is this
project's first 32-bit processor, and the first of the parts that the [`MCU-FE310`](../../docs/tasks/MCU-FE310.md) tree puts together to a chip.

> **Claim scope.** EXPERIMENTAL. This is the processor alone, without the chip's memories, timer, interrupt controller and devices. It says what a
> program can observe, step by step. It says nothing of time on hardware.

## The sources

The chip's manual (`SIFIVE-FE310-G002`, v19p07) says which core it is and what is particular about it. For everything else it refers to the RISC-V
specifications: the user-level ISA 2.1 and the privileged architecture 1.10. This project has the ratified publication of 2026-01-20 pinned, whose
machine chapter is version 1.13. Twelve of its pages are sources of this unit ([`sources.sexp`](sources.sexp)), and so are version 1.10 itself
(`RVP-1-10`) and the manual that SiFive wrote for the same core without the chip (`SIFIVE-E31-V2P0`).

The two versions differ in what a program can see, and the unit follows the older one (`D-PRIV-REVISION`):

- an `mret` keeps `MPRV`;
- an `ebreak` leaves zero in `mtval`, where later versions allow its address;
- a register field that cannot hold a value takes the same legal one each time that value is written;
- `mcounteren` has no bit for the time in a processor without a time register;
- the registers that came later are absent.

## The processor

| What | Value |
| --- | --- |
| Instructions | 95, of which 27 have 16 bits: the base, M, A, C, Zicsr, Zifencei, `mret` and `wfi` |
| Registers | 32 of 32 bits, and a program counter |
| Modes | machine and user. No supervisor mode, no address translation, no delegation |
| Memory protection | eight regions of four bytes or more; those with a lock bind machine mode too |
| Counters | cycles and completed instructions with 64 bits, two event counters with 40, each in two registers |
| Interrupts | three lines: external, software and timer, in that order of priority; one handler or a table of them |

The registers are in [`state.sexp`](state.sexp), and those that are the upper half of another or fixed at zero in [`csr-others.sexp`](csr-others.sexp), with the one rule that takes two fields.

## What the sources leave open

[`profile.sexp`](profile.sexp) answers each open point with a decision that carries its reason. The ones that a program can see:

| Decision | The unit's answer |
| --- | --- |
| `D-MISALIGNED-DATA` | a load, a store or an atomic at an address that is no multiple of its size traps as misaligned |
| `D-TRAP-VECTOR` | one handler stands at any multiple of 4, a table of handlers at a multiple of 64 |
| `D-SETTLED` | what a field holds after a value it cannot hold: machine mode after supervisor mode in `MPP`, for example |
| `D-PMP` | no region can be written and not read: the right to write is dropped |
| `D-TVAL` | `mtval` holds the bits of an illegal instruction |
| `D-WFI` | user mode does not have `wfi` |
| `D-RESERVATION` | an `lr.w` reserves its word, and every `sc.w` ends the reservation; a memory can refuse the `lr.w` and take an `amoadd.w` |
| `D-IDENTITY-ZERO` | the numbers of the maker and of the core read zero, because no source gives them |
| `D-NO-DEBUG` | the registers of the debugger's triggers are absent, though the chip has them |
| `D-COUNTERS` | the event counters keep what is written to them, and count nothing yet |

The last two are gaps, not choices: a program that uses either behaves differently on the chip.

## The definition and the engine

The instructions are written in `definitions/riscv/rv32*.sem.sexp`, in the same language as those of the 64-bit processor, and their encodings come from
the pinned upstream tables. The one engine of this project, `crates/semulith-core/src/exec_rv64gc.rs`, runs both processors: what differs is data. So a
program for this processor is run with `semulith run FILE.elf --profile e31-lab-v0`.

## The evidence

- **30 guests** in [`guests/`](guests/), 1,882 steps together. `scripts/derive_e31_expectations.py` derives what each step must do. It is a second
  reading of the specification, with its own decoder and its own rules, and reads nothing of the model. The engine does the same at every step.
- **Two simulators that others wrote** run the same guests: Sail, the architecture's formal model, and Spike. `scripts/run_e31_smoke.py` compares each
  step, and names the eleven guests in which one of them differs by a decision above or by its own start.
- **56 requirements** ([`requirements.sexp`](requirements.sexp)) cover each instruction and each decision, and [`interactions.sexp`](interactions.sexp) names the guests for each
  pair of eight concerns.

The author of the second reading wrote the engine's data too. So the two readings can share a mistake about the text, which is why the simulators count.
They were not enough: both follow later versions of the architecture. A reader who had not written the unit compared it with version 1.10 and found that it
followed later rules in several places. They are repaired, and the list above comes from that reading.

## Status

Its book is [`docs/models/e31-lab-v0/`](../../docs/models/e31-lab-v0/src/introduction.md). Open are the event counters, the recorded campaign over the public
architecture tests, a gate's report and a release decision.
