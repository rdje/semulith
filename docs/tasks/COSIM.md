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
  Children: `COSIM.1`, `COSIM.2`, `COSIM.3`, `COSIM.4`, `COSIM.5`, `COSIM.6`, `COSIM.7`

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
  Status: `done` (`2026-12-29`)
  Goal: the timer as a model, and as a second description in the stand-in, written from the text alone.
  Acceptance: the example of the text, a list of random accesses, the same list again, and planted mistakes on both sides.
  Done (`2026-12-29`, `SEMULITH-CO-0003`; evidence target/cosim/c): **the timer's model and its design agree** over the text's example and 20,000 random steps, 43,108 edges with
  4,950 reads, in two processes. The program `semulith-timer PROGRAM` makes the comparison with whatever program speaks the messages, so `.4` needs no more
  of our side. The random program aims at the hard places: a match together with a write of each register, and a reset in the middle of an access.
  **What this does not show**: both descriptions here have one author. A sentence of the text that was read wrongly was read wrongly twice. `.4` is the test of that.
  Changed on the way: the timer is no unit with a dossier yet. A dossier names a published source, and no board has this timer. `.5` puts it on a
  board, and there it gets one.

- ID: `COSIM.4` — **the timer in NEXSIM**
  Status: `done` (`2026-12-29`)
  Goal: the comparison of `.3` with NEXSIM's design at the other end.
  Acceptance: as for `.3`, with the versions of both programs in the record.
  Done (`2026-12-29`, `SEMULITH-CO-0004`; evidence target/cosim/d): **the model and NEXSIM's design agree, from the first run on**: the text's example and 60,000 random
  steps from three seeds, 129,903 edges with 14,933 reads and 1,611 rises of the interrupt line, each program twice with the same answers word for word.
  The versions: `semulith-timer` of `SEMULITH-CO-0003`; NEXSIM's `nexsim-cosim` 0.1.0, built from its commit `55aff910`, sha256 `1ee74d2737e03a25fab5111396e9f1d5045460d37744e2e2875b3236e75f8698`.
  The two descriptions have different authors, who built them from the text and did not see each other's before this run.
  **What this does not show**: that a chip behaves so. The timer is no chip; it was made for this. `.6` is the comparison with a real one.
  Nor two of the rules: that the inputs of one time change together, and that they come behind the design's own work. The timer behaves the same without
  them. `.5` asks for a design at the other end that does not.
  From NEXSIM, for `.5`: requests may be sent before the earlier answers are read. Who does so must read while it sends, or both sides wait
  for each other when the pipes are full, and must count only the first error, for every later request on its way is refused too.

