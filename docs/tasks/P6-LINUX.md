# P6-LINUX: boot Linux to useful userspace

## Metadata

- Tree ID: `P6-LINUX`
- Status: `active` (opened `2026-12-24` by `.1` slice a)
- Roadmap lane: `ROADMAP.md` §6 → **P6 — Boot Linux to useful userspace**
- Gate: `LINUX`
- Depends on: `P5-BOARD` (gate `BOARD`)
- Unlocks: `P7-COMPUTER`
- Created: `2026-09-13`
- Owner: repo-local workflow

## Goal

A reproducible cold boot that reaches userspace `init` and a console shell, runs a guest
program, exercises timer-driven scheduling, and completes a documented shutdown or reboot path.

## Non-Goals

- Not a proof of the CPU. Linux is an independently developed, demanding **integration
  workload**; it validates composition and workload progress, not processor completeness
  (`docs/EVIDENCE_AND_GATES.md` §8).
- No desktop, graphics or input. Those are a separately sized later increment (`ROADMAP.md` §P7).

## Acceptance Criteria — gate `LINUX`

A reproducible cold boot reaches userspace `init` and a console shell, runs a guest program,
exercises timer-driven scheduling, and completes a documented shutdown or reboot path. **A
kernel banner alone is insufficient.**

## Task Tree

- ID: `P6-LINUX.1` — **pin the system**
  Status: `active` (slice a done `2026-12-24`)
  Goal: firmware, kernel, build configuration, hardware description and initramfs, all pinned by hash.
  Acceptance: the boot is reproducible from the recorded set alone.
  Slice a (`2026-12-24`, `SEMULITH-P6-0001`; evidence target/p6-linux/1): `systems/alpine-on-virtboard/system.sexp` (`schema/system.sexp`) names the three downloads by address, size and
  SHA-256, the file taken out of each, where each part goes in memory, the hash of the finished image, and what a run must show. `scripts/linux_system.py` fetches, builds, runs and judges.
  BOARD-GEN holds the device tree to the board's definition, since it is a second map of the board. The first program checks the machine: the hashes of the 83 files of its root,
  floating point, a gzip round trip, preemption, a program ended by a signal, and the kernel's own count of its faults.
  Result: two runs on two builds of the tree, the same console to the byte (12,737 bytes, SHA-256 `7e9e8ad2464a5837ad48b53b90153649e0310243ea64e8a3a0633276d78a5fb9`) and the same 4,616,320,292 steps. The kernel counted 451.611079 s of the machine's time.
  Left: slice b, a run by the landed commit from an empty download store, recorded.

- ID: `P6-LINUX.2` — **the firmware/SBI contract**
  Status: `done` (`2026-12-24`)
  Firmware chosen: OpenSBI 1.7 as released ([`decision_linux-firmware-is-opensbi.md`](../decisions/decision_linux-firmware-is-opensbi.md)). 
  Goal: run compatible M-mode firmware providing the selected SBI services before entering the S-mode kernel. Successor of `profiles/rv64gc-lab-v0`'s `REQ-D-SBI`.
  Acceptance: a host-modelled SBI is a **different contract** and is never silently substituted (`ROADMAP.md` §P6). Which route is in use is stated in the report.
  Done (`2026-12-24`, `SEMULITH-P6-0006`; evidence target/p6-linux/2). The route is real firmware in machine mode; the host answers no call. `systems/sbi-services-v0.sexp`
  (`schema/services.sexp`) has 22 calls for the services of `REQ-D-SBI`, timer, console, system reset and hart state, with the base extension and the interrupt a hart sends itself.
  `scripts/linux_firmware.py` makes a supervisor program from it, runs it where the kernel would be, and judges what it wrote down.
  Result: 22 of 22 as the specification says, after 6,613,755 steps; every register but `a0` and `a1` is kept in every call; OpenSBI names version 3.0. The timer was pending 5 ticks after
  its time, and a suspended hart slept 19801 ticks until its alarm. Outside, and named so: a stopped hart, remote fences, and extensions after 2.0.

