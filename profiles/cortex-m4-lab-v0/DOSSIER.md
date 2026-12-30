# `cortex-m4-lab-v0`: Arm's Cortex-M4

A 32-bit processor for microcontrollers with instructions for signals and a floating-point unit, as it stands in Nordic's nRF52833, the chip of the
second micro:bit (`@LEAF@`, 2026-12-30). It runs the Thumb instructions of the architecture Armv7-M, of 16 and of 32 bits: 293 names in 385 encodings.

## Status

Experimental. No gate has judged the unit, and no decision releases it.

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 82 rules: 60 that the manuals state, 21 where they leave something open, and one about the comparison |
| `contract-obligations.sexp` | the same 82 as promises, and 6 things that the processor expects of its surroundings; each with a positive and a negative check in `crates/semulith-armv7m/src/guests/checks.rs` |
| `guests/` | 1272 steps of 27 programs. The record of each was worked out by hand from the manuals |
| `interactions.sexp` | seven concerns, and which guest holds each pair of them |
| `references.sexp` | QEMU, with which random programs are compared, and LLVM's assembler |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pins, the state, the decisions, the release identity |

The engine is `crates/semulith-armv7m`, and its instructions are rows of `definitions/arm/v7m/`.

## What the manuals leave open

| Record | What is open | What the model does |
| --- | --- | --- |
| `D-CONFIG` | which options the processor has | those of the nRF52833 |
| `D-RESET-UNKNOWN` | the registers after a reset | zero, and LR all ones |
| `D-ENDIAN` | the order of the bytes | the lowest one first |
| `D-STM-BASE` | what STM stores for its base within the list | the old value |
| `D-EXCLUSIVE-SIZE` | how much memory LDREX marks | all of it |
| `D-UNPREDICTABLE` | an instruction that is UNPREDICTABLE | a UsageFault, as for an undefined one |
| `D-PRIORITY-BITS` | how many bits a priority has | three |
| `D-ENTRY-KEEPS` | R0 to R3, R12 and the flags in a handler | they keep their values |
| `D-TAIL-CHAIN` | a second exception at a return | it begins at once, without a new frame |
| `D-NO-LATE-ARRIVAL` | a more urgent interrupt while an exception begins | it begins afterwards. **The chip differs** |
| `D-WHOLE-INSTRUCTIONS` | an interrupt within a list or a division | it waits for the end. **The chip differs** |
| `D-PRECISE` | when a store reports that the bus refused it | at once. **The chip can be later** |
| `D-NO-TRACE` | the registers for tracing and debugging | not there. **The chip has them** |
| `D-FLOAT-KEEPS` | S0 to S15 after they have been stored | they keep their values |
| `D-CYCLES` | the cycles of an instruction | those of the processor's manual |
| `D-REFILL` | the time of a branch | one cycle more, the shortest |
| `D-DIVIDE-TIME` | the time of a division | 2 cycles and one for each three bits of the result, at most 12 |
| `D-ENTRY-TIME` | the time until a handler runs | 12 cycles, or 6 |
| `D-RETURN-TIME` | the time of a return | 10 cycles, or 27 |
| `D-SAVE-TIME` | the time to store waiting floating-point registers | 17 cycles |
| `D-FETCH` | when an instruction is read | when it runs |

## The guests

| Guest | What it does | Steps |
| --- | --- | --- |
| `moves` | moves and constants, signs and zeros, turned and moved bits | 43 |
| `arith` | sums, differences and comparisons in all their forms, with every flag; the stack pointer | 59 |
| `logic` | operations on bits, shifts by 0, 32 and more | 70 |
| `products` | products of words and halfwords, sums of them, divisions | 64 |
| `parallel` | halfwords and bytes side by side, the flags GE | 51 |
| `saturate` | results that do not fit, and the flag Q | 26 |
| `memory` | loads and stores of every size in their short forms, the stack | 32 |
| `addressing` | every way to name a place in memory, addresses that are not aligned, hints about memory | 72 |
| `lists` | lists of registers, pairs, exclusive accesses | 35 |
| `branches` | every condition both ways, calls and returns, tables of branches | 91 |
| `blocks` | all fifteen forms of IT, flags within a block, a branch at its end | 74 |
| `system` | the special registers with and without privilege, masks, hints, barriers, sleep | 77 |
| `calls` | SVC from a program, on both stacks and within a block, frames that need a word for their alignment | 50 |
| `faults` | faults of every kind, what the registers say of each, and how a handler goes on | 137 |
| `escalation` | a fault without an exception of its own, and a breakpoint | 19 |
| `lockup` | a fault in the handler of a fault | 2 |
| `priorities` | three interrupts, one within another, one behind another | 28 |
| `groups` | priorities in two parts, and a mask with a number | 24 |
| `tick` | the timer, its flag, and the mask | 23 |
| `protection` | three regions, a part of one switched off, and a program without privilege | 60 |
| `itself` | what the processor says of itself, and which bits can be written | 27 |
| `rewrite` | a program that changes itself | 16 |
| `late` | an interrupt within an instruction, and one that comes while another begins | 34 |
| `returns` | a return with a value that means nothing | 8 |
| `float` | numbers of single precision: sums, products, quotients, roots, comparisons, conversions, rounding | 89 |
| `floats-in-memory` | loads, stores and lists of its registers | 29 |
| `float-frames` | exceptions of a program that uses the unit: room in the frame, registers that wait | 32 |

## Checking it

```sh
cargo test -p semulith-armv7m guests                  # the records, step by step
python3 scripts/compare_armv7m.py float-system        # random programs beside QEMU
```
