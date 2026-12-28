# CHANGELOG.md

## SEMULITH-BC-0007 (leaf BOARD-COMPOSE.7 slice b) — A board that knows the date

`clockboard-lab-v0` has the serial port, the timers, the interrupt controller and the real-time clock of QEMU's `virt` machine, at the same addresses. It is put together from its
description. The board states the date on which it is switched on, so every run sees the same times, and the date lies 4 milliseconds before the low half of the clock runs over: the moment that
a program which reads the halves in the wrong order gets wrong. A reset leaves the clock going. `semulith board run program.elf --board clockboard-lab-v0` runs a program on it.

## SEMULITH-BC-0006 (leaf BOARD-COMPOSE.7 slice a) — A clock that knows the date

The real-time clock of QEMU's RISC-V machine has a dossier, a book and a model, `goldfish-rtc-lab-v0`. It counts nanoseconds since 1970 and has an alarm. The model never asks
the computer for the time: the board says at which date it is switched on, so a run can be repeated. The contract has 29 rules, and 51 mistakes planted on
purpose were all caught. No board uses it yet.

## SEMULITH-BC-0005 (leaf BOARD-COMPOSE.3 slice f) — A board says what it is

`semulith board hardware --board NAME` writes a board's hardware description, from the same definition as the machine, so another project can
check its own against it. `semulith version` names the build. **A run whose steps are spent has exit status 3 now, where it had 1.**

## SEMULITH-BC-0004 (leaf BOARD-COMPOSE.3 slice b) — The odd board has a book

`oddboard-lab-v0` is a registered unit, and its book, `docs/models/oddboard-lab-v0/`, has a program that runs on it and a list of what goes
wrong first for a program written for QEMU's `virt` machine. `scripts/run_on_board.py` starts a program where the board's own RAM begins.

## SEMULITH-BC-0003 (leaf BOARD-COMPOSE.3 slice a) — A machine from a board's description

If all parts of a board are known, its description is enough to run programs on it: `semulith board run --assembled`. The two
boards that were written by hand judge that machine: probes, random requests and three billion steps of Linux leave the same to
the byte. The first board that exists only as a description is `oddboard-lab-v0`, unlike QEMU's `virt` machine on purpose.

## SEMULITH-SP-0001 (tree SPEED) — Correct first, then as fast as a real computer

The director asked that Semulith run as fast as it can once its functions are locked, so that working with it feels like working with a real PC. The new
tree `SPEED` plans that: what is measured, a clock that keeps pace, a translator generated from the same definitions, and the proof that no result
changes. It begins after the gates for the board, for Linux and for the whole system.

## SEMULITH-P7-0022 (leaf P7-COMPUTER.7 slice b) — Two readers checked the third board, and what they found is repaired

Two independent readers compared the third board with the documents it is built from. They found six mistakes in how the disk and the network card behave in unusual cases, and six places where our own records were wrong or out of date. All are repaired, and each repair has a test that fails without it.

## SEMULITH-P7-0021 (leaf P7-COMPUTER.7 slice a) — The third board has a gate report

The third board, the one with a disk and a network card, now has a report that says what is proven about it and what is still open. Three of its five questions are answered. The other two wait for release decisions, first of the processor and then of the board.

## SEMULITH-BC-0002 (leaf BOARD-COMPOSE.2 slice a) — The registers of the parts are data, and boards are judged by them

Each of the eight devices has a file with its registers: place, size, widths and direction of access. A board is refused
now if a device's region is too small, begins at a wrong address or answers widths that no register has. A test loads
from and stores to every device and compares the models with these files.

## SEMULITH-BC-0001 (leaf BOARD-COMPOSE.1 slice a) — A list of rules that every board keeps

`python3 scripts/board_rules.py FILE` says which rules a board's description breaks, and why each rule is there. The list
has 35 rules with their sources; 29 are kept, each with a proof, and 6 are open, each with an owner. Four kinds of
broken board that passed before are refused now, among them two devices of one name.

## SEMULITH-P7-0019 (leaf P7-COMPUTER.6 slice b) — A run can stop and go on later

