# P7-COMPUTER: deliver a useful headless computer

## Metadata

- Tree ID: `P7-COMPUTER`
- Status: `active` (opened `2026-12-25` by `.1`)
- Roadmap lane: `ROADMAP.md` §6 → **P7 — Deliver a useful headless computer**
- Gate: `SYSTEM`
- Depends on: `P6-LINUX` (gate `LINUX`)
- Unlocks: the later SMP system, jointly with `MC-MULTICORE`
- Created: `2026-09-13`
- Owner: repo-local workflow

## Goal

The first bounded full-computer release: persistent block storage, file workloads, networking,
reset and reboot, and system snapshots — each added as an **individually specified increment**
with reproducible guest workloads and device evidence.

## Non-Goals

- No graphics, keyboard/pointer input or desktop. Those form a subsequent product increment
  with an explicit device list and performance budget, kept visible rather than hidden inside
  this milestone (`ROADMAP.md` §P7).

## Acceptance Criteria — gate `SYSTEM`

The declared headless workload suite passes, storage persists correctly, and snapshot/restore
preserves the relevant CPU, device and event state.

## Task Tree

- ID: `P7-COMPUTER.1` — **declare the workload suite**
  Status: `done` (`2026-12-25`, `SEMULITH-P7-0001`; evidence target/p7/1)
  Goal: name the guest workloads the release will claim, before implementing the devices they need.
  Acceptance: the suite is the claim; anything outside it is explicitly unclaimed.
  Result: `systems/headless-suite-v0.sexp`, eleven workloads: three on the disk, three on files (one of them a database that survives a power failure, one a compiler), two on the network, a
  restart, and two on snapshots. Each says what the guest does, what has to come out, and who finds that result without the model: a program of the host, a document, bytes this project wrote,
  or a second run that takes another way. Six sentences name what is outside. `scripts/workload_suite.py --check` runs at every commit: each leaf that builds something has a workload, and
  none needs a device that a later leaf brings.

- ID: `P7-COMPUTER.2` — **persistent block storage**
  Status: `done` (`2026-12-25`; slices a to g)
  Goal: a block device with its own dossier, requirement links and evidence.
  Acceptance: persistence verified across a full stop/start cycle, not just within a run.
  Slices: a the interrupt controller; b the block device behind VIRTIO's memory-mapped transport; c the board that has both; d the command that runs a file on it with a disk; e its firmware probes; f its book; g the suite's three workloads on the disk.
  Slice a (`2026-12-25`, `SEMULITH-P7-0002`; evidence target/p7/a): **`riscv-plic-lab-v0`**, RISC-V's platform-level interrupt controller, dossier, book and model
  (`crates/semulith-board/src/plic.rs`). The specification 1.0.0 has 18 pages and was read whole: 30 rules, of which it leaves 13 open for a board. 22 expected steps were derived before the model
  existed. Rules that a simple model gets wrong: a claim does not look at the threshold; a completion for a source that is not enabled is ignored; a request, once made, is not taken back when its
  line goes off; a line that is still on at the completion asks again.
  Choice worth naming: whether a claim may return a source of priority 0 is not stated outright. The model says no, since such a source "never interrupts". Rejected: returning it, which would give
  a driver an interrupt that nothing had announced.
  Slice b (`2026-12-25`, `SEMULITH-P7-0003`; evidence target/p7/b): **`virtio-blk-lab-v0`**, a disk: VIRTIO 1.2's block device behind registers in memory, dossier, book and model
  (`crates/semulith-board/src/virtio_blk.rs`). The sections that it needs were read whole: 58 rules, of which the text leaves 21 open for a board. 23 expected steps were derived before the model
  existed, and it met all of them at its first run; three more, before the disk that can only be read was added, which `W-DISK-ERRORS` asks for. It is the first device here that reads and writes the machine's memory by itself.
  Choices worth naming: a write that no flush has followed is **lost** when the power goes, as the text allows, so that a program which forgets to flush fails here and not in the field. A
  request is carried out when the board lets the device work, not within the store that announces it: rejected, since a driver would then never see a disk that is busy. A driver that breaks
  the queue's rules gets a device that stops and asks for a reset, and nothing is guessed.
  Found on the way, and repaired before it could do harm (`P4-SYSTEM.26` c): the processor's contract said that nothing but the hart writes memory. A disk does, and a store-conditional
  must then fail if the disk wrote to the reserved bytes (RVI-A §12.1.2). The hart now hears of each write; slice c's board has to report what the disk writes.
  Slice c (`2026-12-25`, `SEMULITH-P7-0004`; evidence target/p7/c): **`computer-lab-v0`**, the third board: `virtboard-lab-v0` with the interrupt controller and the disk. Definition with 20 decisions,
  composition verdict (ten assumptions claimed, 57 open points answered), and `crates/semulith-board/src/computer.rs`, which holds a second board and adds to it, so the two cannot drift apart.
  The disk works between two steps of the hart, one request each 1,000 ticks, and every byte it writes is reported to the hart. Its addresses and interrupt numbers are those of QEMU's machine.
  Choices worth naming: one place for a disk, not QEMU's eight, since a place without a device is a device too, and has no dossier; the disk works at fixed ticks and never at once, so that a
  driver meets a request that is still open; the power goes when a run ends without a request for a reset, and takes with it what was not flushed.
  The generators learned a board with an interrupt controller: which device it is, its shape, and which source each device drives. A source without a controller, a controller nobody listens
  to and two devices on one source are refused by name.
  Slice d (`2026-12-25`, `SEMULITH-P7-0005`; evidence target/p7/d): **`semulith board run --board computer-lab-v0 --disk FILE`**. The file is the disk. It is written once, when the command ends, beside
  itself and then under its own name, so a run that is cut off cannot leave half a disk; and never over a file that somebody else has changed. What a program did not flush is lost, and said.
  A board with interrupts from devices needed a better answer to "has the program ended": one that sleeps goes on while the disk has a request, something is due on the serial line, or a script or a
  person may still type. Rejected: writing the file at every flush, as a virtual machine does. A run that is interrupted would then have changed its own input, and could not be repeated.
  Slice e (`2026-12-25`, `SEMULITH-P7-0006`; evidence target/p7/e): **firmware probes for the third board, and a judge for devices that act by themselves**. `disk` drives the disk as a first driver would:
  one read, one write with a flush, and one write without, which the power takes. `interrupts` follows a request of the serial port to machine mode and to the signal for supervisor mode. `bounds`
  asks for what must be refused. The second board's five run here too. A probe now lists what a device writes to RAM, what its interrupt line does, and the disk before and after. Each device runs alone
  as before; the interrupt controller hears the lines that the probe lists and not the ones that another device drives, so a fault in one is never the other's. Rejected: letting the lone devices drive
  each other. One fault would then show in two of them, and the first in the order of their names would be blamed.
  Slice f (`2026-12-25`, `SEMULITH-P7-0007`; evidence target/p7/f): **the third board has a book and is a registered unit**: `docs/models/computer-lab-v0/`, 24 answers in `materials/category-needs.sexp`, and
  its generated tables under MATERIALS-BILL. The page for drivers says what this board asks of them that QEMU's machine does not show at once: flush what must last, sleep and do not count
  instructions, tell the disk and then the controller. The chapter on what a unit demands had one demand that no board had met, a device that writes memory; it now says what that cost.
  Slice g (`2026-12-25`, `SEMULITH-P7-0008`; evidence target/p7/h): **Linux starts from the disk, and the three workloads of the suite pass** (`W-DISK-ROOT`, `W-DISK-KEEPS`, `W-DISK-ERRORS`).
  `systems/alpine-on-computer/` is Alpine's own kernel and root archive on the third board. The machine is switched on three times with one disk. The first time it checks every file and leaves some of its
  own; the second time it finds them, fills the disk and makes room again; the third time it finds them on a disk that nothing can write. Afterwards the host checks the disk without the model.
  `scripts/linux_disk.py` makes that disk: an ext4 file system from the archive, the same bytes at each build, by e2fsprogs built from its pinned source. It also reads what a run left there.
  The three runs took 6,089,278,268, 6,272,075,481 and 5,309,166,965 steps.
  Choices worth naming: the archive in memory holds a shell and four kinds of driver and nothing else, so whatever the system shows has come from the disk. What the files must hold was computed on the
  host from this project's own rule, before any run. The disk is marked clean by the guest: a disk that needs a repair after an orderly power-off would be a fault.
  Rejected: the whole distribution in memory with the disk mounted beside it, as the first trial had it. The largest driver, `ext4`, then found no room in 128 MiB; and it would not have been the root.

