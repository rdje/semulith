# Every Arm processor, one engine for each architecture

- **Type:** `decision`
- **Date:** `2026-12-29`
- **Status:** `active`
- **Owner / source:** the user, on 2026-12-29; the order is the workflow's
answers: Which Arm processors does Semulith model, with how many engines, and in which order?

## The fact / decision

The user's words: "SEMULITH needs to support all Arm CPUs, I mean all families, no exceptions".

1. **All families.** The tree [`ARM-ALL`](../tasks/ARM-ALL.md) has a leaf for each architecture, from the ARM1 to Armv9-A.
2. **One engine for each architecture.** A processor is an engine with options. A second engine for the same instructions would be a second place for the
   same mistake.
3. **The order:** the Cortex-M family; the 64-bit processors, from the Cortex-A76; Armv7-A and Armv7-R, from the Cortex-A8; Armv4 to Armv6; Armv8-R; the first ones.

## Why

The Cortex-M family is half done, and the boards in work need it. The Cortex-A76 comes next because its manual is held, QEMU can judge it, and the Raspberry Pi 5
has it. Armv7-A has the appendices for Armv4 to Armv6, so those follow it. The first processors come last: fewest programs need them, and of the ARM1 to ARM6 no manual was found.

## How to apply

- A new Arm processor starts with the question which engine it is, and which options it needs.
- A missing manual is a request in `materials/requests.sexp`, and the processor's row says so. It is no reason to leave the processor out.
- Work in progress is not dropped for this goal. It is the order for what comes next.
