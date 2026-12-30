# `cortex-m0plus-lab-v0`: Arm's Cortex-M0+

A small 32-bit processor for microcontrollers, as it stands twice in Raspberry Pi's RP2040 (`MCU-RP2040.1`, 2026-12-29). It runs the
Thumb instructions of the architecture Armv6-M: 77 names in 86 encodings, nearly all of them 16 bits long.

## Status

Experimental. No gate has judged the unit, and no decision releases it.

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 50 rules: 32 that the manuals state, 17 where they leave something open, and one about the comparison |
| `contract-obligations.sexp` | the same 50 as promises, and 6 things that the processor expects of its surroundings; each with a positive and a negative check in `crates/semulith-armv6m/src/guests/checks.rs` |
| `guests/` | 494 steps of 16 programs. The record of each was worked out by hand from the manuals |
| `interactions.sexp` | six concerns, and which guest holds each pair of them |
| `references.sexp` | QEMU, with which random programs are compared |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pins, the state, the decisions, the release identity |

The engine is `crates/semulith-armv6m`, and its instructions are rows of `definitions/arm/v6m.sexp`.

## What the manuals leave open

| Record | What is open | What the model does |
| --- | --- | --- |
| `D-CONFIG` | which options the processor has | those of the RP2040 |
| `D-STACK-ALIGNED` | a stack pointer that is no multiple of 4 | the lowest two bits are dropped |
| `D-RESET-UNKNOWN` | the registers after a reset | zero, and LR all ones |
| `D-ENDIAN` | the order of the bytes | the lowest one first |
| `D-STM-BASE` | what STM stores for its base within the list | the old value |
| `D-UNPREDICTABLE` | an instruction that is UNPREDICTABLE | a HardFault, as for an undefined one |
| `D-BREAKPOINT` | BKPT without a debugger | a HardFault |
| `D-ENTRY-KEEPS` | R0 to R3, R12 and the flags in a handler | they keep their values |
| `D-TAIL-CHAIN` | a second exception at a return | it begins at once, without a new frame |
| `D-NO-LATE-ARRIVAL` | a more urgent interrupt while an exception begins | it begins afterwards. **The chip differs** |
| `D-WHOLE-INSTRUCTIONS` | an interrupt within LDM, STM, PUSH or POP | it waits for the end. **The chip differs** |
| `D-RETURN-VALUE` | a return value that means nothing | a HardFault, with the value in LR |
| `D-WORDS-ONLY` | a byte at the processor's registers | a HardFault |
| `D-CYCLES` | the cycles of an instruction | those of the processor's manual |
| `D-ENTRY-TIME` | the time until a handler runs | 15 cycles, or 7 |
| `D-RETURN-TIME` | the time of a return | the instruction and 8 cycles |
| `D-FETCH` | when an instruction is read | when it runs |

## The guests

| Guest | What it does | Steps |
| --- | --- | --- |
| `moves` | moves, signs and zeros, the address of a datum | 17 |
| `arith` | sums, differences and comparisons, with every flag; a product | 28 |
| `logic` | operations on bits, shifts by 0, 32 and more, turned bytes | 35 |
| `memory` | loads and stores of every size, lists, the stack | 32 |
| `branches` | every condition both ways, calls and returns, a table of addresses | 75 |
| `system` | the special registers with and without privilege, hints, barriers, sleep | 44 |
| `calls` | SVC from a program and on both stacks, frames that need a word for their alignment | 43 |
| `faults` | eight kinds of fault, and what the frame says of each | 44 |
| `priorities` | three interrupts of two priorities, one within another, one behind another | 28 |
| `tick` | the timer, its flag, and the mask | 24 |
| `protection` | regions, one above another, rights, and a program without privilege | 42 |
| `lockup` | a fault in the handler of a fault | 2 |
| `itself` | an interrupt that a handler makes pending again | 20 |
| `rewrite` | a program that changes itself | 16 |
| `late` | a more urgent interrupt that comes while another begins | 36 |
| `returns` | a return with a value that means nothing | 8 |

## Checking it

```sh
cargo test -p semulith-armv6m guests             # the records, step by step
python3 scripts/compare_armv6m.py plain          # random programs beside QEMU
```
