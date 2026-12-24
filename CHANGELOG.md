# CHANGELOG.md

## SEMULITH-XTASK-0115 (leaf XTASK.29) — a check that finds its text can no longer say it did not

One of the commit gate's checks refused twice this morning, although the text it looked for stood in its own output. The cause is a shell habit: `printf … | grep -q`. When `grep` finds the
text it leaves, and if the computer is busy the writer is still writing and gets killed, which counts as a failure. Paused on purpose, the pipe missed the text 50 times out of 50.
All 28 places that asked this way now read the text without a pipe, and a test refuses new ones.

## SEMULITH-RM-0061 (leaf ROADMAP-V3.4) — the README says where the project is going, and what exists

The README named CPUs and DSPs only, and did not say that a board exists. It now opens with the whole aim: CPUs, DSPs, MCUs, GPUs, NPUs, and the boards built from
them. A table under it says what each kind has today; for MCUs, GPUs and NPUs that is nothing yet. The roadmap, the book's introduction and the About text
on GitHub say the same.

## SEMULITH-P5-0032 (leaf P5-BOARD.7) — the board has a gate report, and it says what is missing

The board now has its own gate, measured from its files, and the first verdict is `incomplete`. Three of five questions are green: it uses the accepted processor, it answers everything that processor needs, and its firmware probes pass. Two are open. Its devices promise 148 checks that nothing links to a test yet, and nobody has decided to accept the board.

## SEMULITH-P5-0031 (leaf P5-BOARD.16) — any program runs on the board from the command line

One command now runs an assembly file or an ELF file on the network board and shows what the program printed. Text for the serial port and network frames can be given as recorded inputs, so every run can be repeated. The command says how the run ended. If the program crashed, it names the first fault and where it happened. The director's ideas are recorded for later: composing boards and processors of our own, and linters that check them against rules.

## SEMULITH-XTASK-0114 (leaf XTASK.28) — the commit checks stop re-reading the same files

Every commit runs 1,583 checks of the evidence tools. A third of them read the processor's definition again for each small test. Fourteen of those programs now keep it in memory while its files are unchanged. All 522 of their runs give the same answers as before, for about half the computing time.

## SEMULITH-P5-0030 (leaf P5-BOARD.5 slice d) — small programs try the whole board, and a failure has an owner

Three small programs now find the board's devices and use them: one prints on the serial port, one answers a network frame, and one checks what the board must refuse. Each has a list of required answers, written from the datasheets before it ran. When something is wrong, the first wrong answer decides whose fault it is: the processor, the contract, a device or the way the board joins them. We planted a fault at every access and wrote fourteen defects into the real code, and all went to the right owner. This closes the firmware probes; a command that runs any program on the board is next.

## SEMULITH-P5-0029 (leaf P5-BOARD.5 slice c) — the board's network chip has a model

The network board now answers everywhere. A program can configure the network chip, send frames and receive recorded ones; the test program sends back every frame it gets. The chip drops a frame when its memory is full, so a careless driver loses frames here as it can on real hardware. Writing the model showed three points on which the manufacturer's datasheet says nothing, and the board now answers each by name. Loopback, power saving, wake-up and flow control are not built: a program that asks for one is stopped and told so.

## SEMULITH-P5-0028 (leaf P5-BOARD.5 slice b) — the board runs its first programs

The network board is now a machine: the processor, 2 GiB of memory and the serial port, joined by an address map generated from the board's definition. One test program prints a line on the console and another echoes what it receives. The 204 laboratory programs that inject no fault run on the board too, and every step matches the laboratory. The network chip has no model yet, so a program that reaches it is stopped and told so.

## SEMULITH-XTASK-0113 (leaf XTASK.27) — the commit checks run side by side

Every commit runs 45 checks. They used to run side by side, but each check that moved to Rust joined a queue, because two of them could not use cargo at once, and in the end all 45 stood in it. The gate now builds the tool once and gives every check its own way to it, so they run side by side again. Measured on a busy machine: 2,778 seconds of checking in 1,254. The longest single check now sets the time, and is the next thing to shorten. No check was removed or weakened, and the messages are the same, in the same order.

## SEMULITH-P5-0027 (leaf P5-BOARD.5 slice a) — the board's serial port has a model

A new crate, `semulith-board`, holds the first device model: the serial port. It is checked against values taken from the manufacturer's manual in October, before the model was written. The manual leaves six points open, and the board now has to answer each of them by name. Characters move only when the program polls the port, so a careless driver loses characters here just as it can on real hardware. No program runs on the board yet; the next step joins the processor, the memory and the devices.

## SEMULITH-P4-0450 (leaf P4-SYSTEM.25 slice b) — version 2 of the processor is accepted

GitHub ran the pushed commit on a real x86-64 machine and a real arm64 Mac: 584 tests passed on each, and all 210 guest programs gave the same results on both and here. That was the last thing missing, so `rv64gc-lab-v0` version 2 is accepted and its report reads `passed` on all ten axes. The network board is therefore on an accepted processor. The board itself stays experimental: no program has run on it yet.

## SEMULITH-XTASK-0112 (leaf XTASK.13 slice r) — the two property probes judge a frozen copy

A damaged live file made both probes fail beside the check that owns the file. They now run from a root that holds frozen data and today's code, and pass in the same six damaged states. The probe of the live declarations takes over what they checked on the live tree and does more: it compares all 42 recorded cases with their guest programs, where at most four were read before.

## SEMULITH-GU-0068 (leaf GEN-UNTRACK.14 slice b) — the board's generated files live in one ignored directory

The eight files a board definition generates are written to `generated/profiles/netboard-lab-v0/`, no longer beside the sources. Checks that walk the unit folders look in both places, so none of them stopped judging the board, and a copy left in the old place is refused by name. The links in the units' documents are now followed: 19 led nowhere, ten are repaired, and the other nine wait for the next change to the processor whose documents are pinned.

