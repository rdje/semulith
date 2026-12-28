# CHANGELOG.md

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

