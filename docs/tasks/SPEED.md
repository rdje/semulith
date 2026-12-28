# SPEED: as fast as a real computer, once what it does is right

## Metadata

- Tree ID: `SPEED`
- Status: `proposed`
- Roadmap lane: optimization, after the milestones (`ROADMAP.md` §1, the row of the backend)
- Gate: none; it may not change the result of any gate
- Depends on: the decisions of the gates `BOARD`, `LINUX` and `SYSTEM`, all on version 3 of the processor
- Unlocks: a computer in a window that a person can work with; tests of minutes that take hours today
- Created: `2026-12-28`
- Owner: repo-local workflow

## Goal

The director's two messages of `2026-12-25`: "after functional correctness is achieved, we need to make SEMULITH run at speed, that is make it run as
fast as it possibly can", and "At full speed it shall be feel like we are working on a normal and real PC, so SEMULITH shall run really fast when
functionality is locked."

In numbers: about 1,000 million steps a second, where the engine makes 13 million today. A person who types at Linux waits for no answer, and Linux is
there within some ten seconds.

## What there is

- The engine evaluates the definition of each instruction as data. Two rounds of work made it about 70 times faster without a change in any result
  (`P4-SYSTEM.26` a) and a third faster again (`.26` g): from 0.19 to 13.18 million steps a second, then from 535 to 362 cycles of the host for one step.
- Such an evaluator has a floor. At 1,000 million steps a second the host has three or four cycles for a step. Only code for the host itself does that:
  the guest's program has to be translated.
- The definitions are data. So the translator can be generated from the same definitions as the engine, and no instruction is described twice.
- The clock of the boards ticks once in a step, 10 million times in a second of the guest. Today that second lasts about as long as a real one. An engine
  that is 75 times faster would let the guest's clock run 75 times too fast. So speed needs another clock before anybody can feel it.

## Non-Goals

- Not now. No leaf begins before the three gates have decided, whatever a profile shows.
- No result that differs. An optimization that changes a register, a byte, or the step at which an interrupt comes is a defect.
- No second description of an instruction, written by hand for speed.
- No claim about the time that a program takes on hardware.

## Acceptance Criteria

- Each program of `.1` runs at the speed that `.1` sets for it, measured on a quiet host.
- The engine of today stays, and is the judge: every fast path gives the same state as the engine, at every point where the two can be compared.
- Every run can still be repeated to the byte, and one that kept pace with a real clock can be replayed from its recording.
- Code that needs `unsafe` stands in one crate of its own, which has its own review. The models stay without it.
- The browser build keeps working. It may be slower, and says how fast it is.

## Task Tree

- ID: `SPEED`
  Status: `proposed`
  Goal: a computer made of these models feels like a real one, and computes what the slow one computes.
  Children: `SPEED.1`, `SPEED.2`, `SPEED.3`, `SPEED.4`, `SPEED.5`, `SPEED.6`

- ID: `SPEED.1` — **what is measured, and how fast it has to be**
  Status: `pending`
  Goal: a small set of programs with a target for each: Linux from power-on to its prompt, an answer at the prompt, a compiler, a database, and loops
  that only compute, only use memory or only trap. Host cycles and host instructions for one step are counted beside the time, because a busy host spoils
  a time. An established emulator runs the same programs as a yardstick, and not as a judge.
  Acceptance: a table of today's numbers with their spread, a target for each row, and one command that measures again.

- ID: `SPEED.2` — **a clock that keeps pace with the host**
  Status: `pending`
  Goal: a mode in which a second of the guest lasts a real second at any speed of the engine. When the guest saw which time is recorded with everything
  else that comes from outside, so that a replay needs no clock. Today's mode, in which a step is a part of a second, stays the one for evidence.
  Acceptance: a recorded session of Linux at the prompt replays to the byte.

- ID: `SPEED.3` — **what the evaluator can still give**
  Status: `pending`
  Goal: straight runs of instructions that are decoded once and run without asking for each step what only a trap, a store to code or an interrupt changes.
  It needs no `unsafe`, helps the browser as well, and prepares the blocks that a translator takes.
  Acceptance: the numbers of `.1` before and after, and the comparison of `.5` on each.

- ID: `SPEED.4` — **a translator that is generated from the definitions**
  Status: `pending`
  Goal: a decision first, with measurements: an existing code generator as a dependency, or a small one of our own; which hosts; what the browser does.
  Then code of the host for each block of the guest, memory and translation of addresses included, and a return to the engine for all that is rare.
  Acceptance: the target of `.1`, and `.5` without a difference.

- ID: `SPEED.5` — **the proof that nothing changed**
  Status: `pending`
  Goal: the fast path beside the engine: every test program and every architecture test, random programs with traps in the middle of a block, code that
  changes itself, and Linux. Interrupts come at the same step in both. Faults planted in the translator show that the comparison sees them. It is built
  before `.3` and `.4` land, because they are judged by it.
  Acceptance: no difference, and every planted fault caught.

- ID: `SPEED.6` — **devices that do not hold it up**
  Status: `pending`
  Goal: disk and network move whole pages, and a device that has nothing to do costs nothing. What a program sees of their order stays.
  Acceptance: the rows of `.1` that wait for a device.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `SPEED.1` | `pending` | nothing is made faster before it is known what is slow, and how fast is enough; the tree waits for the three gates |

## Decisions

- `2026-12-28`: correct first, then fast (`docs/decisions/decision_speed-comes-after-correctness.md`). The engine stays the authority, as
  `decision_interpreter-before-compiler.md` has it, and a translator is derived from the same data.

## Open Questions

- Whether an existing code generator can be a dependency of a project that pins and vendors all of them (`.4`).

## Blockers

- The three gates have not decided yet. This is the plan, not a fault.

## Verification Log

| Date | Leaf | Command | Result |
| --- | --- | --- | --- |
| `2026-12-28` | `SPEED` | none; the tree is a plan | the numbers above are those of `P4-SYSTEM.26` a and g |

## Commit Log

| Leaf | Commit | Carries |
| --- | --- | --- |
| `SPEED` | `SEMULITH-SP-0001` | the tree, its decision |

## Changelog

- `2026-12-28`: tree created, proposed (`SEMULITH-SP-0001`).