- ID: `P7-COMPUTER.3` — **file workloads**
  Status: `done` (`2026-12-25`; slices a and b)
  Goal: guest file workloads with reproducible expected results.
  Acceptance: results are independently derived, not read back from the model.
  Slices: a the work on files, and the compiler; b the database, and the power that fails in the middle of its work.
  Slice a (`2026-12-25`, `SEMULITH-P7-0009`; evidence target/p7/i): **Linux works on 1,020 files and compiles a C program** (`W-FILES`, `W-PROGRAM`), in `systems/alpine-work-on-computer/`. The kernel, the firmware and
  the first stage are byte for byte those of `alpine-on-computer`; the disk also holds three packages of the distribution, as their publisher serves them: `tcc`, its library, and the C library's headers.
  **The same work is done twice.** `files` is one POSIX script. The machine runs it with the distribution's tools, this host with its own, which other people wrote. `program.c` is built there by `tcc` and here
  by the host's compiler. `scripts/linux_work.py` prints what this host finds, the document pins the hash of that text, and the console must hold the same lines, to the last one. So the expected
  result was fixed before the first run. The archive that the machine packs is read from its disk by this host, and each file in it is held to the rule that made the tree.
  The run took 14,037,935,134 steps.
  Choices worth naming: the text of the 1,020 files follows a rule, so no archive is kept in the repository. The program ends with status 7, so that a compiler whose program never ran cannot pass.
  Its first version wrote past the end of an array; the host's sanitizer said so before any run on the machine.
  The first archive had 3,000 longer files, and the run would have taken most of a day. The suite asks for some thousand files, and 1,020 short ones keep that; nothing that is done with them was left out.
  Rejected: comparing the packed archives themselves. Two good implementations of `tar` write other bytes for the same files.
  Slice b (`2026-12-25`, `SEMULITH-P7-0010`; evidence target/p7/j): **a database loses nothing that it confirmed when the power fails** (`W-DATABASE`). `systems/alpine-work-on-computer/` is switched on three times. The first time it does slice a's
  work. The second time SQLite fills a table with 12,000 rows in 120 transactions, and the power fails after 5,200,000,000 steps, in the middle of its work; it had confirmed 117. The third time the database opens, finds
  nothing wrong with itself, holds 117 transactions (and nothing of the one that was cut), and does the rest. This host's own SQLite then reads the file from the disk and compares every row with the rule.
  **What each start must print is arithmetic.** The rows follow a rule, so `scripts/linux_work.py` computes the counts and sums for any number of confirmed transactions, without a database.
  **SQLite is asked for more than its usual care.** With `synchronous = FULL` a transaction that was confirmed may be gone after a power failure that comes at once, for the removal of its journal is not yet on the disk; SQLite's
  documentation says so. The script asks for `EXTRA`. A power failure here is the end of the steps, and the disk keeps only what Linux had told it to keep.
  28 faults were planted in the judge of the database. At first 9 survived and one no longer fitted; it took 9 more tests to catch them all. One of the nine changed nothing that can happen, and another fault took its place.
  Rejected: to cut the power at many places in one slice. Each costs a whole run; `P7-COMPUTER.6` can start many from one saved state.

- ID: `P7-COMPUTER.4` — **networking**
  Status: `done` (`2026-12-28`; slices a to f)
  Goal: a network device increment with device evidence and a reproducible guest workload.
  Acceptance: external interaction is replayable — recorded event streams, not live timing (`ENV-03`).
  Slices: a the part that every VIRTIO device has, taken out of the disk; b the network card, its dossier and model; c the card on the third board; d the command that
  reaches the wire, and another program as the other machine; e the card's firmware probe; f Linux on the network, in both directions.
  Slice a (`2026-12-25`, `SEMULITH-P7-0011`; evidence target/p7/k): **the disk's registers, queues and handshake are a part of their own**, `crates/semulith-board/src/virtio.rs`. A network card has the
  same registers and another number of queues, so the part is written for `N` of them. What a request means stays with the device. Nothing that a program can see has changed.
  **What the move showed:** the disk's tests wrote and read its registers by the names that the model itself uses. Give a name another number, and both sides moved together: no test noticed. So a second driver
  was written that knows the numbers of the specification and nothing else. It starts the disk and reads a sector. A value other than 0 and 1 for `QueueReady` had no test either, and has one now.
  All 106 planted faults are caught, wrong numbers behind right names among them.
  Rejected: a second copy of the registers for the card. A repair in one would have been forgotten in the other.
  Slice b (`2026-12-25`, `SEMULITH-P7-0012`; evidence target/p7/l): **the network card is a unit**, `virtio-net-lab-v0`: the network device of VIRTIO 1.2 behind registers in memory, for which Linux has
  a driver. It has a dossier (59 rules, of which 25 are open points that a board must answer), 17 expected steps written before the model, a model, and a book.
  A packet is an Ethernet frame. The driver offers one with one store, and keeps empty buffers for what arrives. The card completes no check sums and cuts no segments: it offers its address and nothing else,
  so a driver does all of that itself, and what goes on the wire is what the driver wrote.
  All 60 planted faults are caught.
  Rejected: the chip of the first board (`lan9118-lab-v0`). It takes each byte of a packet through one register, and the machine whose addresses this board has uses VIRTIO.
  Slice c (`2026-12-25`, `SEMULITH-P7-0013`; evidence target/p7/m): **the third board has the network card**, `net0`, at `0x1000_2000` as source 2, where QEMU's machine has its second place for such
  a device. The board answers the card's 25 open points in four new decisions; the verdict binds 82 points now. The decision about a disk that writes memory by itself covers both devices, and has another name.
  **The other end of the network is outside the board** (`D-COMP-NET-WIRE`, for `ENV-03`). What arrives is an input of the run: packets, each with its tick. A packet needs at least 1,000 ticks from one end to the
  other. Therefore whoever plays the other machine has to be asked only once in that time, and no answer can come too late. Two runs with the same packets are the same, tick for tick.
  The card looks at the driver's packets each 1,000 ticks and sends one each time: 15 megabytes a second at most. One that arrives and finds no buffer is lost, as on a real network.
  All 60 planted faults are caught. Linux is told of the card: its description of the machine has one more line, so the image has another hash.
  Rejected: a wire without delay. The other machine would have to be asked after each instruction, or a run would depend on how fast this computer is. And a wire to this computer's own network: no run could be
  repeated.
  Slice d (`2026-12-25`, `SEMULITH-P7-0014`; evidence target/p7/n): **another program is the other machine.** `semulith board run --other-machine COMMAND` starts it, and the two talk in lines of text: which packet
  left the machine at which tick, and which is to arrive when. The program can be written in any language, in eight lines for one that sends everything back. Its exit status counts, so it can say
  that it did not receive what it should have.
  `--network-record FILE` writes down what passed, and `--network-replay FILE` gives the same run again without the program, and ends it if the machine sends anything else than it did then (`ENV-03`).
  Neither side sees the other's clock: a slow program gives the same run as a fast one, to the last message of the command.
  **What the planted faults showed:** 40 of 40 are caught now, but seven were not at first. The tests lacked a packet that leaves in the last moments of a run, an answer that is due to a card which was reset meanwhile, and
  another machine that asks to be woken and then changes its mind.
  Rejected: the other machine inside the model, written in Rust. It would come from the same hands as the card. An outside program can be anybody's.
  Slice e (`2026-12-25`, `SEMULITH-P7-0015`; evidence target/p7/o): **the card has a firmware probe**, `network.s`, a small driver: it loses a packet for which it has no buffer, receives the next one, sends one and
  receives the answer into a buffer of two parts. Its list has 54 accesses with their steps, nine writes of the card to RAM, six changes of its interrupt line and four packets. All of it was derived from the specification and the
  program's text, and the first run agreed with it. The probe of the bounds asks the card too, and the board runs nine probes now.
  A list may name packets now (`passage` in `schema/probe.sexp`): what arrives and when, and what must leave, to the byte and the tick. The judge has a card of its own beside the board, with a wire of its own, so it can say whose
  fault a wrong packet is.
  19 faults were planted, twelve in the card and the board, and each of these went to the part that had it; seven in the judge.
  Slice f (`2026-12-28`, `SEMULITH-P7-0016`; evidence target/p7/q): **Linux is on a network** (`W-NET-FETCH`, `W-NET-SERVE`), in `systems/alpine-net-on-computer/`. It takes an address, fetches a file of 2.7 megabytes and
  stores it on the disk. Then it serves three files at once from the disk, and refuses a fourth that does not exist. The run took 6,517,354,687 steps.
  **The other machine is `scripts/linux_network.py`**, written from the protocols' own documents (ARP, IPv4, ICMP, UDP, DHCP, TCP, HTTP) and from nothing in the model. It checks each packet that Linux sends, 921 in this run: lengths, sums,
  addresses, the window, and that a byte said twice is the same byte. Three packets are lost on purpose, one in the middle of a file in each direction and one at the very end of a file, where only a timer can notice it.
  `tcpdump`, a third program, reads the recording and finds nothing wrong in its 3,605 packets. The recording alone gives the same run again, to the byte (`ENV-03`).
  48 faults were planted in the other machine and in what starts it, and each is caught by a control that names it. Nine were not at first; and nine others only seemed to be, because the copy that they ran in lacked a folder.
  Rejected: this computer's own network. A run would depend on it, and nobody could repeat one. And a recording kept in the repository: the same command makes it again, and its hash goes into the record of a run.

