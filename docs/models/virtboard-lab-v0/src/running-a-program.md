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
  a millisecond of the machine's time.

## How a run ends

| What is said | When | Exit code |
| --- | --- | --- |
| `passed` | the program stored `0x5555` at `0x0010_0000` with exit status 0 | 0 |
| `failed`, or another status, or a reset asked for | the program stored another request there | 1 |
| `ended` | the program jumps to itself or waits, and neither the processor's nor the board's timer can wake it | 0 |
| `crashed` | a trap leads to a handler that traps at its own first instruction, again and again | 1 |
| `still running` | the step budget is spent | 1 |

A file or a command that cannot be used has exit code 2. Nothing runs after the store that ends the program.

The console shows the text as it comes, so a long run can be watched. `--serial-input TEXT` gives the program something to read. This board has no
network, so `--frames` is refused.