## SEMULITH-P5-0026 (leaf P5-BOARD.13 slice c2b) — the board runs on the project's real processor contract

The network board was defined on the first, small processor. It is now defined on `rv64gc-lab-v0` version 2, the processor meant to boot an operating system: it has privilege levels, page tables, atomics, floating point and its own clock and timer interrupt. Each of that processor's ten assumptions is answered by one named part of the board. The serial console, the network chip and the memory map are the same. No program runs on the board yet, and the board counts as accepted only when the processor's version 2 is.

## SEMULITH-P5-0025 (leaf P5-BOARD.13 slice c2a) — the platform export can describe the accepted processor

The file that tells other tools what the board offers was written for the first processor: no clock, no interrupts, a run that stops when the guest asks. The accepted processor has its own clock and timer interrupt, handles its own traps, and runs until its step budget ends. The generator now reads these facts from either processor's contract and refuses a contract it was not taught. The board still uses the first processor, and its file says what it said before.

## SEMULITH-P5-0024 (leaf P5-BOARD.13 slice c1) — the composition tools read a versioned contract

A processor with a versioned contract keeps every rule it ever declared, and the board tools read them all. They now take the rules in force, follow a replaced rule to its successor, and read a rule that only the base processor holds from there. Two units may describe the same manual in their own words. The board check no longer asks the processor's rules to answer its own assumptions; the board's claims do. The three composition tools' own tests, which no gate ran, now run in BOARD-GEN. The board itself does not move yet.

## SEMULITH-P5-0023 (leaf P5-BOARD.13 slice b) — the network chip's records name no processor

The LAN9118's records explained its frozen clocks by one processor's contract. They now say what the clocks are, what must never reach the guest, and that the composing board declares the value. The rule is unchanged. The leaf also records what the re-base onto `rv64gc-lab-v0` needs, and a dependency in that processor's contract on a record its catalogue does not hold.

## SEMULITH-AG-0001 (leaf AG-OS.1) — archogen's interfaces are readable, and its first machine is on record

`AG-OS.1` said that no eADL grammar or typed API had been supplied. Since 2026-12-23 archogen's language, checked-plan format, a real plan and its first machine can be read, at a commit it named. The leaf records them, the fence around its sealed evaluation set, and what a run must hold; `P5-BOARD.15` is opened for the board that machine needs. The platform export says that no adapter reads it yet, where it said that archogen had no interface.

## SEMULITH-P5-0022 (leaf P5-BOARD.13 slice a) — the composition verdict judges the board

The check that a board fits its processor could pass with no board: the processor's own guarantees answered its assumptions, and the board named its answer for three of eight. Now each environment assumption must be claimed by exactly one part of the board, and a missing or doubled claim is refused by name. The netboard claims all eight. `gen_board.py` also refuses a region past 2^64, and the board's dossier points to the processor's digest instead of copying a stale one. A claim is a named decision, not a proof.

## SEMULITH-AC-0112 (leaf ARTIFACT-CLEANUP.55) — the recurring cleanup: 22 orphan session directories and 6 approved outputs removed

