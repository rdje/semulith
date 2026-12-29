# A design beside a model

A model says what a program sees of a device. The design of the same device, its RTL, says what each register does at each edge of the clock. An event-driven
simulator runs the design. This chapter is what Semulith and such a simulator agree on, so that the two can be compared edge by edge, and one can stand in for
the other. The work is the task tree `COSIM`.

Semulith's side is the crate `semulith-cosim`. It holds every answer of the simulator against the rules below, and has a small stand-in for the simulator, so that
its tests need no other program. NEXSIM, the first simulator meant for the other end, has checked both texts against its engine; its side is the program `nexsim-cosim`. Nothing in them is
special to it.

## The messages

### Who does what

- Semulith leads. It owns the time and the clock, and starts the simulator as a child process.
- The simulator has one design with named inputs and outputs. It answers, and never speaks first.
- Every signal of the cut belongs to one clock, which is one of the inputs.

### Form

- Requests on stdin, answers on stdout, one message a line, ASCII, fields separated by one space. Anything for people goes to stderr.
- A time is a decimal number of femtoseconds since the start, below 2^64.
- A value has one character for each bit, the highest first, out of `0 1 x z`, and always the full width.
- Each request has exactly one final line as its answer: `ok ...` or `error CODE TEXT`. Lines before it are part of the answer.
- Semulith may send several requests before it reads the answer to the first one. The simulator takes them in their order and answers each of them, also those behind an error, which it refuses until `bye`.
- It sends at most eight requests ahead, and reads all their answers before it sends the next ones. So neither side ever waits for the other one while both of them write. `hello`, `open` and `bye` are always sent alone.
- After an `error` the simulator only takes `bye`.
- A name has no space and no `=`. A design with another one is refused at `open`.
- Semulith gives the child process a time limit: a design can run for ever at one time without the simulator seeing it.

### Requests

| Request | Lines before the final one | Final line |
| --- | --- | --- |
| `hello 0` | | `ok 0 NAME VERSION` |
| `open DESIGN` | `port NAME in\|out WIDTH`, one for each | `ok` |
| `set T NAME=VALUE ...` | | `ok` |
| `run T` | `change T1 NAME VALUE`, in the order of time, then of the ports | `ok now T next T2`, `ok now T next none`, or `ok now T1 finished` |
| `get NAME ...` | `value NAME VALUE`, one for each | `ok now T` |
| `bye` | | `ok`, and the process ends with status 0 |

### Rules

1. `set T` needs a T that is not before the present time, and not before the T of an earlier `set`. It only records; `run` carries it out.
2. An input that is set at T changes after everything the design does at T by itself. Then everything at T settles again.
3. All inputs of one time change together: no process of the design sees one new and another one old.
4. `run T` does all work up to T and at T, with every delta cycle. Afterwards the time is T, also when the last event was before.
5. `change` tells only settled values: at most one line for an output and a time, and only if it differs from the last value told. The first `run` tells every output once.
6. `next` is the time of the next event of the design itself, or of the next recorded `set`. It is a hint: perhaps no output changes there.
7. `x` and `z` are told as they are. Semulith refuses one only where it samples it: before the reset they are normal.
8. The same requests give the same answers, byte for byte.
9. A design can end by itself. `run` then says `finished` with that time, which may be before T, and only `get` and `bye` are taken. An end with a failure is the error `fatal`.
10. A port is a vector of bits. An `x` or `z` for an input that cannot hold one is an error, and never becomes 0.

Codes: `version`, `syntax`, `name` (unknown), `direction` (an output was set), `width`, `past`, `limit` (the time does not fit), `unsettled` (one time never comes to rest), `state` (rule 10), `fatal`, `internal`.

### The clock and the data

Rising edge number n, from 1 on, is at E(n) = floor(n * 10^15 / hz), computed anew for each n, so that nothing adds up. At time 0 Semulith sets every input, and the clock to 0. Then it does this for each edge:

1. `run E(n)-1` and `get`: these are the outputs as they hold when the edge comes. Only here are they sampled, and from the second edge on: before the first one a design has not been reset, and its outputs may be x.
2. `set E(n) clk=1`, `run E(n)`.
3. At E(n) plus a quarter of the period: `set` of the inputs that Semulith changes because of edge n.
4. At E(n) plus half of the period: `set clk=0`.