- ID: `P7-COMPUTER.5` — **reset and reboot at system scope**
  Status: `done` (`2026-12-30`; slice a)
  Goal: full-system reset and reboot with devices returning to their specified reset state.
  Acceptance: retained state that must survive reset is identified, not discovered.
  Slices: a, a Linux that restarts the machine twice while its disk and its network are busy, against three starts from power-on (`W-RESTART`).
  Slice a (`2026-12-30`, `SEMULITH-P7-0017`; evidence target/p7/s): **after a restart nothing is left but the disk.** `systems/alpine-restart-on-computer/` restarts itself twice, each time in the middle of writing one file and fetching
  another. The third time it finds both files that were confirmed before a restart, fetches its file whole, and serves files. 18,031,242,736 steps; the restarts come after 5,538,989,522 and 11,276,438,624.
  **Three starts from power-on are the comparison.** Each gets a copy of the disk as the start before left it. One after another they print what the run with restarts printed, to the byte, exchange the same packets at the same ticks, and leave the
  same disk. So whatever a device kept over a restart by mistake would show, whether or not somebody thought of it. What has to survive is named, and it is one thing: the bytes on the disk, flushed or not, since the power stayed on.
  That is what the goal asks for, that the retained state is identified and not discovered: the decision about resets in the board's definition (`D-COMP-RESET`) says it, and the comparison allows nothing else.
  **The first two scripts proved less than they said, and both runs passed.** The first learned the size of a file by sending all of it through a pipe, and wrote others the same way, which costs billions of steps; so the download was long over when it
  restarted. The second waited until the file had 500,000 bytes, and at the second restart the half file of the life before had them already: it restarted before anything was fetched. Each time the console said that the network was busy, and the
  recorded packets said that it was not. The script removes now what the life before left, and asks whether the program that fetches is still there. The records of this slice are written only if the packets agree: the last one came
  6,355,815 steps before the first restart and 7,372,117 before the second, and 1,724,283 and 2,290,754 bytes had arrived, of 2.7 million.
  12 faults were planted in the comparison, and each is caught.

- ID: `P7-COMPUTER.6` — **system snapshots**
  Status: `active` (`2026-12-28`)
  Goal: snapshot and restore preserving relevant CPU, device and event state.
  Acceptance: a mid-execution snapshot captures **all future-relevant pending state** and validates compatibility; a seed without the generator version and event stream is insufficient (`docs/ARCHITECTURE.md` §7).
  Slices: a, the whole state of the second and the third board goes into bytes and comes back; b, `semulith board run` stops a run, saves it and goes on in another process, and refuses what does not fit
  (`W-SNAPSHOT-REFUSED`); c, a Linux run in more than a hundred processes against the one that nobody stopped (`W-SNAPSHOT`).
  Slice a (`2026-12-28`, `SEMULITH-P7-0018`; evidence target/p7/t): **the whole state of a board and its processor can be taken out and put back** (`crates/semulith-board/src/carry.rs`). Each part has one function
  for both ways, so nothing is saved in one order and put back in another. The macro `carried!` makes that function from the list of all the fields of a part. A field that is not in the list does not compile, so one that somebody
  adds later cannot be forgotten.
  **The proof goes through every step.** Each firmware probe of both boards runs once as it is, and once with a stop after each of its steps. After a stop everything goes into bytes, and from there into another board that was in
  use and another processor; the run goes on there. The end, the state at the end, the console, the disk and every packet are the same.
  What no probe reaches has tests of its own: translation, floating point, a reservation and the wait of the processor, and a break on the serial line. A state that is cut short, goes on too long or has a value that the part cannot
  hold is refused.
  38 faults were planted. 35 were caught at once. The other three, a value that is there no longer and two about a break, needed tests that did not exist; they are there now.
  Rejected: a format that outlives the code. It would need a rule for each old form of each part, and a snapshot can be made again by its run. Slice b's file names the build that wrote it instead. And copying the memory of this
  process: it holds addresses of this computer.
  Slice b (`2026-12-28`, `SEMULITH-P7-0019`; evidence target/p7/u): **`semulith board run` can stop a run and go on with it in another process.** `--snapshot-after N --snapshot FILE` stops after N steps and writes the file;
  `--resume FILE` goes on. Beside the board the file holds what a run knows outside it: how far it has come, the last traps, what is still to be typed, and what is left of a recording. The command looks at the console and at the wire at
  fixed steps of the run and never by a clock, so a stop between two looks changes nothing.
  **What does not fit is refused before anything runs** (`W-SNAPSHOT-REFUSED`): a file that is cut short, too long or has one bit changed (a SHA-256 stands before the contents), another build of the command, another board, another
  program, and another disk than the one with which the run began. Each refusal has its own words.
  At a stop the command says what was under way: a request to the disk, a packet, a timer. The workload asks for a stop with all three at once, and slice c has to show one.
  Choices worth naming: a snapshot belongs to the very executable that wrote it. That is strict, and it can never read a state wrongly. The file that is the disk stays as it was at a stop, and only the process that ends the
  run writes it. Another machine that is a program has a state that nobody here can save, so its recording is played instead. Another script may follow one that is done, so a system need start only once for many experiments.
  44 faults were planted, and all are caught. Two of them were not at first, a stop that lies beyond the budget and a packet that is reported long before it leaves; the tests have a case for each now.

