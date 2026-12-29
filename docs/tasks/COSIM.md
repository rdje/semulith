# COSIM: a design in an event-driven simulator beside a model, and in its place

## Metadata

- Tree ID: `COSIM`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: a model that can be trusted as if it were the chip
- Gate: none of its own yet; it may not change the result of any gate
- Depends on: `.1` to `.3` on nothing; `.4` on a server in NEXSIM, whose own user decides about it; `.6` on a simulator that reads RTL files
- Unlocks: the RTL of a chip as the judge of its model; a board with a part that exists only as RTL
- Created: `2026-12-29`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-28`: NEXSIM, the user's own event-driven simulator, and Semulith shall find a way to simulate together, "despite living in
different world".

A model here says what a program sees of a device. RTL says what each register of the device does at each edge of its clock. The two meet where a program
meets the device: at the bus and at the interrupt. Everything there belongs to one clock, so the two can be compared edge by edge, and one can stand in
for the other.

Two uses follow, in this order:

1. **The design judges the model.** Both get the same accesses, and every read, every level of the interrupt and every number of cycles has to agree.
2. **The design takes the model's place.** A board has the design as one of its parts, and a program uses it.

## What there is

- The boards run by cycles or by steps, and a device is asked with a read, a write and a number of cycles that pass. None of that depends on where
  the device computes.
- The message list and the text of the first shared block, a small timer, stand in [the book](../book/src/plan/cosimulation.md). NEXSIM has checked both:
  the messages against its engine, and the timer with a program of its own, which it wrote from the text alone.
- NEXSIM cannot read RTL files yet. Its designs are built through its programming interface. The parsers for SystemVerilog, Verilog and VHDL exist in PGEN,
  the user's parser generator; names, types and hierarchy are NEXSIM's own work, without a date.

## Non-Goals

- No simulator of our own for RTL.
- Nothing that only NEXSIM can do. Any program that speaks the messages can stand at the other end.
- No claim that a chip is right because its model and its design agree. Both can have read the same sentence wrongly.
- No speed in version 0. Each cycle costs a few messages.
- No change of an existing model's result.

## Acceptance Criteria

- A device that is described in one text, built twice by two sides that did not look at each other, agrees at every edge over a list of random accesses.
- Two runs of the same list give the same messages, byte for byte.
- Every planted mistake, on either side, is found and named by the access at which it shows.
- An `x` or `z` where a value is sampled is an error, never a 0.

## Task Tree

- ID: `COSIM`
  Status: `active`
  Goal: a design and a model run together, first side by side and then one in the other's place.
  Children: `COSIM.1`, `COSIM.2`, `COSIM.3`, `COSIM.4`, `COSIM.5`, `COSIM.6`

- ID: `COSIM.1` — **what both sides agree on**
  Status: `done` (`2026-12-29`)
  Goal: who leads, the messages, the rules of time, and a first block that both can build from its text.
  Acceptance: both sides have checked the texts against what their engines can do, and no question is open.
  Done (`2026-12-29`, `SEMULITH-CO-0001`; evidence target/cosim): **the messages and the timer are agreed.** Semulith leads, owns the time and the clock, and starts the
  simulator as a child process. It samples the outputs just before an edge and changes the inputs a quarter of a period behind it.
  **What checking found.** The first edge cannot be at time 0, because the sample before it would be before the start. The outputs before the first edge
  have no value in RTL, so nobody may sample them. A design can end itself or loop for ever at one time, and both need an answer. And the timer's text said
  in two places less than its own rules about when the interrupt rises and falls.

- ID: `COSIM.2` — **our side of the messages**
  Status: `done` (`2026-12-29`)
  Goal: a crate that starts the simulator, speaks the messages, makes the clock and does a bus access; and a small stand-in for the simulator, so that every
  test runs without one.
  Acceptance: each rule of the text has a stand-in that breaks it and is refused by the rule's name; a simulator that does not answer, ends early or never
  stops is an error within a limit.
  Done (`2026-12-29`, `SEMULITH-CO-0002`; evidence target/cosim/b): **the crate `semulith-cosim`**. It starts a simulator as a child process, holds every answer against 13 rules,
  makes the clock, samples just before an edge, changes inputs behind it, and does a bus access. It depends on no other crate: it knows signals and time, and
  no device of this project. The stand-in is a small simulator for designs written in Rust, as a library and as the program `semulith-standin`.
  Two rules cannot be seen from outside in general: that the inputs of one time change together, and that they come behind the design's own work. A design
  that shows it if they do not is part of the tests here, and is needed again for `.4`.

- ID: `COSIM.3` — **the timer, twice**
  Status: `pending`
  Goal: the timer as a unit with a dossier and a model like any other, and as a second description in the stand-in, written from the text alone.
  Acceptance: the example of the text, a list of random accesses, the same list again, and planted mistakes on both sides.

- ID: `COSIM.4` — **the timer in NEXSIM**
  Status: `blocked` (NEXSIM builds its server when its own user says so)
  Goal: the comparison of `.3` with NEXSIM's design at the other end.
  Acceptance: as for `.3`, with the versions of both programs in the record.

- ID: `COSIM.5` — **a design on a board**
  Status: `pending`
  Goal: a part of a board that answers through the messages. The processor waits as long as the design makes it wait.
  Acceptance: a program uses the timer on a board and sees no difference between the model and the design; a board with such a part refuses to be saved.

- ID: `COSIM.6` — **the published RTL of a chip judges its model**
  Status: `pending`
  Goal: a device of which this project has a model from the manual and the maker has published the RTL. The model was not written from the RTL, so each can
  find the other's mistakes.
  Acceptance: a list of the differences, each with its cause: the model, the RTL, or a sentence that can be read in two ways.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `COSIM.3` | `pending` | the first comparison; both descriptions of the timer can be written here |

## Decisions

- `2026-12-29`: a design runs in a process of its own, Semulith leads, and the two exchange text (`docs/decisions/decision_a-design-runs-beside-semulith-in-its-own-process.md`).

## Open Questions

- Which device is the first for `.6`. SiFive has published the RTL of its E300 platform, on which the FE310 stands, and the blocks for a serial port, pins, a
  pulse-width modulator and a serial interface. They are written in a Scala-based language, from which the Verilog has to be generated first. The licence,
  and what the FE310-G002 has beyond them, have to be read before this is planned.

## Blockers

- `.4` waits for NEXSIM, `.6` for a simulator that reads RTL files. `.2`, `.3` and `.5` wait for nobody.

## Verification Log

| Date | Leaf | Command | Result |
| --- | --- | --- | --- |
| `2026-12-29` | `COSIM.1` | the example of the timer, computed by a script here and by a second one that NEXSIM wrote from the text | the 19 rows are the same; NEXSIM reports 4,000 random runs of 40 edges against the sentences that follow from the rules |
| `2026-12-29` | `COSIM.2` | `cargo test -p semulith-cosim`; planted faults | 28 tests pass, 6 of them with the stand-in as a process; 106 of 106 faults caught |

## Commit Log

| Leaf | Commit | Carries |
| --- | --- | --- |
| `COSIM.1` | `SEMULITH-CO-0001` | the tree, its decision, and the two texts |
| `COSIM.2` | `SEMULITH-CO-0002` | the crate `semulith-cosim` with its stand-in |

`COSIM.2` (`2026-12-29`, `SEMULITH-CO-0002`):

- [x] **ROOT CAUSE (the issue)** — the messages were agreed on and nothing spoke them: `git ls-files crates/semulith-cosim | wc -l` gave 0.
- [x] **FIX** — the crate `semulith-cosim`: `Value`, `Link` and `Process`, `Simulator` with its rules, `Clocked`, `Bus`, and the stand-in.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cosim` → `test result: ok. 28 passed; 0 failed` over its two test programs; `python3 -B target/cosim/b/faults.py` → 106 planted faults, each caught.
- [x] **NO REGRESSION** — no other crate depends on it, and none was changed. `cargo clippy -p semulith-cosim --all-targets -- -D warnings` → rc=0.

## Changelog

- `2026-12-29`: `.2` done (`SEMULITH-CO-0002`): our side of the messages, and a stand-in for the simulator.
- `2026-12-29`: tree created, `.1` done (`SEMULITH-CO-0001`).
