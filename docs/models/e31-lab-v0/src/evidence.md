# The evidence

| What | Where | What it shows |
| --- | --- | --- |
| 30 programs, 1,882 steps | `profiles/e31-lab-v0/guests/` | at each step the engine changes the registers that the specification says, and no others |
| the same programs a second time | `crates/semulith-verify/src/run_e31/tests.rs` | a run is the same again from a reset |
| 15 pairs of instructions, exchanged on purpose | the same file | the programs notice when an instruction does what its neighbour should |
| tests of the engine with this processor | `crates/semulith-core/src/hart/tests.rs` | interrupts and waiting, which a program alone cannot cause |
| the same programs on Sail and on Spike | `scripts/run_e31_smoke.py` | two simulators that others wrote agree, step by step |

The first four run at every commit. The last one needs the simulators, which `scripts/fetch_references.sh` gets.

## Where the simulators differ

Each difference is named in the script with its reason. One that is not named is a finding, and so is a named one that does not occur.

| Program | Who | Why |
| --- | --- | --- |
| `csr-choices` | both | what a write of a reserved value does. The architecture leaves it open, and `profile.sexp` decides |
| `csr-outside` | both | registers that later versions of the architecture have and this chip does not |
| `csr-events` | both | the event counters have 40 bits on this chip, 64 in Sail, and none in Spike |
| `csr-cycle` | Sail | a write to the cycle counter: Sail's clock ticks after it, and here the write takes that tick's place |
| `mode-wait` | Spike | user mode has `wfi` there |
| `mode-handler` | Spike | a table of handlers may stand at any multiple of 4 there |
| `csr-forms` | Spike | the number of the core, which Spike gives as its own, and the bits that open its counters |
| `csr-absent`, `csr-counters`, `mode-counters`, `mix-edge` | Spike | it runs five instructions of its own first, and counts them |

Spike also puts the address of an `ebreak` in `mtval`, as later versions of the architecture allow. The script takes that address for zero, only where a handler reads
the register after one, and says how often it did.

## What this does not show

The second reading and the definition have the same author. A mistake about what the text means could be in both. The two simulators are the
answer to that, and they do not cover the rows above.

Such a mistake was there. The unit asked every handler for a multiple of 64, by a sentence of the manual's Table 18, and the simulator was set to do the same. A
Zephyr shell that others had built for a board with this chip has its handler elsewhere, and it did not start. The rule is `D-TRAP-VECTOR` now.

A second kind was there too. Both readings were of the version 1.13, and the chip follows 1.10 of 2017. When that document was at hand, a reader who had not
written the unit held the two against each other. The unit had followed later rules for `mtval` at an `ebreak`, for illegal values in three fields, and for one bit of
`mcounteren`. The two simulators could not show it, for neither knows version 1.10.

Nothing here has been compared with a real chip.