Run at 2026-12-23T15:28 to 15:41Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0112`, 26 h after the last run. 423,413,900 B of orphan session directories and 16,180,102 B of approved outputs removed, residue 0; 112 unrecorded candidates kept. Three landed scratch repositories went too.

## SEMULITH-XTASK-0111 (leaf XTASK.26) — a busy host no longer decides the gate's own probes

The approved push of 2026-12-23 was refused: on a machine at load 150, macOS briefly refused a clean-up call in the capture collector, and three of the gate's 1,637 control runs failed. GU-0067 had repaired the same thing for four probes; three more run the collector in a child program, where that repair did not reach and its check did not look. `scripts/settle_killpg.py` now covers a probe and every Python it starts. With the refusal imitated across all processes, the seven probes that run the collector pass, and a test holds the behaviour.

## SEMULITH-GU-0067 (leaf GEN-UNTRACK.14 slice a) — generated files get one directory, and the knowledge map moves there first

The director ruled that files the repository can regenerate belong in one directory Git ignores, not beside the sources. A generated file whose path would be `P` now lives at `generated/P`. The brief measured what each of the 15 classes costs to move: five (79 files) can go now, and six (73 files) wait for a version window because a dossier, a credit or a recorded run names their path. The knowledge map is first, at `generated/KNOWLEDGE_MAP.md`; its links, its check and its independent qualifier follow it, with the same 22 observations as before. The ruling on November's old copies is recorded too: published once, no history rewritten. The first commit run was stopped by a rare macOS refusal in the capture collector's tests under load; those tests now ask again, and the collector's own repair is scheduled for the next contract window.

## SEMULITH-XTASK-0110 (leaf XTASK.13 slice q) — the capture-review and authorities probes judge a frozen copy

Both probes read the same 15 files of the live dossier, so one damaged live file failed them alongside the check that owns it: ten failures in five damaged clones. They now judge the frozen copy the other capture probes use, which already held everything they need. In the same clones both pass, neither opens a live file, and `probe_div_command.py`'s live arms still name every one of the five. All 52 mutation runs match the driver's counts. The capture guard's real spawn test, which macOS refused once under load and so stopped this commit, now holds and asks again as the guard itself does.

## SEMULITH-P4-0449 (leaf P4-SYSTEM.25 slice a) — every shell script parses under a hosted Mac's bash, and a manifest that fails is red

The push of 2026-12-23 started the portability run that version 2's acceptance needs. Its two x86-64 jobs passed, and its two macOS jobs stopped before any test: Apple's bash 3.2 cannot parse `scripts/fetch_references.sh`, which bash 5 accepts. That script and `scripts/check_table_arity.sh` are repaired, and a test now holds every tracked shell script to bash 3.2. Rehearsing the Mac job here also showed that the native leg stayed green when a guest of its digest manifest failed to run; it now reads red. The hosted run has to pass as a whole, so version 2 stays experimental until one more push.

## SEMULITH-P4-0448 (leaf P4-SYSTEM.22 slice h) — version 2 of rv64gc-lab-v0 is experimental, and `experimental` closes no gate

Version 2 has its release decision: experimental, pinned to its dossier. Nine of ten axes are green. The tenth waits for a native x86-64 host to run the engine that `P4-SYSTEM.23` grew, which takes a push (`P4-SYSTEM.25`). Recording it showed that the gate report read `passed` for an experimental decision whenever the other axes were green. It now reads `incomplete`, and only an accepted version closes `CPU-SYSTEM`.

## SEMULITH-P4-0447 (leaf P4-SYSTEM.22 slice g) — the gate report judges every arch-test suite at the pin

A unit's external campaign used to be held to the suites its own row named, which is how the five `Zmmul` files were missed. The report now reads a tracked inventory of all 83 RV64 suites at the pinned commit and judges each test file's stated requirements against the unit's facts. A suite that applies and is not required, or not run in full, opens the axis by name. Both processors' rows hold: 391 files for rv64gc, 51 for rv64i.

## SEMULITH-P4-0446 (leaf P4-SYSTEM.22 slice f4) — the 55 privileged arch-test files pass, and the external campaign is complete

Every arch-test file that applies to rv64gc now runs on semulith, Sail and spike and is recorded: 391 files in 23 suites, 324,577 signature slots, all passing. Five of them are the `Zmmul` suite, which M implies and no earlier list had named. `G-REGRESSION` closes; version 2's release decision is the last open axis. Sail runs the privileged suites with `satp`'s Bare mode declared, which its profile configuration wrongly denies (`P4-SYSTEM.24` corrects it at the next contract window). In 6 files spike names a misaligned atomic's fault by the other cause the architecture allows; the runner accepts exactly that, and the record names each file and count.

## SEMULITH-P4-0445 (leaf P4-SYSTEM.22 slice f3) — the arch-test configuration is generated, and every unprivileged suite is recorded under it

The arch-test framework compiles its tests from a header describing the device, and a missing line silently weakens a test on every model at once. `scripts/gen_act4_config.py` now writes that header from each unit's tracked facts, one rule per macro, and the campaign refuses a stale header or a macro with no rule. Under it the framework's own boot runs and tests start in U-mode: all 331 unprivileged files that apply to rv64gc pass on semulith, Sail and spike (318,162 signature slots), Zcd, Zicsr, Zicntr and Zifencei recorded for the first time, and rv64i's 51 pass again. Files run in parallel, and a `semulith run` no longer keeps 2 GiB resident: its allocator now asks the system for zeroed pages.

## SEMULITH-AC-0111 (leaf ARTIFACT-CLEANUP.53) — the recurring cleanup: 34 orphan session directories and 6 approved outputs removed

Run at 2026-12-22T13:28–13:45Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0111` (mode 700), 303.5 h after the last run: no commit landed between 2026-12-10 and 2026-12-22, and the census then needed AC-0110's exemption. The orphan act removed 34 directories (5,241 files, 1,365,396,246 B), untouched since before the last act; the guarded core removed the 6 approved outputs (16,180,108 B); residue 0. 85 unrecorded candidates (398,918,280 B) stay: 72 are the portability runs' of 2026-12-09 and 2026-12-10. A first strict plan was made before the orphan act by mistake and discarded unused before anything was deleted. The scratch repositories under `target/` are the 4 known keepers and `P4-SYSTEM.22`'s mirror. `.55` is next, due 24 h after this run.

## SEMULITH-AC-0110 (leaf ARTIFACT-CLEANUP.54) — the harness's own file watcher is exempt from the handoff census

Claude Code 2.1.355 starts a `git fsmonitor--daemon` for each session's repository, which holds the checkout's directory open, so the handoff census could never read `handoff: OK` and the overdue cleanup could not run. On the director's ruling of 2026-12-22 the daemon is one row of `doctrine/sanctioned_processes.tsv`, matched on its exact flags; any other fsmonitor daemon still counts, which a new probe arm holds. Evidence: `target/artifact-cleanup/AC0110`.

## SEMULITH-P4-0444 (leaf P4-SYSTEM.23 slice f2) — rv64i's portability measured again, and the CSR-set leaf closes

rv64i's four portability legs ran again on the grown engine (1 h 42 min): native arm64 and x86-64 under Rosetta with a byte-identical manifest over the 49 guests, Miri and big-endian powerpc64, all green. Its gate rows cover the grown engine again and its report reads `G-PORTABILITY` green. `P4-SYSTEM.23` closes: the CSR set is the pinned minimum of 38 under contract v5, the 42 cases credited again, and every recorded run the change lapsed measured again, the hosted matrix aside, which needs a push.

## SEMULITH-XTASK-0109 (leaf XTASK.13 slice p) — the method probe judges a frozen copy

`probe_div_method.py` built its controls from the live default case's 106 reviewed files, so any damaged live definition, profile file or schema refused the whole probe: 0 tests ran in each of six damaged clones. Its template is now the frozen copy the retention and command probes already use, its inputs built inside the copy and its method review pointed at the frozen case; the one control that edited a declaration does it inside the copy too. In the same damaged clones all 23 synthetic controls pass and only the real-tree arm, live by design, reports the damage. Live reads fell from 160 to 140, all of them that arm's; both probes' mutation arms match the driver's lines, plain and optimized.