- ID: `P6-LINUX.3` — **entry state and placement**
  Status: `done` (`2026-12-24`)
  Goal: satisfy Linux's actual RISC-V entry-state and placement requirements as a separate, named system contract.
  Acceptance: the requirements are cited from the kernel's own boot documentation, not inferred from a working boot.
  Done (`2026-12-24`, `SEMULITH-P6-0005`; evidence target/p6-linux/3). `systems/linux-riscv-entry-v0.sexp` (`schema/entry.sexp`) has six requirements: five cite `boot.rst` and
  `boot-image-header.rst` of Linux 7.3.11 by heading, each file named by its SHA-256, and supervisor mode is the laboratory's. SMP entry, UEFI and ACPI are named as outside.
  `semulith board run --stop-at ADDRESS --save DIRECTORY` keeps the processor and the RAM; `scripts/linux_entry.py` judges them and never reads the console.
  Result: entered at `0x8020_0000` after 6,512,898 steps, 6 of 6 met. The kernel has the 32,329,728 bytes that its header asks for. 2 regions with no-map, 327,680 bytes, hold
  the firmware's program, its scratch space and every byte of RAM it changed, but for the device tree.

- ID: `P6-LINUX.4` — **reach `init` and a shell**
  Status: `active` (slices a and b done `2026-12-24`)
  Goal: cold boot to userspace `init` and an interactive console shell.
  Acceptance: console output captured and replayable; the run identity records every pinned input.
  Slice a (`2026-12-24`, `SEMULITH-P6-0002`; evidence target/p6-linux/4): `semulith board run --serial-script FILE` types on the serial port of either board. The file has four acts: `wait`,
  `at`, `type` and `keys` (`crates/semulith-cli/src/board/script.rs`). The console is looked at every 65,536 steps, so the run depends on the program and the script alone.
  `systems/alpine-on-virtboard/session.script` holds a session: the shell names its machine and its terminal, a program is written and run, Ctrl-C ends another (status 130), and the shell
  ends with 7, which the first program prints.
  Result: the document's 17 expected lines in their order; console 13,164 bytes, SHA-256 `da227f37f2dfdf7183f04c8ab3692ff444b400cb5b4113d0bfc8b84f5f4fb944`, 4,661,850,805 steps.
  Slice b (`2026-12-24`, `SEMULITH-P6-0004`; evidence target/p6-linux/4b): `--serial-live FILE` passes on what a person types and writes it down as a script of `at` and `keys`
  (`crates/semulith-cli/src/board/live.rs`). A key reaches the board only at a look at the console, so the step says exactly when. On a terminal the keys go through one by one and Ctrl-C belongs
  to the program; Ctrl-] ends the run, and the terminal is put back.
  Result: a session in the Linux shell typed on a terminal device, 85 looks that found keys, and the same session played again from the file: the same console, 12,956 bytes, SHA-256
  `0e4c0ba2eee9d87fd621e6cf16007520ea4bcfb340b4a4d8c559044af092660b`, after the same 4,676,934,368 steps.
  Slice c (`2026-12-24`, `SEMULITH-P6-0009`; evidence target/p6-linux/8): **the run's identity in one record**, `systems/<id>/run.sexp` (`schema/run.sexp`), written by
  `linux_system.py --record`. It names the commit, and by SHA-256 the document, the first program, the device tree, the session, the board, the image and the machine's code. The system runs twice
  side by side; the two must agree to the byte, and the entry state and the firmware's services are judged with the same command. `--check` refuses a record of other inputs than the ones here.
  A trial on a short system: two runs, the same 2,995,050,356 steps, the same console (SHA-256 `7797c46c051cffc9…`), both contracts met. Left: the record itself, by a landed commit (`.1` b).

- ID: `P6-LINUX.5` — **run a guest program and exercise scheduling**
  Status: `done` (`2026-12-24`)
  Goal: execute a userspace program; demonstrate timer-driven preemption actually occurring.
  Acceptance: scheduling is demonstrated by observed preemption, not by the kernel booting.
  Done (`2026-12-24`, `SEMULITH-P6-0007`; evidence target/p6-linux/5). The programs are Alpine's own, unmodified, and one that the session writes in the shell. Preemption is counted in the
  board's command (`crates/semulith-cli/src/board/share.rs`): a supervisor timer interrupt taken in user mode, after which the next instruction in user mode runs under another `satp`.
  Result: 580,513 such interrupts, and after 262,548 of them another program went on; the document asks for at least 1000. The run is `.6`'s session with its reboot, on the code of
  this slice: console 25,942 bytes, SHA-256 `8850bb18a15032ab8afbcb1b894304d24476f5036c0b4f55f70367db2b29c877`, 9,327,828,480 steps. The kernel's count for two busy programs (`nonvoluntary_ctxt_switches`) agrees that both were interrupted.

