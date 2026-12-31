# The commands

Every command of `semulith`, and every option. A test holds this page to the program: a command, an option or a board that is missing here, or that the program does not have, is refused.

An option that takes a value can be written `--steps 3` or `--steps=3`. A command that cannot run says why and ends with exit status 2.

| To do this | Use |
| --- | --- |
| run a program on a board | [`semulith board run`](#semulith-board-run) |
| get a board's addresses and interrupts, for another program | [`semulith board hardware`](#semulith-board-hardware) |
| check that a board works | [`semulith board probe`](#semulith-board-probe) |
| see every step of a program on a processor alone | [`semulith run`](#semulith-run) |
| see how the project finds mistakes | [`semulith demo`](#semulith-demo) |
| know which build this is | [`semulith version`](#semulith-version) |

## `semulith board run`

`semulith board run program.elf` runs a program on a board. What the program writes to its serial port goes to standard output, and everything else to standard error.

| Option | Meaning |
| --- | --- |
| `--board NAME` | the board; `netboard-lab-v0` if there is none |
| `--steps N` | the most instructions that may run, 100,000,000 if there is none |
| `--serial-input TEXT` | a text that arrives at the serial port from the start |
| `--serial-script FILE` | what is typed there, and when. For `microbit-v2-lab-v0` also what a hand does: `press a`, `release a`, `tilt -1000 0 0`, `pause 100` |
| `--serial-live FILE` | you type; the new file gets a script that gives the same run again |
| `--serial-rate N` | the bits a second at which the terminal of `uno-r3-lab-v0` sends and reads; 9600 if you say nothing |
| `--frames FILE` | what arrives at the Ethernet chip of `netboard-lab-v0`: a frame in each line, in hexadecimal |
| `--disk FILE` | the disk of `computer-lab-v0`; the file has the changes when the run has ended |
| `--disk-read-only FILE` | the same, and no program can write it |
| `--by-radio FILE` | the program of a second `microbit-v2-lab-v0` that is in reach of the first one's radio |
| `--save-data FILE` | where the file goes that a computer would see on a `microbit-v2-lab-v0` after the run: what a program kept with `log` |
| `--other-machine COMMAND` | a program that is at the other end of the network of `computer-lab-v0` |
| `--network-record FILE` | write down each packet that passes there |
| `--network-replay FILE` | play such a recording again, without the other program |
| `--restarts N` | how often a program may ask for a reset and start again; never if there is none |
| `--boot-rom FILE` | the boot program of a real chip for `pico-lab-v0`, 16,384 bytes, instead of the project's own |
| `--console uart\|usb` | where the text of a program for `pico-lab-v0` is read: at its serial port, as if there is none, or at its USB cable |
| `--stop-at ADDRESS` | end the run before the instruction at this address, as `0x80000014` |
| `--save DIRECTORY` | when the run ends, write the registers and the memory into this new directory |
| `--snapshot-after N` | stop after so many instructions; goes with `--snapshot` |
| `--snapshot FILE` | the new file that the whole computer goes into |
| `--resume FILE` | go on from such a file |
| `--assembled` | put the board together from its description instead of using the model written for it; the two do the same |
| `--design NAME@ADDRESS[:SOURCE]` | put a design beside the board, at an address where the board has nothing, with its interrupt at this source |
| `--simulator COMMAND` | the simulator that the design runs in; without it, the project's own model of the design runs |

The exit status is 0 if the program ended or passed or the run stopped where you asked, 1 if it failed or crashed, and 3 if its instructions were spent. These options do not go together:

- a snapshot, and `netboard-lab-v0`, a design, `--other-machine` or `--network-record`;
- `--resume`, and `--serial-input` or `--network-replay`: what they gave is in the file already;
- `--snapshot`, and `--save`;
- `--network-replay`, and one of the other two options of the network;
- `--design`, and one of the first three boards without `--assembled`;
- `--restarts`, and `netboard-lab-v0`, which no program can reset;
- a snapshot, `--save` or `--restarts`, and a [board with a microcontroller](microcontrollers.md).

[Co-simulation](../plan/cosimulation/on-a-board.md) has a whole run with a design. The page "Running a program" in the books of `virtboard-lab-v0` and `computer-lab-v0`, in `docs/models/`, has the acts of a script, the messages at the end of a run, and what the
program at the other end of the network has to say.

## `semulith board hardware`

Writes the board's description to standard output: its memory, its devices with their addresses, and its interrupts. The machine is made from the same source, so another program can hold its own idea of
the board against it.

| Option | Meaning |
| --- | --- |
| `--board NAME` | the board; it has to be there |

## `semulith board probe`

Runs the small test programs that belong to a board, and says for each whether it passed. `oddboard-lab-v0`, `clockboard-lab-v0` and the boards with a microcontroller have none here. The exit status is 0 if all passed, and 1 otherwise.

| Option | Meaning |
| --- | --- |
| `--board NAME` | the board; `netboard-lab-v0` if there is none |

## `semulith board simulator`

Is a simulator itself, for `--simulator`: it answers on its standard input and output for the designs that are written in Rust in this project. It takes nothing.

## `semulith run`

`semulith run program.elf` runs a program on a processor with nothing but memory, and prints each step: the address, the instruction, and the registers that changed. On `rv64i-lab-v0` the run ends at the first
trap. On `rv64gc-lab-v0` a trap goes to the program's own handler.

| Option | Meaning |
| --- | --- |
| `--profile NAME` | the processor: `rv64i-lab-v0`, which is small and the one if there is none, or `rv64gc-lab-v0`, which is the one on the boards |
| `--steps N` | the most instructions that may run, 1,000,000 if there is none |
| `--base ADDR` | where the memory begins, `0x80000000` if there is none |
| `--size BYTES` | how large it is, 2 GiB if there is none |
| `--trace-stores` | print each store into memory too, after the steps |
| `--trace-walks` | print each read of a page table too; `rv64gc-lab-v0` only |
| `--events FILE` | write everything that passed between the processor and the memory into a file; `rv64gc-lab-v0` only |

The exit status is 0 at a trap and when the instructions are spent: both are what the program did, and no mistake of the model.

## `semulith events summary`

`semulith events summary run.jsonl` reads a file of `--events` and says who talked to whom, how often, and which traps came. It takes no option.

## `semulith events chrome-trace`

`semulith events chrome-trace run.jsonl` turns the same file into one that Perfetto or `chrome://tracing` shows as a picture over time. It takes no option.

## `semulith demo`

Runs one of the project's small test programs, prints each step, and compares the result with what was written down for it. With `--mutate` the processor has a mistake in it on purpose, and the command shows
the first step at which that is seen. Without `--guest` it lists the names of both.

| Option | Meaning |
| --- | --- |
| `--profile NAME` | the processor, as for `semulith run` |
| `--guest NAME` | the test program; it has to be there |
| `--mutate NAME` | the mistake |
| `--json` | the same as data; `rv64i-lab-v0` only |

The exit status is 1 if the result is not the expected one. With a mistake in the processor that is what should happen.

## `semulith bundle`

Writes a run of a test program to standard output, with everything that it depends on, so that it can be repeated anywhere.

| Option | Meaning |
| --- | --- |
| `--profile NAME` | the processor |
| `--guest NAME` | the test program; it has to be there |
| `--mutate NAME` | a mistake in the processor |

## `semulith replay`

`semulith replay run.json` repeats such a run and compares it step by step. The exit status is 0 if both are the same.

| Option | Meaning |
| --- | --- |
| `--profile NAME` | the processor |

## `semulith snapshot`

`semulith snapshot program.elf --at 1000` stops a program of `semulith run` in the middle, and writes the processor and the memory to standard output. For a program on a board use `--snapshot` of
[`semulith board run`](#semulith-board-run).

| Option | Meaning |
| --- | --- |
| `--at N` | after how many instructions; it has to be there |
| `--profile NAME` | the processor |
| `--steps N` | the most instructions that may run; not below `--at` |
| `--base ADDR` | where the memory begins |
| `--size BYTES` | how large it is; at most 64 MiB for `rv64gc-lab-v0` |

## `semulith resume`

`semulith resume program.json` goes on from there, and prints the steps as `semulith run` does.

| Option | Meaning |
| --- | --- |
| `--profile NAME` | the processor |

## `semulith reduce`

Takes a test program and a mistake that it finds, and leaves out instructions as long as the program still finds the mistake at the same step.

| Option | Meaning |
| --- | --- |
| `--profile NAME` | the processor |
| `--guest NAME` | the test program; it has to be there |
| `--mutate NAME` | the mistake; it has to be there |
| `--evaluations N` | how many shorter programs may be tried, from 2 to 512; `rv64gc-lab-v0` only |

## `semulith bench`

Measures how fast the interpreter of `rv64i-lab-v0` is on this computer, with four kinds of work.

| Option | Meaning |
| --- | --- |
| `--iterations N` | how often each kind of work is repeated in a run, 10,000 if there is none |
| `--reps R` | how many runs are measured, 12 if there is none |
| `--warmup W` | how many runs come before them and do not count, 2 if there is none |

## `semulith check-examples`

Checks the project's own example records in `examples/` against their rules. It is for people who work on SEMULITH.

| Option | Meaning |
| --- | --- |
| `--root DIR` | the project's directory, if it is not the current one |

## `semulith version`

Prints the version and the SHA-256 of the program itself. It takes nothing.

## The scripts beside the command

| Script | What it does |
| --- | --- |
| `scripts/run_on_board.py FILE.s` | turns a text with instructions into a program and runs it on a board; it takes the options of `semulith board run` |
| `scripts/linux_system.py` | fetches, builds and runs a whole Linux: `--fetch`, `--build` and `--run`, each with a name from `systems/` |
| `scripts/linux_network.py --pcap` | turns a recording of the network into a file for Wireshark |
