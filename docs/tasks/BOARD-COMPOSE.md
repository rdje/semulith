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
  Status: `active` (`2026-12-28`)
  Goal: a device's dossier says what is only prose and Rust today: the size and the alignment of its window, the widths of
  an access, its registers with their offsets, the interrupts it raises or takes, whether it reads and writes memory by
  itself, and which clock it needs. Also the usual answer to each point that the part's source leaves to the board: the
  third board answers 57 of them by hand, and a board that nobody writes needs them from the parts.
  Acceptance: the three boards are judged by these facts; a board that contradicts one of its parts is refused; the model's
  own constants and the dossier's are held equal by test. The page's list of device accesses then has the registers' names.
  Slices: a, the registers of the parts as data, and the rules that rest on them; b, the interrupts, the memory accesses, the clock and the usual answers of each part.
  Slice a (`2026-12-28`, `SEMULITH-BC-0002`; evidence target/bc/2): **each of the eight devices has its registers in a file of its dossier** (`profiles/<unit>/registers.sexp`,
  `schema/registers.sexp`): the place, the size, the widths of an access, whether it is read or written, the arrays with what they are counted by, and the bit of another register that decides
  whether it is there. Each one names the requirement that states it. Three rules that were open are kept now, and one is new: a region holds all of its device's registers and
  begins where the widest one can be read, a device answers the widths that its registers have, and a part has such a file, in which no two registers are at one place.
  **The data and the models are two sources, and a test holds them equal.** `gen_board.py` writes the table of each board into its `map.rs`. The test loads from and stores to every
  device of the three boards, at and around each register and at samples of the empty space, and compares whether the model has something there with what the table says, in both directions.
  **What it found.** Three controls of the generators had judged boards whose part did not fit into its region; they have room now. The models had no error. The registers `queue_reset`
  of the two virtio devices are not in the files: they exist only with a feature that our models do not offer.

- ID: `BOARD-COMPOSE.3` — **a machine from its description**
  Status: `active` (`2026-12-28`)
  Goal: `semulith board run` takes a board's file and puts the machine together from it at run time.
  Acceptance: the boards that were written by hand are the judges. On the same programs, the probes and a start of Linux
  among them, the machine from the file writes the same recording to the byte. Its speed is measured against theirs.
  Slices: a, the machine, from a plan that is generated when the project is built, and the first board that is only a description; b, the odd board's book and its registration;
  c, its firmware probes; d, a board's file that the command reads when it runs; e, the first board's two older devices; f, what
  another project can hold on to.
  Slice a (`2026-12-28`, `SEMULITH-BC-0003`; evidence target/odd): **one machine runs any board of known parts from its description** (`crates/semulith-board/src/assembled.rs`).
  `gen_board.py` writes a plan into each board's `map.rs`: what answers where, how the devices reach the processor, and the clocks. `semulith board run --assembled` takes it.
  A description says now what only the hand-written models knew: the serial port's input clock, how often the disk and the card work, and the card's address (`BR-PART-FACTS`).
  It can also say what no board here had: a boot memory with its program (`BR-ROM-PROGRAM`), registers 1, 2, 4 or 8 bytes apart, memory that is not zero after a
  reset, a clock slower than the processor, a timer whose level comes late, and an interrupt source that rests after its completion.
  **The judges are the boards that were written by hand.** Each firmware probe of the second and the third board, 960,000 random requests on both, and a start of Linux from
  the disk of the third (3,000,000,000 steps) leave the same answers, console text, recording, registers and memory, to the byte.
  A step of the assembled machine costs 2,020 instructions of this Mac, and one of the hand-written board 1,909.
  **What those boards do not have is judged on `oddboard-lab-v0`**, a board that is unlike QEMU's `virt` machine on purpose and that archogen asked for (`AG-OS`). There is no code for it, only
  its description, and a test holds the machine to each number of its dossier.
  **What it found.** The loader counted on a memory that reads zero, so on this board a program's `.bss` would have held something else; it writes the zeros now. The export for
  compatibility checkers could not state a resting source, the spacing of the registers or a memory that is not zero.
  Slice b (`2026-12-28`, `SEMULITH-BC-0004`; evidence target/odd/b): **the odd board is a registered unit with a book**, `docs/models/oddboard-lab-v0/`: 24 answers in `materials/category-needs.sexp`,
  its generated tables under MATERIALS-BILL, and a page with a program that runs on it and with what goes wrong first for a program that comes from `virt`. A test runs that program from the page itself.
  `scripts/run_on_board.py` had one start address for all boards; it reads the board's own from its definition now.
  Slice f (`2026-12-28`, `SEMULITH-BC-0005`; evidence target/odd/c): **another project can check its own description of a board against the program that it runs on.** archogen asked for it: a copied file
  and the emulator can part unseen. `semulith board hardware --board NAME` writes the hardware description that was generated with the machine's own map, and `semulith version` the digest of the
  program's file. A run whose steps are spent has exit status 3 now. It was 1 before, like a program that failed or crashed, and a system that waits for its next timer interrupt never ends otherwise.
  The line that says how a run ended is a promise now, in the second board's book and in a test.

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

