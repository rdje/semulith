# A processor with an engine of its own is held by records of every step

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.1` slice c, the first such unit

## The question

The project's units had two shapes. A RISC-V processor composes shared encoding tables and runs on the shared engine, and its guests are compared step by
step. The DSP has a crate of its own, and only the end of a program is compared with a reference. The Cortex-M0+ has a crate of its own too, but its
instructions are data and its programs can be followed step by step. Which rules hold for it?

## The decision

1. **The vehicle says it.** `profile.sexp` declares `(route sibling-crate) (comparison per-step-trace)`, and the text of the vehicle says where the instructions are.
2. **Every declared instruction has to be in the record of a guest.** `EXERCISE-COVERAGE` judges such a unit by its `*.expected.sexp`, as it judges a RISC-V one.
3. **The declared scope is compared with the instruction table by a test of the crate**, because `UNIT-COMPOSITION` only knows shared tables. The gate says so in its line.
4. **A record names everything that a step changes**, and the test refuses a change that the record does not name. Flags, both stack pointers, the number of the
   exception, the masks, words of memory and cycles count.
5. **Each rule of the contract names a step that shows it, and what the step would have done without the rule.** The table is in the crate, and a test compares
   its names with the contract.
6. **What the processor expects of its surroundings is checked by breaking it.** One guest runs in surroundings that do not keep the promise, and has to notice.

## Why

The end of a program hides what its middle did wrong and undid. A record of each step shows it, and it can be written before the program runs. That is the only
evidence here that does not come from the engine or from another model.

## Rejected

- **An `encoding.sexp` for the unit**, made from the crate's table. It would be a second copy that nothing needs.
- **Records written by a second program**, as for the RISC-V units. It would have to know every rule of the exceptions, and would be a second engine. The records
  are short enough to be worked out by hand, and the random programs have QEMU.

## How to apply

The next processor with a crate of its own declares the same vehicle, puts its guests and their records into `profiles/<unit>/guests/`, and takes
`crates/semulith-armv6m/src/guests.rs` and `guests/checks.rs` as the pattern.