- ID: `P6-LINUX.6` — **shutdown and reboot**
  Status: `done` (`2026-12-24`)
  Goal: a documented shutdown path and a reboot path.
  Acceptance: both complete without a wedged model; reset ordering matches the board contract.
  Done (`2026-12-24`, `SEMULITH-P6-0003`; evidence target/p6-linux/6). Shutdown: `poweroff` reaches the test device through the firmware, and the run ends as passed (`.1` a). Reboot:
  `semulith board run --restarts N` starts the board again when the program asks for a reset. The order is the one of `D-VIRT-RESET`: the instruction that asks finishes and nothing runs
  after it, the characters in the transmitter leave, and then a new board and a new processor in their cold state get the file loaded again. The console, characters still on their way, the
  script and the step budget are outside the machine and go on.
  Result: the session reboots once from the shell. Both boots pass every check of the first program; console 25,942 bytes, SHA-256 `8850bb18a15032ab8afbcb1b894304d24476f5036c0b4f55f70367db2b29c877`, 9,327,828,480 steps, of them 4,661,453,932 before
  the reset. The run was made once for this slice and `.5`, with the program as `.5` leaves it: that one also counts how often the timer shares the processor, and changes nothing the machine does.

- ID: `P6-LINUX.7` — **seam-error routing**
  Status: `done` (`2026-12-24`)
  Goal: for every failure found here, classify its owner — CPU, environment contract, device, or composition — reduce the failing interaction, amend the responsible artifact, **invalidate affected evidence**, and rerun the relevant gates (`docs/CPU_ENVIRONMENT.md` §5).
  Acceptance: no failure is fixed at the boot layer to make the boot proceed.
  Done (`2026-12-24`, `SEMULITH-P6-0008`; evidence target/p6-linux/7). `systems/alpine-on-virtboard/findings.sexp` has each failure and each complaint with its owner, its cause and the smallest
  place that states or tests the fact. `linux_system.py --check` refuses a repair in the system that showed a failure, a place that lost its text, and a finding with two ends or none. A run is
  refused when the kernel complains of something no finding owns, or stops saying what one accounts for. Result: five findings, one amended (`BF-PRIVILEGED-VERSION`, the processor's), four
  right about this machine, which account for five lines of the kernel. `.5`'s run, judged by it: ok, console SHA-256 `8850bb18a15032ab8afbcb1b894304d24476f5036c0b4f55f70367db2b29c877`. The leaf is reopened by the next finding, not by a date.

- ID: `P6-LINUX.8` — **the `LINUX` gate report**
  Status: `done` (`2026-12-24`, `SEMULITH-P6-0010`; evidence target/p6-linux/9)
  Goal: generate from pinned inputs.
  Acceptance: states explicitly that it does not retroactively prove CPU completeness.
  Result: `scripts/gate_report.py alpine-on-virtboard --gate LINUX`, in `make generated`, with `scripts/linux_gate.py` behind it. ROADMAP's sentence is eight axes. Each is measured from the
  system's document, its recorded run, the two contracts, the findings and the board's own gate; `linux-gate.sexp` declares only which console line shows which step, and who owns what is open.
  The second paragraph of the report says that it does not prove the processor. A recorded run counts only while the machine's code is the one it ran on.
  Today it reads `incomplete`, 6 axes of 8: no landed commit has a recorded run yet (`.1` b), and the board waits for its decision (`P5-BOARD.20`).

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `P6-LINUX.1` | `active` | slice b: a run by the landed commit, from an empty download store |

## Trial before the tree opened (`2026-12-24`)

Run while `P4-SYSTEM.26` keeps version 3 of the processor open, to find what Linux needs from it before its evidence is measured again. Files in target/linux-trial, a scratch directory;
`.1` makes them repeatable. Nothing below closes a leaf.

- **Inputs, as published:** OpenSBI 1.7's release archive (sha256 `97a6f532…7164`, `generic/firmware/fw_dynamic.elf`, moved to `0x8000_0000`), Alpine's `linux-lts` 7.3.11-r0
  (`98e7a83a…6b97`), Alpine's root filesystem 3.25.1 (`a063c755…cd72`, the hash its publisher gives) as an initial RAM disk with a shell script as `/init`, and a device tree written by hand.
- **Result:** the kernel ran `/init` as process 1. The script read `/proc/cpuinfo`, slept one second by the kernel's clock, and called `poweroff`; the firmware wrote to the board's test
  device, and `semulith board run` ended with exit code 0 after 1,441,428,518 steps, 213 s on a busy host. The kernel counted 132,156 timer interrupts.
- **Found in the processor:** OpenSBI finds the privileged version by reading `mcounteren`, `mcountinhibit` and `menvcfg` in that order (`lib/sbi/sbi_hart.c` at `v1.7`, lines 941 to 949),
  and stops at the first that traps. `mcountinhibit` is optional, and `D-CSR-SET` leaves it out. So OpenSBI took the hart for version 1.10 and never set `menvcfg.STCE`, while the device
  tree said `sstc`, and Linux's first write of `stimecmp` was an illegal instruction (`riscv_timer_starting_cpu`). With the register present and all its bits reading zero, which WARL allows,
  it says 1.12 and Linux uses the timer. `P4-SYSTEM.26` c owns the change. Without `sstc` in the device tree the kernel booted past its drivers on the firmware's timer, with no change.
- **Not shown:** an interactive shell (serial input is a recording made before the run), preemption between two programs, a reboot, and a second run with the same output.
- **For `.1` and `.2`:** OpenSBI is the firmware to choose, unless `.1` finds a reason against it. It needed no change.

## Decisions

- `2026-09-13`: single-core console Linux reaching userspace and executing a program is the
  first Linux deliverable. Headless networking/storage and an optional desktop are later
  releases (`ROADMAP.md` §1).

## Open Questions

- ~~Which firmware implementation.~~ Answered `2026-12-24`: OpenSBI, as released (`decision_linux-firmware-is-opensbi.md`). The revision is selected: SBI 2.0, by `REQ-D-SBI`, which moved here from `CPU-SYSTEM`'s scope (`decision_the-seventeen-called.md`).

## Blockers

- `P5-BOARD` gate `BOARD` for `virtboard-lab-v0` (`P5-BOARD.20`) stands before this tree's gate report (`.8`). It does not stand before `.1` to `.7`: pinning a system and running it
  claims nothing about the board.

## Acceptance Checklist (filled per leaf at execution time)

`P6-LINUX.1` slice a (`2026-12-24`, `SEMULITH-P6-0001`):

- [x] **ROOT CAUSE (the issue)** — `git ls-tree --name-only f868966b | grep -c '^systems$'` printed 0: the trial's inputs were named in prose, in the section below, and its image was built by hand in
  `target/linux-trial`.
- [x] **FIX** — `systems/alpine-on-virtboard/`, `schema/system.sexp`, `scripts/linux_system.py`; `xtask/src/check_board_gen.rs` runs its controls and its `--check` at every commit.
- [x] **ADDRESSED (verified)** — `LINUX-SYSTEM alpine-on-virtboard: ok` twice, console SHA-256 `7e9e8ad2464a5837…` both times. `LINUX-SYSTEM --self-test: 31 pass / 0 fail`, of them 27 controls that
  damage one thing and are refused by its name.
- [x] **NO REGRESSION** — `BOARD-GEN --self-test: 24 pass / 0 fail`; no model file changes in this slice (`git diff --stat HEAD~1 -- crates profiles` is empty).
- [x] **LOCKSTEP** — the P6 chapter, the toolbox, the doctrine's page, the decision, live documents.

`P6-LINUX.4` slice a (`2026-12-24`, `SEMULITH-P6-0002`):

- [x] **ROOT CAUSE (the issue)** — `semulith board run` took its serial input as one recording made before the run, which arrives as fast as the port has room: a shell cannot be asked
  anything after an answer (`grep -c serial_script crates/semulith-cli/src/board.rs` printed 0).
- [x] **FIX** — `crates/semulith-cli/src/board/script.rs`; `type_in` on both boards; the session, and `systems/alpine-on-virtboard/init` gives the shell a session and a terminal of its own.
- [x] **ADDRESSED (verified)** — `LINUX-SYSTEM alpine-on-virtboard: ok`, console SHA-256 `da227f37f2dfdf7183f04c8ab3692ff444b400cb5b4113d0bfc8b84f5f4fb944`;
  `a_script_answers_what_the_console_shows` runs one script twice and compares.
- [x] **NO REGRESSION** — `cargo test -p semulith-cli --test board | grep -o '[0-9]* passed'` printed `29 passed`; without the option nothing is typed.
- [x] **LOCKSTEP** — both boards' handbooks, the toolbox, the P6 chapter, live documents.

`P6-LINUX.6` (`2026-12-24`, `SEMULITH-P6-0003`):

- [x] **ROOT CAUSE (the issue)** — `semulith board run` ended a run with exit code 1 at a program's request for a reset, `grep -c 'this command gives none' crates/semulith-cli/src/board.rs` printed 1.
- [x] **FIX** — the loop over starts in `run`, `take_input` on the board, `starts_again` in the script; `(restarts 1)` in the system's document.
- [x] **ADDRESSED (verified)** — `LINUX-SYSTEM alpine-on-virtboard: ok` with two boots, console SHA-256
  `8850bb18a15032ab8afbcb1b894304d24476f5036c0b4f55f70367db2b29c877`; `a_program_starts_again_as_often_as_it_may` covers the count, the
  budget, the characters on their way and the script.
- [x] **NO REGRESSION** — `cargo test -p semulith-cli --test board | grep -o '[0-9]* passed'` printed `30 passed`; without the option a request for a reset still ends the run with exit code 1.
- [x] **LOCKSTEP** — the board's handbook, the toolbox, the P6 chapter, live documents.

`P6-LINUX.4` slice b (`2026-12-24`, `SEMULITH-P6-0004`):

- [x] **ROOT CAUSE (the issue)** — the serial input came from files alone: `grep -c stdin crates/semulith-cli/src/board.rs` printed 0, so nobody could type to a program.
- [x] **FIX** — `crates/semulith-cli/src/board/live.rs`, and `Typist` in `board.rs` joins it with the script.
- [x] **ADDRESSED (verified)** — `what_is_typed_live_can_be_played_again` compares a live run with its replay; the Linux session gave console SHA-256
  `0e4c0ba2eee9d87fd621e6cf16007520ea4bcfb340b4a4d8c559044af092660b` both times. On a terminal
  device the settings after the run equal those before it, with macOS's `stty` and with GNU's.
- [x] **NO REGRESSION** — `cargo test -p semulith-cli --test board | grep -o '[0-9]* passed'` printed `31 passed`; an existing file is refused and stays as it was.
- [x] **LOCKSTEP** — both boards' handbooks, the toolbox, the P6 chapter, live documents.

`P6-LINUX.3` (`2026-12-24`, `SEMULITH-P6-0005`):

- [x] **ROOT CAUSE (the issue)** — the entry state was known only from a kernel that booted: no file named what it needs, and `semulith board run` could not stop at an address or
  keep the machine (`grep -c stop_at crates/semulith-cli/src/board.rs` printed 0).
- [x] **FIX** — the contract and its schema, `scripts/linux_entry.py`, `crates/semulith-cli/src/board/save.rs`; BOARD-GEN runs its controls and `--check` at every commit.
- [x] **ADDRESSED (verified)** — `LINUX-ENTRY alpine-on-virtboard: 6 of 6 requirements met`; `LINUX-ENTRY --self-test: 35 pass / 0 fail`, 23 of them a machine broken in one way.
  The first run said 5 of 6: the check asked for our start stub to be reserved, which runs once and is not kept. It now asks for the part of the image that has the trap handler.
- [x] **NO REGRESSION** — `cargo test -p semulith-cli --test board`: 32 passed, 0 failed; `BOARD-GEN --self-test: 25 pass / 0 fail`.
- [x] **LOCKSTEP** — the board's handbook, the toolbox, the doctrine's page, the P6 chapter, live documents.

`P6-LINUX.2` (`2026-12-24`, `SEMULITH-P6-0006`):

- [x] **ROOT CAUSE (the issue)** — that the firmware offers the services was known from its own banner and from a kernel that booted. A kernel works around what it does not find, and no file named
  a call and its answer (`ls systems | grep -c sbi` printed 0).
- [x] **FIX** — the contract and its schema, `scripts/linux_firmware.py`; BOARD-GEN runs its controls and `--check` at every commit.
- [x] **ADDRESSED (verified)** — `LINUX-FIRMWARE alpine-on-virtboard: 22 of 22 calls answered as the specification says`, twice with the same output; `LINUX-FIRMWARE --self-test: 34 pass / 0
  fail`, 23 of them answers wrong in one way.
- [x] **NO REGRESSION** — `BOARD-GEN --self-test: 26 pass / 0 fail`; no model file changes in this slice.
- [x] **LOCKSTEP** — the toolbox, the doctrine's page, the P6 chapter, live documents.

`P6-LINUX.5` (`2026-12-24`, `SEMULITH-P6-0007`):

- [x] **ROOT CAUSE (the issue)** — that programs share the processor was read from Linux's own files (`grep -c nonvol systems/alpine-on-virtboard/init`
  printed 2), so the system under test was its own witness.