You can now stop a run at any step, save it to a file, and go on later as if nothing had happened. That makes it easy to start Linux once and try many things from the same point. Files that are damaged or belong to something else are refused, with the reason.

## SEMULITH-P7-0018 (leaf P7-COMPUTER.6 slice a) — The whole state of a machine can be saved and put back

Everything our second and third machines are doing at a given moment can now be saved and put back. We tested it by stopping each firmware probe after every single step, moving it to another machine, and going on. Nothing changed.

## SEMULITH-MC-0001 (leaf MC-MULTICORE.1 slice a) — how several processor cores will run together

Semulith's processor has one core. We decided how several of them will work side by side on one memory: they take turns, and a run can always be repeated exactly. A trial with up to four cores showed that no work gets lost, and it showed that very short turns can leave one core waiting for ever, so turns are longer than that.

## SEMULITH-P5-0057 (leaf P5-BOARD.15 slice k) — A program by others runs on the second board

archogen is a sibling project that generates operating systems. Its first program, written for QEMU, now runs on our second board without a change and ends as it should.
On the way there the board showed two mistakes in it that QEMU cannot show, because in QEMU a character needs no time and a serial port no settings. Both are repaired at archogen.

## SEMULITH-P7-0016 (leaf P7-COMPUTER.4 slice f) — Linux fetches and serves files over the network

Linux on our third machine now has a network. It gets an address, downloads a file, and serves files to several requests at once. We lose packets on purpose, and every file still arrives whole. You can open the recorded conversation in Wireshark.

## SEMULITH-P7-0015 (leaf P7-COMPUTER.4 slice e) — A small driver tries the network card

A new test program uses the network card the way a first driver would. Everything it should see, down to the moment each packet passes, was worked out on paper first. The very first run matched it.

## SEMULITH-P7-0014 (leaf P7-COMPUTER.4 slice d) — Any program can be the machine at the other end

You can now connect our third machine to a program of your own, in any language, which plays the computer at the other end of the network cable. The conversation can be recorded and played again exactly, even without that program.

## SEMULITH-P7-0013 (leaf P7-COMPUTER.4 slice c) — Our third machine has a network card

The third machine can now send and receive packets. Who answers at the other end is decided outside the model, and every packet has an exact moment, so a run can be repeated to the last detail. Every fault that we planted in it was caught.

## SEMULITH-P7-0012 (leaf P7-COMPUTER.4 slice b) — A network card has a model

We modelled the kind of network card that Linux finds on most virtual machines. Its rules come from the published specification, each with a check that our model keeps it and a check that a wrong card would be caught. The next step puts it into our third machine.

## SEMULITH-P7-0011 (leaf P7-COMPUTER.4 slice a) — The part that a disk and a network card have in common

A network card of the VIRTIO family has the same registers as our disk. We moved that part out of the disk's model, so that both devices use one and the same. On the way we found that no test would have noticed a wrong register number behind a right name. Now one does.

## SEMULITH-P7-0010 (leaf P7-COMPUTER.3 slice b) — a database survives a power failure

Linux on the third board now runs a real database. We cut the power in the middle of its work, switched the machine on again, and everything that it had confirmed was there: 117 transactions, not one lost.

## SEMULITH-P4-0456 (leaf P4-SYSTEM.26 slice g) — the engine works a third less for each instruction

Every instruction costs the host about 32% less work. The engine now remembers what an instruction word means instead of working it out each time, and it stopped copying the whole register file at every step. Nothing else changed: Linux starts from its disk three times as before, with the same consoles, the same step counts and the same disk, to the byte.

## SEMULITH-P7-0009 (leaf P7-COMPUTER.3 slice a) — Linux works on files and compiles a program

The third board now does useful work. Linux unpacks 1,020 files, searches and sorts them, and builds a C program from source with a compiler that runs on the machine. Your own computer does the same work with its own tools, and both must print the same lines.

## SEMULITH-P7-0008 (leaf P7-COMPUTER.2 slice g) — Linux starts from a disk and keeps its files