- ID: `COSIM.5` — **a design on a board**
  Status: `done` (`2026-12-29`)
  Goal: a part of a board that answers through the messages. The processor waits as long as the design makes it wait.
  Acceptance: a program uses the timer on a board and sees no difference between the model and the design; a board with such a part refuses to be saved;
  and a design in NEXSIM that shows it if the inputs of one time do not change together, or not behind the design's own work.
  Slice a (`2026-12-29`, `SEMULITH-CO-0005`; evidence target/cosim/e): **a program on a board uses a timer that runs in another simulator.** `semulith board run --design timer@0x60000000:12 --simulator COMMAND` puts the design at that
  address of any board that is put together from its description, with its interrupt line at source 12. Without `--simulator` the block is the project's model of that name.
  One step of the board is one edge of the design's clock. The processor waits for as many edges as the design wants, and everything else on the board goes on meanwhile. The interrupt controller sees the line at an edge, as it was just before.
  With NEXSIM's timer (`nexsim-cosim` 0.1.0) a program that sleeps until its interrupts ran 61,239 steps of the board with 1,802 accesses: the console, the notes, the processor and the memory are those of the run with the model.
  **Since the same day the design can be a SystemVerilog file.** NEXSIM serves one (its commit `5b9818b2`, with PGEN's parser). Its `timer.sv` agrees with the model over 30,000 random steps, 64,802 edges, and the board's runs are the same again.
  A device that has no model here, `examples/cosimulation/adder.sv`, does its work on the board too. Six mistakes planted in `timer.sv` were all found by the comparison edge by edge, and none by the program on the board: a passing program says little about a device.
  A step costs 951 microseconds with NEXSIM and 0.7 with the model, and nearly all of that is the way between the two processes.
  **The book has a chapter for it**, `docs/book/src/plan/cosimulation/on-a-board.md`: every step from the build to a design of one's own, what happens inside, every limit with its reason, and what could be better and what that needs. Its program and its simulator in Python run in the tests.
  **Changed on the way**: the timer gets no dossier, and no board is made for it. A dossier names a published source, and this timer has only the page that describes it. What a person has is a design of their own and a board to try it on, so the design is an option of the run.
  Slice b (`2026-12-29`, `SEMULITH-CO-0006`; evidence target/cosim/f): **NEXSIM keeps the two rules that no single answer can break.** The design `order` (`examples/cosimulation/order.sv`) says when a process has seen one of two inputs of a time without the other,
  and what its own clock took of an input that changed at that moment. `semulith-order PROGRAM` asks: 200 times two inputs changed at one time, in one request or in two, and nobody saw them apart; 200 times an input changed when the design's own clock rose, and the clock took the old value.
  Whoever connects another simulator has the same tool.
  Slice c (`2026-12-29`, `SEMULITH-CO-0007`; evidence target/cosim/g): **a step beside a design takes 250 microseconds in place of 805.** None of the requests of an edge depends on the answer to another one, so Semulith sends them in one go and then takes the answers,
  each against the same rules as before. With three simulators at the other end the board's program ran 3.2 to 3.5 times as fast, and every run said the same as before, word for word. The messages have one sentence more: requests may be sent ahead.
  This closes the leaf. What would be faster still needs a new version of the messages, or no second process; the book's chapter has the list.

- ID: `COSIM.6` — **the published RTL of a chip judges its model**
  Status: `pending`
  Goal: a device of which this project has a model from the manual and the maker has published the RTL. The model was not written from the RTL, so each can
  find the other's mistakes.
  Acceptance: a list of the differences, each with its cause: the model, the RTL, or a sentence that can be read in two ways.

- ID: `COSIM.7` — **two descriptions of any design**
  Status: `done` (`2026-12-29`)
  Goal: a program that runs a design in two simulators with the same random inputs and names the first edge at which an output differs, without knowing the design.
  Acceptance: the same design twice gives no difference; planted mistakes are found, and how surely is measured; the book shows a run of each kind, and a test holds it to them.
  Done (`2026-12-29`, `SEMULITH-CO-0008`; evidence target/cosim/h): **`semulith-compare DESIGN --a "…" --b "…"`**. FSMGEN, another project of this maintainer, asked for it: it executes the source of a state machine and also makes HDL of it, and wants to know that the two do the same.
  Its own timer, a state machine written from the book's text alone, had no difference to the model in `semulith-timer` (40,000 random steps with 11 seeds), and the board's program `ticker.elf` ran with it as with the model. These are its reports of 2026-12-29, not runs of ours.
  **How sure it is.** 18 mistakes planted in the timer: with 2,000 edges a seed found one 84 times in 100, with 20,000 edges 99 times in 100, and four seeds found all. Quite random inputs would find few: the wide ones often repeat what an output has just had.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `COSIM.6` | `pending` | a design and a model by different hands can be compared edge by edge now; the first device has to be chosen, and its licence looked at |

## Decisions

- `2026-12-29`: a design runs in a process of its own, Semulith leads, and the two exchange text (`docs/decisions/decision_a-design-runs-beside-semulith-in-its-own-process.md`).

## Open Questions

- Which device is the first for `.6`. SiFive has published the RTL of its E300 platform, on which the FE310 stands, and the blocks for a serial port, pins, a
  pulse-width modulator and a serial interface. They are written in a Scala-based language, from which the Verilog has to be generated first. The licence,
  and what the FE310-G002 has beyond them, have to be read before this is planned.

## Blockers

- `.6` waits for a simulator that reads RTL files. `.5` waits for nobody.

## Verification Log

| Date | Leaf | Command | Result |
| --- | --- | --- | --- |
| `2026-12-29` | `COSIM.1` | the example of the timer, computed by a script here and by a second one that NEXSIM wrote from the text | the 19 rows are the same; NEXSIM reports 4,000 random runs of 40 edges against the sentences that follow from the rules |
| `2026-12-29` | `COSIM.2` | `cargo test -p semulith-cosim`; planted faults | 28 tests pass, 6 of them with the stand-in as a process; 106 of 106 faults caught |
| `2026-12-29` | `COSIM.3` | `cargo test -p semulith-cosim`; planted faults; `semulith-timer` with the stand-in | 39 tests pass; 66 of 66 faults caught; 43,108 edges agree, twice |
| `2026-12-29` | `COSIM.4` | `semulith-timer --seed N --steps 20000 nexsim-cosim` for the seeds 2, 3 and 4 | exit=0 three times; 129,903 edges agree, twice |
| `2026-12-29` | `COSIM.5` a | `cargo test -p semulith-board -p semulith-cosim -p semulith-cli`; 69 planted faults; the example program with both timers of NEXSIM and with the model | 490 pass, 0 fail; 69 of 69 caught; the same runs, exit=0 |
| `2026-12-29` | `COSIM.5` b | `cargo test -p semulith-cosim`; 14 planted faults; `semulith-order` with NEXSIM | 43 pass, 0 fail; 14 of 14 caught; both rules kept, exit=0 |
| `2026-12-29` | `COSIM.5` c | `cargo test -p semulith-cosim -p semulith-cli`; 28 planted faults; `semulith-timer` with NEXSIM; the board's program with the command before and now, in turns | 160 pass, 0 fail; 28 of 28 caught; 43,145 edges agree; 3.2 to 3.5 times as fast, the same output |
| `2026-12-29` | `COSIM.7` | `cargo test -p semulith-cosim`; 56 planted faults in the comparison; 18 in the timer that it judges | 59 pass, 0 fail; 56 of 56 caught; 18 of 18 found |

## Commit Log

| Leaf | Commit | Carries |
| --- | --- | --- |
| `COSIM.1` | `SEMULITH-CO-0001` | the tree, its decision, and the two texts |
| `COSIM.2` | `SEMULITH-CO-0002` | the crate `semulith-cosim` with its stand-in |
| `COSIM.3` | `SEMULITH-CO-0003` | the timer as a model and as a design, and the program that compares them |
| `COSIM.4` | `SEMULITH-CO-0004` | the record of the comparison with NEXSIM's timer |
| `COSIM.5` a | `SEMULITH-CO-0005` | `Design` and `Beside` in `semulith-board`; `--design`, `--simulator` and `board simulator` in the command |
| `COSIM.5` b | `SEMULITH-CO-0006` | The design `order` in SystemVerilog and in the stand-in, and `semulith-order` |
| `COSIM.5` c | `SEMULITH-CO-0007` | The requests of an edge are sent together |
| `COSIM.7` | `SEMULITH-CO-0008` | `semulith-compare`: two descriptions of any design, side by side |

`COSIM.2` (`2026-12-29`, `SEMULITH-CO-0002`):

- [x] **ROOT CAUSE (the issue)** — the messages were agreed on and nothing spoke them: `git ls-files crates/semulith-cosim | wc -l` gave 0.
- [x] **FIX** — the crate `semulith-cosim`: `Value`, `Link` and `Process`, `Simulator` with its rules, `Clocked`, `Bus`, and the stand-in.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cosim` → `test result: ok. 28 passed; 0 failed` over its two test programs; `python3 -B target/cosim/b/faults.py` → 106 planted faults, each caught.
- [x] **NO REGRESSION** — no other crate depends on it, and none was changed. `cargo clippy -p semulith-cosim --all-targets -- -D warnings` → rc=0.

`COSIM.3` (`2026-12-29`, `SEMULITH-CO-0003`):

- [x] **ROOT CAUSE (the issue)** — the text of the timer had an example, and nothing here ran it: `git ls-files crates/semulith-cosim/src/timer.rs | wc -l` gave 0.
- [x] **FIX** — `semulith_cosim::timer` with the model and the comparison, `standin::Timer` with the design, and the program `semulith-timer`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cosim` → `test result: ok`, 39 tests; `python3 -B target/cosim/c/faults.py` → 66 planted faults on both sides and in the comparison, each caught; `semulith-timer semulith-standin` → exit=0.
- [x] **NO REGRESSION** — the tests of `.2` are among these. No other crate depends on this one. `cargo clippy -p semulith-cosim --all-targets -- -D warnings` → rc=0.

`COSIM.5` slice a (`2026-12-29`, `SEMULITH-CO-0005`):

- [x] **ROOT CAUSE (the need)** — nothing on a board could answer from outside: `git ls-files crates/semulith-board/src/beside.rs | wc -l` → 0, and `--design` was an unknown option, exit=2.
- [x] **FIX** — `crates/semulith-board/src/beside.rs`; `crates/semulith-cli/src/board/design.rs` with the options; `Bus::access_watched` in `semulith-cosim`; tests beside each and in `crates/semulith-cli/tests/board/design.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board -p semulith-cosim -p semulith-cli` → `test result: ok`, 490 passed and 0 failed, 24 of them new; 69 planted faults, all caught, two of them only after a test had been made stricter; with NEXSIM at the other end, built in and from a SystemVerilog file, the runs are those with the model, exit=0.
- [x] **NO REGRESSION** — the machine without a block beside it runs by the same loop as before, and its tests are among these 490 (`cargo test`).
- [x] **LOCKSTEP** — the book's new chapter, the tool's row, the structure, the live documents.

`COSIM.5` slice b (`2026-12-29`, `SEMULITH-CO-0006`):

- [x] **ROOT CAUSE (the need)** — rules 2 and 3 of the messages were tested with the stand-in only, whose server is ours: `git ls-files crates/semulith-cosim/src/order.rs | wc -l` → 0.
- [x] **FIX** — `crates/semulith-cosim/src/order.rs`, the program `semulith-order`, the design in `standin/order.rs` and in `examples/cosimulation/order.sv`.
- [x] **ADDRESSED (verified)** — with NEXSIM (its commit `5b9818b2`) `semulith-order` ends with exit=0 after 200 tries of each rule; 14 planted faults, all caught; five designs that see a broken rule are refused, each by the rule.
- [x] **NO REGRESSION** — `cargo test -p semulith-cosim` → `test result: ok`, 43 passed and 0 failed.
- [x] **LOCKSTEP** — both chapters of the book, the tools' table, the live documents.

`COSIM.5` slice c (`2026-12-29`, `SEMULITH-CO-0007`):

- [x] **ROOT CAUSE (measured)** — each request waited for its answer, so the computer had to wake the other process five times for a step: `git grep -c send_all crates/semulith-cosim | wc -l` → 0. With NEXSIM a step took 805 microseconds, and even now the two programs compute for 0.6 of the 3.1 seconds that the run takes.
- [x] **FIX** — `Simulator::ask_all`, `Link::send_all`, and `Clocked::edge`, which uses them.
- [x] **ADDRESSED (verified)** — the old and the new command in turns, three times each: 847 → 242 microseconds a step with Semulith's small simulator, 805 → 250 with NEXSIM's built-in timer, 1,076 → 329 with the SystemVerilog file; the output is the same; 28 planted faults, all caught; `semulith-timer` with NEXSIM over 43,145 edges, exit=0.
- [x] **NO REGRESSION** — `cargo test -p semulith-cosim -p semulith-cli` → `test result: ok`, 160 passed and 0 failed. The tests of every rule of the messages are the old ones.
- [x] **LOCKSTEP** — both chapters of the book, the live documents.

`COSIM.7` (`2026-12-29`, `SEMULITH-CO-0008`):

- [x] **ROOT CAUSE (missing)** — only the timer could be compared: `git grep -c semulith-compare HEAD -- crates | wc -l` → 0.
- [x] **FIX** — `semulith_cosim::pair` and the program `semulith-compare`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cosim` → `test result: ok`, 59 passed and 0 failed; 56 planted faults, all caught; 18 of 18 mistakes in a timer found by one of four seeds.
- [x] **NO REGRESSION** — nothing that was there is changed: `cargo test -p semulith-cosim` → `test result: ok`, with every earlier test.
- [x] **LOCKSTEP** — both chapters of the book, the live documents.

## Changelog

- `2026-12-29`: `.3` done (`SEMULITH-CO-0003`): the timer, twice, and a program that compares.
- `2026-12-29`: `.2` done (`SEMULITH-CO-0002`): our side of the messages, and a stand-in for the simulator.
- `2026-12-29`: tree created, `.1` done (`SEMULITH-CO-0001`).
- `2026-12-29`: `.4` done (`SEMULITH-CO-0004`): the model and NEXSIM's design agree.
- `2026-12-29`: `.5` slice a (`SEMULITH-CO-0005`): a design stands beside a board.
- `2026-12-29`: `.5` slice b (`SEMULITH-CO-0006`): the order in the simulator.
- `2026-12-29`: `.5` slice c (`SEMULITH-CO-0007`): the requests of an edge together; the leaf is done.
- `2026-12-29`: `.7` (`SEMULITH-CO-0008`): two descriptions of any design, compared; opened and done.