- ID: `P7-COMPUTER.7` — **the `SYSTEM` gate report**
  Status: `active` (`2026-12-28`)
  Goal: generate from pinned inputs.
  Acceptance: the report names the declared suite as the boundary of the claim.
  Slices: a, the third board has a gate report of its own; b, what two readers found on that board is repaired; c, the report of the gate `SYSTEM`, whose boundary is the declared suite; d, the recorded runs of its systems, and
  the two decisions, after the processor's version 3.
  Slice a (`2026-12-28`, `SEMULITH-P7-0021`; evidence target/p7/w): **the third board says itself what is open.** `profiles/computer-lab-v0/board-gate.sexp` declares its evidence, its limits and what stands open, and
  `gate_report.py computer-lab-v0 --gate BOARD` measures the rest. Its devices, its composition and its firmware are green. Two axes are open, and each names its owner: the processor's version 3 waits for its decision
  (`P4-SYSTEM.26`), and the board for its own (this leaf).
  **The first draft of the report was wrong, and said that no probe reaches the timer and the test device.** They are reached: this board's judge runs the second board's five probes too, and the script could not see it. The
  manifest names such a board now (`probes-of`), and the script believes it only after a look: the judge has to say so in its own text, and a device counts only if both boards have the same unit in the same region.
  15 faults were planted in this. Six got past the first self-test, which had no case for a judge that is there and does not say so, nor for a device that no probe uses; each has one now.
  Slice b (`2026-12-28`, `SEMULITH-P7-0022`; evidence target/p7/y, target/p7/w/review): **two readers who did not write the third board compared it with its sources, and what they found is repaired.** Each had a copy of the tree, the
  specifications, and a brief that asked for contradictions. They found nothing wrong in the interrupt controller, the map, the wiring and the saved runs. In the disk and the card they found six faults of behaviour, though every check passed:
  - **A device that had stopped counted as busy for ever.** The command then said that the program was still running, not that it had ended, and a snapshot listed a request to the disk that nobody would carry out. Both readers found it.
  - **A part of a chain that is not in memory was noticed only when it was used**, and the board's decision says that it breaks the queue. The device looks at every part first now. A write whose status byte has no place changes nothing on the disk.
  - A chain of more than 2^32 bytes was accepted (§2.7.5.2). It breaks the queue now.
  - A driver that accepted a feature above number 63 could not take it back before the agreement. It can now.
  - The card alone took anything that arrives as a packet, and left the limit of 14 to 1514 bytes to the wire. It has the limit itself now.
  - The disk went on counting forbidden accesses over a restart, where every other device begins at 0. It begins at 0 now, and keeps what is written on it.
  Six records were wrong or behind, and are corrected: a store to `Status` that leaves a flag out does set the others; the configuration space answers bytes and half-words; `QueueReset` and `FAILED` had no word about them; the disk's time is the
  board's and no store to `mtime` moves it; and two pages said that nothing shows Linux on this board. One doubt was unfounded: the numbers of the interrupts do stand in the held description of QEMU's machine.
  **Why the checks passed:** each was written by the author of the code, from the same reading of the text. Each fault has a test now that fails when its repair alone is undone; those are among the 24 faults that were planted, and all are caught.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `P7-COMPUTER.6` | `active` | slice c: a Linux run in more than a hundred processes (`W-SNAPSHOT`) |
| 2 | `P7-COMPUTER.7` | `active` | slice c: the report of the gate `SYSTEM` |

## Decisions

- `2026-09-13`: graphics and a desktop are a **separate** increment. The long-term personal
  computer ambition is preserved without hiding its work inside this gate.

- `2026-12-25` (`.1`): **the suite is written before the devices**, and it is the claim. A workload may be added or changed only by a slice that says why; one that turns out too hard is not
  quietly dropped, it stays and the gate stays open.
- `2026-12-25` (`.1`): **the disk goes on a new board**, not on a new version of `virtboard-lab-v0`. That board waits for its decision (`P5-BOARD.20`), and its evidence is about the machine as it is.
  The new one keeps its map and adds an interrupt controller and a block device.
- `2026-12-25` (`.1`): the devices are built while the gate `LINUX` is still open. Nothing of this tree is claimed before that gate has passed.

## Open Questions

- Which snapshot boundaries are genuinely implementable at this stage. Answered by what
  `P4-SYSTEM` and `P5-BOARD` actually implemented, not by what would be convenient.

## Blockers

- `P6-LINUX` gate `LINUX`: it blocks the claim, not the work.

## Acceptance Checklist (filled per leaf at execution time)

