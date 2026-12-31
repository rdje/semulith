# First steps

SEMULITH runs programs on computers that exist only as models. You give it a program and the name of a board. It runs the program on that board, one instruction after the
other, shows what the program writes to its serial port, and says how the run ended.

This chapter goes from nothing to a program of your own on a board, and then to Linux. [The commands](commands.md) has every command with every option.

## 1. Build the command

You need Git, Python 3 and Rust. The repository names its version of Rust, and `rustup` fetches that one by itself.

```sh
make refs vendor sources
cargo build --release -p semulith-cli
```

The first line is needed once, and it needs the network. `refs` fetches the official tables of the RISC-V instructions, `vendor` the few libraries that the project uses, and `sources` writes the parts of
the program that are made from those tables. Such parts are not in the repository, so without this line the second one stops and says what is missing.

The command is then `target/release/semulith`. It needs nothing else, and you can copy it to another place.

```sh
target/release/semulith version
```

This prints the version, and the SHA-256 of the program itself: two people with the same number have the same SEMULITH.

## 2. Run a first program

`examples/first-steps/hello.s` is a program for `virtboard-lab-v0`:

```text
{{#include ../../../../examples/first-steps/hello.s}}
```

```sh
python3 scripts/run_on_board.py examples/first-steps/hello.s \
  --semulith target/release/semulith --board virtboard-lab-v0
```

```text
Hi!
board run: passed, as the program says, after 17 steps; pc = 0x80000044, x10 = 0x0
the serial port noted Notes { lost_characters: 0, empty_reads: 0, status_writes: 0, reserved_bits: 0, without_a_divisor: 4 }
```

The first line is the program's own. The second one says how the run ended: the program told the board's test device that it passed, after 17 instructions. The third one
comes from the serial port, which counts what a program should not do. This one never set the speed of the port, and the model forgives that.

`run_on_board.py` turns the text into a program file, `target/board-programs/hello.elf`, and starts `semulith board run`. It passes all options but `--semulith` on. It knows the project's
own spelling of the instructions: the operands of `sb x6, 0, x5` are the value, the offset and the address.

**See what the port does.** Remove the two lines that switch on its queue, and run the program again. Only `H` comes out, and the last line has `lost_characters: 3`. A serial port needs time for
each character, and one that comes too early is lost. The model does what the part does.

## 3. Run a program of your own

Any tool that makes RISC-V programs will do. The program is an ELF file, linked to the address where the memory for programs begins:

```sh
target/release/semulith board run program.elf --board virtboard-lab-v0
```

A program that never ends stops after 100,000,000 instructions, or after as many as `--steps N` says. The exit status says how it went:

| Exit status | What happened |
| --- | --- |
| 0 | the program ended or passed, or the run stopped where you asked it to |
| 1 | it failed or crashed |
| 2 | nothing ran: an option, a file or a name is wrong, and the message says which |
| 3 | the instructions are spent, and the program was still running |

## 4. Choose a board

| Board | What it has | Programs begin at |
| --- | --- | --- |
| `netboard-lab-v0` | a serial port and an Ethernet chip; the board when you name none | `0x8000_0000` |
| `virtboard-lab-v0` | a serial port, a timer, and a way to say "passed"; boots Linux | `0x8000_0000` |
| `computer-lab-v0` | the same with an interrupt controller, a disk and a network card; boots Linux from the disk | `0x8000_0000` |
| `oddboard-lab-v0` | about the parts of `virtboard-lab-v0` and an interrupt controller, all at unusual addresses, to find software that takes too much for granted | `0x4000_0000` |
| `clockboard-lab-v0` | a serial port, a timer, an interrupt controller and a clock with the date and an alarm | `0x8000_0000` |
| `hifive1b-lab-v0` | SiFive's HiFive1 Rev B, with a microcontroller of 32 bits, three lights and a serial port | `0x2001_0000`, in the flash memory |
| `pico-lab-v0` | the Raspberry Pi Pico, with two Arm processors, a light, a button and a serial port | `0x1000_0000`, in the flash memory |
| `pico-2-lab-v0` | the Raspberry Pi Pico 2 with its two RISC-V processors, a light, a button and a serial port | `0x1000_0000`, in the flash memory |
| `uno-r3-lab-v0` | the Arduino UNO R3, with a processor of eight bits, a light, a button and a serial port | `0`, in the program memory |
| `microbit-v2-lab-v0` | the micro:bit V2, with an Arm processor, 25 lights, two buttons, a motion sensor and a serial port | `0`, in the flash memory |

The first five have the same processor, `rv64gc-lab-v0`, with 64 bits, and [Boards with a microcontroller](microcontrollers.md) is about the others. Each of the five has a book of its own in `docs/models/`, with its address map and what a program should know. A program for one of them
does not run on each of the others: on `netboard-lab-v0` the program above crashes at its first `sb`, because the serial port is somewhere else there, and the command says so.

## 5. Give the program something to read

- `--serial-input TEXT` sends a text to the serial port from the start.
- `--serial-script FILE` types when the program asks: `wait login:` and then `type root`.
- `--serial-live FILE` lets you type yourself. `Ctrl-]` ends the run. The file gets what you typed, and gives you the same run again.
- `--disk FILE` puts a disk into `computer-lab-v0`. The file is the disk, sector for sector.

## 6. Boot Linux

```sh
python3 scripts/linux_system.py --fetch alpine-on-virtboard
python3 scripts/linux_system.py --build alpine-on-virtboard
target/release/semulith board run generated/systems/alpine-on-virtboard/system.elf \
  --board virtboard-lab-v0 --steps 100000000000 --restarts 9 --serial-live my.script
```

The first line downloads Alpine Linux and checks each file, the second one puts it together, and the third one starts it with your keyboard as its console. `systems/` has three more, all
for `computer-lab-v0`: one that starts from a disk, one with a network, and one that compiles a C program and keeps a database.

Give it time. The first 200,000,000 instructions took 16 seconds on an Apple M4 Pro that had other work to do, and the session that the project has pinned for this system, from the start over a
login to the end, has 4,661,850,805 of them.

## 7. Look closer

- **Stop somewhere.** `--stop-at ADDRESS` ends the run before the instruction at that address, and `--save DIRECTORY` writes down the processor's registers and the memory.
- **Go on later.** `--snapshot-after N --snapshot FILE` keeps the whole computer in a file, and `--resume FILE` goes on from there, as if nothing had happened.
- **See each instruction.** `semulith run` runs a program on a processor alone, without a board, and prints every step.
- **Put a design beside a board.** A part can live in another simulator while the board runs: [Co-simulation](../plan/cosimulation/on-a-board.md).

## What does not work yet

- The command runs programs for RISC-V with 64 bits, for the HiFive1, for the Raspberry Pi Pico and the Pico 2, for the Arduino UNO and for the micro:bit V2. The other processors in [The models](../models.md) have no board that the command knows.
- It is a model that is made to be right and to be read. It is much slower than a real computer.
- Nothing here is connected to your own network. The other end of the network card is a program that you name, or nobody.
- The boards follow no real board to the last detail. Each board's book says what it leaves out.