- [x] **FIX** — `crates/semulith-cli/src/board/share.rs`; `shared_least` in `schema/system.sexp`, judged by `scripts/linux_system.py`.
- [x] **ADDRESSED (verified)** — `LINUX-SYSTEM alpine-on-virtboard: ok` with `another went on 262548 times`, console SHA-256
  `8850bb18a15032ab8afbcb1b894304d24476f5036c0b4f55f70367db2b29c877`; `a_program_that_goes_on_itself_gave_nothing_away` and
  `nothing_else_takes_the_processor_from_a_program` hold the counter, and three controls hold the judge.
- [x] **NO REGRESSION** — `cargo test -p semulith-cli --test board`: 32 passed, 0 failed; `LINUX-SYSTEM --self-test: 34 pass / 0 fail`.
- [x] **LOCKSTEP** — the board's handbook, the P6 chapter, live documents.

`P6-LINUX.7` (`2026-12-24`, `SEMULITH-P6-0008`):

- [x] **ROOT CAUSE (the issue)** — the one failure met at the boot was told in prose, and nobody read the kernel's complaints: `ls systems/alpine-on-virtboard | grep -c findings` printed 0.
- [x] **FIX** — `systems/alpine-on-virtboard/findings.sexp`, `schema/findings.sexp`; `routed` and `judge` in `scripts/linux_system.py`.
- [x] **ADDRESSED (verified)** — `LINUX-SYSTEM alpine-on-virtboard: ok` on a run with two starts; `LINUX-SYSTEM --self-test: 45 pass / 0 fail`, of them eleven new, ten that must refuse.
- [x] **NO REGRESSION** — `linux_system.py --self-test` keeps its 34 earlier controls and `--check` finds 0 faults; no file of `crates` or `profiles` changes in this slice.
- [x] **LOCKSTEP** — the P6 chapter, the doctrine's page, live documents.

