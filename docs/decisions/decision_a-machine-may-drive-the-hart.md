# A machine may drive the hart: interrupt levels and time are inputs between steps

- **Type:** `decision`
- **Date:** `2026-12-24`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.26` slice b, `SEMULITH-P4-0452`; asked for by `P5-BOARD.15`, whose board has a timer block. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: How does a machine with a timer or an interrupt controller interrupt the hart, where does the time register's value come from, and what stays true of a hart that no machine drives?

## What was in the way

Contract version 5 held MSIP, MTIP and MEIP at zero and made the hart's own cycle count the only time. Both were true of the laboratory. Neither is true of a board with a timer block: its counter is a register that a program can write, and it raises MTIP.

## The call

A machine drives five things: the levels of MSIP, MTIP and MEIP, the interrupt controller's signal into SEIP, and `time`. They are one typed value, `Inputs` (`crates/semulith-core/src/inputs.rs`), which the machine hands over between two steps with `ArchitecturalState::drive`.

| Question | Answer | Source |
| --- | --- | --- |
| Can software clear a machine level? | No. It writes the register of the device that drives it. | RVP-MACHINE §2.1.1.9 |
| What is SEIP? | The OR of the bit that software writes and the controller's signal. | RVP-MACHINE §2.1.1.9 |
| What do CSRRS and CSRRC modify in SEIP? | Software's bit alone. Otherwise the signal would stay set after it fell. | RVP-MACHINE §2.1.1.9 |
| What does `time` read? | The driven `mtime`; without one, the cycle count, as before. | RVP-MACHINE §2.1.1.10 |
| What does Sstc compare with? | The same value that `time` reads. | RVP-SSTC §12.1 |

A hart that nobody drives behaves as under version 5. The laboratory drives nothing, so its 210 guests and the credited cases keep their meaning, and no credit lapsed.

## What was rejected

- **Interrupts as events in a queue.** The specification defines levels. A queue would need rules for lost and repeated events that no source gives.
- **Interrupts as an answer to a memory request.** An event could then arrive in the middle of an instruction.
- **A device in the engine.** The timer block is a device of a board, with its own dossier (`sifive-clint-lab-v0`). The processor knows only levels.

## What stays open

`state.sexp` says that a new environment contract must reopen its census of hidden state. Its table of `mip` still states what the hart stores, which is unchanged, but the census was answered for a hart that nothing drives. Every credited case pins that file, so it is edited once, when the cases are captured again (`P4-SYSTEM.26`). Until then `G-STATE` reads open.

## How to apply

- A board calls `drive` before each step, with the levels its devices show and the time its counter has.
- A device that writes memory needs a rule about reservations first: the contract still says that nothing but the hart ends one.