So both sides take, at each edge, what the other one had before it. No input ever changes together with the clock.

### A bus access

Semulith's adapter does it with these messages: it sets address, data and strobe behind an edge, looks at `ready` before each following edge, and takes the data at the first one with `ready` high. It counts the edges. After a declared number of them without `ready` it is an error.

### What version 0 leaves out

- Several cycles in one request. Each cycle costs a few messages, so version 0 is slow. A request "go on for n cycles, but stop at a change of an output" can follow when the proof stands.
- Saving. A board with such a part refuses to be saved. Because of rule 8, repeating all requests leads to the same state.
- More than one clock, wires that both sides drive, and paths without a clock.

### The proof

1. A small timer with a bus port and an interrupt, described in one text that both sides build from without looking at each other: a model in Semulith, a design in the simulator.
2. A list of random accesses goes to both. Every read, every level of the interrupt and every number of cycles must agree.
3. The same list twice gives the same answers, byte for byte.
4. Mistakes are planted on either side, one at a time, and each must be found.
5. The design takes the place of the model on a board, and a program uses it.

## The first shared block: a timer

Both sides build it from this text alone: Semulith a model, NEXSIM a design. Nobody looks at the other one's work before the comparison.

### Ports

Inputs `clk` 1, `rst_n` 1, `req` 1, `we` 1, `addr` 2, `wdata` 32. Outputs `ready` 1, `rdata` 32, `irq` 1. All are 4-state, bit 0 is the lowest.

### What it holds

COUNT (32 bits), COMPARE (32), EN (1), IE (1), HIT (1), and `ready` and `rdata`, which are registers too. `irq` is HIT and IE, without a register behind it.
So an output only changes because of a rising edge of `clk`, and then in the same moment. A falling edge does nothing.

### What a rising edge does

"Before" is what a register held, or an input was, just before the edge.
1. If `rst_n` is 0: COUNT, EN, IE, HIT, `ready` and `rdata` become 0, and COMPARE becomes 0xffffffff. Nothing else happens. The reset is only looked at here: between two edges it has no effect.
2. Otherwise an access is taken if `req` is 1 and `ready` was 0 before. Then `ready` becomes 1, else it becomes 0. So `ready` is 1 for one cycle, and while it is, no access is taken.
3. `rdata` becomes, for a read that is taken, the register that `addr` names, as it was before the edge. At every other edge it becomes 0, also for a write.
4. If EN was 1 before, COUNT becomes COUNT + 1, and 0 after 0xffffffff.
5. There is a match if EN was 1, no write to COUNT is taken at this edge, and the new COUNT equals COMPARE as it was before the edge.
6. A write that is taken puts `wdata` into its register, and wins over the counting:

| addr | Register | A read gives | A write does |
| --- | --- | --- | --- |
| 0 | COUNT | COUNT | COUNT becomes `wdata` |
| 1 | COMPARE | COMPARE | COMPARE becomes `wdata` |
| 2 | CTRL | bit 0 EN, bit 1 IE, the others 0 | EN and IE become bits 0 and 1, the others are ignored |
| 3 | STATUS | bit 0 HIT, the others 0 | HIT becomes 0 if bit 0 is 1, the others are ignored |

7. A match makes HIT 1. If a write clears it at the same edge, the match wins.

What follows from this:

- A new COMPARE counts from the next edge on. If the counter reaches the old value at the edge of the write, that is a match. If the new value is what COUNT has already, that is none.
- A write to COUNT is never a match, whatever the value is.
- A write that sets EN does not count at its own edge, and one that clears it still does.
- `irq` is 1 behind an edge exactly when HIT and IE are both 1 behind it. So it rises with a match while IE is 1 or becomes 1 at the same edge, and with a write that sets IE while HIT is 1. It falls with a write that clears IE, with one that clears HIT unless a match comes at the same edge, and at a reset edge.

### What whoever uses it does

- Before the first edge no register has a value: `ready`, `rdata` and `irq` are x there, and nobody samples them. Whoever compares begins with what is behind edge 1.
- `rst_n` is 0 from the start for the first two edges, and becomes 1 a quarter of a period behind the second one. All other inputs are 0 from the start.
- For an access `req`, `we`, `addr` and `wdata` are set behind an edge and stay until `ready` was 1 before an edge. Behind that edge they may change, to the next access too.
- So an access takes two edges: the one at which it is taken, and the one before which `ready` and `rdata` can be read.

