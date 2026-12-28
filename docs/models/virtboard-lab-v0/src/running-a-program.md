# Running a program

A RISC-V program runs on this board as on the [first one](../../netboard-lab-v0/src/running-a-program.md), with one more word on the command:

```text
$ python3 scripts/run_on_board.py tick.s --board virtboard-lab-v0
...
board run: passed, as the program says, after 30012 steps; pc = 0x8000007c, x10 = 0x0
```

`tick.s` prints a dot each millisecond, three times, and says that it passed. Its text is in the board's `DOSSIER.md`. An ELF file from another tool
runs with `cargo run --release -p semulith-cli -- board run program.elf --board virtboard-lab-v0`. It must be linked to run in RAM, from
`0x8000_0000`.

## What a program should know

- **Set the serial format first.** After a reset a 16550 sends 5 data bits, so text loses its upper bits. Store `0x03` in the line control
  register at `0x1000_0003` for 8 bits. The board does what the part does; QEMU's machine hides the mistake.
- **The registers of the serial port are one byte apart and take one byte.** A wider access is an access fault.
- **Wait with `wfi`.** The timer's compare value is at `0x0200_4000`, the clock at `0x0200_bff8`, and `time` reads the same clock. 10,000 ticks are
  a millisecond of the machine's time. The compare value starts at 0, so set it before you enable the interrupt.
- **No atomic operation on a device.** `amoswap` at `msip` is an access fault, though the manual of the FU540 allows it. Use `sw`.

## The same board from its description

`--assembled` runs the program on a machine that is put together from the board's definition, instead of the model that was written for it. Both do the same, step for step. It is there to
compare the two, and the only way for a board that has no model of its own, such as `oddboard-lab-v0`.

## Programs that share the processor

When an operating system runs programs in user mode, the last lines say how often the processor's supervisor timer (`stimecmp`) took it from a program, and how often another program went on then. The
command counts that on the processor, by the page table each program runs under. It does not ask the operating system.

## Looking at the machine in the middle of a run

`--stop-at 0x80200000` ends the run before the instruction at that address, with exit code 0. `--save DIRECTORY` makes the directory and writes two files at the end of any run:
`processor.sexp` with the pc, the mode, the registers and the CSRs, and `ram.bin` with the whole RAM. A board whose RAM has a gap gets `ram-2.bin` for the part after it. The devices are not in them.

## Stopping a run and going on later

```text
$ cargo run --release -p semulith-cli -- board run system.elf --board virtboard-lab-v0 --steps 90000000000 \
    --serial-script log-in.script --snapshot-after 4000000000 --snapshot ready.snapshot
$ cargo run --release -p semulith-cli -- board run system.elf --board virtboard-lab-v0 --steps 90000000000 \
    --resume ready.snapshot --serial-script experiment.script
```

The first command stops after 4,000,000,000 steps and writes everything into a new file. The second one goes on with the next step, in another process, today or next week. What it prints and does is what the first would have
printed and done. You can go on from one file as often as you like, so a system has to start only once.

- `--steps` and `--restarts` count from the beginning of the run, not from the stop.
- What the script still had to do is in the file. When it is done, another `--serial-script` may follow, and its first `wait` looks behind what the last one found.
- The file belongs to the board, the program and the very build of the command that wrote it. Another one refuses it, and says why. So does a file that is damaged.
- The first board, `netboard-lab-v0`, has no snapshots.

## How a run ends

| What is said | When | Exit code |
| --- | --- | --- |
| `passed` | the program stored `0x5555` at `0x0010_0000` with exit status 0 | 0 |
| `failed`, or another status | the program stored another request there | 1 |
| `the program asks for a reset` | it stored `0x7777` there, and `--restarts` allows no other start | 1 |
| `stopped at` | the program came to the address of `--stop-at` | 0 |
| `stopped after` | `--snapshot-after` steps are taken, and the run is in the file | 0 |
| `ended` | the program jumps to itself or waits, and neither the processor's nor the board's timer can wake it | 0 |
| `crashed` | a trap leads to a handler that traps at its own first instruction, again and again | 1 |
| `still running` | the step budget is spent | 3 |

These forms are a promise to other programs, on every board. The first line on standard error that begins with `board run: ` and is not about a restart says how the run ended, with
one of the words above right after that. The code of a program that failed stands in `failed, as the program says, with code 7, after 58 steps`, and the status of one that ended with
another than 0 in `ended by the program with status 7, after 58 steps`.

`semulith board hardware --board virtboard-lab-v0` writes the board's hardware description, which is generated from the same definition as the machine: a program's own description of the
board can be held against it at each check. `semulith version` says which build does so.

A file or a command that cannot be used has exit code 2. Nothing runs after the store that ends the program.

`--restarts N` lets a program that asks for a reset start again, up to N times. Each start is cold: a new board, a new processor, and the file loaded again. What is outside the
machine goes on: the console text, characters that have not arrived yet, the script and the step budget.

The console shows the text as it comes, so a long run can be watched. `--serial-input TEXT` gives the program something to read. This board has no
network, so `--frames` is refused.

## Typing while the program runs

`--serial-script FILE` types at the right moment. The file has one act a line, done in order:

| Act | Meaning |
| --- | --- |
| `wait TEXT` | go on when the console has shown this text, after what the `wait` before it found |
| `at STEP` | go on when the program has taken this many steps |
| `type TEXT` | type the text and the Enter key |
| `keys HEX` | type these bytes and nothing more: `03` is Ctrl-C |

An empty line and one that starts with `#` do nothing. A program that shows what is typed shows the question before the answer, so wait for the end of the question first.
`systems/alpine-on-virtboard/session.script` is a whole session in a Linux shell.

To type yourself, name a new file with `--serial-live FILE`. The program gets each key at once, Ctrl-C too, and Ctrl-] ends the run. The file receives what you typed as a script of `at`
and `keys`, so `--serial-script FILE` gives the same run again, to the step. A Linux shell to try it in:

```text
$ python3 scripts/linux_system.py --fetch alpine-on-virtboard
$ python3 scripts/linux_system.py --build alpine-on-virtboard
$ cargo run --release -p semulith-cli -- board run generated/systems/alpine-on-virtboard/system.elf \
    --board virtboard-lab-v0 --steps 100000000000 --restarts 9 --serial-live my.script
```

The command looks at the console every 65,536 steps and never at a clock of your computer, so one program and one script always give the same run. A script that is still waiting when
the run ends says for what.
