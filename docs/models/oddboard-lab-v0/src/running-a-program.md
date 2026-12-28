# Running a program

A program runs on this board as on the [second one](../../virtboard-lab-v0/src/running-a-program.md), and that page describes the command and the ways a run
ends. This page is about what is different here.

This program says `ok` and passes:

```text
# hello-odd.s: say "ok" on oddboard-lab-v0, then say that the program passed.
      lui   x5, 0xb000            # the serial port, its registers 4 bytes apart
      addi  x6, x0, 0x83
      sw    x6, 0x0c, x5          # LCR: 8 data bits, and the divisor next
      addi  x6, x0, 13
      sw    x6, 0x00, x5          # the divisor: 115,385 baud from 24 MHz
      sw    x0, 0x04, x5
      addi  x6, x0, 3
      sw    x6, 0x0c, x5          # LCR: 8 data bits
      addi  x7, x0, 0x6f          # "o"
      jal   x1, send
      addi  x7, x0, 0x6b          # "k"
      jal   x1, send
      lui   x8, 0x9000            # the test device
      lui   x9, 0x5
      addi  x9, x9, 0x555
      sw    x9, 0, x8             # passed
send: lw    x6, x5, 0x14          # LSR
      andi  x6, x6, 0x20          # may the next character come?
      beq   x6, x0, send
      sw    x7, 0x00, x5
      jalr  x0, x1, 0
```

```text
$ python3 scripts/run_on_board.py hello-odd.s --board oddboard-lab-v0
ok
board run: passed, as the program says, after 348 steps; pc = 0x40000040, x10 = 0x0
```

The first 43 of the 348 steps are the boot program's.

A system that waits for its next interrupt never ends by itself. Give it `--steps N`: its run has exit status 3 when they are spent, and 1 only if it failed or crashed.
`semulith board hardware --board oddboard-lab-v0` writes the board's hardware description, from the same definition as the machine, for a check against your own.

An ELF file from any other tool runs the same way: `cargo run --release -p semulith-cli -- board run program.elf --board oddboard-lab-v0`. It is linked at
`0x4000_0000`, where the RAM for programs begins, and has 16 MiB up to the gap.

## What goes wrong first

A program that comes from `virt` or from the [third board](../../computer-lab-v0/src/running-a-program.md) mostly stops at one of these.

- **Its stack is not where it thinks.** Every register but `a0`, `a1` and `t0` holds all ones at the start, so a program that uses `sp` without setting it
  traps, and the trap goes to a jump to itself in the boot memory.
- **Its traps go to the supervisor.** `mideleg` and `medeleg` are set already. That matters as soon as the program leaves machine mode.
- **The serial port answers at every fourth byte only.** An access that begins between two registers is an access fault.
- **It reads the interrupt controller's machine context as context 0.** Here that is context 1.
- **It is interrupted once more.** The timer's level falls 20 steps after `mtimecmp` is written, so a short handler returns into the same interrupt.
- **It waits for the time in a loop with a limit.** `mtime` moves once in 1,024 steps.

## Two parts of memory

`--save DIRECTORY` writes the first part of RAM into `ram.bin` and the part after the gap into `ram-2.bin`. In the parts that nobody wrote, each word holds the
complement of its own address, so a wrong value in a register often says where it came from.
