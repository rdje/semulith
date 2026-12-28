# BOARD-COMPOSE: rules that every board keeps, and boards of our own

## Metadata

- Tree ID: `BOARD-COMPOSE`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §6 (P5), after gate `BOARD`: one board definition, and everything generated from it
- Gate: none of its own yet; a board made here passes gate `BOARD` like any other before anything rests on it
- Depends on: the second and the third board (`P5-BOARD.15`, `P7-COMPUTER.2`), whose parts it puts together
- Unlocks: a board for a purpose without new code; a much wider test of the parts and of the machine
- Created: `2026-12-28`
- Owner: repo-local workflow

## Goal

The director's idea of `2026-12-24`, asked as one for later: propose boards of our own from the parts we have, with the
features one wants, and boot on them; and a tool, "a board linter", that puts a board together only if its description
keeps the rules without which it could not start.

Three things follow, in this order:

1. **The rules**, each with its source and with a broken board that it refuses.
2. **A machine put together from its description**, not written by hand for each board.
3. **Boards that nobody wrote**: from a wish, and at random, all of which keep the rules.

## What there is

- `profiles/*/board.sexp` is the one definition. The address map, the interrupts' wiring and the hardware description
  come from it (`scripts/gen_board.py`).
- `gen_board.py` refused some kinds of a broken description before this tree: regions that overlap, a device without a
  place, two devices at one interrupt source, a clock declared in part. `gen_platform.py` refused some more. The rules had
  no list and no sources, and nothing said which ones were missing.
- The composer (`MODEL-COMPOSE`) holds the assumptions of a processor's contract against what the parts promise.
- The machine is not generated: `virtboard.rs` and `computer.rs` name their devices in Rust.

## Non-Goals

- A board made here is a laboratory board. It claims nothing about hardware that exists.
- A board that keeps the rules is one that can start, not one that is accepted: gate `BOARD` stays what it is.
- No second set of facts about a device. A rule reads the device's dossier and never repeats it.

## Task Tree

- ID: `BOARD-COMPOSE.1` — **the rules, written down**
  Status: `active` (`2026-12-28`)
  Goal: a catalogue with one record for each rule: what it says, the clause or the decision that it comes from, and what
  refuses a board that breaks it. Four kinds: the description itself, the processor's contract, the parts, and what a
  firmware and a kernel need before they can start (the boot chain).
  Acceptance: every refusal of today has its record; each rule that no board is held to yet is named as open; every rule that is
  enforced has a control, a board broken in that point alone, which is refused by the rule's name.
  Slices: a, the catalogue, the rules that a description alone proves, and the tool; b, what a start needs: memory, a clock and an end, for a board
  that says it is for Linux.
  Slice a (`2026-12-28`, `SEMULITH-BC-0001`; evidence target/bc/1): **a board has a list of rules to keep** (`systems/board-rules-v0.sexp`), and
  `python3 scripts/board_rules.py FILE` says which ones a board breaks, with the reason and the source of each. 35 rules: 23 kept by the reader and by this
  tool, 6 by other tools, 6 open. **What measuring found.** Of 12 boards that cannot work, the two generators refused 4. Eight passed: a device twice under
  one name, a device with two places, a disk whose dossier is a serial port's, a controller of 5,000 sources where 1,023 are the most, 16 bytes of
  memory, a controller's window without its claim registers, a timer that answers bytes only, and a timer at an odd address. The first four
  are refused now. The other four need facts of the parts (`.2`) or of the start (slice b), and stand in the catalogue as open.
  **Our own controls had impossible boards.** Eight of them took a serial port for the clock, or a network card for a test device or for the console, and
  five of the eight expected such a board to pass. They have real parts now, two of them new in the frozen set.
  Every rule is a function of its own, and the generator names all that a board breaks, not the first. 48 planted faults in the rules, the
  reader and the catalogue's own check are caught. Three were not at first: each had no control, and has one now.

- ID: `BOARD-COMPOSE.2` — **what a part asks of its board, as data**
  Status: `pending`
  Goal: a device's dossier says what is only prose and Rust today: the size and the alignment of its window, the widths of
  an access, its registers with their offsets, the interrupts it raises or takes, whether it reads and writes memory by
  itself, and which clock it needs. Also the usual answer to each point that the part's source leaves to the board: the
  third board answers 57 of them by hand, and a board that nobody writes needs them from the parts.
  Acceptance: the three boards are judged by these facts; a board that contradicts one of its parts is refused; the model's
  own constants and the dossier's are held equal by test. The page's list of device accesses then has the registers' names.