## SEMULITH-P4-0443 (leaf P4-SYSTEM.23 slice f1) — the recorded runs measured again on the grown engine

The CSR set's growth and the hart's new observer moved `crates/semulith-core/src`, so every recorded run that covers it had stopped counting as evidence. Run again on today's engine: the arch-test campaigns (318 of 318 files for rv64gc, 51 of 51 for rv64i), the four compiled workloads, and rv64gc's four portability legs (native arm64, x86-64 under Rosetta with a byte-identical manifest, Miri, big-endian powerpc64), 1 h 44 min in all, every one passing as before. The gate rows cover the grown engine again and rv64gc's `G-PORTABILITY` closes: 2 of 10 axes open, `G-REGRESSION` and `G-RELEASE`, both `.22`'s. rv64i's portability record is next (f2); the hosted matrix waits for a push.

## SEMULITH-AC-0109 (leaf ARTIFACT-CLEANUP.52) — the recurring cleanup: 6 approved outputs removed, no orphan session

Run at 2026-12-09T22:05–22:14Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0109` (mode 700), 25.5 h after the last run because it waited for a slot on the shared host. The orphan act found no orphan session directory. The guarded core removed the 6 approved outputs (16,180,103 B), residue 0, and kept 217 unrecorded candidates (1,100,692,427 B): 141 of AC0108's 160 are gone, 19 remain, and the 198 new ones are the day's Cargo sessions under roots AC0108 already held. The scratch repositories under `target/` are the 4 known keepers. `.53` is next, due 24 h after this run.

## SEMULITH-LB-0007 (leaf LAB-BENCH.2 slice d) — the engine seen live: the bench's runtime view

`bench/runtime.html` steps an rv64gc program in the engine itself, in the page, and draws who talks to whom as it happens: the hart in its mode, each region of the platform's map, the traps and returns, the edges each step crosses lit with what crossed them, the counts, the newest events and the registers. A tracked guest, an ELF of one's own (a 16 MiB laboratory at `0x80000000`, up to 1,000,000 steps) or a stream recorded with `semulith run --events` replayed. `semulith-verify::session` is the stepping session behind it, plain Rust: stepped in any chunks it hands out exactly the lines one whole run writes, which the tests hold for the 210 guests and the CLI for the same ELF. The wasm exports reuse one reply buffer instead of leaking a string a step. Leaf `.2` done; `.3`, a device on the view, is proposed.

## SEMULITH-LB-0006 (leaf LAB-BENCH.2 slice c) — a recorded run read back: the summary and the timeline

`semulith events summary FILE` reads a `--events` stream back as who talked to whom (with counts and the first and last step), the steps each privilege mode retired and the hart's own events with their causes named; `semulith events chrome-trace FILE` writes the same stream as a timeline Perfetto or `chrome://tracing` opens locally, with tracks for the hart's mode, its traps and returns, and each memory region. One guest's summary is reviewed and pinned. Evidence: `target/lab-bench/lb0006`.

## SEMULITH-LB-0005 (leaf LAB-BENCH.2 slice b) — the hart's own events in the stream

The engine reports what no boundary crossing shows: every trap, interrupt, return from a trap, WFI wait and wake, with its cause, the modes before and after and where the pc went, through an observer that does nothing unless a run asks for events, so the existing step path keeps its callers and its speed (release medians 3.835 s and 3.89 s, ranges overlapping). `semulith run --events` now shows, for example, `svade-v3`'s four page faults handled in supervisor mode, each followed by the return that retries the access. Over the 210 guests every reported transfer agrees with the trace. Evidence: `target/lab-bench/lb0005`.

## SEMULITH-LB-0004 (leaf LAB-BENCH.2 slice a) — the event stream: what the engine does, as data

`semulith run <elf> --profile rv64gc-lab-v0 --events FILE` writes the run's event stream beside the unchanged trace: every request the hart makes of its environment (fetch, load, store, atomic read, store permission, page-table walk) with its answer and the region that answered, and every retired step with its pc, mode and register writes, as `semulith-events-v1` JSON Lines. The observer forwards every request untouched; over the 210 guests the observed run equals the unobserved one, and one guest's reviewed stream is pinned. Evidence: `target/lab-bench/lb0004`.

## SEMULITH-LB-0003 (leaf LAB-BENCH.2 brief) — the engine seen at runtime, live

The user asked to see what the engine does while it runs, and who talks to whom, live. The bench tree's parked second leaf takes it, re-scoped and measured against the engine: one environment boundary every CPU crossing passes, the hart's traps and returns inside the step, no device model running yet, and no case pinning an engine source. Four slices follow: a versioned event stream from `semulith run`, the hart's own events through a no-op-by-default observer, a who-talked-to-whom summary with a timeline export, and the browser bench stepping the engine itself and drawing each step's events, with no server and no new dependency.

## SEMULITH-XTASK-0108 (leaf XTASK.13 slice o) — the command probe judges a frozen copy, which builds its own inputs

`probe_div_command.py`'s 18 synthetic controls ran on a live copy of the default case and read 50 live files; they now run on the frozen copy slice n made, with the live code, and the copy's own preparer, author and case reader build its inputs, its synthetic trace and its declared control. The retention probe, which since P4-SYSTEM.23 c refused whole on a damaged live definition or state, uses the same builder and passes every damaged state measured. Two arms stay on the live tree by design, as predictions about the default case's retained package. Evidence: `target/xtask/xt0108`.

## SEMULITH-P4-0442 (leaf P4-SYSTEM.23 e) — the 42 credits re-issued, and the last predecessor leaves

