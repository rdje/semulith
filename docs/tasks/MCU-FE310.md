# MCU-FE310: the first microcontroller, SiFive's FE310-G002, and its board

## Metadata

- Tree ID: `MCU-FE310`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the rules for boards (`BOARD-COMPOSE`), the models of the serial port, the timer and the interrupt controller
- Unlocks: the first chip as a composed unit; a board on which small systems for microcontrollers can run
- Created: `2026-12-28`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible, and boards that ARCHOGEN can
run on ([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

The FE310-G002 is a small RISC-V microcontroller, and the HiFive1 Rev B is the board that carries it. It is a good first one for
four reasons: its manual is public and in the corpus; its processor speaks an instruction set that this project has; three of its devices,
the serial port, the timer and the interrupt controller, are kinds that have models; and real programs exist for it.

## Non-Goals

- The time that an instruction or an access takes on the real chip.
- Analogue behaviour: voltages, currents, the shape of an edge.
- The debug interface (chapters 21 and 22 of the manual).

## Acceptance Criteria

- Each device has a dossier, a book and a model, with every rule checked in both directions.
- A program that was built for the HiFive1 Rev B, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-FE310.1` — **the processor**
  Status: `active` (`2026-12-29`)
  Goal: the E31 core: RV32IMAC with machine and user mode, its control registers and its physical memory protection.
  Acceptance: the core has a dossier and an engine, and is compared with a second model on programs of its own.
  Slices: a one engine for every RISC-V hart; b the processor as a registered unit; c the public architecture tests as a recorded campaign; d the events that
  its event counters count; e the gate's report and a release decision.

  Slice a (`2026-12-29`, `SEMULITH-FE-0007`; evidence target/rv32/a): **one engine for every RISC-V hart**
  ([`decision_one-engine-for-every-risc-v-hart.md`](../decisions/decision_one-engine-for-every-risc-v-hart.md)). The evaluator in `exec_rv64gc.rs` is generic over the
  new trait `Hart` (`crates/semulith-core/src/hart.rs`): the width of a register, the instruction table, the state, and protection of physical memory. The
  64-bit processor is its first implementation and behaves as before.
  Slice b (`2026-12-29`, `SEMULITH-FE-0008`; evidence target/rv32/b): **`e31-lab-v0`, the processor as a registered unit**, dossier and book. 95 instructions, machine and user mode,
  eight protected regions, counters of 64 and 40 bits in two registers each, and three interrupt lines. `semulith run FILE.elf --profile e31-lab-v0` runs a program.
  What a guest must do comes from a second reading of the specification, `scripts/derive_e31_expectations.py`: its own decoder and its own rules, nothing of the model.
  30 guests, 1,882 steps; the engine does the same at each, and so do Sail and Spike (`scripts/run_e31_smoke.py`) but for 11 guests whose differences are named.
  Points that a simple model gets wrong: one handler stands at any multiple of 4 and a table of handlers at a multiple of 64; `mret` keeps `MPRV`, because the chip follows version 1.10;
  a write to one half of a counter takes the place of that instruction's own tick; an instruction of four bytes may be split over the border of a region, and the fault names its second half.
  Planting faults in the second reading showed that no guest had ever trapped with its interrupts on, and that offsets of all ones and all zeros hide exchanged fields. Three guests were
  added for that. A ready-made Zephyr shell for a board with this chip corrected the unit once: its handler stands 16 bytes behind a multiple of 64, and the unit had taken a
  sentence of the manual's Table 18 for both modes (`D-TRAP-VECTOR`). `make refs` gets this processor's two further tables, or no fresh clone could build it.
  **A reader who had not written the unit held it against version 1.10 of the privileged architecture**, which the chip follows, and found later rules in it: `mtval` at an `ebreak`, the
  value of three fields after an illegal write, and the time bit of `mcounteren`. Both readings and both simulators had agreed on them, because all four know later versions. The state
  can say now which legal value follows each illegal one (`settled`, `D-SETTLED`). The reader also found that a memory could not refuse an `lr.w` and take an `amoadd.w`, as this chip's
  does: the processor asks for the two in different ways now (`Request::LoadReserved`).
  Not in it: the event counters keep what is written and count nothing (d); the debugger's triggers; the time of anything.

- ID: `MCU-FE310.2` — **the devices**
  Status: `active` (`2026-12-28`)
  Goal: the devices of the chip that have no model: clocks, pins, the always-on domain, pulse-width modulation, the serial interface with its
  flash memory, and the memory that is programmed once. For the serial port, the timer and the interrupt controller, whose kinds have
  models: what is different here.
  Acceptance: each device has its rules, steps that were derived by hand from the manual, a positive and a negative check for each rule, and
  planted faults that are all caught.
  Slices: a the clock generator; b the pins; c the always-on domain; d pulse-width modulation; e the serial interface; f the memory that is programmed once.
  Slice a (`2026-12-28`, `SEMULITH-FE-0001`; evidence target/fe310/devices/1): **`sifive-prci-lab-v0`**, the clock generator, dossier, book and model
  (`crates/semulith-board/src/prci.rs`). 25 rules, of which the manual leaves 13 open for a board, and 12 expected steps that were derived by hand from the manual.
  Points that a simple model gets wrong: the ring oscillator's divider is before the PLL, the last divider also divides a PLL that is bypassed, and `pllr` has three bits in the table and two in the text.
  Choice worth naming: a PLL with settings that the manual does not allow never locks, so that a program's mistake shows. Rejected: a clock outside of the ranges, which would hide it.
  Slice b (`2026-12-28`, `SEMULITH-FE-0002`; evidence target/fe310/devices/2): **`sifive-gpio-lab-v0`**, the pins, dossier, book and model
  (`crates/semulith-board/src/gpio.rs`). 25 rules, of which the manual leaves 7 open for a board, and 18 expected steps that were derived by hand from the manual.
  Four rules stand in no sentence of the chapter, only in its Figure 9: edges are taken behind the input gate, a pending bit does not need its enable, a level that goes on is noted again, and a pin
  that is not let in counts as low. So `low_ip` is set at every pin soon after a reset.
  Choice worth naming: which signals of its pin a device of the chip controls is "fixed in the hardware" and listed nowhere, so whoever composes the chip has to say it with each function. Rejected: a
  list of our own in the model, which would look like a fact.
  Slice c (`2026-12-28`, `SEMULITH-FE-0003`; evidence target/fe310/devices/3): **`sifive-aon-lab-v0`**, the always-on domain, dossier, book and model
  (`crates/semulith-board/src/aon.rs`). 48 rules, of which the manual leaves 20 open for a board, and 28 expected steps that were derived by hand from the manual.
  It has the watchdog, the real-time counter, sixteen backup registers, the unit that puts the chip to sleep, the causes of a reset, and the slow clock. One `tick` is one cycle of that clock.
  **The manual disagrees with itself in five places**, which the dossier lists: 16 or 32 backup registers, whether the counter's pending bit can be written, the width of `rtccounthi`, the first
  frequency of the slow oscillator, and a cause register with two fields whose places are given nowhere.
  Choices worth naming: `wakeupcause` in the bits 0 and 1 and `resetcause` in the bits 8 and 9 of `pmucause`, which programs for the real chip can confirm or refute (`.5`); and registers without a
  reset value keep what they hold unless power was off. Rejected: clearing them at every reset, as one sentence could be read, since their tables have an X and not a 0.
  Slice d (`2026-12-28`, `SEMULITH-FE-0004`; evidence target/fe310/devices/4): **`sifive-pwm-lab-v0`**, pulse-width modulation, dossier, book and model
  (`crates/semulith-board/src/pwm.rs`). 24 rules, of which the manual leaves 7 open for a board, and 23 expected steps that were derived by hand from the manual.
  The chip has three, one with comparators of 8 bits and two with 16; the model takes the width when it is made. A test draws every waveform of the manual's Figures 11 and 12 and compares it with the
  printed one.
  Choice worth naming: in the second half of a centred cycle the text lets the deglitch circuit hold a bit, and the figure takes the comparison itself. The model follows the figure. Rejected: the
  text's reading, which needs a circuit that the figure does not have.
  Slice e (`2026-12-28`, `SEMULITH-FE-0005`; evidence target/fe310/devices/5): **`sifive-spi-lab-v0`**, the serial interface, dossier, book and model
  (`crates/semulith-board/src/spi.rs`). 54 rules, of which the manual leaves 20 open for a board, and 19 expected steps that were derived by hand from the manual.
  The chip has three. One can show a flash memory in a window of the address space, from which the chip starts its programs. The model takes the number of pins, the flash and the depth of the
  queues when it is made. It exchanges whole frames with what is on its lines, each at the cycle of its last edge.
  **How many frames a queue holds stands nowhere in the manual**, so the board that composes the block has to say it. Choices worth naming: a read of the window takes no time, and a long read command
  ends when a register gets another value. Rejected: a depth of eight as a fact, which is that of the same chip's UART.
  Slice f (`2026-12-28`, `SEMULITH-FE-0006`; evidence target/fe310/devices/6): **`sifive-otp-lab-v0`**, the memory that is programmed once, dossier, book and model
  (`crates/semulith-board/src/otp.rs`). 28 rules, of which the manual leaves 17 open for a board, and 14 expected steps that were derived by hand from the manual.
  The controller is described, and the memory behind it is not: for its signals the chapter refers to a data sheet that it does not name. So 17 of the 28 rules are open points.
  Choice worth naming: **a pulse that is not as the procedure has it programs nothing**, be it too short, too early, with a wrong voltage, with several bits, or with a clock outside 1 MHz to 37 MHz.
  Rejected: programming a bit after any pulse, which would hide the mistakes that damage a real chip.

  The three devices whose kinds have models, compared with chapters 9, 10 and 18 of the manual:

  - **Timer** (`sifive-clint-lab-v0`): fits as it is, `Clint::new(1)`. It counts the slow clock of the always-on domain. The manual's Table 24 lists the
    reserved range after `mtimecmp` twice, the first time in the wrong place.
  - **Interrupt controller** (`riscv-plic-lab-v0`): fits as it is, with 52 sources, one context and 3 bits of priority; a test of the model has this shape. Sources: 1 watchdog,
    2 real-time counter, 3 and 4 the serial ports, 5 to 7 the serial interfaces, 8 to 39 the pins, 40 to 51 the modulators, 52 the I²C device.
  - **Serial port** (`sifive-uart-lab-v0`): **does not fit yet**. The registers and the queues of 8 are the same. But `div` has 16 bits here and 20 in the model, and it is 3 after a
    reset here and 289 in the model, where both are constants. The model needs these two as parameters before `.3` can compose the chip.

- ID: `MCU-FE310.3` — **the chip, composed**
  Status: `active` (`2026-12-29`)
  Goal: the processor and the devices on the chip's own address map, with its clocks and its interrupt sources.
  Acceptance: one description says what the chip is made of, and the rules for boards judge it.
  Slices: a the flash memory beside the chip; b the chip as a machine; c what the chip is made of as data, with rules that judge it, and its answers to what its parts leave open.

  Slice a (`2026-12-29`, `SEMULITH-FE-0009`; evidence target/fe310/chip/flash): **`spi-nor-lab-v0`**, the memory that a microcontroller of this kind takes its programs from, dossier, book and model
  (`crates/semulith-board/src/flash.rs`). 39 rules, 13 of them open for a board, and 14 expected steps that were derived by hand from the data sheet. It comes first because the chip's tests talk to it.
  Its source is the data sheet of a sister part, the W25Q128JV: the board's own memory is an IS25LP032D, whose data sheet the corpus does not have (`REQ-FLASH-IS25LP032D`). Where two makers may differ, the point is open.
  Choice worth naming: **the memory is strict.** A write takes the time that the data sheet gives, and until then only the status is answered; a command in another form, with bytes too many, or before its time does nothing, and is counted.
  Rejected: a memory that has done a write as soon as it is told, which this model was at first. A program that forgets to wait would run here and fail on the board.

  Slice b (`2026-12-29`, `SEMULITH-FE-0010`; evidence target/fe310/chip/b): **the FE310-G002 as a machine** (`crates/semulith-board/src/fe310.rs`): the E31, nine kinds of devices, two memories
  and two ROMs on the address map of the manual's Table 4, the 51 interrupt lines of Table 26 that have a device here, and the pins of Table 53. A reset goes the chip's own way: the power unit runs its wakeup program, the core starts
  at `0x1004`, and the mode pins lead it to the flash memory, to the memory that is programmed once, or to the mask ROM.
  How time goes is a decision of its own ([`decision_a-step-is-a-cycle-of-the-cores-clock.md`](../decisions/decision_a-step-is-a-cycle-of-the-cores-clock.md)): the program chooses its clock, a second one of 32,768 Hz goes beside it, and a chip that sleeps goes at that one.
  Three parts were changed for it, and the boards that use them behave as before: the serial port takes its divisor's width and first value from its chip, and moves its characters with a clock if its owner has one;
  the pins say which function has them; a step on a board takes any RISC-V hart.
  Choices worth naming: when power is applied the chip's memories hold the complement of their addresses, so that no program can rely on zeros; when the power unit switches the core's supply off, they lose what they held;
  a load-reserved and a store-conditional are refused everywhere, as section 3.5 of the manual says for uncached memory; an access to the I²C block is refused and counted, because it has no model.
  Not in it: how many cycles an instruction takes, the caches, the debugger.

- ID: `MCU-FE310.4` — **the board**
  Status: `active` (`2026-12-30`)
  Goal: the HiFive1 Rev B: the chip, its crystals, its flash memory, its lights and its connectors.
  Acceptance: the board's own schematic gives every connection, and its definition keeps the rules.
  Slices: a the board as a machine and the command that runs a program on it; b its description, judged by rules, with a dossier and a book.

  Slice a (`2026-12-30`, `SEMULITH-FE-0011`; evidence target/fe310/chip/h): **a program for SiFive's HiFive1 Rev B runs from the command**:
  `semulith board run program.elf --board hifive1b-lab-v0`. The board's schematic (revision B01) gives what is around the chip: the crystal of 16 MHz, the oscillator of 32,768 Hz that a grounded pin
  makes the slow clock, the flash memory of 32 Mbit, three lights between the supply and pins 19, 21 and 22, the reset and wake buttons, and the serial port to the terminal at 115,200 bits a second.
  **Nothing starts a program but the board itself.** The command writes the file into the flash memory, as a person's tool does, and switches the power on. The chip finds its way from the mode pins over the boot program to
  `0x2001_0000`. What a file wants in the chip's own memories is refused, since they hold nothing when the power comes on: a program copies its data there itself, as it has to on the board.
  `target/fe310/chip/try/hello.c`, a C program with its own start-up code, prints through the serial port, repeats what is typed there, and rests for good after Enter: 189,784 steps.
  **When has a program ended that cannot stop its machine?** When it stays where it is and nothing can come any more: no interrupt that it listens to, no bite of the watchdog, no waking, and no character that is still leaving.
  The command says so with status 0, and it says what a person would notice at a real board or would search for in vain: for how long the board was on, which lights went on, how many characters came at a rate at which the terminal
  reads rubbish, and what the flash memory did not do because it was busy or not enabled.
  A Zephyr shell that others built for the board's first revision is refused with status 2, because its place is behind the end of this revision's memory.
  Not in it: the radio module, snapshots, restarts by option (the board starts again by itself), `--watch`, and the board's description, which slice b brings.

- ID: `MCU-FE310.5` — **software on it**
  Status: `pending`
  Goal: programs that were made for the board, up to a small operating system.
  Acceptance: what they print and what they do at the pins is what their sources say.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-FE310.1` | `active` | slice c: the public architecture tests as a recorded campaign; done: one engine, and the processor as a registered unit |
| 2 | `MCU-FE310.2` | `active` | I²C, when its source is here; done: the clock generator, the pins, the always-on domain, pulse-width modulation, the serial interface, the memory that is programmed once |
| 3 | `MCU-FE310.3` | `active` | slice c: what the chip is made of as data, with rules that judge it, and its answers to what its parts leave open; done: the flash memory, and the chip as a machine |
| 4 | `MCU-FE310.4` | `active` | slice b: the board's description, judged by rules, with a dossier and a book; done: the board as a machine, and its command |

## Decisions

- `2026-12-28`: **a device model has no clock of its own.** The clock generator gives a frequency, and the other devices count ticks. The chip
  (`.3`) decides what a tick is in steps of the processor.
- `2026-12-28`: **the I²C device is left out until its source is here.** The manual gives its address and refers to the specification of
  OpenCores' I2C Master Core, which the corpus does not have.

## Open Questions

- What the board's flash memory, an IS25LP032D, does differently from the Winbond W25Q128JV, after whose data sheet `spi-nor-lab-v0` was made (`REQ-FLASH-IS25LP032D`).
- What the I²C block does (`REQ-OPENCORES-I2C`).

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-28` | `MCU-FE310.2` a | the tests, checks and planted faults of the clock generator | 237 tests pass; 52 of 52 faults caught |
| `2026-12-28` | `MCU-FE310.2` b | the tests, checks and planted faults of the pins | 246 tests pass; 56 of 56 faults caught |
| `2026-12-28` | `MCU-FE310.2` c | the tests, checks and planted faults of the always-on domain | 256 tests pass; 96 of 96 faults caught |
| `2026-12-28` | `MCU-FE310.2` d | the tests, checks and planted faults of pulse-width modulation | 269 tests pass; 69 of 69 faults caught |
| `2026-12-28` | `MCU-FE310.2` e | the tests, checks and planted faults of the serial interface | 281 tests pass; 126 of 126 faults caught |
| `2026-12-28` | `MCU-FE310.2` f | the tests, checks and planted faults of the memory that is programmed once | 293 tests pass; 70 of 70 faults caught |
| `2026-12-29` | `MCU-FE310.1` a | the core crate and every other crate; 400,000,000 steps of a Linux start on the engine before and after | 200 and 764 tests pass; console, processor state and 128 MiB of memory the same to the byte; 4.0 % more host instructions a step |
| `2026-12-29` | `MCU-FE310.1` b | every crate's tests; the guests on the engine, on Sail and on Spike; faults planted in the engine and its data, in the second reading, and in the two tools | 563 and 503 tests pass; 30 guests, 0 findings; 76 of 76, 96 of 96 and 19 of 19 faults caught |
| `2026-12-29` | `MCU-FE310.3` a | the tests, checks and planted faults of the flash memory | 348 tests pass; 72 of 72 faults caught |
| `2026-12-29` | `MCU-FE310.3` b | the tests of the chip and of the parts that it changed; planted faults | 392 tests pass, 39 of them the chip's own; 129 of 129 faults caught |
| `2026-12-30` | `MCU-FE310.4` a | the board's and the command's tests; a C program; planted faults | 408 and 86 tests pass; it prints, answers and ends after 189,784 steps; 82 of 82 faults caught |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-FE310.2` a | `SEMULITH-FE-0001` | the clock generator |
| `MCU-FE310.2` b | `SEMULITH-FE-0002` | the pins |
| `MCU-FE310.2` c | `SEMULITH-FE-0003` | the always-on domain |
| `MCU-FE310.2` d | `SEMULITH-FE-0004` | pulse-width modulation |
| `MCU-FE310.2` e | `SEMULITH-FE-0005` | the serial interface |
| `MCU-FE310.2` f | `SEMULITH-FE-0006` | the memory that is programmed once |
| `MCU-FE310.1` a | `SEMULITH-FE-0007` | `hart.rs`; the evaluator, the decoder and the trap path over any hart |
| `MCU-FE310.1` b | `SEMULITH-FE-0008` | `e31-lab-v0`: profile, definition, guests, second reading, book; `run --profile e31-lab-v0`; ELF files of 32 bits |
| `MCU-FE310.3` a | `SEMULITH-FE-0009` | `spi-nor-lab-v0`: dossier, book, model; two documents asked for |
| `MCU-FE310.3` b | `SEMULITH-FE-0010` | `fe310.rs`: the chip; a serial port with a clock; how time goes on a chip |
| `MCU-FE310.4` a | `SEMULITH-FE-0011` | `hifive1b-lab-v0`: `hifive1.rs`, and `semulith board run --board hifive1b-lab-v0` |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-FE310.2` slice a (`2026-12-28`, `SEMULITH-FE-0001`):

- [x] **ROOT CAUSE (the issue)** — the clock generator of the FE310-G002 had no model: `git ls-files crates/semulith-board/src/prci.rs` named no file.
- [x] **FIX** — `profiles/sifive-prci-lab-v0/`, `docs/models/sifive-prci-lab-v0/`, `crates/semulith-board/src/prci.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 237 passed; 0 failed`, with the 12 expected steps and 50 checks; `python3 -B target/fe310/devices/mutate.py 1 prci` → `52 of 52 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 237 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-FE310.2` slice b (`2026-12-28`, `SEMULITH-FE-0002`):

- [x] **ROOT CAUSE (the issue)** — the pins of the FE310-G002 had no model: `git ls-files crates/semulith-board/src/gpio.rs` named no file.
- [x] **FIX** — `profiles/sifive-gpio-lab-v0/`, `docs/models/sifive-gpio-lab-v0/`, `crates/semulith-board/src/gpio.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 246 passed; 0 failed`, with the 18 expected steps and 50 checks; `python3 -B target/fe310/devices/mutate.py 2 gpio` → `56 of 56 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 246 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-FE310.2` slice c (`2026-12-28`, `SEMULITH-FE-0003`):

- [x] **ROOT CAUSE (the issue)** — the always-on domain of the FE310-G002 had no model: `git ls-files crates/semulith-board/src/aon.rs` named no file.
- [x] **FIX** — `profiles/sifive-aon-lab-v0/`, `docs/models/sifive-aon-lab-v0/`, `crates/semulith-board/src/aon.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 256 passed; 0 failed`, with the 28 expected steps and 96 checks; `python3 -B target/fe310/devices/mutate.py 3 aon` → `96 of 96 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 256 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-FE310.2` slice d (`2026-12-28`, `SEMULITH-FE-0004`):

- [x] **ROOT CAUSE (the issue)** — pulse-width modulation of the FE310-G002 had no model: `git ls-files crates/semulith-board/src/pwm.rs` named no file.
- [x] **FIX** — `profiles/sifive-pwm-lab-v0/`, `docs/models/sifive-pwm-lab-v0/`, `crates/semulith-board/src/pwm.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 269 passed; 0 failed`, with the 23 expected steps and 48 checks; `python3 -B target/fe310/devices/mutate.py 4 pwm` → `69 of 69 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 269 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-FE310.2` slice e (`2026-12-28`, `SEMULITH-FE-0005`):

- [x] **ROOT CAUSE (the issue)** — the serial interface of the FE310-G002 had no model: `git ls-files crates/semulith-board/src/spi.rs` named no file.
- [x] **FIX** — `profiles/sifive-spi-lab-v0/`, `docs/models/sifive-spi-lab-v0/`, `crates/semulith-board/src/spi.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 281 passed; 0 failed`, with the 19 expected steps and 108 checks; `python3 -B target/fe310/devices/mutate.py 5 spi` → `126 of 126 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 281 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-FE310.2` slice f (`2026-12-28`, `SEMULITH-FE-0006`):

- [x] **ROOT CAUSE (the issue)** — the memory that is programmed once of the FE310-G002 had no model: `git ls-files crates/semulith-board/src/otp.rs` named no file.
- [x] **FIX** — `profiles/sifive-otp-lab-v0/`, `docs/models/sifive-otp-lab-v0/`, `crates/semulith-board/src/otp.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 293 passed; 0 failed`, with the 14 expected steps and 56 checks; `python3 -B target/fe310/devices/mutate.py 6 otp` → `70 of 70 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these 293 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-FE310.1` slice a (`2026-12-29`, `SEMULITH-FE-0007`):

- [x] **ROOT CAUSE (the issue)** — the evaluator could run one processor: `grep -n "ArchitecturalState" crates/semulith-core/src/exec_rv64gc.rs` named the 64-bit state in every signature, and widths were written as `64`.
- [x] **FIX** — the trait `Hart`; `step`, `step_over`, `step_observed`, `step_observed_over` and the decoder's index and memory for each hart.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-core` → `test result: ok`, 200 pass / 0 fail, with the same functions called for the 64-bit hart as before.
- [x] **NO REGRESSION** — `bash target/rv32/cmp.sh 400000000 OLD NEW`: `console: the same`, `processor.sexp: the same`, `ram.bin: the same`; the other crates 764 pass / 0 fail.
- [x] **LOCKSTEP** — the decision record, the roadmap's row on 32 bits, the tree, live documents. No behaviour changed, so no book page did.

`MCU-FE310.1` slice b (`2026-12-29`, `SEMULITH-FE-0008`):

- [x] **ROOT CAUSE (the issue)** — the project had no 32-bit processor: `cargo run -p semulith-cli -- run hello.elf --profile e31-lab-v0` was refused, `rc=2`.
- [x] **FIX** — `profiles/e31-lab-v0/`, `docs/models/e31-lab-v0/`, `definitions/riscv/rv32*.sem.sexp`; `pmp.rs` and `state_e31.rs` in the core; the generators read the width from the unit's state; `PROFILE-CONSISTENCY` counts the upper halves in `csr-others.sexp` among a unit's registers.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-core -p semulith-verify` → `test result: ok`, 563 pass / 0 fail; `python3 -B scripts/run_e31_smoke.py` → `30 guest(s), 0 finding(s)`.
- [x] **NO REGRESSION** — the other crates 503 pass / 0 fail; `bash target/rv32/cmp.sh 400000000 OLD NEW` → `console: the same`, `ram.bin: the same` for the 64-bit processor.
- [x] **LOCKSTEP** — dossier, book, catalogue of units, the 24 answers, `README.md`, the plan's chapter, the toolbox, live documents.

`MCU-FE310.3` slice a (`2026-12-29`, `SEMULITH-FE-0009`):

- [x] **ROOT CAUSE (the issue)** — what the serial interface of the chip talks to had no model: `git ls-files crates/semulith-board/src/flash.rs` named no file, and the interface's tests had a stand-in of a few lines.
- [x] **FIX** — `profiles/spi-nor-lab-v0/`, `docs/models/spi-nor-lab-v0/`, `crates/semulith-board/src/flash.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; the data sheet in `materials/catalog.sexp`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 348 passed; 0 failed`, with the 14 expected steps and 78 checks; `python3 -B target/fe310/chip/mutate.py flash flash` → `72 of 72 caught`.
- [x] **NO REGRESSION** — the board crate's other tests are among these (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, `materials/requests.sexp`, the live documents.

`MCU-FE310.3` slice b (`2026-12-29`, `SEMULITH-FE-0010`):

- [x] **ROOT CAUSE (the issue)** — nine devices and a processor of this chip had models, and nothing put them together: `git ls-files crates/semulith-board/src/fe310.rs` named no file.
- [x] **FIX** — `crates/semulith-board/src/fe310.rs` with its tests; `Shape` and `clocked` in `uart.rs`; `is_given` in `gpio.rs`, `may_act` in `aon.rs`, `levels` and `rests_high` in `spi.rs`; `bus.rs` steps any hart.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 392 passed; 0 failed`; planted faults: `97 of 97 caught` in the chip, `18 of 18 caught` in what says that it rests, `14 of 14 caught` in the serial port (`target/fe310/chip/mut/*/mutations.log`).
- [x] **NO REGRESSION** — the tests of the four boards are among these (`cargo test -p semulith-board`) and unchanged; the serial port's own tests are unchanged, and new ones were added behind them.
- [x] **LOCKSTEP** — the decision record on time, the plan's chapter, the live documents. The chip has no dossier yet: that is slice c, and the tree says so.

`MCU-FE310.4` slice a (`2026-12-30`, `SEMULITH-FE-0011`):

- [x] **ROOT CAUSE (the issue)** — no board had a microcontroller: `semulith board run hello.elf --board hifive1b-lab-v0` was refused, `no board hifive1b-lab-v0`, `rc=2`.
- [x] **FIX** — `crates/semulith-board/src/hifive1.rs`; `crates/semulith-cli/src/board/hifive1.rs`; `board probe` and `board hardware` say that a board has none yet, where they had said that there is no such board.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 86 passed; 0 failed`; `cargo test -p semulith-board --lib` → `408 passed; 0 failed`; planted faults: `42 of 42 caught` in the board, `35 of 35 caught` in the command, `5 of 5 caught` in how time reaches the flash memory.
- [x] **NO REGRESSION** — the command's tests of the other boards are among these (`cargo test -p semulith-cli --test board`) and unchanged.
- [x] **LOCKSTEP** — the book's page `using/microcontrollers.md` with a C program in `examples/hifive1`, which was built and run as the page says, `README.md`, the plan's chapter, the toolbox, the live documents. The board has no dossier yet: that is slice b, and the tree says so.

## Changelog

- `2026-12-30`: `.4` slice a (`SEMULITH-FE-0011`): the HiFive1 Rev B runs programs from the command.
- `2026-12-29`: `.3` slice b (`SEMULITH-FE-0010`): the FE310-G002 as a machine.
- `2026-12-29`: `.3` slice a (`SEMULITH-FE-0009`): a serial flash memory.
- `2026-12-29`: `.1` slice b (`SEMULITH-FE-0008`): the E31 is a registered unit.
- `2026-12-29`: `.1` slice a (`SEMULITH-FE-0007`): one engine for every RISC-V hart.
- `2026-12-28`: `.2` slice f done (`SEMULITH-FE-0006`): the memory that is programmed once.
- `2026-12-28`: `.2` slice e done (`SEMULITH-FE-0005`): the serial interface.
- `2026-12-28`: `.2` slice d done (`SEMULITH-FE-0004`): pulse-width modulation.
- `2026-12-28`: `.2` slice c done (`SEMULITH-FE-0003`): the always-on domain.
- `2026-12-28`: `.2` slice b done (`SEMULITH-FE-0002`): the pins.
- `2026-12-28`: `.2` slice a done (`SEMULITH-FE-0001`): the clock generator.
- `2026-12-28`: opened, from the user's word of that day.
