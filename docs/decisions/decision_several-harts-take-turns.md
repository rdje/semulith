# Several harts take turns, whole steps at a time, and a turn is at least 32 steps

- **Type:** `decision`
- **Date:** `2026-12-28`
- **Status:** `active`
- **Owner / source:** `MC-MULTICORE.1` slice a, `SEMULITH-MC-0001`. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: In which order do several harts of one machine execute, what does each see of the others' stores, which progress is promised to each, and what does such a run not show?

## The call

**A run of several harts is one sequence of whole instruction steps.** One hart takes a step, all its memory requests are answered, and only then does a hart take the next one. The harts take turns, and a turn is a number of steps in one piece.
Which hart has which turn, and how long it is, is an input of the run and is recorded with it. So the same inputs give the same run, as with one hart.

| Question | Answer | Source |
| --- | --- | --- |
| Is that allowed? | Yes. The sequence itself is a global memory order. It keeps every hart's program order, each load gives the latest store before it, and no foreign store falls between the two halves of an AMO. | RVI-RVWMO §17.1.1.4 |
| What does a hart learn of another's store? | Its address and length, before the next step, by the report that a device's write has today (`memory_written`). It ends a reservation of which it touches a byte. | RVI-A §12.1.2 |
| And of another's load, or LR? | Nothing. They end no reservation. | RVI-A §12.1.3 |
| What is promised to harts in constrained LR/SC loops? | More than the architecture asks: each of them succeeds, if turns have at least 32 steps. | RVI-A §12.1.3, and below |
| Which hart is which? | The machine numbers its harts at the cold reset. The numbers differ, and one is 0. | RVP-MACHINE §2.1.1.5 |
| What time does each read? | The machine's one `mtime`, which every hart is handed. It moves by one each time as many steps are taken as there are harts, whoever takes them. | RVI-ZICNTR §6.1.1 |
| Do FENCE.I and SFENCE.VMA reach other harts? | No. Each acts on its own hart, and software asks the others by an interrupt. | RVI-ZIFENCEI §4.1, RVP-SUPERVISOR §11.1.3.2 |

## Why 32 steps

The architecture promises only that *some* hart gets through (§12.1.3). That is not much. In a trial, two harts of today's processor increment one counter for ever, one of them with a longer loop. When they alternate step by step, the short loop succeeds
83,332 times in a million steps, and the long one **never**. That is lawful, and an operating system with a lock would stand still on it.

A constrained loop has at most 16 instructions. So within 32 steps in one piece a hart comes back to its LR and through its SC, wherever it was, and nobody else stores anything meanwhile. It was measured too: with a loop of 16 instructions, every turn
of 30 steps or more has its success, against one other hart and against three. Turns of 29 steps do not always.

What else can end an attempt is the hart's own trap, or a device that writes to the reserved bytes. The architecture excepts both.

## The trial

Two, three and four harts, one memory, 205 orders (step by step, pieces of 2, 3, 7 and 100 steps, and 200 drawn ones), 500 increments each. It is a trial with the processor as it is, and no evidence for any gate.

| Increment by | Another hart's stores | Counts lost |
| --- | --- | --- |
| LR/SC | reported | none, in all 615 runs |
| LR/SC | **not** reported | some, in all 615 |
| AMOADD | reported | none, in all 615 |
| a load, an addition and a store | reported | some, in all 615 |

The two rows that lose counts show that the harts do meet. So the processor needs no new engine for this: it needs its number, and a machine that takes turns.

## What such a run does not show

Every load here sees the latest store of any hart. Real harts may do less: with two harts that each store one word and then load the other's, RVWMO lets both loads give the old values. In the trial's 205 orders that never came.
So a program that forgets a fence runs well here and may fail on hardware. No report may say otherwise. Whether Semulith should look for such outcomes is `MC-MULTICORE.5`, with a checker that exists and a pinned set of litmus tests.

## What was rejected

- **A thread of the host for each hart.** The order would be the host's, so no run could be repeated. Host threads are not multicore (`ENV-04`).
- **One step each, in turn, as the only order.** It is the simplest, and it starves a hart as shown. It stays available, since it finds other mistakes than long turns do.
- **An order of single memory requests.** Finer. It could show something new only inside an instruction that makes several requests, and it needs an engine that stops in the middle of one.
- **Store buffers in the default machine.** A weak machine is one choice among many that RVWMO allows. It would be a model of a certain hardware, and it needs its own sources and its own name.

## How to apply

- The contract gets **version 8**. With one hart, everything reads as in version 7, whose records stay as they are. Those that a second hart makes untrue are superseded, and one is new: who takes which step.
- `mhartid` becomes a value that the machine sets at reset. `state.sexp` states it, and every credited case pins that file, so this waits for the processor's version 3 to be decided and then goes in one window (`MC-MULTICORE.1` slice b).
- The order of turns belongs to the machine, and the runner that takes them to `semulith-board`. The default is turns of 64 steps. A drawn order says its seed and the longest wait of a hart, which is what "eventually" means in it.