The 42 case credits the CSR set's growth lapsed are re-issued, each one id on and naming the case captured again at slice d; the CSR-SET credit binds the version 5 obligation and states the 68 witnesses its case holds. Every requirement the profile includes derives implemented again (46, and 2 not applicable), the 42 trace rows return under the new ids, and the report holds three axes open, as before the window: regression and release for version 2, and portability until slice f measures the moved engine again. The method review's default is the new M case, and the last predecessor leaves the tree. The probes return to their credited predictions, and the book's examples are measured again on the successors. Three corrections: the claim-scope page had named two open axes since the window opened, five book commands named cases that had left the tree, and two sentences still described the retired legacy cases. Evidence: `target/p4-system-23/e`.

## SEMULITH-P4-0441 (leaf P4-SYSTEM.23 d) — the 42 captured once each, and a declared case regenerates from its pins

The 42 cases declared under contract version 5 are captured once each from c's commit, through the guarded capture: every baseline and repeat agrees with the pinned Sail, every control diverges at its predeclared witness, and every capture is complete. The 41 renewed cases' traces, streams, guests, expectations and configurations are byte-identical to their predecessors' in history; what differs is the declarations, receipts, results and records, which name the new id. The 12 configuration effects and the page-table walk are measured again under the successors' names: eleven effect traces and the walk equal their predecessors', and the CSR-SET case's, whose guest grew to the 38 CSRs, shows the same first difference. Each case's outcome record is written last. The regeneration step a fresh clone runs rebuilt only recorded cases, so a clone made between a declaration and its capture held none of a declared case's inputs: it now rebuilds a declared case's prepared inputs, each held to the pin in its declaration, then its declarations, which the capture derives again. Rehearsing that found a second gap, there since b1: the step stopped at the first recorded case whose pins the window had moved, after 4 files of some 300. A differing class is still never written and a credited case still refuses, but an uncredited one is now named stale and the rest goes on, as a host holding its bytes reads it invalidated; the three consumers that still refuse such a case on a fresh clone are recorded for `GEN-UNTRACK.13` (eight new controls). The probes leave the capture window, and comments written at c that placed the M case's exit at d now name e, where the method review's rows, which name this commit, are written. Evidence: `target/p4-system-23/d`.

## SEMULITH-AC-0108 (leaf ARTIFACT-CLEANUP.51) — the recurring cleanup: 6 approved outputs removed, no orphan session

