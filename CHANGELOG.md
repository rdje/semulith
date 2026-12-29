# CHANGELOG.md

## SEMULITH-FE-0009 (leaf MCU-FE310.3 slice a) — The memory beside the chip that holds its programs

A microcontroller takes its programs from a small memory beside it, over a serial interface. That memory has a model now, with 39 rules from the
data sheet of a part of its kind. Writes take their real time, and a program that does not wait for them gets nothing. 72 mistakes planted on
purpose were all caught. The data sheet of the very part on the HiFive1 Rev B is asked for.

## SEMULITH-XTASK-0122 (leaf XTASK.34) — A busy computer no longer looks like an endless loop

The checks before a commit end a program that never finishes. They judged that by the clock, after seconds, so on a very busy computer they ended good programs too and refused a good commit. They wait half an hour now. Where a check looks for an endless loop on purpose, it counts the processor time that the loop uses.

## SEMULITH-FE-0008 (leaf MCU-FE310.1 slice b) — A 32-bit processor: SiFive's E31

`e31-lab-v0` is the processor of the FE310 microcontroller: RV32IMAC, machine and user mode, protection of physical memory. It is a registered unit with a
dossier and a book, and `semulith run FILE.elf --profile e31-lab-v0` runs a 32-bit program on it. A second reading of the specification says what
30 guests must do in 1,882 steps. The engine, Sail and Spike do so, and each difference that remains is named with its reason.

## SEMULITH-ARM-0001 (tree ARM-ALL) — Every Arm processor, all families

The director wants Semulith to support all Arm processors, without exceptions. The new tree `ARM-ALL` has a leaf for each architecture, from the first ARM to
Armv9-A, with the order of the work. The book has a page, "Every Arm processor", that says for each family what is in work, what is planned and which manuals
are missing. Most of them came on the same day, on six requests of this project.

## SEMULITH-CO-0008 (leaf COSIM.7) — two descriptions of any design are compared, edge by edge

`semulith-compare` starts two simulators that have a design of the same name, gives both the same random inputs, and stops at the first edge at which an output differs. It needs to know nothing of the design. The book's chapter "A design beside a model" shows how it is used.
18 mistakes planted in a timer were all found with four runs of 20,000 edges. One run found 99 in 100.

## SEMULITH-BA-0003 (leaf BOOK-APPARATUS.3) — the book says how Semulith is used

The book has a new part, "Using Semulith": the way from a fresh copy of the project to a program on a board and to Linux, and every command with every option. Tests refuse a commit in which the book and the program differ.
The steps were followed in a fresh clone, which showed that the co-simulation chapter's first step did not build there; that is repaired, and so is an introduction that knew one board of five.

## SEMULITH-CO-0007 (leaf COSIM.5 slice c) — a board beside a design runs 3.2 to 3.5 times as fast

A step of a board whose device runs in another simulator needs five requests. Semulith waited for each answer before it sent the next one. Now it sends the five together, and a step with NEXSIM takes 250 microseconds in place of 805.
Every answer is held against the same rules as before, and every run said the same, word for word. It is still far slower than a model. 28 mistakes planted on purpose were all caught.

## SEMULITH-CO-0006 (leaf COSIM.5 slice b) — NEXSIM changes the inputs of one time together, and behind the design's own work

Two rules of the messages between Semulith and a simulator cannot be seen in any single answer. A small design in SystemVerilog shows them, and the new program `semulith-order` asks a simulator with it. NEXSIM keeps both, 200 times each.
Whoever connects another simulator can ask it the same way. 14 mistakes planted on purpose were all caught.

## SEMULITH-CO-0005 (leaf COSIM.5 slice a) — A program on a board uses a timer that runs in NEXSIM

`semulith board run --design timer@0x60000000:12 --simulator COMMAND` puts a design at a free address of a board. The design runs in another simulator, and a program on the processor uses it
like any other device: it reads and writes its registers and sleeps until its interrupt. The processor waits as long as the design wants, and the rest of the board goes on.

The design can be a SystemVerilog file, which NEXSIM reads with PGEN's parser. A program ran 61,239 steps of the board with 1,802 accesses to NEXSIM's timer, built in and from its file, and everything it left is what it leaves
with Semulith's own model. A small device without a model works too. The book's new chapter "Co-simulation: a design on a board" explains every step, every limit and what could be better.

It is slow: a step of the board takes 951 microseconds, against 0.7 with the model. A run with a design cannot be saved. And a program that passes says little about the device: it noticed none of six planted
mistakes, and the comparison edge by edge found them all. 69 mistakes planted in Semulith's side were all caught, two of them only after a test had been made stricter.

## SEMULITH-CO-0004 (leaf COSIM.4) — Semulith's timer and NEXSIM's agree, edge by edge

