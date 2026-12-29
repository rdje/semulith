# Co-simulation: a design on a board

A board of Semulith is made of models: Rust code that does what a program can see of a device. The design of a device, its RTL, is something else. It says what
every register does at every edge of a clock, and an event-driven simulator runs it.

Co-simulation puts the two together. A program runs on a processor of Semulith, and one of the devices that it uses is a design in another simulator. The
program does not notice. This chapter shows how to do it, what happens inside, how to bring a design of your own, what is not possible today, and what could be better.

The messages between the two programs, their rules and the first shared design have [a chapter of their own](../cosimulation.md). You need it only for connecting another
simulator. The work is the task tree `COSIM`.

## What it is good for

- **A design before there is a chip.** The software for a device can run against its RTL: a driver, its interrupts, its order of accesses.
- **A device that nobody has a model of.** Its RTL can stand on a board at once.
- **A look at whether both fit together.** The same program runs with the model and with the design. What is different is a mistake in one of them, or in the text both were made from.
  But a program sees only what it uses: [what a passing program does not show](#how-it-was-checked).

It is not made for speed. [How fast it is](#how-fast-it-is) has the numbers.

## The words

| Word | What it means here |
| --- | --- |
| board | the machine that Semulith simulates: processor, memory, devices |
| step | one instruction of the processor, and the time that passes with it. On `clockboard-lab-v0` it is 100 ns |
| design | the device that runs in the other simulator |
| edge | a rising edge of the design's clock |
| model | Semulith's own Rust version of the same device |
| the simulator | the other program. NEXSIM is the first one |

## A first run, step by step

### 1. Build the command

```sh
make refs vendor sources
cargo build --release -p semulith-cli
```

The first line is needed once in a fresh copy of the project, and [First steps](../../using/first-steps.md) says what it does. The command is `target/release/semulith`.

### 2. Look at the program

`examples/cosimulation/ticker.s` is a program of 39 instructions for `clockboard-lab-v0`. It uses the timer of the other chapter, which counts the edges of its clock and
interrupts when it reaches a number. The program

1. switches the serial port on, and source 12 of the interrupt controller;
2. sets the timer's COMPARE to 100, and lets it count and interrupt;
3. sleeps until the interrupt (`wfi`), reads COUNT, sets COMPARE to 100 more, clears the interrupt, and writes the low digit of COUNT as a letter: `a` is 0, `p` is 15;
4. does this five times, and then tells the board's test device that it has passed.

### 3. Run it with the model

```sh
python3 scripts/run_on_board.py examples/cosimulation/ticker.s --semulith target/release/semulith \
  --board clockboard-lab-v0 --steps 100000 --design timer@0x60000000:12
```

`run_on_board.py` turns the text into a program file and starts `semulith board run`. It passes the other options on. `--design timer@0x60000000:12` puts the block `timer` at the
address `0x60000000`, where this board has nothing, and leads its interrupt line to source 12. No simulator is named yet, so the block is Semulith's model. This comes out:

```text
gmcio
board run: passed, as the program says, after 532 steps; pc = 0x80000098, x10 = 0x100000
the serial port noted Notes { lost_characters: 0, empty_reads: 0, status_writes: 0, reserved_bits: 0, without_a_divisor: 6 }
accesses to the design: 17, for which the processor waited 17 steps
```

The first line is the program's own. COUNT was 102, 204, 306, 408 and 510, whose low digits are 6, 12, 2, 8 and 14: each reading comes 102 edges behind the last one.
The last line counts the accesses. The third one says that the program never set the speed of the serial port, which this board forgives.

### 4. Run it with a simulator

A small simulator is part of the command, so that this needs no other program:

```sh
python3 scripts/run_on_board.py examples/cosimulation/ticker.s --semulith target/release/semulith \
  --board clockboard-lab-v0 --steps 100000 --design timer@0x60000000:12 \
  --simulator "target/release/semulith board simulator"
```

The timer now runs in a second process, as a design that changes at the edges of its clock. The four lines are the same, letter for letter.

### 5. Run it with NEXSIM

```sh
python3 scripts/run_on_board.py examples/cosimulation/ticker.s --semulith target/release/semulith \
  --board clockboard-lab-v0 --steps 100000 --design timer@0x60000000:12 \
  --simulator /path/to/nexsim-cosim
```

`nexsim-cosim` is NEXSIM's program with a timer built into it. That timer was written by somebody else, from the same text. The four lines are the same again.

NEXSIM can also take the timer from a SystemVerilog file. [A design in SystemVerilog](#in-systemverilog-with-nexsim) shows how.

### 6. Compare more than the console

`--save DIRECTORY` writes what is left at the end: `processor.sexp` with every register of the processor, and `ram.bin` with the memory. Run the program twice with the same options, once
without `--simulator`, each with a directory of its own that does not exist yet. Then compare:

```sh
diff -r with-the-model with-the-design
```

No output means that nothing is different.

## The options

| Option | What it does |
| --- | --- |
| `--design NAME@ADDRESS` | Puts the block `NAME` at the address, in hexadecimal with `0x`. Its interrupt line leads nowhere |
| `--design NAME@ADDRESS:SOURCE` | The same, with its interrupt line at a source of the board's interrupt controller |
| `--simulator COMMAND` | Starts the program that has the design. Words are separated by spaces, and there are no quotes: neither the program nor an argument can have a space in its name. Without this option the block is Semulith's model of that name, and today there is one, `timer` |
| `--steps N` | The run stops after N steps. **Always give it**: see [an idle program never ends by itself](#limits-of-the-run) |
| `--save DIRECTORY` | Writes the processor and the memory at the end |
| `--assembled` | Needed for a board that also has code of its own, such as `computer-lab-v0`: the machine is then put together from the board's description |

The address and the source have to be free. `profiles/BOARD/board.sexp` says what a board has where. The size of the block is a power of 2, and its address a multiple of that size.

`semulith board simulator` takes no option. It answers the messages on its standard input, for the designs that are written in Rust in this project.

## What happens inside

### The start

1. Semulith starts the simulator as a child process and greets it. It opens the design, and gets the list of its ports.
2. It checks the names and widths of the ports, and that the block fits at its address. If anything is wrong, the run does not begin.
3. At time 0 every input gets the value 0, the reset too: it is active at 0.
4. Two edges pass with the reset. Behind the second one it becomes 1. All this is over before the processor's first instruction. So step 1 of the board has edge 3.

### A step

Semulith owns the time. One step of the board is one edge of the design's clock, and the clock has the frequency of the board. For every step, these are the messages. A time is in
femtoseconds, `>` is what Semulith says, and `<` is the answer. The lines are from the run above with NEXSIM:

```text
> set 12150000000 clk=0
< ok
> run 12199999999
< ok now 12199999999 next none
> get ready rdata irq
< value ready 0
< value rdata 00000000000000000000000000000000
< value irq 1
< ok now 12199999999
> set 12200000000 clk=1
< ok
> run 12200000000
< ok now 12200000000 next none
```

1. In the middle between two edges the clock falls.
2. The design runs until one femtosecond before the edge. Then Semulith looks at the outputs. It never looks at another time.
3. The clock rises, and the design does its work for this edge.

Five requests, five answers, for each step in which nothing is asked of the design. Semulith sends the five in one go and then reads the answers. Here each answer stands beside its request. The run above has 551 edges and 2,794 requests.

### An access

The processor does a load or a store at an address of the block. The first access of the program writes 100 to COMPARE. Times are in nanoseconds here:

| Time | What happens |
| --- | --- |
| 1,725 | Semulith sets `req=1 we=1 addr=01 wdata=100`, a quarter of a period behind the last edge |
| 1,800 | An edge. The design takes the write, and `ready` becomes 1 |
| 1,900 | Just before this edge Semulith sees `ready` at 1. The access is done, and a read would have its data in `rdata` now |
| 1,925 | Semulith sets `req=0`, or the next access |

This access takes two edges. The instruction is one step, so the processor waits for one more. **Everything else on the board goes on while it waits**: the board's own timer, the serial port, the
disk, and the design itself. A design that needs more time keeps `ready` at 0, and the processor waits longer.

The address on the bus counts words of 4 bytes: a load at `0x6000000c` has `addr` 3. Only a load or store of 4 bytes at a multiple of 4 reaches the design. What a program gets for another access:

| Access | What the processor does |
| --- | --- |
| a load of 1, 2 or 8 bytes, or `lr.w` | load access fault, `mcause` 5 |
| a store of 1, 2 or 8 bytes, or another atomic instruction | store access fault, `mcause` 7 |
| a load of 4 bytes at another address | load address misaligned, `mcause` 4 |
| a store of 4 bytes at another address | store address misaligned, `mcause` 6 |
| a jump into the block | instruction access fault, `mcause` 1 |

### An interrupt

`irq` is a level: it is 1 as long as the design wants something. It is an output like every other one, so Semulith sees it just before an edge. This is the first interrupt of the program:

| Edge | What happens |
| --- | --- |
| 121 | COUNT reaches 100, and `irq` becomes 1 |
| 122 | Just before it Semulith sees `irq` at 1, and tells the interrupt controller in this step. The processor is told at the end of the step, and wakes |
| 123 | The program asks the interrupt controller who it was. The answer is 12 |
| 124 | The program reads COUNT. The design answers with what COUNT was before this edge: 102 |

So the interrupt controller sees a change of the line **one step after** it happened. The model does the same.

While the processor waits for an access, the line is looked at too, at each edge. A short pulse is not lost: the controller keeps a request until the program claims it.

### A reset

If the program asks the board's test device for a reset and `--restarts` allows it, the design has its two reset edges again. Its time goes on: it is not started anew.

### The end

The run ends when the program says so, when it crashes, or after `--steps`. Then Semulith says `bye` and waits until the simulator has ended. If the design has failed, there is no farewell,
and the child process is stopped.

| Exit status | Meaning |
| --- | --- |
| 0 | the program has passed or ended |
| 1 | the program has failed, or the design has |
| 2 | the run did not begin: an option, a file or the design is not right |
| 3 | `--steps` are over |

## A design of your own

### Its ports

A design that stands on a board needs these ports, with these names and widths:

| Port | Way | Bits | Meaning |
| --- | --- | --- | --- |
| `clk` | in | 1 | The clock |
| `rst_n` | in | 1 | The reset. It is 0 for the first two edges |
| `req` | in | 1 | 1 while the processor wants an access |
| `we` | in | 1 | 1 for a write |
| `addr` | in | 1 to 28 | Which word. The block has 4 bytes for each address |
| `wdata` | in | 32 | The data of a write |
| `ready` | out | 1 | 1 when the access is done |
| `rdata` | out | 32 | The data of a read, valid together with `ready` |
| `irq` | out | 1 | The interrupt, for as long as it is 1. A design without one holds it at 0 |

`req`, `we`, `addr` and `wdata` change a quarter of a period behind an edge, and stay until the design was ready. `ready`, and `irq` at every edge behind the reset, need a level: an x there ends the run. So does an x in `rdata`
when a read is done. An input with another name is refused. An output with another name may be there, and nobody looks at it.

### As a Python file

`examples/cosimulation/timer.py` is a whole simulator in one file, with the timer as its design. It has 152 lines, and most of them are for the messages. To try a device of your own:

1. Copy the file.
2. Write a class with `INPUTS`, `OUTPUTS`, `shown` and `rises`. `shown` says what the outputs are now. `rises` does what the device does at an edge of its clock.
3. Put it into `DESIGNS` with its name.
4. Run it with `--design NAME@0x60000000:12 --simulator "python3 my_device.py"`.

### In Rust

`crates/semulith-cosim/src/standin.rs` has the small simulator of this project. A design there is a type with the trait `Design`: `ports` lists its ports, and `react` is called whenever an input has changed.
The timer is in `standin/timer.rs`, 136 lines. A new design goes into the list `designs`, and `semulith board simulator` has it.

### In SystemVerilog, with NEXSIM

Since 2026-12-29 NEXSIM serves a module from a SystemVerilog file. This is a whole device, `examples/cosimulation/adder.sv`. Semulith has no model of it:

```systemverilog
{{#include ../../../../../examples/cosimulation/adder.sv}}
```

`examples/cosimulation/adder.s` is a program for it. It writes 30 and 35 into the two registers, reads the sum, and writes the character with that number:

```sh
export NEXSIM_SV_PARSER=/path/to/parseability_probe
python3 scripts/run_on_board.py examples/cosimulation/adder.s --semulith target/release/semulith \
  --board clockboard-lab-v0 --steps 1000 --design adder@0x60000000 \
  --simulator "/path/to/nexsim cosim examples/cosimulation/adder.sv"
```

```text
A
board run: passed, as the program says, after 18 steps; pc = 0x80000048, x10 = 0x100000
the serial port noted Notes { lost_characters: 0, empty_reads: 0, status_writes: 0, reserved_bits: 0, without_a_divisor: 2 }
accesses to the design: 3, for which the processor waited 3 steps
```

1. The name in `--design` is the name of the module.
2. NEXSIM does not read SystemVerilog alone. It starts `parseability_probe`, the parser program of the PGEN project, and finds it through `NEXSIM_SV_PARSER`.
3. The files are read once, when NEXSIM starts. After a change of the file just start the run again.
4. A mistake in the file ends the run before it begins. NEXSIM says where it is, for example `adder.sv:17:1: syntax error`, and Semulith says `the simulator has ended`.

What a file can hold grows from week to week. NEXSIM's own book has the list, on its page "Running a SystemVerilog File". The version of NEXSIM of 2026-12-29 (commit `6bfc9ea0`) takes packages and
assignments to a part of a signal. It had no arrays, structs, enums, functions, `generate` or `inout` ports yet. A module runs with the values that its parameters have in the file. What NEXSIM does not support is refused with its name, and never left out silently.

VHDL files cannot be read yet.

### In another simulator

Any program that speaks [the messages](../cosimulation.md#the-messages) can be at the other end: a wrapper around a compiled design, for example. This has been done for NEXSIM only. A good order for the work:

1. Give it the timer of the text as its first design.
2. Run `semulith-timer PROGRAM`. It compares the design with the model at every edge, first over 19 edges that the text lists one by one, then over 2,000 random steps. It names the first edge that is different.
3. Run `semulith-order PROGRAM`. It asks for [the order in which the simulator does things](../cosimulation.md#the-second-shared-design-the-order), which the timer does not show.
4. Run the program of this chapter on the board.
5. Only then take a design of your own. If there is a second description of it, `semulith-compare` runs [both side by side](../cosimulation.md#two-descriptions-of-any-design).

```sh
cargo run --release -p semulith-cosim --bin semulith-timer -- --steps 2000 --seed 1 python3 examples/cosimulation/timer.py
```

```text
timer.py 1: the example of the text agrees over 19 edges
seed 1: 2000 random steps agree over 4248 edges, with 486 reads, and the interrupt line rose 54 times
the same again: every answer is the same, word for word
```

## When it does not work

A message before the run begins, with exit status 2:

| Message | What to do |
| --- | --- |
| `it wants NAME@0x… or NAME@0x…:SOURCE` | Write the address in hexadecimal, with `0x` |
| `uart0 is there` | Take an address where the board has nothing |
| `a block of a power of 2, at a multiple of its size` | A block of 16 bytes begins at a multiple of 16 |
| `source 10: uart0 has it`, `there are 1 to 95` | Take another source |
| `… has no interrupt controller` | Leave `:SOURCE` out, or take another board |
| `… needs --assembled` | Only a board that is put together from its description can have a design |
| `no model has the name …` | `--simulator` is missing |
| `the simulator does not start` | The program is not there, or its path has a space |
| `the simulator has ended` | It ended without an answer. What it said for people is on the screen |
| `the simulator refuses (name): …` | It has no design of that name. Every code is in [the table of the messages](../cosimulation.md#rules) |
| `… has no port irq`, `rdata has 16 bits, and not 32` | See [its ports](#its-ports) |
| `nothing on the board drives its input …` | Remove the input, or give it a fixed value inside |
| `the answer breaks the rule …` | The simulator does not keep a rule of the messages. The line is the one that it said |
| `a snapshot cannot hold what is in the design` | `--snapshot` and `--resume` do not go with `--design` |

A message at the end of a run, behind `the design failed:`, with exit status 1:

| Message | What it means |
| --- | --- |
| `irq is x at edge 122` | An output had no level where it was looked at. A register without a reset is the usual reason |
| `no answer from the design in 10000 edges` | `ready` never became 1 |
| `the simulator said nothing for 60s` | It hangs, or the design runs for ever at one time |
| `the simulator has ended` | It crashed, or somebody stopped it |
| `the design ended itself at … fs` | The design called `$finish` |
| `the simulator refuses (…)` | It found a mistake while it ran |

To see every message, put a small program between the two that writes them down. This one is enough:

```python
import subprocess, sys, threading
log = open(sys.argv[1], "w")
child = subprocess.Popen(sys.argv[2:], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def back():
    for line in child.stdout:
        log.write("< " + line.decode())
        sys.stdout.buffer.write(line)
        sys.stdout.buffer.flush()
answers = threading.Thread(target=back)
answers.start()
for line in sys.stdin.buffer:
    log.write("> " + line.decode())
    child.stdin.write(line)
    child.stdin.flush()
child.stdin.close()
answers.join()
sys.exit(child.wait())
```

It is used as `--simulator "python3 record.py messages.txt /path/to/nexsim-cosim"`. The requests of a step are sent together, so their answers may stand behind all of them.

## How fast it is

Slow. That is so for every co-simulation with an exchange at each edge, and these are the numbers for this one. The program is the one above with 120 rounds in place of 5, on 2026-12-29, on a computer that was busy with other work at the same time:

| Who has the timer | One step of the board | Before `SEMULITH-CO-0007` |
| --- | --- | --- |
| the model, in Semulith itself | 0.7 of a microsecond | |
| Semulith's small simulator, in another process | 242 microseconds | 847 |
| NEXSIM, built in | 250 microseconds | 805 |
| NEXSIM, from the SystemVerilog file | 329 microseconds | 1,076 |

The two rows of NEXSIM are two versions of it, so they do not say what the file itself costs.

A board of 10 MHz has 10 million steps in a second of its own time. With NEXSIM that second takes about 42 minutes. A test of a driver with 100,000 steps takes about 25 seconds.
A session in Linux is out of reach: the one that is pinned for the second board has 4,661,850,805 steps, which would be about 13 days.

**Where the time goes.** In the run with NEXSIM's built-in timer the two programs computed for 0.6 of 3.1 seconds. The rest is the way from one process to the other and back: the computer has to wake the other process for each step.
The more other work it has, the longer that takes. When the requests still went one by one, a step took 169 microseconds at a quiet moment of 2026-12-29, and 805 at the busy one of this table.

**What has been done about it.** Semulith used to wait for each answer before the next request, five times for a step. None of the five depends on the answer to another one, so they are sent in one go now. That is the difference between the two columns.

## How it was checked

- **The link.** 490 tests in the three crates that take part. 69 mistakes were planted in the code on purpose, one at a time, and a test found each, two of them only after that test had been made stricter.
- **The timer alone.** NEXSIM's built-in timer and the model agreed over 60,000 random steps, which are 129,903 edges. Their authors did not see each other's work before.
  NEXSIM's timer in SystemVerilog and the model agreed over 30,000 random steps, 64,802 edges.
- **The timer on a board.** This chapter's program ran with the model, with NEXSIM's built-in timer and with the SystemVerilog file, with 5 rounds and with 600. The long run has 61,239 steps and 1,802 accesses.
  The console, the notes, the processor and the whole memory were the same at the end.
- **This chapter.** The timer's program and the Python file run in the tests at every commit, and have to give the lines that are printed here. The runs with NEXSIM are of 2026-12-29, with `nexsim-cosim` 0.1.0, NEXSIM's
  commit `5b9818b2` and PGEN's parser 1.0.257. They are not part of the tests, because those need no other program.

**What a passing program does not show.** Six mistakes were planted in the SystemVerilog timer, one at a time: a match that loses against a write, for example, or an interrupt that ignores its switch.
The comparison edge by edge found all six, the first at edge 3 and the last at edge 44. The program on the board noticed none of them, and wrote its five letters every time. It never does what
would have shown them. So a program on a board shows that the software and the device work together in the way that the program uses. Whether the device is right is a question for `semulith-timer`, or
for a comparison like it.

And one more thing is not shown: that the link is right for every design. Two designs have been used on a board, with one kind of access and one interrupt line.

## Limits

### Limits of the bus

| Limit | Why, and what it means |
| --- | --- |
| Only words of 4 bytes | A device with registers of 8 or 16 bits, such as a 16550 serial port, needs a wrapper in the design and a driver that uses words. No device with registers of 64 bits |
| One access at a time | The processor waits for each one, also for a write. There are no bursts and no queue |
| The design cannot begin an access | It has no way to the memory. A device with DMA, a second processor or a cache in RTL cannot stand on a board |
| No answer "error" | The bus has no signal for it, so a design cannot cause an access fault |
| One interrupt line | A device with several needs them joined inside. Interrupts that are messages are not possible |
| Fixed names of the ports | Nothing maps other names, or a standard bus such as APB, AHB or AXI. That needs a wrapper in the design |
| Nothing but the bus and the line | Pins of the device to the outside, such as a serial line or a display, stay open |

### Limits of time

| Limit | Why, and what it means |
| --- | --- |
| One clock, at the board's frequency | A design with two clocks, or with another ratio to the processor's, cannot be driven |
| The processor is not exact in its cycles | One instruction is one step, whatever it is. Semulith has no pipeline and no cache. So the number of edges between two accesses is not that of a real chip. What a program computes is right, but a measurement of its speed is not |
| The line is seen one step later | Real hardware has a delay there too, but another one |
| An access has no cost of its own | The board adds nothing for the way over a bus. An access takes as long as the design wants |
| At most five hours of simulated time | A time is a number of femtoseconds below 2^64, which is 5 hours and 7 minutes. The speed sets a much lower limit |

### Limits of the run

| Limit | Why, and what it means |
| --- | --- |
| An idle program never ends by itself | With models alone Semulith knows when nothing can come any more, and ends the run. It cannot know what a design will do. So a program that waits for ever runs until `--steps` |
| One design in a run | There is one `--design`, and one simulator with it |
| Only boards from a description | `clockboard-lab-v0` and `oddboard-lab-v0` always, `computer-lab-v0` and `virtboard-lab-v0` with `--assembled`; the last one has no interrupt controller. A board with code of its own only, such as `netboard-lab-v0`, cannot have a design |
| No snapshot | Nobody can take out what is in the design. A long run cannot be saved and continued |
| Fixed limits | 60 seconds for an answer, 10,000 edges for an access. No option changes them |
| No record of the signals | Semulith writes no wave file. NEXSIM or the script above has to do it |
| An x is an end | A real circuit goes on with some level. Here the run stops, because nobody can say which |
| The same computer | The simulator is a child process. It has all rights of the user who starts the run, so only name a program that you trust |

### Limits of the simulator at the other end

| Limit | Why, and what it means |
| --- | --- |
| What a SystemVerilog file can hold | NEXSIM's reading of files is young. Its page has the list, and it grows |
| No VHDL | NEXSIM cannot read it yet |
| PGEN's parser is needed | NEXSIM does not ship it, so it has to be built first |
| No parameters from outside | The messages have no word for them. A module has the values of its file |
| Only NEXSIM has been tried | The messages are open to every simulator, but nobody has written the other side for another one |

## What could be better

None of this is there yet.

### Faster

| Improvement | Gain | What it needs |
| --- | --- | --- |
| Several edges in one request: "go on for n cycles, but stop when an output changes" | The most for a program that seldom uses the device: n edges for one exchange | A new version of the messages, on both sides. Semulith has to know for how many steps the processor will not touch the device |
| Skip the time in which the processor sleeps | Most programs wait for most of the time | The same request, and the board's own next event |
| No second process | No waiting at all between the two. What is left is what both compute | NEXSIM has an interface for C programs. The crate of the boards allows no unsafe code, so the connection needs a place of its own and a decision |

### More kinds of designs

| Improvement | Gain | What it needs |
| --- | --- | --- |
| Accesses of 1, 2 and 8 bytes | Most real devices | One more signal for the bytes that count, and wider data |
| A description of the ports: which signal is which | A design as it is, without a wrapper | A small file beside the design, in the form of the project's other descriptions |
| Standard buses: APB first, then AHB and AXI | Blocks that are bought or published | An adapter for each, with tests against its standard |
| The design begins accesses | DMA, and processors in RTL | A second bus in the other direction, and an order for two masters |
| Several interrupt lines, several designs, several clocks | Whole subsystems | The messages allow more ports today. More clocks need new rules for the time |
| Pins to the outside | A serial port in RTL whose text appears on the console | An adapter from the pins to the board's console or network |

### Better to work with

| Improvement | Gain | What it needs |
| --- | --- | --- |
| Save and continue | Long runs, and a jump to shortly before a mistake | The same requests give the same answers, so a saved run can be repeated up to its moment. That takes as long as the first time. A real state of the design needs a new request |
| The model and the design in one run | The first difference is found at the edge where it happens, and not at the end | Both get each access, and every output is compared. `semulith-timer` does this without a board |
| A wave file with the processor's instructions beside the signals | One picture of both worlds | A writer for the signals of the cut, or the simulator's own file with our marks |
| `--messages FILE` | No script for a look at the messages | A small change of the command |
| Options for the limits | Slow designs, and quicker tests | A small change of the command |
| More boards | Designs beside the model of a real chip | A board with code of its own has to be put together from a description first |
| Parameters of a module | One file for several sizes of a device | A new word in the messages, on both sides |
| NEXSIM in the tests | A change on either side that breaks the link is found at once | A build of NEXSIM and of PGEN's parser that the tests can count on |
| A published RTL against our model of the same device | A judge for the models that comes from the maker itself | `COSIM.6`: a device whose RTL is published under a licence that allows it |