### The comparison

`semulith-timer PROGRAM` starts the program `PROGRAM`, which has to speak the messages and to have a design `timer`, and compares it with the model behind
every edge: first the example below, then 2,000 random steps, then the same steps again. Another number of steps is `--steps N`, and another program
`--seed N`. It ends with 0 if everything agrees and with 1 at the first difference, which it names by its edge.

`semulith-standin` can be at the other end. Its timer was written from this text too, but by the same hand as the model.

NEXSIM's timer was not. Its author and the model's did not see each other's work before the first comparison, on 2026-12-29. The two agreed at once, and over
60,000 random steps, which are 129,903 edges of the clock.

FSMGEN has a third one, a state machine in its own language, written from this text alone. Its authors ran `semulith-timer` with it on 2026-12-29 and report: no difference at the first comparison, none in 12 runs with 40,000 random steps in all, and three mistakes that they planted were found.

### A worked example

The inputs are those at the edge, and all the rest is what there is behind it. COMPARE is hexadecimal where it is ffffffff, all other numbers are decimal. It was computed from the rules above by a small script, not by a simulator.

| edge | rst_n req we addr wdata | ready rdata irq | COUNT COMPARE EN IE HIT |
| --- | --- | --- | --- |
| 1 | 0 0 0 0 0 | 0 0 0 | 0 ffffffff 0 0 0 |
| 2 | 0 0 0 0 0 | 0 0 0 | 0 ffffffff 0 0 0 |
| 3 | 1 1 1 1 3 | 1 0 0 | 0 3 0 0 0 |
| 4 | 1 1 1 1 3 | 0 0 0 | 0 3 0 0 0 |
| 5 | 1 1 1 2 3 | 1 0 0 | 0 3 1 1 0 |
| 6 | 1 1 1 2 3 | 0 0 0 | 1 3 1 1 0 |
| 7 | 1 0 0 0 0 | 0 0 0 | 2 3 1 1 0 |
| 8 | 1 0 0 0 0 | 0 0 1 | 3 3 1 1 1 |
| 9 | 1 1 0 0 0 | 1 3 1 | 4 3 1 1 1 |
| 10 | 1 1 0 0 0 | 0 0 1 | 5 3 1 1 1 |
| 11 | 1 1 1 3 1 | 1 0 0 | 6 3 1 1 0 |
| 12 | 1 1 1 3 1 | 0 0 0 | 7 3 1 1 0 |
| 13 | 1 1 1 1 10 | 1 0 0 | 8 10 1 1 0 |
| 14 | 1 1 1 1 10 | 0 0 0 | 9 10 1 1 0 |
| 15 | 1 1 1 3 1 | 1 0 1 | 10 10 1 1 1 |
| 16 | 1 1 1 3 1 | 0 0 1 | 11 10 1 1 1 |
| 17 | 1 0 0 0 0 | 0 0 1 | 12 10 1 1 1 |
| 18 | 1 1 0 3 0 | 1 1 1 | 13 10 1 1 1 |
| 19 | 1 1 0 3 0 | 0 0 1 | 14 10 1 1 1 |

At edge 8 the counter reaches 3. At edge 9 a read of COUNT gives 3, what it was before. At edge 15 a write clears HIT, and the counter reaches 10 at the same edge: the match wins.

NEXSIM's timer in SystemVerilog agrees too, since 2026-12-29: 30,000 random steps, 64,802 edges.

## The second shared design: the order

Most rules can be held against each answer, and `semulith-cosim` does that. Rules 2 and 3 cannot: a simulator that gives the design one input before the other, or an input before the design's own work, still gives answers of the right form.
The design `order` makes it visible. Its text is `examples/cosimulation/order.sv`:

```systemverilog
{{#include ../../../../examples/cosimulation/order.sv:4:}}
```

`semulith-order PROGRAM` asks the simulator that has it. It changes `a` and `b` 200 times at one time, in one request or in two, also when `beat` rises, and `apart` has to stay 0. Then it changes `d` 200 times exactly when `beat` rises: `taken`
has to have the old value and `follows` the new one. At the end it changes `a` alone, so that a design that sees nothing is found out too.

