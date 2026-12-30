# The evidence

| What | Where | What it shows |
| --- | --- | --- |
| 21 programs, 373 steps | `profiles/avre-plus-lab-v0/guests/` | at each step the engine changes what the manual says, and nothing else; every one of the 86 encodings and of the 111 names runs |
| each value of each record, changed | `crates/semulith-avr/src/guests.rs` | a wrong value is refused, and so is one that is missing |
| 110 checks for the 47 rules and the 8 expectations | `crates/semulith-avr/src/guests/checks.rs` | a step shows each rule, and its opposite is refused |
| tests of the engine | `crates/semulith-avr/src` | every instruction with all its operands against the formulas of the manual, the stack, interrupts, the assembler |
| random programs beside QEMU | `scripts/compare_avr.py` | a model by others does the same, register by register |

All but the last one run at every commit. The last one needs `qemu-system-avr`.

## The guests

| Guest | What it does | Steps |
| --- | --- | --- |
| `asleep` | the sleep, an interrupt that ends it, one that cannot, the watchdog, a breakpoint | 17 |
| `bits` | one bit of a register whose other bits must not notice | 6 |
| `branches` | every branch, with its flag alone and with all the others | 112 |
| `differences` | differences, comparisons and NEG, with every flag | 19 |
| `flags` | each flag alone, by its name and by its number | 19 |
| `inside` | the registers, the stack pointer and the flags as bytes of the data | 14 |
| `interrupts` | two interrupts at once, one within another, and what comes between them | 30 |
| `jumps` | jumps forwards, backwards and to an address in Z | 7 |
| `logic` | operations on bits, and which flags stay | 14 |
| `memory` | loads and stores with each pointer, moving and at a distance | 31 |
| `moves` | moves, exchanged halves, one bit through T | 12 |
| `nothing` | a word that is no instruction | 3 |
| `own` | a pointer that is loaded or stored through itself | 7 |
| `products` | products of numbers and of fractions, with and without a sign | 14 |
| `rewrite` | a program that writes an instruction and runs it | 9 |
| `shifts` | shifts by one place, and the bit that falls out | 12 |
| `skips` | instructions that leave out the next one, of one word or two | 12 |
| `stack` | calls and returns, and the two bytes of an address | 15 |
| `sums` | sums of one byte and of two, with every flag | 11 |
| `tables` | bytes from the program memory | 6 |
| `wrap` | from the end of the program memory to its beginning | 3 |

## What this does not show

The records and the definition have the same author. If a sentence of the manual was understood wrongly, both can be wrong in the same way. QEMU is the
answer to that, as far as it goes: the comparison leaves out cycles, interrupts and the sleep. For these only the records and the tests of the chip
speak.

Nothing here has been compared with a real chip.