Run at 2026-12-08T20:33–20:42Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0108` (mode 700), 34 h after the last run because it waited for a slot on the shared host. The orphan act found no orphan session directory. The guarded core removed the 6 approved outputs (15,809,970 B), residue 0, and kept 160 unrecorded candidates (877,067,544 B): 159 are new since AC0107, the day's Cargo sessions under `target/debug` and the wasm target, not yet superseded. The scratch repositories under `target/` are the 4 known keepers and the clone `P4-SYSTEM.23` d and e are rehearsed on. The one-entry record is overwritten; .52 is next, due 24 h after this run.

## SEMULITH-P4-0440 (leaf P4-SYSTEM.23 c) — the other 41 cases declared one id on, and 40 predecessors and the two legacy cases leave

Every case pins the state table b1 grew, so the 41 other case-backed declarations are made again one id on, under contract version 5: the authority moved in none, the prepared pins in none, and the overlays and alternatives follow their cases. Every declaration also pins `matched_gpr_property.py`, so the tools' default case moves first, to `rv64gc-m-forms-v9`, the credited M case's successor, and the two legacy cases the defaults named, `rv64gc-signed-div-truncation-v2` and `rv64gc-m-forms-v3`, retire, as decided in November; the CSR-SET case is declared again in place. 40 predecessors and the two legacy cases leave the tree in the same commit, with the 40 reference files named for them and their G-TRACE rows, each listed on the retired-cases page and read back from history. `rv64gc-m-forms-v8` stays, the method and policy reviews' captured default, until slice d captures its successor. Fourteen probes are restated for the window, and five PROFILE-CONSISTENCY pins move with their reasons: the new default has 25 claims where the legacy one had one. Found on the way: the retention probe copied four generated files from a legacy case's directory, so `make generated` would have refused; they are now built from tracked sources and held to the reviewed bytes. And the command probe's malformed-record control hard-coded the legacy case's step count, which hid the `planned-schema` seam for any other default; it uses the case's own count now. The closed b1 record and rows move verbatim to archive part 46.

## SEMULITH-P4-0439 (leaf P4-SYSTEM.23 b3) — the engine is held to Sail on every CSR access, and the 13 places they may differ are named

`scripts/probe_csr_engine_sail.py` runs the engine and the pinned Sail, under the profile's matched configuration, on every access of the 38 CSRs and of the author probe's ten reserved ones, from M, S and U. It reads the reset value, then writes zero, all ones and the two alternating patterns and reads each back, under a handler that returns by `mret` (144 guests, 1296 accesses). Each trace is read as one outcome per access, so a trap on one side cannot shift the rest. The measurement found 13 differences beyond the five b1 fixed, and none is a defect: WARL choices (`mstatus.MPP`'s reserved 2, the counter-enables' HPM bits), WLRL codes (`mcause`, `scause`), `mie`'s M-level enables (the matched configuration has no machine interrupt source), the five counters (Zicntr disabled there), and the optional `mcountinhibit` and `tselect`. The probe names each with its latitude and fails on any other difference, and on a named one that agrees. PROFILE-CONSISTENCY runs it at every commit with four controls: Sail's `vendorid` 1 and `medeleg` bit 0 withdrawn, through its published keys, and a residual dropped or a stale one added. Pointed at b1's parent engine it reads `40 differ`: the identity registers' reads, `senvcfg` in M and S, and `menvcfg`'s FIOM read-backs, nothing else. Sail itself refuses `writable_fiom` false while Sv39 is supported, the rule b1 applied. Where the pinned binary is absent, as in hosted CI, every arm reads its skip. The reference row, the references chapter, the decision and the book name the residuals. The closed `.23` a record and rows and `.14` a20's record move verbatim to archive part 45.

## SEMULITH-P4-0438 (leaf P4-SYSTEM.23 b1) — the CSR set is the pinned minimum of 38, under contract version 5, and the CSR-SET case moves with it

The state table gains `mvendorid`, `marchid`, `mimpid` and `mconfigptr`, which are read-only and read 0, and `senvcfg`; FIOM becomes writable in `menvcfg` and in `senvcfg`. The profile and `D-CSR-SET` read 38, behind 31 storage owners, and the engine's tables are regenerated; `privilege.rs` does not change. Contract version 5 supersedes OB-CSR-SET and OB-GC-ENV-RESET, REQ-D-CSR-SET names the successor, and the registry and the reset boundary follow. The author gains the five registers and both FIOM rules, and still reproduces its 42 owned guests byte for byte. Every case pins the state table, so the 42 case credits lapse: they are retired here, their requirements read `planned`, and G-STATE, G-TRACE, G-OBLIGATIONS and G-PORTABILITY are open, owned by `.23` (6 of 10 axes). The old CSR-SET case could not stay, since it binds a superseded obligation. `csr-set.s` grows to the 38 (213 steps, 8 traps), judged by the author, the lab fixture and Sail (`AGREE 213 declared steps`). `rv64gc-csr-set-v5` is declared with 68 properties, 15 of them new, and `rv64gc-csr-set-v4` leaves, listed on `retired-cases.md` from `de59798e`. Twelve probes are restated for the window, as `.20` f1 did, and GUEST-GEN gains a RED arm for `senvcfg`. The CSR author-engine probe reads 120 write cases over 28 CSRs, 0 differ; `cargo test`, xtask's 47 tests, GUEST-GEN (417 / 0) and PROFILE-CONSISTENCY pass.

## SEMULITH-P4-0437 (leaf P4-SYSTEM.23 b brief) — what grows with the CSR set, and the window that grows it

The set the pinned architecture requires is 38: `mvendorid`, `marchid`, `mimpid` and `mconfigptr` read 0 and trap on a write, `senvcfg` holds a writable FIOM, and so does `menvcfg`. The brief maps each place that moves: the state table and the profile, the generated engine tables and `privilege.rs`, two hand-written counts, the expectations author and its reserved list, OB-CSR-SET in frozen contract v0, and the CSR-SET case, whose declaration names all 33. The window follows `.20`'s: b1 retires the 42 credits the change lapses, b2 changes the model under contract v5, b3 adds a tracked probe that holds the engine and Sail to each access, then c to f declare, capture, re-issue and re-measure. The closed `.22` f records move verbatim to `docs/tasks/archive/P4-SYSTEM-44.md`.

## SEMULITH-GU-0063 (leaf GEN-UNTRACK.13 brief) — one regeneration step for a fresh clone, and the empty repair ledger retired: the census and the plan

A fresh clone regenerates in six steps that are written twice, as a Makefile comment and as six commands in CI's doctrines workflow, and no target chains them. The repair ledger, empty since `.8` c, is read by GENERATED-UNTRACKED alone and named in four documents. Slice a adds `make regenerate`, which CI then uses, verified end to end on a fresh clone. Slice b lets GENERATED-UNTRACKED judge the tracked files by the ignore rules alone and removes the ledger; then the tree closes. `.9`'s closed checklists move verbatim to `docs/tasks/archive/GEN-UNTRACK-6.md`.

## SEMULITH-GU-0062 (leaf GEN-UNTRACK.11) — the pre-push boundary lists the generated blobs a range would publish, and refuses them without the director's acceptance

Untracking a file does not remove the blobs its earlier commits hold, and a push publishes every blob in its range. `scripts/push_range_inspect.py` lists each blob a range adds at a path the ignore rules declare generated, writes the record to `target/push/range-generated.tsv` and prints its sha256. `scripts/pre_push.sh` now asks it right after the cadence gate, and refuses a carrying range unless `SEMULITH_PUSH_GENERATED_ACCEPTED` equals the record's digest, on the director's word alone (four new self-test arms, 19 in all). Today's unpublished range, 103 commits, carries 104 generated blobs (601,767 bytes) in 20 commits, mostly the book index and the materials pages from before `.4`: an open question for the director. The tree's own acceptance is not yet met, so `.13` is added: one regeneration step for a fresh clone, and the empty repair ledger retired.

## SEMULITH-GU-0061 (leaf GEN-UNTRACK.10 slice b) — the P4 seal's 12 navigation stubs are written by `make sources` and leave tracking, and leaf `.10` closes

The P4 reader's authentication moves into `authenticated`, and `derive_stubs` returns each stub without reading the stubs on disk; `load_terminal` still requires every stub, equal to its derivation. `scripts/write_history_stubs.py` now writes both seals' 16 stubs. TASK-PRESERVATION holds every published `docs/tasks/archive/` file exact, as before, except that one of the 12 generated stubs may leave the index while the working tree holds its published bytes. The 12 are declared and untracked. Five probe controls and a new mutation cover the exemption (48 tests, normal and `-O`; all ten mutations fail). With slice a, none of the 16 stubs is tracked, and GEN-UNTRACK stands at 11 of 12, `.11` next.

## SEMULITH-GU-0060 (leaf GEN-UNTRACK.10 slice a) — the qualification seal's 4 navigation stubs are written by `make sources` from the authenticated seal and leave tracking

The qualification seal's descriptor pins each stub's bytes, and its reader re-derives every stub, so the stubs are generated. The reader gains `derive_stubs`, which authenticates the descriptor and the object without reading the stubs. `scripts/write_history_stubs.py` installs them as a job of `make sources`. QUALIFICATION-PRESERVATION keeps the descriptor, the front door and the object exact in every view, and now lets a stub leave the index; a stub may never re-enter it with bytes HEAD did not hold, and the reader still requires every stub on disk, equal to its pin. The 4 are declared in `.gitignore` and untracked. Ten probe controls cover it (42 tests, normal and `-O`). Three index-readers ledger rows whose pathspecs now meet the stubs become `excluded`: a stub holds no claim and no acceptance box.

## SEMULITH-GU-0059 (leaf GEN-UNTRACK.10 brief) — the 13 files the census left unclassified are settled as records and stay tracked; the history seals' 16 navigation stubs are generated

The census of 2026-11-23 kept no list of its 13 unclassified files, so the brief re-derives them by producer and checks them against that commit: four history descriptors, the benchmark record `baseline.sexp`, `docs/push-approvals.md` and seven upstream re-run captures. The descriptors record approved acts and are pinned by digest in their readers; the others are concise records of one run or act. All stay tracked (`docs/decisions/decision_history-seals-stay-their-stubs-are-generated.md`), as do the sealed objects and cleanup ledgers, which are retained authored history. The 16 navigation stubs are pure derivations of their seals, re-derived and compared by both verifiers, so they are generated. Two preservation gates hold them exact today; slices a (the qualification seal's 4) and b (the P4 seal's 12) amend each gate and untrack the stubs. `.8`'s and `.12`'s closed checklists move verbatim to `docs/tasks/archive/GEN-UNTRACK-5.md`.

## SEMULITH-AC-0107 (leaf ARTIFACT-CLEANUP.50) — the recurring cleanup: 5 orphan sessions and 6 approved outputs removed

Run at 2026-12-07T10:24–10:35Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0107` (mode 700), 118 h after the last run because this session was suspended from 2026-12-02 to 2026-12-07. The orphan act removed 5 orphan incremental session directories (1,448 files, 419,772,965 B), residue 0: superseded `xtask` sessions under `target/debug` and the wasm target. The guarded core removed the 6 approved outputs (15,781,928 B), residue 0; 13 unrecorded candidates (62,643,272 B) are kept. Against AC0106, 42 of its 43 unrecorded are gone and 12 are new, under no new root; the scratch repositories under `target/` are the same 4 known keepers. The one-entry record is overwritten, and `.51` is next, due 24 h after this run.