`P6-LINUX.4` slice c (`2026-12-24`, `SEMULITH-P6-0009`):

- [x] **ROOT CAUSE (the issue)** — a run's identity was spread over prose: `ls systems/alpine-on-virtboard | grep -c run.sexp` printed 0, and nothing noticed when an input changed after a run.
- [x] **FIX** — `record`, `recorded`, `inputs`, `machine` and `agreed` in `scripts/linux_system.py`; `schema/run.sexp`.
- [x] **ADDRESSED (verified)** — a short system recorded from a commit: two runs, console SHA-256
  `7797c46c051cffc91987641706ed18eae21667d182b40a6550c9e5598b7c9430`; `LINUX-SYSTEM --self-test: 62 pass / 0 fail`, of them seventeen new.
- [x] **NO REGRESSION** — `LINUX-SYSTEM --check: 0 fault(s)`, and the 45 earlier controls of `--self-test` pass as before; no file of `crates` or `profiles` changes in this slice.
- [x] **LOCKSTEP** — the P6 chapter, the toolbox, live documents.

`P6-LINUX.8` (`2026-12-24`, `SEMULITH-P6-0010`):

- [x] **ROOT CAUSE (the issue)** — the gate `LINUX` was a sentence of ROADMAP.md: `grep -c LINUX scripts/gate_report.py` printed 0, so no file said which part of it holds.
- [x] **FIX** — `scripts/linux_gate.py`, `schema/linux-gate.sexp`, `systems/alpine-on-virtboard/linux-gate.sexp`; GATE-REPORT reads the reports of systems too.
- [x] **ADDRESSED (verified)** — `LINUX-GATE --self-test: 31 pass / 0 fail`; the report's verdict is `incomplete`, open axes 6 of 8, each with its owner.
- [x] **NO REGRESSION** — `GATE-REPORT: ok` with the earlier reports unchanged; the controls of `linux_system.py` pass as before.
- [x] **LOCKSTEP** — the P6 chapter, the toolbox, live documents.