On the third board Linux now starts from a disk instead of from memory. We switch the machine on three times with the same disk: it writes files, finds them again after the power was off, fills the disk, and copes with a disk that can only be read. The host then checks the disk without our model, and finds the file system sound and every byte as computed beforehand.

## SEMULITH-P7-0007 (leaf P7-COMPUTER.2 slice f) — The third board has its handbook

The computer with a disk has a book now: what it was built from, what those documents leave open, how a program uses the disk and the interrupts, and what was tested. It is also registered as a unit, so the checks that hold the other models to their sources hold this board too.

## SEMULITH-P7-0006 (leaf P7-COMPUTER.2 slice e) — When the disk writes a wrong byte, we know whose fault it is

The third board has its own small test programs: one drives the disk, one follows an interrupt from the serial port to the processor, and one asks for everything that must be refused. The disk writes memory by itself, so the judge now also checks each byte it writes, each interrupt line, and what is left on the disk when the power goes. If something is wrong, it names the board, the device or the processor.

## SEMULITH-P7-0005 (leaf P7-COMPUTER.2 slice d) — A file on your computer is the machine's disk

`semulith board run program.elf --board computer-lab-v0 --disk my.img` runs a program on the third board, and `my.img` is its disk. What the program writes and flushes is in the file when the command ends, and the next run finds it. What it forgot to flush is lost, as on a real machine, and the command says so. The file is replaced in one move, so a run that is cut off never leaves half a disk.

## SEMULITH-P7-0004 (leaf P7-COMPUTER.2 slice c) — A machine with a disk

The third board is the second one with an interrupt controller and a disk. A program can ask the disk for a block, go to sleep, and be woken when it is there. The disk writes memory by itself, and the processor hears of each write, so that a lock taken at that moment cannot go wrong. After a restart the disk still has everything; after a loss of power it has what was flushed. Every run is the same, tick for tick, and 37 mistakes planted on purpose were all caught. The board runs programs from Rust; the command for it comes next.

## SEMULITH-P7-0003 (leaf P7-COMPUTER.2 slice b) — A disk, for the machine that keeps its files

The laboratory's machines forget everything when they are switched off. This is the disk that will change that: the simple one that virtual machines offer, for which Linux has a driver. It has a written contract of 58 rules, a book and a model. The model met all 26 predictions at once, agrees with a plain second account over 20,000 random requests, survives a queue full of nonsense, and catches 93 mistakes planted on purpose. What a program writes and does not flush is lost when the power goes, as on a real disk. No board uses it yet; the one that will comes next.

## SEMULITH-P7-0002 (leaf P7-COMPUTER.2 slice a) — An interrupt controller, for the machine with a disk

A disk works while the processor does something else, and then has to say that it is done. RISC-V's interrupt controller carries that message. It now has a written contract of 30 rules, a book and a model, tested on the rules, on a second plain account of the same behaviour, and with 40 mistakes planted on purpose, all of them caught. No board uses it yet; the disk comes next.

## SEMULITH-P7-0001 (leaf P7-COMPUTER.1) — What the computer has to do, written down first

Before any disk or network is built, a list now says what the finished computer must be able to do: eleven workloads, from starting off a disk to continuing after a stop in the middle. Each one names how its expected result is found without asking the model. What the list leaves out is not claimed, and a check at every commit keeps the list from shrinking to fit what gets built.

## SEMULITH-P6-0010 (leaf P6-LINUX.8) — The Linux gate, measured

The project's goal for Linux was one sentence in the roadmap. A report now measures it, in eight questions, each answered from files: what is pinned, what a recorded run showed, who owns each complaint of the kernel. It reads `incomplete` today, because no landed commit has a recorded run yet and the board is not released. It also says plainly that a Linux boot does not prove the processor.

## SEMULITH-P6-0009 (leaf P6-LINUX.4 slice c) — A Linux run can be put on record

One command now takes a commit, boots Linux twice from it, and writes a short record if both boots pass and give the same bytes. The record names everything the run depended on by its hash. If one of these things changes later, the record no longer counts, and the project says so.

## SEMULITH-P5-0056 (leaf P5-BOARD.20 slice b) — The second board, read by others

