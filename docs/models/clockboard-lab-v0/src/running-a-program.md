# Running a program

A program runs on this board as on the [second one](../../virtboard-lab-v0/src/running-a-program.md), and that page describes the command and the ways a run
ends. This page is about the clock.

This program sleeps until an alarm rings, a millisecond after it started. Then it says `ok` and passes:

```text
# hello-clock.s: sleep on clockboard-lab-v0 until an alarm rings, say "ok", and say that the program passed.
      lui   x5, 0x101             # the clock
      lui   x6, 0xc000            # the interrupt controller
      addi  x7, x0, 1
      sw    x7, 44, x6            # source 11 has priority 1
      lui   x8, 0xc002
      lui   x9, 0x1
      addi  x9, x9, -2048
      sw    x9, 0, x8             # and is enabled for machine mode: bit 11
      csrrs x0, mie, x9           # so is the processor's external interrupt
      sw    x7, 0x10, x5          # the alarm may ask for an interrupt
      lwu   x10, x5, 0x00         # TIME_LOW first: it keeps the high half
      lwu   x11, x5, 0x04         # TIME_HIGH
      slli  x11, x11, 32
      or    x10, x10, x11         # now, in nanoseconds since 1970
      lui   x12, 0xf4
      addi  x12, x12, 0x240       # 1,000,000: a millisecond later
      add   x10, x10, x12
      srli  x11, x10, 32
      sw    x11, 0x0c, x5         # ALARM_HIGH first
      sw    x10, 0x08, x5         # ALARM_LOW sets the alarm
      wfi                         # it wakes, and takes no trap: mstatus.MIE is 0
      lui   x8, 0xc200
      lw    x13, x8, 4            # claim: 11
      sw    x0, 0x1c, x5          # CLEAR_INTERRUPT, and only then
      sw    x13, 4, x8            # complete
      lui   x5, 0x10000           # the serial port
      addi  x6, x0, 0x83
      sb    x6, 3, x5             # LCR: 8 data bits, and the divisor next
      addi  x6, x0, 2
      sb    x6, 0, x5             # the divisor: 115,200 baud
      sb    x0, 1, x5
      addi  x6, x0, 3
      sb    x6, 3, x5             # LCR: 8 data bits
      addi  x7, x0, 0x6f          # "o"
      jal   x1, send
      addi  x7, x0, 0x6b          # "k"
      jal   x1, send
      lui   x8, 0x100             # the test device
      lui   x9, 0x5
      addi  x9, x9, 0x555
      sw    x9, 0, x8             # passed
send: lbu   x6, x5, 5             # LSR
      andi  x6, x6, 0x20          # may the next character come?
      beq   x6, x0, send
      sb    x7, 0, x5
      jalr  x0, x1, 0
```

```text
$ python3 scripts/run_on_board.py hello-clock.s --board clockboard-lab-v0
ok
board run: passed, as the program says, after 10121 steps; pc = 0x800000a4, x10 = 0x18f4803dffd24428
```

10,000 of the steps are the millisecond, and `x10` holds the time of the alarm.

An ELF file from any other tool runs the same way: `cargo run --release -p semulith-cli -- board run program.elf --board clockboard-lab-v0`. It is linked at
`0x8000_0000`.

## The date

```text
the date = 2026-12-25 12:52:35 UTC + 100 ns for each tick of mtime
```

That holds until the program writes one of the two clocks. The 39,984th step of a program is the first that finds the next high half, `0x18f4803e`. A program that
wants to meet that moment waits for a `mtime` a little before 39,983 and reads the time in a loop. It should not print before: at 115,200 baud a character takes 868
steps.

## What goes wrong first

- **It reads `TIME_HIGH` first.** The register gives the half that the last read of `TIME_LOW` kept. Before any such read that is 0, so the first date is in 1970.
- **It writes `ALARM_LOW` first.** That write sets the alarm, with the high half of before. After a reset it is 0, so the alarm lies in the past and rings at once.
- **It completes before it clears.** The line is still high, and the controller asks again at once.
- **It expects a reset to set the time back.** The clock goes on, and `mtime` begins with 0.
- **It never let the alarm ask.** With `IRQ_ENABLED` 0 an alarm rings and nobody hears it. A program that waits for it then waits for ever, and the command says that
  the run has ended.

## Runs that stop and go on

`--snapshot`, `--resume` and `--restarts` work here too. A snapshot has the date and the alarm, and `--snapshot` says how many steps are left to it. With `--restarts` a
program that asks the test device for a reset finds the clock where it was.