Semulith and the event-driven simulator NEXSIM simulated together for the first time. Each had built the same small timer from one text, without a look at the other's work.
They agreed on the first run, and over 60,000 random steps: 129,903 clock edges with 14,933 reads and 1,611 interrupts. A second run of each program gave the same
answers word for word. Next, the timer becomes a part of a board, and a processor's program uses it while it runs in the other simulator.

## SEMULITH-CO-0003 (leaf COSIM.3) — A model and a design of one timer run side by side and agree

The timer that Semulith and NEXSIM each build from one text exists here twice: as a model, and as a design with registers and a clock. The new program
`semulith-timer` runs both in two processes and compares every output behind every clock edge. They agree over 20,000 random steps, 43,108 edges, and a second run gives the
same answers word for word. 66 mistakes planted in the model, the design and the comparison were all caught. The same program will compare NEXSIM's timer.

## SEMULITH-CO-0002 (leaf COSIM.2) — Semulith can speak to an event-driven simulator

The crate `semulith-cosim` starts a simulator as a child process, makes the clock for its design, samples the outputs just before each edge, and does bus
accesses. Every answer is held against 13 rules, and an unknown bit is an error where it is sampled. A small stand-in for the simulator, for designs written
in Rust, breaks each rule once in the tests. 106 mistakes planted on purpose were all caught.

## SEMULITH-FE-0007 (leaf MCU-FE310.1 slice a) — One engine for every RISC-V hart

The engine that runs the 64-bit processor runs any RISC-V hart from its data now: width, instruction table, registers, protection of memory. The first
other one is the 32-bit processor of SiFive's FE310 microcontroller, in the next slice. A Linux start of 400,000,000 steps is the same to the byte, and
takes the host 4 % more instructions.

## SEMULITH-CO-0001 (leaf COSIM.1) — A design in an event-driven simulator, beside a model or in its place

The user asked that Semulith and NEXSIM, an event-driven simulator, run together. The two agreed on a list of messages and on the text of a first block that each
builds alone. Semulith leads and owns the time; the simulator runs as a child process and answers. Outputs are sampled just before an edge, and an unknown
value is an error, never a 0. The new tree `COSIM` plans our side, the comparison, a design on a board, and published RTL as the judge of a model.

## SEMULITH-FE-0006 (leaf MCU-FE310.2 slice f) — A memory that a program can write only once

The sixth device of the FE310-G002 is a memory of 8 KiB whose bits can be turned from 0 to 1 and never back. The model follows the manual's nine
steps strictly: a pulse that is too short, too early or has a wrong voltage programs nothing, so that a mistake is noticed here and not on a
chip. The contract has 28 rules, and 70 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-FE-0005 (leaf MCU-FE310.2 slice e) — The interface behind which the microcontroller has its programs

The fifth device of the FE310-G002 exchanges short frames with other chips. The first of its three instances also shows a flash memory as if it
were ordinary memory, and that is where the chip finds its programs. The contract has 54 rules, and it says for the first time in this
project when each frame is over, to the cycle. The model was compared with a second account that writes a calendar of clock edges, and
126 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-FE-0004 (leaf MCU-FE310.2 slice d) — The part of the microcontroller that dims a light

The fourth device of the FE310-G002 switches an output on and off so fast that a lamp looks dimmed. The chip has three of them. The contract
has 24 rules, a test draws every waveform that the manual prints, and 69 mistakes planted on purpose were all caught. No board uses
it yet.

## SEMULITH-FE-0003 (leaf MCU-FE310.2 slice c) — The part of the microcontroller that never sleeps

The third device of the FE310-G002 is the part that stays on when the rest is switched off: a watchdog, a counter for the time, sixteen words
of memory, and a small unit that puts the chip to sleep and wakes it. The contract has 48 rules. The manual disagrees with itself in five
places, and the contract names each. 96 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-FE-0002 (leaf MCU-FE310.2 slice b) — The pins of the microcontroller

The second device of the FE310-G002: 32 pins with which a program switches lights, reads buttons and is interrupted, and which it can give to
the chip's other devices. The contract has 25 rules, some of them read from the manual's drawing of the circuit. The model was compared
with a second account that has this circuit gate by gate, and 56 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-FE-0001 (leaf MCU-FE310.2 slice a) — The first device of a microcontroller: its clock generator

SiFive's FE310-G002, on the HiFive1 Rev B, is the first microcontroller that this project models. Its clock generator comes first: two
oscillators, a PLL that multiplies one of them, and the choice of what drives the processor. It has a written contract of 25 rules, a book
and a model, and 52 mistakes planted on purpose were all caught. No board uses it yet; the other devices and the processor follow.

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

