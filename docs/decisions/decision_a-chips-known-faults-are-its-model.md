# A chip's known faults are part of its model

- **Type:** `decision`
- **Date:** `2026-12-31`
- **Status:** `active`
- **Owner / source:** `MCU-RP2350.1` slice a, the processor of the RP2350

## The question

The data sheet of the RP2350 lists faults of the chip. Two are in its RISC-V processor. In a region of protected memory the rights to read and to execute have
changed places (RP2350-E6). And user mode waits with an interrupt while `mstatus.MIE` is clear, where the architecture lets it come (RP2350-E7). Does the
model follow the architecture or the chip?

## The decision

1. **The chip.** A unit that names a chip does what the chip does, faults included, if its maker has published them.
2. **Each fault is one decision of the profile and one constant of the hart.** The engine asks the hart, so the other processors keep the rule of the architecture,
   and a chip without the fault is one constant away.
3. **The fault is named where a reader meets it:** in the decision, in the requirement that it changes, and in the book's page of gaps.
4. **What nobody has published is not added.** If a program shows that a chip does something else, that is a finding, and it gets a source first.

## Why

A model of a chip is there to say what a program will do on that chip. A program that sets up its regions by the architecture alone works on a model that
follows the architecture, and leaks memory to user mode on the chip. That is the mistake that a model can show before the chip does.

The simulators follow the architecture. So the guests that touch a fault cannot be compared with them, and the script that compares names them. The guest
`pmp-span` has the same regions with rights that read the same in both orders, so that all the rest is compared.

## Rejected

- **A switch between the chip and the architecture.** It would double what has to be proved, and nobody has asked for a chip that does not exist. The maker's
  later steppings can be units of their own.