- ID: `BOARD-COMPOSE.7` — **a board that knows the date**
  Status: `active` (`2026-12-28`)
  Goal: archogen generates systems that read a clock and set an alarm, and asked for a board that has one. First a board laid out like the machine its systems were
  written for, QEMU's `virt`, and later one that is not.
  Acceptance: the clock is a unit with rules, expectations and a model. A board with it is judged like the others, and a program that sleeps until an alarm runs on it.
  Slices: a, the clock; b, a board with it, at QEMU's addresses; c, a board with it that is unlike QEMU's.
  Slice a (`2026-12-28`, `SEMULITH-BC-0006`; evidence target/clock/a): **`goldfish-rtc-lab-v0`**, the real-time clock of QEMU's `virt` machine, dossier, book and model (`crates/semulith-board/src/goldfish.rs`).
  No chip has it, so its authority is QEMU's code at the held commit. 29 rules, of which that code leaves 6 open for a board, and 20 expected steps, written before the model.
  Choice worth naming: **the model asks no clock of the computer.** The board says at which date it is switched on and how much time has passed, so a run can be repeated.
  Rejected: the Android emulator's older description as the first source. It has four registers less, and an alarm that does nothing; a program meets the code.
  Slice b (`2026-12-28`, `SEMULITH-BC-0007`; evidence target/clock/b): **`clockboard-lab-v0`**, the second board with the interrupt controller of the third and the clock, at the addresses and with the interrupt
  numbers of QEMU's `virt` machine. It is only a description. The machine for described boards learned one new part, and every later board can have it.
  Choice worth naming: **the date is a fact of the board, and was chosen.** It is a whole second, 2026-12-25 12:52:35 UTC, and the low half of the time runs over 3,998,208 ns later. So a program that reads the
  two halves in the wrong order can be caught at the start of a run, and not once in 43 million steps.
  Found while building it: a restart made a new machine with the old disk and nothing else, so a clock would have lost its time; the board says now what a reset leaves (`Assembled::restarted`). And the command
  took a program that waits for an alarm for one that waits for nothing, and ended the run.
  Rejected: the date in the manifest for compatibility checkers. A system that counted on it would run on one day only. It stands in the hardware description.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `BOARD-COMPOSE.1` | `active` | slice b: what a start needs, for a board that says it is for Linux |
| 2 | `BOARD-COMPOSE.2` | `active` | slice b: interrupts, memory accesses, clocks and usual answers of the parts, as data |
| 3 | `BOARD-COMPOSE.3` | `active` | slice c: the odd board's firmware probes |
| 2 | `BOARD-COMPOSE.7` | `active` | slice c: a board with the clock that is unlike QEMU's machine |

## Decisions

- `2026-12-28`: the linter comes before the composer. Without rules a random board that does not start says nothing: it could be
  the board, a part or the machine.

- `2026-12-28` (`.1`): **every rule has a source and a proof that it is kept, or stands as open with an owner**
  ([`decision_every-board-keeps-declared-rules.md`](../decisions/decision_every-board-keeps-declared-rules.md)).

- `2026-12-28` (`.2`): **a part's registers are data beside its model, not the model's source.** Two sources that a test compares find an error in either one; a model that is generated from
  the table would repeat the table's error.

- `2026-12-28` (`.3`): **the machine takes a plan that is generated, not a file.** The project's crates read no S-expressions (`docs/ARCHITECTURE.md` §1.1), so the generator, which has judged the
  board already, writes the plan as Rust data. A form that the command reads at run time is slice d.