```text
nexsim 0.1.0: 200 times two inputs changed at one time, and nobody saw one without the other
nexsim 0.1.0: 200 times an input changed when the design's own clock rose, and came behind it
```

It ends with 0 if both rules are kept, with 1 if one is not, and with 3 if the simulator fails. These two lines are of 2026-12-29.

## Two descriptions of any design

`semulith-timer` knows the timer and nothing else. `semulith-compare` knows no design at all: it starts two simulators that both have one of the same name, gives both the same random inputs, and compares their outputs just before each edge of the clock. So a model
can be held against its RTL, a source against what a tool has made of it, or the same file in two simulators. Neither side needs a board.

```sh
cargo build --release -p semulith-cosim
target/release/semulith-compare timer --a "python3 examples/cosimulation/timer.py" --b target/release/semulith-standin --reset rst_n --steps 2000
```

```text
a: timer.py 1
b: semulith-standin 0.1.0
inputs: clk rst_n req we addr[2] wdata[32]
compared: ready rdata[32] irq
seed 1: the two are the same at 1998 edges
  ready changed 970 times
  rdata changed 244 times
  irq changed 12 times
```

It ends with 0 if every output was the same at every edge. A line for each output says how often it changed, because an output that never changes has not been tested.

Here the second timer never interrupts (`--b "target/release/semulith-standin deaf 0"`). The run stops at the first difference with exit status 1, and shows this edge and the three before it: the inputs that both got, and the outputs, with a star at the one that differs.

```text
a: timer.py 1
b: semulith-standin 0.1.0
inputs: clk rst_n req we addr[2] wdata[32]
compared: ready rdata[32] irq
seed 1: the two differ just before edge 496
edge 493: rst_n=1 req=1 we=1 addr=0x2 wdata=0xffffffff
    ready = 0
    rdata = 0x0
    irq = 0
edge 494: rst_n=1 req=0 we=1 addr=0x2 wdata=0x0
    ready = 1
    rdata = 0x0
    irq = 0
edge 495: rst_n=1 req=0 we=1 addr=0x1 wdata=0x0
    ready = 0
    rdata = 0x0
    irq = 0
edge 496: rst_n=1 req=0 we=1 addr=0x1 wdata=0x0
    ready = 0
    rdata = 0x0
  * irq = 1 in a, 0 in b
```

The difference is seen where an output shows it. What caused it can have happened long before: a register that was written wrongly shows nothing until it is read.

| Option | What it says | Without it |
| --- | --- | --- |
| `--a "PROGRAM …"`, `--b "PROGRAM …"` | The two simulators. The words are divided at spaces, so a path cannot have one | they are needed |
| `--reset NAME` | This input is the reset, and is on while it is 0. `NAME:1` is on while it is 1. It is held for the first two edges, and now and then for one or two later | no input is special |
| `--clock NAME` | This input is the clock | `clk` |
| `--steps N` | So many edges | 20,000 |
| `--seed N` | Another number gives other inputs, the same number the same ones | 1 |
| `--hertz N`, `--limit SECONDS` | The clock's frequency, and how long a simulator may be silent | 16,000,000 and 20 |

**The ports.** Both sides must have the same inputs, with the same widths. The outputs that both have are compared, and the others are named at the start. So registers can be compared too: give them to both designs as more outputs, with the same names.

**An unknown bit** is the same as an unknown bit, and as nothing else. With `--reset` the comparison begins behind the first reset, because what a register has before that depends on the simulator.

**The inputs are not quite random.** A counter of 32 bits would never meet a random number. So a wide input often gets what an output or another input had at the edge before, or a number near it, and else a small number, a very large one, a single 1, or any. A single bit is
mostly 0 for 32 edges, then perhaps mostly 1.

**What it cannot do.** It does not know which side is right. It does not keep the rules of a bus: a request can go away before its answer. Both sides have to agree on that too, or the design needs a small wrapper that keeps the rule. And a run without a difference is no proof. We planted 18 mistakes in
the timer, one at a time. With 2,000 edges and one seed, a mistake was found 84 times in 100, and with 20,000 edges 99 times in 100. With 20,000 edges and four seeds, every mistake was found. So give it several seeds.

## A design on a board

A program on a processor of Semulith can use such a design like any other device. [The next chapter](cosimulation/on-a-board.md) shows how, step by step, with its limits and with what could be better.
