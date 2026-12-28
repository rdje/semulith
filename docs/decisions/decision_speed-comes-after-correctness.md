# Speed comes after correctness, and then it matters

- **Type:** `decision`
- **Date:** `2026-12-28`
- **Status:** `active`
- **Owner / source:** the user, in two messages on 2026-12-25
answers: When is Semulith made fast, how fast, and what may that change?

## The fact / decision

The user's words: "Maybe this wasn't part of the initial roadmap, but after functional correctness is achieved, we need to make SEMULITH run at speed, that is make it run as fast
as it possibly can." And: "At full speed it shall be feel like we are working on a normal and real PC, so SEMULITH shall run really fast when functionality is locked."

1. **First correct, then fast.** The tree [`SPEED`](../tasks/SPEED.md) begins when the gates `BOARD`, `LINUX` and `SYSTEM` have decided on version 3 of the processor.
2. **Fast means that a person notices no difference to a real computer.** The aim is about 1,000 million steps a second; the engine makes about 13 million today.
3. **Today's engine stays, and judges every faster one.** A faster path is derived from the same definitions and may change no result.

## Why

A fast model that is wrong gives wrong answers with confidence, and everything that is built on it inherits them. A slow one costs only time. And speed is easier to prove when there is
a trusted engine to compare with.

## How to apply

- Before the tree begins, work on speed only where a test cannot be run otherwise. `P4-SYSTEM.26` a and g were such work.
- A proposal for speed names the comparison that shows that no result changed.