## SEMULITH-GU-0058 (leaf GEN-UNTRACK.9 slice e) — the four golden snapshots are regenerated from their frozen inputs and pinned, and the class closes: 78 fixtures, none tracked

STATE-GEN's `state_rv64gc.rs`, GUEST-GEN's `guests_rv64gc.rs`, DEF-GEN's `definition_rv64gc.rs` and BOOK-INDEX's `index.md` are each the generator's output on its family's frozen inputs, and today's generators reproduce all four byte for byte with the arguments their self-tests use. `scripts/write_fixture_snapshots.py` runs the four commands into scratch and installs a snapshot only when its digest equals its pin in `scripts/fixtures/generated-snapshots.tsv`, as a job in the last stage of `make sources`; when all four hold their pins it runs nothing. The four are declared in `.gitignore` and untracked, and leaf `.9` is done: GEN-UNTRACK 10 of 12, `.10` next. The leaf file had passed its 131,072-byte ceiling, so `.7`'s four closed checklists moved verbatim to `docs/tasks/archive/GEN-UNTRACK-4.md`.

## SEMULITH-GU-0057 (leaf GEN-UNTRACK.9 slice d) — the capture-retention probe's 15 runtime copies of generated files are written by `make generated` and pinned, and its copy of a captured receipt is gone

The probe's frozen runtime held 15 copies of generated files, each equal to the live file at its path: the ten fragments, the div case's two expectation records, `guest.elf` and `reference-config.json`, and the div excerpt. Five of them exist only after the excerpts' and the cases' regeneration, so `make sources` cannot write them, and sourcing them inside the probe would make a changed live file fail PROFILE-CONSISTENCY's self-test, against XTASK.13's ruling 5. `scripts/fixtures/generated-copies.tsv` gains a `step` column: a and b's 16 rows are `sources`, these 15 `generated`. `make generated` writes them in a new step 5, held to their pins, and `--pages` names them (47 files). They are declared in `.gitignore` and untracked. The probe's `first-receipt.json` copied the div case's receipt, a capture no clone holds; the probe compared only three key sets, which it now states itself, and the copy is removed. A pin altered stops `make generated` naming the row; the probe passes its 12 tests with the copies untracked; PROFILE-CONSISTENCY is ok with its self-test; `cargo test -p xtask` 47 passed. Evidence: `target/gen-untrack/gu0057`.

## SEMULITH-GU-0056 (leaf GEN-UNTRACK.9 slice c) — GUEST-GEN's frozen owned corpus's 42 records are derived from their frozen sources and pinned, and the brief's count is corrected from 64 to 78

The author probes' frozen tree holds 42 expectation records beside 42 frozen guest sources. The pinned deriver, pointed at that tree, reproduces all 42 byte for byte: they are generated. The brief had counted 28, the ones equal to today's live records; the other 14 were frozen at `8aa34ba0` as copies of the live records as they then were, and their sources have since drifted, so no byte match saw them. Comparing every other fixture with each generated path of its name at the fixture's last change finds those 14 and no other: the class is 78 (60 copies of today's generated files, 14 of a generated file as it was, 4 snapshots), not 64. `scripts/write_frozen_owned.py`, the last stage of `make sources`, derives the 42 from their frozen sources and installs each only when its digest equals its pin in `scripts/fixtures/guest-gen/owned-records.tsv` (0.3 s; nothing derived when every record already holds its pin). The 42 are declared in `.gitignore` and untracked; the frozen sources stay tracked. A pin altered is refused by name, nothing written. `make sources` lists 127 files; GUEST-GEN's self-test 416 pass; `cargo test -p xtask` 47 passed; GENERATED-UNTRACKED 0 generated paths tracked. Evidence: `target/gen-untrack/gu0056`, the census correction in `target/gen-untrack/gu0053`.

