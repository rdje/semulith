# DOSSIER — `virtboard-lab-v0` (EXPERIMENTAL)

The second board: one **`rv64gc-lab-v0`** hart, 128 MiB of RAM and three devices. It is the first with a clock of its own, so a program on it
can be interrupted by a timer, and the first on which a program can say that it has finished. Opened by `P5-BOARD.15` (`2026-12-24`,
[`docs/tasks/P5-BOARD.md`](../../docs/tasks/P5-BOARD.md)) for [archogen](../../docs/ARCHOGEN_INTEGRATION.md)'s first machine. Its addresses are those
of QEMU's RISC-V `virt` machine, from which that target is described.

> **Claim scope.** EXPERIMENTAL. The board is defined, judged against the processor's contract, and runs programs from Rust
> (`crates/semulith-board/src/virtboard.rs`). `semulith board run` runs a file on it. It is not QEMU's machine: it has
> none of that machine's other devices, and a table below lists the differences found so far. No decision releases it: `make generated` writes the gate's report,
> `generated/profiles/virtboard-lab-v0/BOARD-REPORT.md`, from [`board-gate.sexp`](board-gate.sexp) and the board's records, and two of its five questions are open.

## The canonical definition

[`board.sexp`](board.sexp) is the source, checked against [`schema/board.sexp`](../../schema/board.sexp). It pins each part by version and digest.

| Part | Unit | Its source |
| --- | --- | --- |
| processor | `rv64gc-lab-v0` version 3, contract `rv64gc-lab-env-v7` | its own dossier |
| `uart0`, the serial port | `tl16c550c-lab-v0` | TI's data sheet `SLLS177I` |
| `clint0`, the timer and the software interrupt | `sifive-clint-lab-v0` | FU540-C000 manual v1p5, chapter 9 |
| `test0`, by which a program ends its run | `sifive-test-lab-v0` | QEMU's `sifive_test.c` |

`make sources` generates from it the address map ([`map.md`](../../generated/profiles/virtboard-lab-v0/map.md)), the hardware description
([`hardware.sexp`](../../generated/profiles/virtboard-lab-v0/hardware.sexp)), the four composed catalogues and the export for a compatibility checker
([`platform.sexp`](../../generated/profiles/virtboard-lab-v0/platform.sexp)). None of them is tracked.

## Time

The machine has one clock, `mtime` in `clint0`, at 10 MHz. One step of the hart is one tick, and a waiting hart steps too (`D-VIRT-TIME`). The
serial line runs on the same clock: at 230,400 baud, the fastest its divisor gives, a character of ten bits takes 434 ticks (`D-VIRT-UART-WIRE`).
So two runs of one program are the same, tick for tick, and no host time reaches the guest. How long the program takes on hardware is not
modelled.

An example: a program sets `mtimecmp` to `mtime` plus 100,000, enables the timer interrupt and executes `wfi`. 100,000 ticks, 10 ms, after it
read `mtime`, the interrupt is taken.

The serial port moves one bit after another, both ways at once. A recording begins when the program has set a format, and waits for a place in the
receiver, so nothing that arrives is overrun. With everything at its reset value the port sends 5 data bits at 230,400 baud, so a program must set
the format, as a driver does. A character that is on the line when the program enters loop-back is spoiled.

## How a run ends

A program stores `0x5555` at `0x10_0000` to say that it has finished, or `(code << 16) | 0x3333` to say that it has failed, and executes nothing
after that store (`D-VIRT-END`). A program that never does ends as on the first board: when nothing more can happen, when no handler runs, or at the
step budget. A request for a reset (`0x7777`) ends the run too. The board has a cold reset only, so whoever runs it starts it again
(`D-VIRT-RESET`).

## Running a program

```text
# tick.s — print a dot each millisecond, three times, then say that the program passed.
      jal   x1, start             # x1: the interrupt handler, the next instruction
      ld    x9, x6, 0             # the time it was due
      add   x9, x9, x7            # is due again one millisecond later
      sd    x9, 0, x6
      mret
start: csrrw x0, mtvec, x1
      lui   x5, 0x10000           # the serial port
      addi  x8, x0, 0x83
      sb    x8, 3, x5             # LCR: 8 data bits, and the divisor next
      addi  x8, x0, 2
      sb    x8, 0, x5             # the divisor: 115,200 baud
      sb    x0, 1, x5
      addi  x8, x0, 3
      sb    x8, 3, x5             # LCR: 8 data bits
      lui   x6, 0x2004            # mtimecmp
      lui   x7, 0x2
      addi  x7, x7, 1808          # 10,000 ticks, 1 ms
      sd    x7, 0, x6
      addi  x8, x0, 128
      csrrs x0, mie, x8           # the timer interrupt
      csrrsi x0, mstatus, 8
      addi  x10, x0, 3
      addi  x11, x0, 46           # "."
next: wfi
      sb    x11, 0, x5
      addi  x10, x10, -1
      bne   x10, x0, next
      lui   x12, 0x100            # the test device
      lui   x13, 0x5
      addi  x13, x13, 0x555
      sw    x13, 0, x12           # passed
```

```text
$ python3 scripts/run_on_board.py tick.s --board virtboard-lab-v0
...
board run: passed, as the program says, after 30012 steps; pc = 0x8000007c, x10 = 0x0
```

An ELF file from any other tool runs the same way: `cargo run --release -p semulith-cli -- board run program.elf --board virtboard-lab-v0`. It must be
linked to run in RAM, from `0x8000_0000`, and starts in machine mode with every register zero. Exit code 0 means that the program passed, or that it
ended as on the first board; 1 that it failed, crashed, ended with another status or ran out of steps; 2 a file or a command that cannot be used.

## Where it differs from QEMU's machine

| Point | Here | QEMU `virt`, commit `9c88811b` |
| --- | --- | --- |
| other devices | none | PLIC, virtio, flash, RTC, PCIe, a second serial port |
| start | at the image's entry, all registers 0 | in its own ROM, with the hart's number and a device tree in `a0` and `a1` |
| time | one tick for each step | the host's clock |
| the serial region | 8 bytes | `0x100` bytes reserved |
| MCR of the serial port | 0 after a reset; bit 5, autoflow control, can be set | `0x08` after a reset; bit 5 reads 0 |
| the serial port's divisor after a reset | 0, which counts as 1: 230,400 baud | 12: 9,600 baud (the variable `divider`) |
| `0x7777` at the test device | ends the run | restarts the machine |

## Dossier status

| Document | Status |
| --- | --- |
| `board.sexp` | the definition: ten assumptions of the processor claimed, 23 open points of the devices answered |
| [`COMPOSITION-VERDICT.md`](COMPOSITION-VERDICT.md) | ACCEPTED, decided again at every commit by BOARD-VERDICT |
| the board in Rust | `crates/semulith-board/src/virtboard.rs`, with 203 of the laboratory's 210 programs run on it, five of them with the timer set first |
| `semulith board run --board virtboard-lab-v0` | runs any program for the board (`crates/semulith-cli/src/board.rs`) |
| `probes/` | five firmware probes, run by `semulith board probe --board virtboard-lab-v0` |
| its book | [`docs/models/virtboard-lab-v0/`](../../docs/models/virtboard-lab-v0/src/introduction.md) |
| [`board-gate.sexp`](board-gate.sexp) | what the gate's report reads; the report is `generated/profiles/virtboard-lab-v0/BOARD-REPORT.md` |
| a release decision | to come, `P5-BOARD.20` |