- `2026-12-28` (`.3`): **the hand-written boards stay.** They are the judges of the assembled machine, and a mistake in the one is not a mistake in the other.

## Open Questions

- The same idea for processors, from their descriptions: which extension needs which, which registers exist together, what
  a random processor would be good for. It gets its own tree when `.5` has shown what rules and random descriptions find.

## Blockers

- None. It waits for the units before it in line.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-28` | `BOARD-COMPOSE.1` a | 12 broken boards before and after; 45 controls; planted faults; `BOARD-GEN` and `PLATFORM-GEN` | 4 more boards refused, 4 named as open; 48 of 48 faults caught |
| `2026-12-28` | `BOARD-COMPOSE.2` a | 67 controls; each device in both directions; planted faults; `BOARD-GEN` and `PLATFORM-GEN` | 3 open rules kept, 1 new; 49 of 49 faults caught |
| `2026-12-28` | `BOARD-COMPOSE.3` a | every probe and 960,000 random requests on two boards; 3,000,000,000 steps of Linux; the odd board's numbers; planted faults | the same to the byte; 43 of 43 faults caught |
| `2026-12-28` | `BOARD-COMPOSE.3` b | UNIT-BOOKS, MATERIALS-BILL and SCOPE-COVERAGE with the new unit; the program of the book's page run on the board | hold; it says `ok` and passes after 348 steps |
| `2026-12-28` | `BOARD-COMPOSE.3` f | the description of each board against the machine's plan; the command's tests; planted faults | the same places and clocks; every form of the verdict held; 11 of 11 faults caught |
| `2026-12-28` | `BOARD-COMPOSE.7` a | the unit's tests, checks and planted faults | 251 tests pass; 51 of 51 faults caught |
| `2026-12-28` | `BOARD-COMPOSE.7` b | the board's tests, the command's, the rules' controls, planted faults | 261 and 72 tests pass; 27 of 27 faults caught |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `BOARD-COMPOSE.1` a | `SEMULITH-BC-0001` | the catalogue of the boards' rules, and the tool that keeps them |
| `BOARD-COMPOSE.2` a | `SEMULITH-BC-0002` | the registers of the parts as data, and the rules that rest on them |
| `BOARD-COMPOSE.3` a | `SEMULITH-BC-0003` | the machine that is put together from a board's description, and the first board without a model of its own |
| `BOARD-COMPOSE.3` b | `SEMULITH-BC-0004` | the odd board's book and registration; programs in assembly begin where the board's RAM does |
| `BOARD-COMPOSE.3` f | `SEMULITH-BC-0005` | the command writes a board's hardware description; a spent budget has a status of its own |
| `BOARD-COMPOSE.7` a | `SEMULITH-BC-0006` | QEMU's real-time clock: dossier, book and model |
| `BOARD-COMPOSE.7` b | `SEMULITH-BC-0007` | a board that knows the date, put together from its description |

## Acceptance Checklist (filled per leaf at execution time)

`BOARD-COMPOSE.1` slice a (`2026-12-28`, `SEMULITH-BC-0001`):

- [x] **ROOT CAUSE (the issue)** — no list said which rules a board keeps: `grep -c 'BR-[A-Z]' scripts/gen_board.py` → `0`; `python3 -B target/bc/1/holes2.py` on the tree of before → 8 of 12 boards that cannot work are `ACCEPTED by both generators` (`target/bc/1/holes2.log`).
- [x] **FIX** — `systems/board-rules-v0.sexp` with its schema, `scripts/board_rules.py`, which `gen_board.py` asks, and possible boards for eight controls in `xtask/src/check_board_gen.rs` and `check_platform_gen.rs`.
- [x] **ADDRESSED (verified)** — the same 12 boards: 8 refused, and the other 4 are the open rules (`target/bc/1/holes3.log`); `python3 scripts/board_rules.py --self-test` → `45 pass / 0 fail`; 48 of 48 planted faults caught (`target/bc/1/mutations.log`).
- [x] **NO REGRESSION** — `cargo xtask check-board-gen` and `check-platform-gen`, with their self-tests: `rc=0`; the three boards of the project keep every rule (`python3 scripts/board_rules.py --check` → `ok, 35 rules, 6 of them open; 3 boards`).
- [x] **LOCKSTEP** — the decision and its index, the toolbox, the book, the live documents.

`BOARD-COMPOSE.2` slice a (`2026-12-28`, `SEMULITH-BC-0002`):

- [x] **ROOT CAUSE (the issue)** — where a device's registers are stood only in prose and in Rust, and `git ls-files '*registers.sexp'` named no file: four of the 12 boards that cannot work were accepted after `BOARD-COMPOSE.1` a (`target/bc/1/holes3.log`), three of them for this reason.
- [x] **FIX** — `schema/registers.sexp`, eight `profiles/<unit>/registers.sexp`, the rules `BR-PART-REGISTERS`, `BR-PART-WINDOW`, `BR-PART-ALIGNED` and `BR-PART-WIDTHS` in `scripts/board_rules.py`, and the table `DEVICES` in each board's `map.rs`.
- [x] **ADDRESSED (verified)** — `python3 scripts/board_rules.py --self-test` → `67 pass / 0 fail`; `--check` → `ok, 36 rules, 3 of them open; 3 boards`; 49 of 49 planted faults in the rules, the table, the data and two models caught (`target/bc/2/mutations.log`).
- [x] **NO REGRESSION** — `cargo test -p semulith-board` → `test result: ok. 229 passed; 0 failed`; `check-board-gen` and `check-platform-gen` with their self-tests: `rc=0` (`target/bc/2/gates.log`).
- [x] **LOCKSTEP** — the dossiers' lists of files, the schema facets, the book, the decision on what comes next, the live documents.

`BOARD-COMPOSE.3` slice a (`2026-12-28`, `SEMULITH-BC-0003`):

- [x] **ROOT CAUSE (the issue)** — each board needed a model written by hand, `virtboard.rs` and `computer.rs`, though both are the same known parts on other wires; `git ls-files crates/semulith-board/src/assembled.rs` named no file.
- [x] **FIX** — `crates/semulith-board/src/assembled.rs`, the plan that `scripts/gen_board.py` writes, `--assembled` in the command, two rules for boards, the facts in three `board.sexp`, and `profiles/oddboard-lab-v0/`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board -- assembled oddboard plic:: ram::` → `test result: ok. 23 passed; 0 failed`; Linux on both machines the same to the byte (`target/odd/cmp-computer.log`); 43 of 43 planted faults caught (`target/odd/mutations.log`).
- [x] **NO REGRESSION** — both crates whole: `test result: ok. 241 passed; 0 failed` and `test result: ok. 92 passed; 0 failed`; `check-board-gen` and `check-platform-gen` with their self-tests `rc=0`; `board_rules.py --self-test` → `80 pass / 0 fail` (`target/odd/gates.log`).
- [x] **LOCKSTEP** — the board's dossier and verdict, the schemas and their facets, the book's plan page and the page on running a program, the toolbox, the live documents.

