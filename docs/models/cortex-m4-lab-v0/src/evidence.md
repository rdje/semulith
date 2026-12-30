# The evidence

| What | Where | What it shows |
| --- | --- | --- |
| 27 programs, 1272 steps | `profiles/cortex-m4-lab-v0/guests/` | at each step the engine changes what the manual says, and nothing else; every one of the 385 encodings runs |
| each value of each record, changed | `crates/semulith-armv7m/src/guests.rs` | a wrong value is refused, and so is one that is missing |
| 176 checks for the 82 rules and the 6 expectations | `crates/semulith-armv7m/src/guests/checks.rs` | a step shows each rule, and its opposite is refused |
| tests of the engine | `crates/semulith-armv7m/src` | every encoding of 16 bits is known or refused as in the manual, exceptions, faults, priorities, the timer, the regions, the floating-point unit |
| random programs beside QEMU | `scripts/compare_armv7m.py` | a model by others does the same, register by register |
| texts beside LLVM's assembler | `scripts/compare_thumb2_text.py` | an assembler by others gives the same encodings |

All but the last two run at every commit. Those need `qemu-system-arm` and `llvm-mc`.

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

## What this does not show

The records and the definition have the same author. If a sentence of the manual was understood wrongly, both can be wrong in the same way. QEMU is the
answer to that, as far as it goes: it does not count cycles as the manual does, it goes on at a sleep, and it stops at a lockup. For these only the
records speak.

The cycles stand on two tables of the manual, for a memory that never waits.

Nothing here has been compared with a real chip.
