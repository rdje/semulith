# The evidence

| What | Where | What it shows |
| --- | --- | --- |
| 44 programs, 3,418 steps | `profiles/hazard3-lab-v0/guests/` | at each step the engine changes the registers that the documents say, and no others |
| tests of the interrupt controller by itself | `crates/semulith-core/src/xh3irq/tests.rs` | each rule of its six registers |
| the same programs a second time | `crates/semulith-verify/src/run_hazard3/tests.rs` | a run is the same again from a reset |
| pairs of instructions, exchanged on purpose | the same file | the programs notice when an instruction does what its neighbour should |
| tests of the engine with this processor | `crates/semulith-core/src/hart/tests/hazard3.rs` and `hazard3/controller.rs` | interrupts, waiting and the two known faults, which a program alone cannot show |
| the same programs on Sail and on Spike | `scripts/run_hazard3_smoke.py` | two simulators that others wrote agree, step by step |

The first five run at every commit. The last one needs the simulators, which `scripts/fetch_references.sh` gets.

## Where the simulators go another way

Each reason is named in the script. A difference without one is a finding.

| Programs | Who | Why |
| --- | --- | --- |
| `fields` | both | the core's own instructions |
| `zc-moves`, `zc-lists`, `zc-return`, `zc-faults`, `mix-lists` | Sail | it does not have the instructions for lists of registers |
| `csr-own` | both | what the registers of this chip hold |
| `csr-absent` | both | they have a time register, and Spike has breakpoints |
| `csr-counters`, `mode-counters` | both | their counters run from the start |
| `pmp-user`, `pmp-locked` | both | the rights to read and to execute have changed places in this chip |
| `pmp-split` | both | here the fetch of one instruction is one access |
| `irq-arrays`, `irq-order`, `irq-nested`, `irq-user`, `irq-mix`, `pmp-machine` | both | the core's own interrupt controller and its rights for machine mode |

Spike also says in `mtval` what caused a trap. This chip's register is always zero, so the script takes zero there, only where a program reads the register, and
says how often. And Spike's log leaves out what a refused list did before it was refused. The instructions behind it show that it was done.

Two programs exist to get closer. `pmp-span` has regions whose rights read the same in both orders, and `csr-fields` has the registers in which the chip keeps
what the simulators keep. Both agree in every step.

## What this does not show

The rows above are where only the second reading speaks for the model, and it has the same author. A mistake about what the data sheet means could be in both.

Nothing here has been compared with a real chip.