`BOARD-COMPOSE.3` slice b (`2026-12-28`, `SEMULITH-BC-0004`):

- [x] **ROOT CAUSE (the issue)** — the checks for units read `materials/units.sexp`, and `grep -c oddboard-lab-v0 materials/units.sexp` gave `0`, so nothing judged its materials; `scripts/run_on_board.py` built every program for `0x8000_0000`, where this board has nothing.
- [x] **FIX** — the book, one row in `materials/units.sexp` and 24 in `materials/category-needs.sexp`, two in `doctrine/fact_ownership.tsv`; `entry_on` in the runner.
- [x] **ADDRESSED (verified)** — `scripts/check_scope_coverage.sh`, `scripts/check_unit_books.sh` and `scripts/check_materials_bill.sh`: `rc=0` each with the new unit; `cargo test -p semulith-cli --test board -- assembled` → `test result: ok. 11 passed; 0 failed`.
- [x] **NO REGRESSION** — `an_assembly_file_runs` holds the runner on the first board, and a board that nobody has described is still the command's to refuse: `no board nosuch`, `rc=2`.
- [x] **LOCKSTEP** — `README.md`, the catalogue of books, the chapter on what a unit demands, the dossier, live documents.

`BOARD-COMPOSE.3` slice f (`2026-12-28`, `SEMULITH-BC-0005`):