`P7-COMPUTER.5` slice a (`2026-12-30`, `SEMULITH-P7-0017`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'W-RESTART' -- systems/alpine-net-on-computer` found no line: a restart was tested with small programs, never with a disk and a network that were busy.
- [x] **FIX** — `systems/alpine-restart-on-computer/`; `cold same` in `schema/system.sexp`; `one_by_one` in `scripts/linux_system.py`, which makes each start again from power-on.
- [x] **ADDRESSED (verified)** — `python3 scripts/linux_system.py --run alpine-restart-on-computer` → `LINUX-SYSTEM alpine-restart-on-computer: ok`, `rc=0` (`target/p7/s/ran/run.log`). 12 of 12 planted defects caught (`target/p7/s/mutations.log`).
- [x] **NO REGRESSION** — the four older systems have no such comparison, and their documents are unchanged; the quick checks: `rc=0` for each (`target/p7/s/pre.log`).
- [x] **LOCKSTEP** — the toolbox, the P7 chapter, live documents. No recorded run yet: that needs a landed commit (`linux_system.py --record`).

`P7-COMPUTER.7` slice b (`2026-12-28`, `SEMULITH-P7-0022`):

- [x] **ROOT CAUSE (the issue)** — two readers' findings with a verdict on each (`target/p7/w/review/findings.md`); each old behaviour, put back alone, fails a test (`target/p7/y/mutations.log`: `CAUGHT`), and `git grep -c 'accepted_more' -- crates` found it in the code; the cause of each is in the leaf.
- [x] **FIX** — `crates/semulith-board/src/virtio.rs`, `virtio/chain.rs`, `virtio_blk.rs`, `virtio_net.rs`, `computer.rs`; both dossiers, `board.sexp`, the board's `DOSSIER.md` and its list of gaps.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 225 passed; 0 failed`; 24 of 24 planted defects caught (`target/p7/y/mutations.log`).
- [x] **NO REGRESSION** — the commands' tests pass unchanged; Linux starts from the disk and prints the same console to the byte (`target/p7/y/linux.log`); the quick checks: `rc=0` for each (`target/p7/y/pre.log`).
- [x] **LOCKSTEP** — both dossiers and their catalogues, the board's definition and book, the P7 chapter, live documents.

`P7-COMPUTER.7` slice a (`2026-12-28`, `SEMULITH-P7-0021`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'computer-lab-v0' -- scripts/regenerate_pages.py` found no line: the third board had no gate report, and its book said so.
- [x] **FIX** — `profiles/computer-lab-v0/board-gate.sexp`; `probes-of` in `schema/board-gate.sexp`; `regions`, `records`, `same`, `takes` and `taken` in `scripts/board_gate.py`; the report is one of the generated pages.
- [x] **ADDRESSED (verified)** — `python3 scripts/board_gate.py --self-test`: `rc=0`, 41 pass and 0 fail, where there were 28; 15 of 15 planted defects caught (`target/p7/w/mutations.log`).
- [x] **NO REGRESSION** — the reports of the two older boards are the same to the byte; the quick checks: `rc=0` for each (`target/p7/w/pre.log`).
- [x] **LOCKSTEP** — the board's list of gaps, the toolbox, the P7 chapter, live documents.

`P7-COMPUTER.6` slice b (`2026-12-28`, `SEMULITH-P7-0019`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'snapshot-after' -- crates/semulith-cli/src` found no line: the command had a snapshot of the processor alone (`semulith snapshot`), and none of a board.
- [x] **FIX** — `crates/semulith-cli/src/board/snapshot.rs`; three options and the loop of a run in `board.rs`; the state of the script, of the recording and of the count of shares.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 52 passed; 0 failed`, seven of them new: runs with packets on the wire, with requests at the disk, over a reset, with a script and with both timers, each whole and in pieces. 44 of 44 planted defects caught (`target/p7/u/mutations.log`).
- [x] **NO REGRESSION** — the other tests of the command pass unchanged, though the loop of a run was rewritten: the first board is made before the terminal is prepared now; the quick checks: `rc=0` for each (`target/p7/u/pre.log`).
- [x] **LOCKSTEP** — the page of both boards about running a program, their lists of gaps, `docs/ARCHITECTURE.md` §7, the toolbox, the P7 chapter, live documents.

`P7-COMPUTER.6` slice a (`2026-12-28`, `SEMULITH-P7-0018`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'fn carry' -- crates/semulith-board/src` found no line: a board could only be made new, so a run could not go on anywhere but in the process that began it.
- [x] **FIX** — `crates/semulith-board/src/carry.rs`, and a line with all its fields beside each part of the two boards.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 221 passed; 0 failed`, nine of them new. 38 of 38 planted defects caught, three of them after a test was added (`target/p7/t/mutations.log`).
- [x] **NO REGRESSION** — no part changed what it does: the nine probes of the third board and the five of the second pass as before; the quick checks: `rc=0` for each (`target/p7/t/pre.log`).
- [x] **LOCKSTEP** — the P7 chapter, live documents. The command and the books follow with slice b, when somebody can use it.

`P7-COMPUTER.4` slice f (`2026-12-28`, `SEMULITH-P7-0016`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'W-NET-FETCH' -- systems/alpine-on-computer` found no line: Linux had the card in its description and no driver for it on the disk, and nobody was at the other end.
- [x] **FIX** — `scripts/linux_network.py`; `network` in `schema/system.sexp`; the other machine, its recording and the replay in `scripts/linux_system.py`; `systems/alpine-net-on-computer/`.
- [x] **ADDRESSED (verified)** — `python3 scripts/linux_system.py --run alpine-net-on-computer` → `LINUX-SYSTEM alpine-net-on-computer: ok`, `rc=0` (`target/p7/q/ran/run.log`). The replay gives the same console and the same disk (`ran/replay.txt`). 48 of 48 planted defects caught (`target/p7/q/mutations.run`).
- [x] **NO REGRESSION** — `linux_network --self-test: 38 pass / 0 fail`; `python3 scripts/linux_system.py --self-test` → `103 pass / 0 fail`; the three older systems build to the bytes that their documents name; the quick checks: `rc=0` for each (`target/p7/q/pre.log`).
- [x] **LOCKSTEP** — the board's list of gaps and its page about running a program, the toolbox, the P7 chapter, live documents. No recorded run yet: that needs a landed commit (`linux_system.py --record`).

`P7-COMPUTER.4` slice e (`2026-12-25`, `SEMULITH-P7-0015`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'net0' -- profiles/computer-lab-v0/probes` found no line: only tests in Rust used the card, and they drive it by its registers without a processor.
- [x] **FIX** — `profiles/computer-lab-v0/probes/network.s` with its list, a longer `bounds.s`; `passage` in the schema and in `scripts/gen_probes.py`; the card's part of the judge in `probe.rs` and `probe/computer_lab_v0.rs`.
- [x] **ADDRESSED (verified)** — `semulith board probe --board computer-lab-v0`: nine probes pass. `cargo test -p semulith-board`: `test result: ok. 212 passed; 0 failed`. 19 of 19 planted defects caught (`target/p7/o/mutations.log`).
- [x] **NO REGRESSION** — `gen_probes --self-test: 46 pass / 0 fail` (six new); the other eight probes pass on their boards; the quick checks: `rc=0` for each (`target/p7/o/pre.log`).
- [x] **LOCKSTEP** — the board's page about its probes, its method, its list of gaps and its dossier; the P7 chapter, live documents.

`P7-COMPUTER.4` slice d (`2026-12-25`, `SEMULITH-P7-0014`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'take_sent' -- crates/semulith-cli/src` found no line: the board had a wire, and only a test in Rust could reach its other end.
- [x] **FIX** — `crates/semulith-cli/src/board/network.rs`; three options of `semulith board run`; `board.rs` looks at the wire each 1,000 steps.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 44 passed; 0 failed`, with a shell script as the other machine. 40 of 40 planted defects caught (`target/p7/n/mutations.log`).
- [x] **NO REGRESSION** — the command's older tests pass unchanged; a board without that network refuses the options by name; the quick checks: `rc=0` for each (`target/p7/n/pre.log`).
- [x] **LOCKSTEP** — the board's page about running a program, with the lines that the two exchange; its dossier and its list of gaps; the P7 chapter, live documents.

`P7-COMPUTER.4` slice c (`2026-12-25`, `SEMULITH-P7-0013`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'virtio-net' -- profiles/computer-lab-v0/board.sexp` found no line: the card had a model, and no machine that a program could use had it.
- [x] **FIX** — `net0` in `profiles/computer-lab-v0/board.sexp` with four decisions; `crates/semulith-board/src/computer.rs` and `computer/wire.rs`; a region in `systems/alpine-on-computer/board.dts`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 212 passed; 0 failed`. `scripts/board_verdict.py profiles/computer-lab-v0`: 82 dispositions bind. 60 of 60 planted defects caught (`target/p7/m/mutations.log`).
- [x] **NO REGRESSION** — the disk, the serial port and the second board's programs behave as before, tick for tick; both Linux systems build to the bytes that their documents name; the quick checks: `rc=0` for each (`target/p7/m/pre.log`).
- [x] **LOCKSTEP** — the board's dossier, verdict and book, the card's dossier and book, the list of models, category needs, the P7 chapter, live documents.

`P7-COMPUTER.4` slice b (`2026-12-25`, `SEMULITH-P7-0012`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'virtio-net' -- materials/units.sexp` found no line: the only network part here was the chip of the first board, which a machine with a disk does not have.
- [x] **FIX** — `profiles/virtio-net-lab-v0/`, `crates/semulith-board/src/virtio_net.rs` with its checks and tests, `docs/models/virtio-net-lab-v0/`, and its rows in the catalogue, the units, the category needs and the fact owners.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib virtio`: `test result: ok. 30 passed; 0 failed`, among them two checks for each of the 59 rules and the 17 expected steps. 60 of 60 planted defects caught (`target/p7/l/mutations.log`).
- [x] **NO REGRESSION** — the disk's checks pass on the shared part; `FACT-OWNERSHIP`, `MATERIALS-BILL`, `SCOPE-COVERAGE` and `UNIT-BOOKS` judge fourteen units; the quick checks: `rc=0` for each (`target/p7/l/pre.log`).
- [x] **LOCKSTEP** — the list of models, the subsystem map, fact owners, the P7 chapter, live documents. The count of units in the live status is 14.

`P7-COMPUTER.4` slice a (`2026-12-25`, `SEMULITH-P7-0011`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'QUEUE_READY' -- crates/semulith-board/src/virtio_blk.rs` found the register file inside the disk's model, so a network card would have needed a copy of it; and its tests knew each register by the model's own name.
- [x] **FIX** — `virtio.rs` and `virtio/chain.rs` out of `virtio_blk.rs`; `a_driver_in_plain_numbers_is_served` and `a_queue_is_ready_or_it_is_not` in `virtio_blk/tests.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib virtio`: `test result: ok. 17 passed; 0 failed`. 106 of 106 planted defects caught (`target/p7/k/mutations.log`).
- [x] **NO REGRESSION** — the disk's 121 checks and its expected steps are unchanged and pass; the board's tests and its firmware probes pass; the quick checks: `rc=0` for each (`target/p7/k/pre.log`).
- [x] **LOCKSTEP** — the P7 chapter, live documents. No contract, no dossier and no book changed.

`P7-COMPUTER.3` slice b (`2026-12-25`, `SEMULITH-P7-0010`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'W-DATABASE' -- systems/alpine-work-on-computer/system.sexp` found no line: nothing had shown that a program's promise about its data outlives a power failure.
- [x] **FIX** — `systems/alpine-work-on-computer/database`; `power cut` and `kind database` in `schema/system.sexp`; the arithmetic and the judge in `scripts/linux_work.py`; runs that end with the power in `scripts/linux_system.py`.
- [x] **ADDRESSED (verified)** — `python3 scripts/linux_system.py --run alpine-work-on-computer` → `LINUX-SYSTEM alpine-work-on-computer: ok`, `rc=0` (`target/p7/j/ran/run.log`). 28 of 28 planted defects caught (`target/p7/j/mutations.log`).
- [x] **NO REGRESSION** — the self-tests of the two scripts: `41 pass / 0 fail`, `91 pass / 0 fail`; the first start does slice a's work and prints what it printed there; the quick checks: `rc=0` for each (`target/p7/j/pre.log`).
- [x] **LOCKSTEP** — the P7 chapter, live documents. No recorded run yet: that needs a landed commit (`linux_system.py --record`).

`P7-COMPUTER.3` slice a (`2026-12-25`, `SEMULITH-P7-0009`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'W-FILES' -- systems/alpine-on-computer` found no line: that system reads its own files and does no work on them.
- [x] **FIX** — `scripts/linux_work.py`, `systems/alpine-work-on-computer/`, packages on the disk in `scripts/linux_disk.py`, and `work` in `schema/system.sexp`.
- [x] **ADDRESSED (verified)** — `python3 scripts/linux_system.py --run alpine-work-on-computer` → `LINUX-SYSTEM: alpine-work-on-computer: ok`, `rc=0` (`target/p7/i/ran/run.log`); `python3 scripts/linux_work.py --expect systems/alpine-work-on-computer/files` prints the same 21 lines on this host.
- [x] **NO REGRESSION** — the self-tests of the three scripts: `17 pass / 0 fail`, `20 pass / 0 fail`, `82 pass / 0 fail`; the image and the disk of `alpine-on-computer` have the digests that they had; the quick checks: `rc=0` for each (`target/p7/i/pre.log`).
- [x] **LOCKSTEP** — the toolbox, the P7 chapter, live documents.

`P7-COMPUTER.2` slice g (`2026-12-25`, `SEMULITH-P7-0008`), and the leaf:

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'W-DISK-ROOT' -- systems/alpine-on-virtboard` found no line: the only Linux system here had its files in memory, so nothing it did outlived the power.
- [x] **FIX** — `systems/alpine-on-computer/`, `scripts/linux_disk.py`, several runs in a row in `scripts/linux_system.py`, and the words for both in `schema/system.sexp` and `schema/run.sexp`.
- [x] **ADDRESSED (verified)** — `python3 scripts/linux_system.py --run alpine-on-computer` made the three runs and refused them for one reason, the same each time: the document asked for 85 files, because the script had counted
  the list of the files among them. With the number corrected, the kept consoles and the kept disk were judged again → `LINUX-SYSTEM alpine-on-computer: ok`, `rc=0` (`target/p7/h/ran/run.log` has both). 84 of 84 files each time, the kept files' hash `f75928db996b59bf…` on a disk
  that was switched off in between, and `e2fsck` finds no fault on the host.
- [x] **NO REGRESSION** — `python3 scripts/linux_system.py --self-test` → `72 pass / 0 fail`; `python3 scripts/linux_disk.py --self-test` → `12 pass / 0 fail`; the first system's document reads and builds as before; the quick checks: `rc=0` for each (`target/p7/h/pre.log`).
- [x] **LOCKSTEP** — the board's dossier and book, the toolbox, the P7 chapter, live documents. No recorded run yet: that needs a landed commit (`linux_system.py --record`).

`P7-COMPUTER.2` slice f (`2026-12-25`, `SEMULITH-P7-0007`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'computer-lab-v0' -- materials/units.sexp` found no line: UNIT-BOOKS, MATERIALS-BILL and SCOPE-COVERAGE read the registry, so none of them judged the third board.
- [x] **FIX** — `docs/models/computer-lab-v0/`, nine pages; one row in `materials/units.sexp`, 24 in `materials/category-needs.sexp`, three in `doctrine/fact_ownership.tsv`.
- [x] **ADDRESSED (verified)** — `scripts/check_unit_books.sh`: `13 book(s)`; `scripts/check_materials_bill.sh` and `scripts/check_scope_coverage.sh`: `rc=0` each, with this board among their units (`target/p7/f/pre.log`).
- [x] **NO REGRESSION** — the quick checks side by side: `rc=0` for each (`target/p7/f/pre.log`). No code changed.
- [x] **LOCKSTEP** — `README.md`, the catalogue of books, the chapter on what a unit demands, the P7 chapter, the board's dossier, live documents.

`P7-COMPUTER.2` slice e (`2026-12-25`, `SEMULITH-P7-0006`):

- [x] **ROOT CAUSE (the issue)** — the judge knew devices that answer and two interrupt lines. `git grep -c 'Disk0' -- crates/semulith-board/src/probe.rs` found no line: a wrong byte from the disk, or a lost interrupt, had no owner.
- [x] **FIX** — `Level`, `Written`, `Sectors` in `crates/semulith-board/src/probe.rs`; `probe/computer_lab_v0.rs`; `schema/probe.sexp`; `scripts/gen_probes.py` (eleven new controls); three probes. The steps are counted from each program's text, and no model runs for that.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib probe::tests`: `test result: ok. 13 passed; 0 failed`, with one fault of each class at each of the third board's accesses. 33 of 33 planted defects caught (`mutations.log`):
  22 in the real sources, each given to the board, the device or the processor that had it, and 11 holes in the judge, each seen by its tests.
- [x] **NO REGRESSION** — the probes and planted faults of the two other boards are among them, with the same counts, 632 and 288. `gen_probes --self-test: 40 pass / 0 fail`.
- [x] **LOCKSTEP** — DOSSIER.md, the toolbox, the command's documentation, the P7 chapter, live documents. The page about the probes comes with the board's book (slice f).

`P7-COMPUTER.2` slice d (`2026-12-25`, `SEMULITH-P7-0005`):

- [x] **ROOT CAUSE (the issue)** — `semulith board run x.elf --board computer-lab-v0` answered `no board computer-lab-v0`: only a Rust program could use the third board, and no file could be its disk. `git grep -c computer-lab-v0 -- crates/semulith-cli` found no line.
- [x] **FIX** — `crates/semulith-cli/src/board.rs` runs a third board, `board/disk.rs` reads and keeps the file; `Computer::rests`, `Line::rests`, `VirtioBlk::contents` and `unflushed`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 38 passed; 0 failed`. A program changes a byte of the disk, and the next run finds it; without a
  flush it is lost, and said; a restart keeps it either way. 31 of 31 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — the tests of the two other boards are among the 38 of `test result: ok. 38 passed; 0 failed`, unchanged but for the sentence that lists the boards. A scratch file belongs to one test: two that used one name failed at random on a busy host, and such a name is refused now.
- [x] **LOCKSTEP** — DOSSIER.md, the toolbox, `scripts/run_on_board.py`, the command's own usage, the P7 chapter, live documents.

`P7-COMPUTER.2` slice c (`2026-12-25`, `SEMULITH-P7-0004`):

- [x] **ROOT CAUSE (the issue)** — `grep -rl 'virtio-blk-lab-v0' profiles/*/board.sexp` found no file: a disk and an interrupt controller had models, and no machine that a program could use had them.
- [x] **FIX** — `profiles/computer-lab-v0/` (definition, dossier, verdict); `computer.rs` with its tests; `Line::interrupt`; `gen_board.py`, `gen_platform.py` and three schemas.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 186 passed; 0 failed`. A program reads the disk and is woken through the controller; another is called for each character;
  a write of the disk ends a reservation; a reset keeps the disk, and a loss of power what was flushed; 203 of the laboratory's programs run unchanged. 37 of 37 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — the two boards' own tests are among them, and their generated files changed in the generator's digest alone; `BOARD-GEN --self-test: 35 pass / 0 fail`,
  `PLATFORM-GEN --self-test: 29 pass / 0 fail` (nine new arms).
- [x] **LOCKSTEP** — DOSSIER.md, COMPOSITION-VERDICT.md, the two devices' dossiers and books, the P7 chapter, the claim scope, the subsystem map, fact owners, live documents.

`P7-COMPUTER.2` slice b (`2026-12-25`, `SEMULITH-P7-0003`):

- [x] **ROOT CAUSE (the issue)** — a machine could keep nothing: `grep -rlc virtio crates/semulith-board/src` found no file, and both boards lose their memory with the run.
- [x] **FIX** — `profiles/virtio-blk-lab-v0/`, `docs/models/virtio-blk-lab-v0/`, `crates/semulith-board/src/virtio_blk.rs` with `chain.rs`, `disk.rs`, `bench.rs`, `tests.rs`, `checks.rs` and
  `checks/wrong.rs`; the specification, long in the catalogue, is adopted.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 170 passed; 0 failed`, with the 26 expected steps, 116 checks, 20,000 random requests after each of which the
  whole memory is compared with a plain second account, and 20,000 queues of nonsense; `grep -c '^CAUGHT' target/p7/b/mutations.log` printed 93, of 93 planted faults. The first
  round had caught 77: the other eleven were holes in the tests, and are closed.
- [x] **NO REGRESSION** — the board crate's other tests are among them; `UNIT-BOOKS: ok (12 units`; no file of the two boards changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the P7 chapter, the subsystem map, live documents.

`P7-COMPUTER.2` slice a (`2026-12-25`, `SEMULITH-P7-0002`):

- [x] **ROOT CAUSE (the issue)** — no device could interrupt a hart: `grep -rlc plic crates/semulith-board/src` found no file, and both boards hold the external levels low.
- [x] **FIX** — `profiles/riscv-plic-lab-v0/`, `docs/models/riscv-plic-lab-v0/`, `crates/semulith-board/src/plic.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; the specification in the catalogue.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 154 passed; 0 failed`, with the 22 expected steps, 60 checks, and 40,000 random uses compared with a plain
  second account; `grep -c '^CAUGHT' target/p7/a/mutations.log` printed 40, of 40 planted faults.
- [x] **NO REGRESSION** — the board crate's other tests are among them; `UNIT-BOOKS: ok (11 units`; no file of the two boards changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the P7 chapter, the subsystem map, live documents.

`P7-COMPUTER.1` (`2026-12-25`, `SEMULITH-P7-0001`):

- [x] **ROOT CAUSE (the issue)** — the gate asks for "the declared headless workload suite", and none was declared: `ls systems | grep -c suite` printed 0.
- [x] **FIX** — `schema/workload-suite.sexp`, `systems/headless-suite-v0.sexp`, `scripts/workload_suite.py`; BOARD-GEN runs its check and its controls.
- [x] **ADDRESSED (verified)** — `WORKLOAD-SUITE --check: 0 fault(s)`, eleven workloads over the five leaves that build something; `WORKLOAD-SUITE --self-test: 16 pass / 0 fail`.
- [x] **NO REGRESSION** — `BOARD-GEN: ok` with the other systems' checks unchanged; no file of `crates` or `profiles` changed (`git diff --stat | grep -c crates` prints 0).
- [x] **LOCKSTEP** — the P7 chapter, the toolbox, live documents.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-25` | `P7-COMPUTER.1` | the suite's check and its controls | eleven workloads, each with an owner and a result found without the model |
| `2026-12-25` | `P7-COMPUTER.2` a | the interrupt controller's tests, checks and planted faults | 154 tests pass; 40 of 40 faults caught |
| `2026-12-25` | `P7-COMPUTER.2` b | the disk's tests, checks and planted faults | 170 tests pass; 93 of 93 faults caught |
| `2026-12-25` | `P7-COMPUTER.2` c | the third board's tests and planted faults | 186 tests pass; 37 of 37 faults caught |
| `2026-12-25` | `P7-COMPUTER.2` d | the command's tests and planted faults | 38 tests pass; 31 of 31 faults caught |
| `2026-12-25` | `P7-COMPUTER.2` e | the judge's tests and planted faults | 13 tests pass; 33 of 33 faults caught |
| `2026-12-25` | `P7-COMPUTER.2` f | the checks of books, materials and scope | 13 units judged, `rc=0` |
| `2026-12-25` | `P7-COMPUTER.2` g | `linux_system.py --run alpine-on-computer` | three runs in a row pass, 17,670,520,714 steps |
| `2026-12-25` | `P7-COMPUTER.3` a | `linux_system.py --run alpine-work-on-computer` | passes, 14,037,935,134 steps |
| `2026-12-25` | `P7-COMPUTER.3` b | `linux_system.py --run alpine-work-on-computer` | passes in three starts, 25,040,184,936 steps; 117 transactions confirmed when the power failed, 117 held; 28 of 28 faults caught |
| `2026-12-25` | `P7-COMPUTER.4` a | the disk's tests and planted faults | 17 tests pass; 106 of 106 faults caught |
| `2026-12-25` | `P7-COMPUTER.4` b | the card's tests, checks and planted faults | 30 tests pass; 60 of 60 faults caught |
| `2026-12-25` | `P7-COMPUTER.4` c | the third board's tests and planted faults | 212 tests pass; 60 of 60 faults caught |
| `2026-12-25` | `P7-COMPUTER.4` d | the command's tests and planted faults | 44 tests pass; 40 of 40 faults caught |
| `2026-12-25` | `P7-COMPUTER.4` e | the judge's tests and planted faults | 212 tests pass; 19 of 19 faults caught |
| `2026-12-28` | `P7-COMPUTER.4` f | `linux_system.py --run alpine-net-on-computer` | passes, 6,517,354,687 steps, 921 packets checked |
| `2026-12-28` | `P7-COMPUTER.6` a | state out and back at every step of the probes; planted faults | 221 tests pass; 38 of 38 faults caught |
| `2026-12-28` | `P7-COMPUTER.6` b | runs whole and in pieces; snapshots that do not fit; planted faults | 52 tests pass; 44 of 44 faults caught |
| `2026-12-28` | `P7-COMPUTER.7` a | the third board's gate report; planted faults | three axes green, two open with an owner; 15 of 15 faults caught |
| `2026-12-28` | `P7-COMPUTER.7` b | two readers; repairs, each with a test; planted faults | six faults of behaviour and six records repaired; 24 of 24 faults caught |
| `2026-12-30` | `P7-COMPUTER.5` a | `linux_system.py --run alpine-restart-on-computer` | passes, 18,031,242,736 steps; each of three starts is the one from power-on; 12 of 12 faults caught |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `P7-COMPUTER.1` | `SEMULITH-P7-0001` | the workloads, declared |
| `P7-COMPUTER.2` a | `SEMULITH-P7-0002` | the interrupt controller |
| `P7-COMPUTER.2` b | `SEMULITH-P7-0003` | the disk |
| `P7-COMPUTER.2` c | `SEMULITH-P7-0004` | the board with both |
| `P7-COMPUTER.2` d | `SEMULITH-P7-0005` | the command, with a disk |
| `P7-COMPUTER.2` e | `SEMULITH-P7-0006` | the firmware probes |
| `P7-COMPUTER.2` f | `SEMULITH-P7-0007` | the book |
| `P7-COMPUTER.2` g | `SEMULITH-P7-0008` | Linux from the disk |
| `P7-COMPUTER.3` a | `SEMULITH-P7-0009` | the files and the compiler |
| `P7-COMPUTER.3` b | `SEMULITH-P7-0010` | a database, and a power failure in the middle of its work |
| `P7-COMPUTER.4` a | `SEMULITH-P7-0011` | the part that VIRTIO devices share |
| `P7-COMPUTER.4` b | `SEMULITH-P7-0012` | the network card |
| `P7-COMPUTER.4` c | `SEMULITH-P7-0013` | the card on the third board, with a wire |
| `P7-COMPUTER.4` d | `SEMULITH-P7-0014` | the command and the other machine |
| `P7-COMPUTER.4` e | `SEMULITH-P7-0015` | the card's firmware probe |
| `P7-COMPUTER.4` f | `SEMULITH-P7-0016` | Linux on the network |
| `P7-COMPUTER.6` a | `SEMULITH-P7-0018` | the state of a board, out and back |
| `P7-COMPUTER.6` b | `SEMULITH-P7-0019` | the command stops a run and goes on |
| `P7-COMPUTER.7` a | `SEMULITH-P7-0021` | the third board's own gate report |
| `P7-COMPUTER.7` b | `SEMULITH-P7-0022` | what two readers found on the third board is repaired |
| `P7-COMPUTER.5` a | `SEMULITH-P7-0017` | the whole system restarts, and nothing but the disk is left |

## Changelog

- `2026-09-13`: Created from `ROADMAP.md` §P7 by `SEMULITH-TREES.3`.
- `2026-12-25`: opened by `.1`, the workload suite (`SEMULITH-P7-0001`).
- `2026-12-25`: `.2` slice a done (`SEMULITH-P7-0002`): the interrupt controller has a dossier and a model.
- `2026-12-25`: `.2` slice b done (`SEMULITH-P7-0003`): the disk has a dossier and a model; slice c, the board, is next.
- `2026-12-25`: `.2` slice c done (`SEMULITH-P7-0004`): the third board has the interrupt controller and the disk, and runs programs from Rust; slice d, the command, is next.
- `2026-12-25`: `.2` slice d done (`SEMULITH-P7-0005`): a file runs on the third board with a disk from the host; slice e, the firmware probes, is next.
- `2026-12-25`: `.2` slice e done (`SEMULITH-P7-0006`): the third board's firmware probes pass; slice f, its book, is next.
- `2026-12-25`: `.2` slice f done (`SEMULITH-P7-0007`): the third board has its book; slice g, the three workloads on the disk, is next.
- `2026-12-25`: `.2` done with slice g (`SEMULITH-P7-0008`): Linux starts from the disk, and what it writes is there after the power was off; `.3`, the file workloads, is next.
- `2026-12-25`: `.3` slice a done (`SEMULITH-P7-0009`): Linux works on 1,020 files and compiles a program, with the host's own results; slice b, the database, is next.
- `2026-12-25`: `.3` done (`SEMULITH-P7-0010`): a database is cut off by a power failure and has all 117 transactions that it had confirmed; `.4`, a network card, is next.
- `2026-12-25`: `.4` opened by slice a (`SEMULITH-P7-0011`): what every VIRTIO device has is a part of its own; slice b, the network card, is next.
- `2026-12-25`: `.4` slice b done (`SEMULITH-P7-0012`): the network card has a dossier, a model and a book; slice c, the card on the third board, is next.
- `2026-12-25`: `.4` slice c done (`SEMULITH-P7-0013`): the third board has the network card and a wire with a delay; slice d, the command and the other machine, is next.
- `2026-12-25`: `.4` slice d done (`SEMULITH-P7-0014`): another program is the other machine, and a run can be recorded and played again; slice e, the firmware probe, is next.
- `2026-12-25`: `.4` slice e done (`SEMULITH-P7-0015`): the network card has a firmware probe; slice f, Linux on the network, is next.
- `2026-12-28`: `.4` done with slice f (`SEMULITH-P7-0016`): Linux fetches a file and serves files over the network, with packets lost on the way; `.5`, the restart of the whole system, is next.
- `2026-12-28`: `.6` begun with slice a (`SEMULITH-P7-0018`): the whole state of a board can be taken out and put back, proved at every step of every firmware probe; slice b, the command, is next.
- `2026-12-28`: `.6` slice b done (`SEMULITH-P7-0019`): the command stops a run, saves it and goes on in another process, and refuses each snapshot that does not fit; slice c, Linux in a hundred pieces, is next.
- `2026-12-28`: `.7` slice a done (`SEMULITH-P7-0021`): the third board has a gate report, with two axes open and an owner for each; slice b, what two readers found, is next.
- `2026-12-28`: `.7` slice b done (`SEMULITH-P7-0022`): two readers compared the third board with its sources, and the six faults and six records that they found are repaired; slice c, the report of the gate `SYSTEM`, is next.
- `2026-12-30`: `.5` done (`SEMULITH-P7-0017`): Linux restarts the machine twice while its disk and its network are busy, and each start is the same as one from power-on with that disk.
