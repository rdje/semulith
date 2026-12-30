# The evidence

| What | Where | What it shows |
| --- | --- | --- |
| 16 programs, 494 steps | `profiles/cortex-m0plus-lab-v0/guests/` | at each step the engine changes what the manual says, and nothing else; every one of the 86 encodings runs |
| each value of each record, changed | `crates/semulith-armv6m/src/guests.rs` | a wrong value is refused, and so is one that is missing |
| 112 checks for the 50 rules and the 6 expectations | `crates/semulith-armv6m/src/guests/checks.rs` | a step shows each rule, and its opposite is refused |
| tests of the engine | `crates/semulith-armv6m/src` | every encoding of 16 bits is known or refused as in the manual, exceptions, priorities, the timer, the regions |
| random programs beside QEMU | `scripts/compare_armv6m.py` | a model by others does the same, register by register |

All but the last one run at every commit. The last one needs `qemu-system-arm`.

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

## What this does not show

The records and the definition have the same author. If a sentence of the manual was understood wrongly, both can be wrong in the same way. QEMU is the
answer to that, as far as it goes: it does not count cycles as the manual does, it goes on at a sleep, and it stops at a lockup. For these only the
records speak.

The cycles stand on one table of the manual, for a memory that never waits.

Nothing here has been compared with a real chip.
