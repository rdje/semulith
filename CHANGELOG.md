# CHANGELOG.md

## SEMULITH-P5-0048 (leaf P5-BOARD.15 slice g) — any program runs on the second board

`semulith board run --board virtboard-lab-v0` runs a file on the board with a clock. The program says itself whether it passed, and that is the command's exit code. An example that sleeps on the timer is in the board's dossier.

## SEMULITH-P5-0047 (leaf P5-BOARD.15 slice f) — a second board, with a clock

The new board has 128 MiB of memory, a serial port, a timer and a device by which a program ends its run, at the addresses QEMU uses. A program on it can sleep until the timer wakes it, and can say whether it passed. Every run is the same, tick for tick. 203 of the laboratory's 210 programs run on it unchanged. It runs from Rust; the command comes next.

## SEMULITH-P5-0046 (leaf P5-BOARD.15 slice d) — a program can say that it has finished

On the first board a program can only stop by doing nothing for ever. The next board gets a small device to which a program writes one number: finished, failed with a code, or start again. It behaves as the same device in QEMU, with 13 rules, each tested on the model and on a deliberately broken one. All parts of the next board now exist.

## SEMULITH-P4-0452 (leaf P4-SYSTEM.26 slice b) — a board can interrupt the processor

Until now nothing outside the processor could interrupt it, and it kept its own time. A board can now hand it interrupt signals and the time of its own clock between two instructions. The rules are version 6 of the processor's contract, each with tests, and a processor that no board drives behaves exactly as before. This is what the next board's timer needs, and later an operating system's clock tick.

## SEMULITH-P4-0451 (leaf P4-SYSTEM.26 slice a) — the processor model runs about 70 times faster

The processor model executed about 0.2 million instructions a second. Booting Linux takes far more than that allows. Most of the time went into looking up registers and instructions by name, again and again; they are now looked up once, and the model executes about 13 million a second. On 2.4 million steps of random programs, the old and the new model did exactly the same. This opens version 3 of the processor: its recorded tests are run again before it is accepted, and until then the processor and the board that uses it read as experimental.

## SEMULITH-P5-0045 (leaf P5-BOARD.15 slice c) — the next board has a timer

Operating systems need a timer that interrupts them. The next board's timer now has a written contract and a working model: a counter, a time at which each processor wants to be woken, and a bit by which one processor can call another. All 18 rules are tested on the model and on a deliberately broken one. The processor cannot receive these interrupts yet; that comes with its next version.

## SEMULITH-P5-0044 (leaf P5-BOARD.15 slice b) — the next board's serial port has a model

The 16550 now works: it sends and receives through its two 16-character buffers, raises its interrupts in the documented order, and passes the self-test by which drivers recognise the part. Each of its 46 rules is tested on the model and on a deliberately broken port. No board uses it yet; the timer comes next.

## SEMULITH-P5-0043 (leaf P5-BOARD.15 slice a) — the next board's serial port is described

The next board is the machine archogen's first operating system expects. Its serial port is a 16550, the kind most boards and Linux use. Its contract is now written from the maker's data sheet: 46 rules, of which 16 say that the sheet leaves something open and the board must decide. There is no model yet; the readings it will be judged by were written first.

## SEMULITH-P5-0042 (leaf P5-BOARD.18) — the first board is accepted

The network board, a processor with memory, a serial port and a network chip, is now accepted, like its processor before it. That means its gate's five questions all read green, on finite evidence and within limits that the report lists. The main limits: it has no timer, so it cannot boot Linux; what it receives is always a recording; and its code was tested on one Mac. The report now refuses a board that calls itself accepted while its gate does not agree.

## SEMULITH-P5-0041 (leaf P5-BOARD.19 slice b) — the command that runs a program on the board tells the truth in rare cases too