Two readers who had not written the second board compared it with its sources. The board answered nothing wrong, but some of its records claimed too much. One proof said that the laboratory's programs run on the board as it is, while the test set the timer first. Now 198 of them do run that way, five need the timer set and are named, and every register is compared after every step.

## SEMULITH-XTASK-0118 (leaf XTASK.20) — A guard that no longer guards says so

Many of the project's checks are tested by planting a mistake in a copy and expecting a failure. If the mistake no longer fitted its place, the test could still report the failure we expect. Now that is an error of its own, in 13 more scripts, and a test reads every such script.

## SEMULITH-P5-0055 (leaf P5-BOARD.22) — The serial port keeps its own time

The second board's serial port now sends and hears bit by bit, by its own clock, as the real part does. Before, the board told it when a character had passed, and that was too coarse: an interrupt that the data sheet delays came at once, and a time-out could come too early. A reader who had not written the model found this, and three more rules it broke, while every check passed. Each now has a check that failed before. Linux boots on the new port.

## SEMULITH-P5-0054 (leaf P5-BOARD.21 slice b) — The serial port counts its own clock

The second board's serial port now makes its speed itself: it counts its input clock and divides it by the number a program has set. When a program changes that number, the new speed holds at once, as the data sheet says; before, it waited for the next character. The same hour, a reader who had not written the model found five rules that it still breaks. They are written down and come next.

## SEMULITH-P5-0053 (leaf P5-BOARD.21 slice a) — The serial port sends and checks a character bit by bit

A character on a serial line is a start bit, the data, perhaps a parity bit, and one or two stop bits. The second board's serial port now makes all of them as its settings ask, and finds a damaged character itself. Before, the model passed whole characters and the board had to say which one was damaged. Programs see no difference on a good line.

## SEMULITH-P5-0052 (leaf P5-BOARD.20 slice a) — The second board has its gate report

The gate for a board asks five questions, and a report answers them from the board's own records. The second board has that report now. Two answers are green: its parts fit together, and its test programs pass. Three are open, each with an owner: the processor's new version, two rules of the serial port that the model keeps only in part, and the release itself.

## SEMULITH-P6-0008 (leaf P6-LINUX.7) — What Linux complains about has an owner

When Linux boots it says what it does not like about the machine. Each of its five complaints now stands in a document with its cause, the part of the machine it belongs to, and the place that states the fact. A new complaint, one that nobody has explained, refuses the run. The one real failure met so far, a register the processor lacked, is on record the same way.

## SEMULITH-P6-0007 (leaf P6-LINUX.5) — Programs under Linux share the modelled processor, counted on the processor

Linux runs several programs on one processor by letting a timer interrupt them. The board's command now counts how often that happens by watching the processor itself, without asking Linux. The run must show it at least a stated number of times.

## SEMULITH-P6-0006 (leaf P6-LINUX.2) — The firmware below Linux answers as its specification says

A small program now takes Linux's place on the board and calls the firmware's services one by one: version, timer, console, processor state and shutdown. Each answer is compared with the official specification. All 22 calls are answered as it says.

## SEMULITH-P6-0005 (leaf P6-LINUX.3) — What Linux expects at its first instruction is written down and checked

The kernel's own documentation says in which state it must be started. Those requirements are now a contract, and a new check stops the board at the kernel's first instruction and judges the processor and the memory there. All six requirements hold. A run can also be stopped at any address, and the machine saved to files.

## SEMULITH-P6-0004 (leaf P6-LINUX.4 slice b) — You can type to a program on a modelled board

A person can now type to a program while it runs on a board, for example in the Linux shell. The command writes down what was typed and when, so the same session can be played again exactly.

## SEMULITH-XTASK-0119 (leaf XTASK.26) — A check no longer counts what a busy host adds

One control of the commit gate plants a fault in the program that collects reference runs, and expects one test to fail. On a busy host the same fault made other tests fail as well, so a good commit was refused. That fault is now judged by its own test alone, which imitates the host.

## SEMULITH-P6-0003 (leaf P6-LINUX.6) — Linux reboots on the modelled board