- [x] **ROOT CAUSE (the issue)** — `semulith board hardware --board oddboard-lab-v0` was `board: run <elf> | probe`, `rc=2`; and `semulith board run` ended with `rc=1` for a program that crashed and for one that still ran when its steps were spent.
- [x] **FIX** — `crates/semulith-board/src/hardware.rs`, `board hardware` and `version` in the command, `SPENT` in `crates/semulith-cli/src/board.rs`; the start of `alpine-work-on-computer` whose power is cut expects status 3.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib hardware` → `test result: ok. 2 passed; 0 failed`; `cargo test -p semulith-cli --test board` → `test result: ok. 66 passed; 0 failed`; 11 of 11 planted faults caught (`target/odd/c/mut/c/mutations.log`).
- [x] **NO REGRESSION** — the other statuses are as they were: `a_program_says_how_it_ended` is unchanged, and `the_verdict_has_the_form_that_the_books_promise` holds all seven (`cargo test -p semulith-cli --test board`).
- [x] **LOCKSTEP** — the books of the first, the second and the odd board, the toolbox, live documents.

`BOARD-COMPOSE.7` slice a (`2026-12-28`, `SEMULITH-BC-0006`):

- [x] **ROOT CAUSE (the issue)** — no device here knew the date: `git ls-files crates/semulith-board/src/goldfish.rs` → no line, and `REQ-GOLDFISH-RTC` in `materials/requests.sexp` was open.
- [x] **FIX** — `profiles/goldfish-rtc-lab-v0/`, `docs/models/goldfish-rtc-lab-v0/`, `crates/semulith-board/src/goldfish.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; three sources in `materials/catalog.sexp`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 251 passed; 0 failed`, with the 20 expected steps and 58 checks; `python3 -B target/clock/mutate.py goldfish goldfish` → `51 of 51 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 251 (`cargo test -p semulith-board --lib`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`BOARD-COMPOSE.7` slice b (`2026-12-28`, `SEMULITH-BC-0007`):

- [x] **ROOT CAUSE (the issue)** — a described board could not have a clock: `python3 scripts/check_sexp_schema.py` on this definition → `field "kind": "goldfish-rtc" is not one of`, `rc=1`; and `semulith board run --restarts` made its new machine from the disk alone.
- [x] **FIX** — `Part::Clock` and `Assembled::restarted` in `crates/semulith-board/src/assembled.rs`, `starts-at-ns` in the schemas, the rules and the generator, `profiles/clockboard-lab-v0/` with its book; the command finds its boards in one list.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 261 passed; 0 failed`; `cargo test -p semulith-cli --test board` → `test result: ok. 72 passed; 0 failed`; `python3 scripts/board_rules.py --self-test` → `83 pass / 0 fail`; 27 of 27 planted faults caught (`target/clock/mut/b/faults.log`).
- [x] **NO REGRESSION** — the boards that were written by hand still judge the machine for described boards (`cargo test -p semulith-board --lib assembled`), and 100,000,000 steps of a loop take 0.4 % more instructions on it than before.
- [x] **LOCKSTEP** — the board's dossier, verdict and book, the project book's list of units, the plan's chapter, `README.md`, the live documents.

## Changelog

- `2026-12-28`: `.7` slice b (`SEMULITH-BC-0007`): `clockboard-lab-v0`, a board that knows the date.
- `2026-12-28`: `.7` slice a (`SEMULITH-BC-0006`): QEMU's real-time clock is a unit.
- `2026-12-28`: `.3` slice f (`SEMULITH-BC-0005`): the command writes a board's hardware description, and a spent budget has exit status 3.
- `2026-12-28`: `.3` slice b (`SEMULITH-BC-0004`): the odd board is a registered unit with a book.
- `2026-12-28`: `.3` slice a (`SEMULITH-BC-0003`): a machine from a board's description, judged by the two hand-written boards, and `oddboard-lab-v0`, the first board that is only a description.
- `2026-12-28`: `.2` slice a (`SEMULITH-BC-0002`): the registers of the eight parts are data, a test holds them and the models equal, and three open rules are kept.
- `2026-12-28`: opened from the director's idea of `2026-12-24`, with `.1` slice a (`SEMULITH-BC-0001`): the rules that every board keeps, each with a source and a proof.