- ID: `BOARD-COMPOSE.3` — **a machine from its description**
  Status: `pending`
  Goal: `semulith board run` takes a board's file and puts the machine together from it at run time.
  Acceptance: the boards that were written by hand are the judges. On the same programs, the probes and a start of Linux
  among them, the machine from the file writes the same recording to the byte. Its speed is measured against theirs.

- ID: `BOARD-COMPOSE.4` — **a board from a wish**
  Status: `pending`
  Goal: say how much memory and which devices; the tool chooses addresses and interrupts, and writes a definition that keeps
  the rules, with its hardware description. The same wish gives the same board.
  Acceptance: a small firmware finds every device of such a board from the hardware description alone, and uses it.

- ID: `BOARD-COMPOSE.5` — **boards at random**
  Status: `pending`
  Goal: from a number, a board that keeps the rules, and a board that breaks exactly one of them.
  Acceptance: many of the first kind run the firmware of `.4`; every one of the second kind is refused by the right name. A
  board that keeps the rules and does not start is a rule that is missing, or a fault of a part: it gets an owner.

- ID: `BOARD-COMPOSE.6` — **Linux on a board that nobody wrote**
  Status: `pending`
  Goal: the pinned Linux system starts on a board of `.4`, with the device tree that comes from the same definition.
  Acceptance: the workloads of the system it is made from pass there.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `BOARD-COMPOSE.1` | `active` | slice b: what a start needs, for a board that says it is for Linux |

## Decisions

- `2026-12-28`: the linter comes before the composer. Without rules a random board that does not start says nothing: it could be
  the board, a part or the machine.

- `2026-12-28` (`.1`): **every rule has a source and a proof that it is kept, or stands as open with an owner**
  ([`decision_every-board-keeps-declared-rules.md`](../decisions/decision_every-board-keeps-declared-rules.md)).

## Open Questions

- How `.3` gets a board's file into the machine. The project's crates read no S-expressions (`docs/ARCHITECTURE.md` §1.1), so either the generator writes a
  form that the command reads, or the LinkedSpec reader is there by then.
- The same idea for processors, from their descriptions: which extension needs which, which registers exist together, what
  a random processor would be good for. It gets its own tree when `.5` has shown what rules and random descriptions find.

## Blockers

- None. It waits for the units before it in line.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-28` | `BOARD-COMPOSE.1` a | 12 broken boards before and after; 45 controls; planted faults; `BOARD-GEN` and `PLATFORM-GEN` | 4 more boards refused, 4 named as open; 48 of 48 faults caught |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `BOARD-COMPOSE.1` a | `SEMULITH-BC-0001` | the catalogue of the boards' rules, and the tool that keeps them |

## Acceptance Checklist (filled per leaf at execution time)

`BOARD-COMPOSE.1` slice a (`2026-12-28`, `SEMULITH-BC-0001`):

- [x] **ROOT CAUSE (the issue)** — no list said which rules a board keeps: `grep -c 'BR-[A-Z]' scripts/gen_board.py` → `0`; `python3 -B target/bc/1/holes2.py` on the tree of before → 8 of 12 boards that cannot work are `ACCEPTED by both generators` (`target/bc/1/holes2.log`).
- [x] **FIX** — `systems/board-rules-v0.sexp` with its schema, `scripts/board_rules.py`, which `gen_board.py` asks, and possible boards for eight controls in `xtask/src/check_board_gen.rs` and `check_platform_gen.rs`.
- [x] **ADDRESSED (verified)** — the same 12 boards: 8 refused, and the other 4 are the open rules (`target/bc/1/holes3.log`); `python3 scripts/board_rules.py --self-test` → `45 pass / 0 fail`; 48 of 48 planted faults caught (`target/bc/1/mutations.log`).
- [x] **NO REGRESSION** — `cargo xtask check-board-gen` and `check-platform-gen`, with their self-tests: `rc=0`; the three boards of the project keep every rule (`python3 scripts/board_rules.py --check` → `ok, 35 rules, 6 of them open; 3 boards`).
- [x] **LOCKSTEP** — the decision and its index, the toolbox, the book, the live documents.

## Changelog

- `2026-12-28`: opened from the director's idea of `2026-12-24`, with `.1` slice a (`SEMULITH-BC-0001`): the rules that every board keeps, each with a source and a proof.