The rows below record one amendment to `.2`, from `P4-SYSTEM.14` a51-0.

- [x] **ROOT CAUSE (WHY + WHERE)** — `REQ-D-SBI` sat in the CPU's catalogue though no firmware runs before this tree, and this tree did not name it: `git show 620afecd:docs/tasks/P6-LINUX.md | grep -c REQ-D-SBI` = 0.
- [x] **ADDRESSED (verified)** — `grep -c 'Successor of' docs/tasks/P6-LINUX.md` = 1: `.2` names it as its predecessor, and the open question keeps only the firmware implementation.
- [x] **NO REGRESSION** — `python3 -B scripts/requirement_status.py --profile rv64gc-lab-v0` `rc=0`, `0 drift, 0 finding(s)`.
- [x] **FIX** — `.2`'s goal and the open question name `REQ-D-SBI` and its selection, SBI 2.0.
- [x] **LOCKSTEP** — `decision_the-seventeen-called.md`, `docs/models/rv64gc-lab-v0/src/requirement-status.md`.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-24` | `P6-LINUX.1` a | two whole runs, the controls, BOARD-GEN | the same console and the same 4,616,320,292 steps |
| `2026-12-24` | `P6-LINUX.4` a | one whole run with the session, 29 command tests | every expected line, 4,661,850,805 steps |
| `2026-12-24` | `P6-LINUX.6` | one whole run with a reboot, 30 command tests | both boots pass, 9,327,828,480 steps |
| `2026-12-24` | `P6-LINUX.4` b | a live Linux session and its replay, 31 command tests | the same console and 4,676,934,368 steps |
| `2026-12-24` | `P6-LINUX.3` | the machine at the kernel's first instruction, 35 controls | 6 of 6 requirements, after 6,512,898 steps |
| `2026-12-24` | `P6-LINUX.2` | 22 calls to the firmware from supervisor mode, 34 controls | every answer as specified |
| `2026-12-24` | `P6-LINUX.5` | one whole run with the count, 34 controls | 262,548 times another program went on |
| `2026-12-24` | `P6-LINUX.7` | `.5`'s run judged again, 45 controls | five findings, each with one owner; one needed a change |
| `2026-12-24` | `P6-LINUX.4` c | a trial recorded on a short system, the controls | the record is written only for runs that agree |
| `2026-12-24` | `P6-LINUX.8` | the report and its controls | `incomplete`, and each open axis has an owner |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `P6-LINUX.1` a | `SEMULITH-P6-0001` | the system pinned |
| `P6-LINUX.4` a | `SEMULITH-P6-0002` | a shell that a script talks to |
| `P6-LINUX.6` | `SEMULITH-P6-0003` | the machine restarts |
| `P6-LINUX.4` b | `SEMULITH-P6-0004` | a person types, and the session can be played again |
| `P6-LINUX.3` | `SEMULITH-P6-0005` | the state in which Linux is entered |
| `P6-LINUX.2` | `SEMULITH-P6-0006` | the firmware's services, called and judged |
| `P6-LINUX.5` | `SEMULITH-P6-0007` | the timer shares the processor out, seen on it |
| `P6-LINUX.7` | `SEMULITH-P6-0008` | what the boot says about the machine has an owner |
| `P6-LINUX.4` c | `SEMULITH-P6-0009` | a run's identity in one record |
| `P6-LINUX.8` | `SEMULITH-P6-0010` | the gate `LINUX`, measured |

## Changelog

- `2026-12-24`: a trial reached userspace and powered the board off; what it found is above (`SEMULITH-P5-0049`).
- `2026-09-13`: Created from `ROADMAP.md` §P6 by `SEMULITH-TREES.3`.
