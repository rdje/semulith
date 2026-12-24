# The firmware under Linux is OpenSBI, as its project publishes it

- **Type:** `decision`
- **Date:** `2026-12-24`
- **Status:** `active`
- **Owner / source:** `P6-LINUX.2`'s open question, answered with `P6-LINUX.1` slice a (`SEMULITH-P6-0001`). The call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Which firmware runs below Linux on a SEMULITH board, in which version, and what would change that?

## The fact / decision

OpenSBI 1.7's released `fw_dynamic.elf`, unchanged and pinned by hash in `systems/alpine-on-virtboard/system.sexp`, runs in machine mode and starts the kernel. No part of SBI is
modelled in the host.

## Why

- `REQ-D-SBI` selects SBI 2.0 by real firmware and calls a host-modelled SBI a different contract. OpenSBI 1.7 offers SBI 3.0, whose calls include those of 2.0, and the kernel says which it uses.
- It is the reference implementation, its source is public, its licence is BSD-2-Clause, and the release has a binary. So nothing has to be built before the first boot.
- It needed no change. It found the board's serial port, timer and power switch from the device tree alone.

## What was not chosen

- A firmware of our own: more code to trust, and a boot would then show our reading of SBI twice.
- An SBI answered by the host: fast, and a different contract. If one is ever wanted it gets its own name and its own runs.
- Building OpenSBI from source: worth doing when its configuration has to change. It would need a pinned compiler first.

## How to apply

A new version is a new pin: change the download, its hashes and the image's hash together, and run the system again. A failure in the firmware is reported to its owner by class
(`P6-LINUX.7`); it is never patched to make a boot proceed.