The second reader also tried the command itself. A program that had finished could be called "still running", one that was still going could be called finished, and a crash report could name the wrong error. All three now follow the processor's own rules. The command also refuses files it used to run wrongly, says what was never sent or read, and no longer breaks when the reader of its output leaves. The board's description for other tools no longer offers traces and snapshots, which a run on the board does not have.

## SEMULITH-P5-0040 (leaf P5-BOARD.19 slice a) — a second reader found seven errors in the network chip, now repaired

Somebody who had not written the model read it against the chip's manual. It differed in seven rare settings: for example, a program that forced a slower speed was told that nothing had changed, and a wake-up signal for another machine could wake this one. No test had noticed, because the tests were written from the same misreading. Each point now has a test of its own, and what the manual leaves unclear is written down as this board's choice.

## SEMULITH-P5-0039 (leaf P5-BOARD.17 slice c5) — both devices of the board now keep every promise

The network chip can also be wired to a narrower bus, where each transfer comes in two halves. The model now has that mode too, for a later board. It was the last open requirement: both devices do all that their manuals define, and each of their 148 declared checks runs. Only one question of the board's gate is left, the decision to accept it.

## SEMULITH-P5-0038 (leaf P5-BOARD.17 slice c4) — the network chip can sleep, and wakes for the right frame

A program can now put the network chip to sleep. It then answers almost nothing, until it is woken by a write, by a frame the program described beforehand, by a "magic packet", or by a signal on the cable. This was the last function the model lacked, so no program is stopped for asking any more. One detail is missing from the manual, and the board says which choice it made.

## SEMULITH-XTASK-0117 (leaf XTASK.31) — A commit's quick checks run side by side

Before each commit 31 quick commands run. Most of them only read the project, yet they waited for each other. Now they run several at a time, and the report says the same, in the same order: 383 and 480 s before, 213 and 317 s after.

## SEMULITH-P5-0037 (leaf P5-BOARD.17 slice c3) — the network chip can ask the other side to wait

When its memory fills up, the chip now sends the standard "please pause" frame, and a "go on" frame when there is room again. It also obeys such a frame when one arrives. In the older half-duplex mode it keeps new frames out instead. The model used to refuse all three.

## SEMULITH-P5-0036 (leaf P5-BOARD.17 slice c2) — a program can switch the network port off and on

A driver switches off the part of the chip that drives the cable when an interface goes down. The model used to refuse that. Now the link goes down, packets wait, and a chip reset tried meanwhile reports a time-out, as the manual says. Switched on again, the link is back. The chip's built-in collision test works too.

## SEMULITH-XTASK-0116 (leaf XTASK.30) — The slowest check no longer reads the practice copies

One check ran three times for each commit and took five minutes each time. It searched the whole folder eleven times, build outputs and practice copies included, 2.8 million files, and then threw away what it had found there. Now it searches once and stays out of them: 0.6 seconds, with the same result.

## SEMULITH-P5-0035 (leaf P5-BOARD.17 slice c1) — the network chip can send a frame to itself

A driver often starts with a self-test: it asks the network chip to return what it sends, and compares. The model used to refuse that. It now does it both ways the chip offers, and nothing reaches the wire meanwhile. A fourth small program runs such a test on the board, and passes.

## SEMULITH-P5-0034 (leaf P5-BOARD.17 slice b) — 94 promises of the network chip are tested, both ways

The network chip's contract makes 55 promises. Our model keeps 47 of them in full, and both checks of each now run: the model passes, and a chip that breaks only that promise is refused. The other eight promises concern functions the model lacks, such as power saving and loopback. Each will be built, or put outside this board's scope by a recorded decision.

## SEMULITH-P5-0033 (leaf P5-BOARD.17 slice a) — every promise of the serial port is tested, both ways

The serial port's contract makes 19 promises, and each asks for two checks. All 38 now run. The first check of a pair examines our model and finds the promise kept. The second gives the same examination a port that breaks that one promise, and it must be refused; this shows the examination can tell the difference. The network chip's 110 checks are next.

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

