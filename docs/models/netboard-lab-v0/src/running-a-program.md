# Running a program

Any RISC-V program can run on the board, from an assembly file or from an ELF file that another tool made.

## From an assembly file

```text
# hello.s — print "Hi!" and a new line on the serial port, then stop.
      lui   x5, 0x10010           # the serial port
      addi  x6, x0, 1
      sw    x6, 0x08, x5          # turn the transmitter on
      lui   x7, 0xA217
      addi  x7, x7, -1720         # "Hi!\n", first character lowest: 0x0A216948
next: lw    x6, x5, 0x00          # negative while the queue is full
      blt   x6, x0, next
      andi  x8, x7, 0xFF
      sw    x8, 0x00, x5
      srli  x7, x7, 8
      bne   x7, x0, next
done: jal   x0, done
```

```text
$ python3 scripts/run_on_board.py hello.s
Hi!
board run: ended after 30 steps; pc = 0x8000002c, x10 = 0x0
```

The project's own assembler reads the file, so the operands are written as in the board's
[firmware probes](the-probes.md), which are longer examples: `lw x6, x5, 0x18` and `sw x6, 0x18, x5`.

## From an ELF file

```text
$ cargo run --release -p semulith-cli -- board run program.elf
```

The program must be linked to run in RAM, from `0x8000_0000` ([The generated map](the-map.md)). It starts in machine mode with every
register zero: there is no boot loader and no operating system on this board.

## What goes in and what comes out

| Option | Meaning |
| --- | --- |
| `--board NAME` | `netboard-lab-v0`, this board, unless it is given; `virtboard-lab-v0` is the second one |
| `--serial-input TEXT` | what arrives on the serial port |
| `--serial-script FILE` | what arrives there and when, by what the console shows: [the acts](../../virtboard-lab-v0/src/running-a-program.md#typing-while-the-program-runs) |
| `--serial-live FILE` | you type while the program runs, and the new file receives a script that gives the run again |
| `--frames FILE` | the network frames that arrive, one a line in hexadecimal, from the destination address to the end of the data; the wire fills a short one and adds its check sequence; `#` starts a comment |
| `--steps N` | the step budget, 100,000,000 unless it is given |

Standard output has the program's console text and nothing else. Standard error says how the run ended, every frame the program sent,
what was left over (characters never sent, serial input or frames never read), and what the devices noted, such as a character that
was lost or a divisor the serial port's manual rules out.

The inputs are written before the run, so the same command always gives the same run. What is typed live is written down with its step, and that script gives the run again.

## How a run ends

The board cannot switch itself off, so a run ends when nothing more can happen on it.

| What is said | When | Exit code |
| --- | --- | --- |
| `ended` | the program jumps to itself or waits, and no interrupt can come: the only one that comes by itself is the processor's own timer | 0 |
| `crashed` | a trap leads to a handler that traps at its own first instruction, again and again, as when no handler was set; the trap that began it is named with its place | 1 |
| `still running` | the step budget is spent | 1 |

A file that cannot be read, is no RISC-V ELF or lies outside RAM is refused, with exit code 2. So is one whose parts overlap, or whose
start address is in none of them, as when it was linked for one address and loaded at another.

`semulith board probe` runs the four firmware probes and prints what each found.