## SEMULITH-GU-0055 (leaf GEN-UNTRACK.9 slice b) — BOARD-VERDICT's three copies of the board's generated documents are pinned, written by `make sources`, and untracked

The frozen board BOARD-VERDICT, BOARD-GEN and PLATFORM-GEN test against held byte copies of netboard's generated `contract-obligations.sexp`, `requirements.sexp` and `sources.sexp`. They are three more rows of `scripts/fixtures/generated-copies.tsv`, written by the copy stage after the boards' stage, declared in `.gitignore` and untracked; the authored `board.sexp` beside them stays. `make sources` lists 85 files; a pin altered stops it naming the row; the three doctrines' self-tests pass (12, 6, 15). No index-readers row meets the copies. Evidence: `target/gen-untrack/gu0055`.

## SEMULITH-GU-0054 (leaf GEN-UNTRACK.9 slice a) — the 13 fixture copies of the definition fragments are pinned and written by `make sources`, and leave tracking

DEF-GEN's and EXERCISE-COVERAGE's self-tests judge frozen copies of the ten generated definition fragments, 13 files in all. They are no longer tracked: `scripts/fixtures/generated-copies.tsv` pins each by the sha256 of its reviewed bytes, and `scripts/write_fixture_copies.py`, the last stage of `make sources`, writes it from its live file only while the live digest equals the pin. A pin that no longer holds stops the step and names the row, with every earlier stage installed; an absent live file is named with its step. `.gitignore` declares the 13, and `make sources` lists them, so the ignore-rule test and the index readers see them. The index-readers ledger caught what the change would have broken: GUEST-GEN's cold parcel probe copied those fixtures into its cold tree with `git ls-files`. It lists through `index_corpus` now; HEAD's probe, run after the untracking, stops on the missing fragment, and the new one passes. DEF-GEN's self-test 56 pass, EXERCISE-COVERAGE's 23, GUEST-GEN's 416; `cargo test -p xtask` 47 passed; GENERATED-UNTRACKED 0 generated paths tracked. Evidence: `target/gen-untrack/gu0054`.

## SEMULITH-AC-0106 (leaf ARTIFACT-CLEANUP.49) — the recurring cleanup: 36 orphan sessions and 6 approved outputs removed

Run at 2026-12-02T11:55–12:03Z on a clean tree with `handoff: OK`, in `target/artifact-cleanup/AC0106` (mode 700). The orphan act removed 36 orphan incremental session directories (2,098 files, 460,431,829 B), residue 0: superseded sessions of the workspace crates and their build scripts, the wasm target, and the `RUST-001` reproduction's builds. The guarded core removed the 6 approved outputs (15,781,930 B), residue 0; 43 unrecorded candidates (361,004,601 B) are kept. Against AC0105, 156 of its 157 unrecorded are gone and 42 are new, under no new root; the scratch repositories under `target/` are the same 4 known keepers. The one-entry record is overwritten, and `.50` is next, due 24 h after this run.

## SEMULITH-GU-0053 (leaf GEN-UNTRACK.9 brief) — 64 of the 364 tracked self-test fixtures copy generated files; each copy becomes a pin written by a step, each golden snapshot a digest

The brief compared every tracked file under `scripts/fixtures/` by sha256 with the 1,086 generated files on disk and every other tracked file. 60 are byte copies of a generated file: the definition fragments in DEF-GEN's and EXERCISE-COVERAGE's trees, the board's generated documents in BOARD-VERDICT's, 28 owned expectations in GUEST-GEN's author corpus, and the capture-retention probe's frozen runtime. 4 are golden snapshots that match no live file. 218 are frozen copies of tracked sources and 82 authored inputs; none of the 64 is pinned by a dependency manifest, and every reader uses them in a doctrine self-test, which the gate runs after the generation steps. The 75 of the rule's census was counted at `902df3fb` with no list kept; applied today the rule gives these 64. Plan: each copy becomes a row of a tracked manifest, written by a step from its live file only while its digest equals the pin, and untracked in the same commit; each snapshot becomes its expected digest; the copy of a capture becomes an authored list of the keys its probe reads. Slices a to e. Evidence: `target/gen-untrack/gu0053`.

## SEMULITH-GU-0052 (leaf GEN-UNTRACK.8 slice c) — the eleven run and measurement records are tracked outcomes: their ignore patterns and ledger rows go, and no generated path is tracked

The two ACT4 campaigns, the workload campaign, both units' hosted-matrix and portability records and the four selection records hold verdicts, digests, identities and their re-run command, and nothing tracked replays them, so they are the concise outcomes the rule keeps (`decision_run-records-are-the-tracked-outcomes.md`). The five `.gitignore` patterns that declared them generated go, and so do their five rows in `doctrine/generated_repair_ledger.tsv`; the objects' pattern stays, under a comment saying why the records beside it are tracked. With `.gitignore` as it was, `git ls-files -ci` listed the 11 records; without the five patterns it lists 0. GENERATED-UNTRACKED reads 0 generated paths still tracked, in 0 ledger rows: the repair debt the director's rule of 2026-11-18 found is paid. The ledger stays, empty, until the tree closes, so `.9` and `.10` untrack each class in the commit that declares it. Leaf `.8` is done. The slice also restores the blank line before leaf `.9` that `SEMULITH-GU-0051` dropped. Evidence: `target/gen-untrack/gu0052`.