A program that asks its board for a reset can now get one: the board and the processor start cold, and the program is loaded again. In the recorded session Linux reboots from its shell, boots a second time, passes the same checks and powers off.

## SEMULITH-P6-0002 (leaf P6-LINUX.4 slice a) — A shell on the modelled board answers

The Linux system on the second board now gives a shell on its serial port, and a small script can talk to it: it waits for a text on the console and then types. The recorded session writes a program, runs it, and stops another with Ctrl-C. The same script always gives the same run.

## SEMULITH-P6-0001 (leaf P6-LINUX.1 slice a) — Linux boots from a pinned description

An unmodified Linux, as the Alpine distribution publishes it, now boots on the second board from three commands. Every file it needs is named by its hash, and the first program checks the machine and powers it off. Two runs printed the same text to the last byte. A shell to type into and a reboot are the next steps.

## SEMULITH-P5-0051 (leaf P5-BOARD.15 slice j) — the second board has its handbook

The second board and its serial port, timer and test device each have a book now: what they were built from, what those documents leave open, and what was tested. They are also registered as units, so the checks that hold the other models to their sources hold these four too.

## SEMULITH-P5-0050 (leaf P5-BOARD.15 slice i) — the second board tests its own devices

Five small programs now test the second board: its serial port, its timer, what it must refuse, and switching itself off. When one fails, the tool says which part is at fault: the processor, a device, or the way the board joins them. They found one fault in the board, which is repaired: after a reset the serial port reported a change on its lines that had not happened. `semulith board probe --board virtboard-lab-v0` runs them.

## SEMULITH-P4-0455 (leaf P4-SYSTEM.26 slice e) — the 42 comparisons count again

The 42 comparisons measured in the previous change now count: 46 of the processor's 48 requirements read `implemented` again, each backed by a recorded result. Before version 3 can be accepted, the long test
campaigns must run again on the new engine, and once on GitHub's machines.

## SEMULITH-P4-0454 (leaf P4-SYSTEM.26 slice d) — the 42 comparisons with the reference model, run again

Each of the 42 comparisons declared in the previous change ran once. In every one, our processor and the reference model agree step by step, and a deliberately wrong expectation is caught. The 41 programs that did
not change gave exactly the traces they gave before, byte for byte. The results count for the processor's report with the next change.

## SEMULITH-P4-0453 (leaf P4-SYSTEM.26 slice c) — the register that Linux's firmware asks for, and 42 cases to measure again

Our trial with Linux stopped on one missing register, `mcountinhibit`. The processor now has it: it reads zero, since this processor never pauses a counter. The register is part of the table that every recorded comparison
with the reference model depends on, so all 42 recorded results were withdrawn and the 42 comparisons declared again. They run in the next step, and until then the processor's report reads `incomplete`.

The processor also learns that a device can write to memory by itself, as a disk does. If that happens while a program is about to take a lock in the same place, the attempt now fails, as the architecture demands.

## SEMULITH-P5-0049 (leaf P5-BOARD.15 slice h) — the console is shown while the program runs, and Linux was tried

`semulith board run` printed a program's text only at its end. It now prints it as it comes, which a run of several minutes needs. That run was Linux: in a trial, an unmodified kernel started on the second board, ran a script as its first process and switched the board off. It needs one more register in the processor, which comes next. A trial is not yet the project's Linux milestone.

## SEMULITH-P5-0048 (leaf P5-BOARD.15 slice g) — any program runs on the second board

`semulith board run --board virtboard-lab-v0` runs a file on the board with a clock. The program says itself whether it passed, and that is the command's exit code. An example that sleeps on the timer is in the board's dossier.

## SEMULITH-P5-0047 (leaf P5-BOARD.15 slice f) — a second board, with a clock

The new board has 128 MiB of memory, a serial port, a timer and a device by which a program ends its run, at the addresses QEMU uses. A program on it can sleep until the timer wakes it, and can say whether it passed. Every run is the same, tick for tick. 203 of the laboratory's 210 programs run on it unchanged. It runs from Rust; the command comes next.

