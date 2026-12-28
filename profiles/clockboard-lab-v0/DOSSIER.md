# DOSSIER — `clockboard-lab-v0` (EXPERIMENTAL)

A board that **knows what day it is**. One `rv64gc-lab-v0` hart, 128 MiB of RAM, a serial port, a timer block, an interrupt controller, a test device, and the
real-time clock of QEMU's RISC-V `virt` machine, all at that machine's addresses and with its interrupt numbers. It is for software that reads the date
or sets an alarm. archogen, which generates operating systems, asked for it.

Nobody wrote a model for it. The machine is put together from [`board.sexp`](board.sexp)
(`BOARD-COMPOSE.7`, `2026-12-25`, [`docs/tasks/BOARD-COMPOSE.md`](../../docs/tasks/BOARD-COMPOSE.md)).

> **Claim scope.** EXPERIMENTAL. Its definition is judged against the processor's contract and against the rules for boards, and a test holds the
> machine to each number below. It has no firmware probes of its own yet, no gate has judged it, and no decision releases it.

## What is where

| Address | What | Interrupt |
| --- | --- | --- |
| `0x0010_0000`, 4 KiB | `test0`: `0x5555` passed, `0x3333` failed, `0x7777` reset | |
| `0x0010_1000`, 4 KiB | `rtc0`, the clock; it answers in the first `0x24` bytes | source **11** |
| `0x0200_0000`, 64 KiB | `clint0`: `msip`, `mtimecmp` at `+0x4000`, `mtime` at `+0xbff8` | the hart's own levels |
| `0x0c00_0000`, 6 MiB | `plic0`: 95 sources, priorities 0 to 7 | context 0 machine mode, context 1 supervisor mode |
| `0x1000_0000`, 8 bytes | `uart0`, a 16550 at 3,686,400 Hz | source 10 |
| `0x8000_0000`, 128 MiB | RAM; programs are loaded here | |

`make sources` generates the full map ([`map.md`](../../generated/profiles/clockboard-lab-v0/map.md)) and the hardware description
([`hardware.sexp`](../../generated/profiles/clockboard-lab-v0/hardware.sexp)). There is no device tree.

A program starts as after a cold reset: at its own first address, in machine mode, with every integer register 0 and interrupts disabled.

## Time

All of it is counted in steps of the hart, a waiting hart's too. One step is one tick of `mtime` (10 MHz) and 100 ns of the date.

| | |
| --- | --- |
| the date at the first step | **2026-12-25 12:52:35 UTC**, `1798203155000000000` ns since 1970 (`0x18f4803d_ffc2fe00`) |
| the date at any step | the date above and 100 ns for each tick of `mtime`, as long as the program writes neither |
| the low half runs over | **3,998,208 ns** later: step **39,984** is the first whose read of `TIME_LOW` keeps `0x18f4803e` |

The date was chosen for that. A program that reads the two halves in the wrong order, or takes them from two moments, can be caught within its first 4
milliseconds, and then every 4.3 seconds. A run can be repeated: no clock of the computer is asked.

A program that prints first should know that a character takes 868 steps at 115,200 baud. After 46 characters the moment is over.

## The clock

The registers are 32 bits wide and take aligned accesses of 4 bytes, nothing else. The [unit's dossier](../goldfish-rtc-lab-v0/DOSSIER.md) describes each.

| Offset | Register | |
| --- | --- | --- |
| `0x00` | `TIME_LOW` | read this half **first**: it keeps the other one |
| `0x04` | `TIME_HIGH` | the half that was kept; 0 before the first read of `TIME_LOW` |
| `0x08` | `ALARM_LOW` | write this half **last**: it sets the alarm |
| `0x0c` | `ALARM_HIGH` | |
| `0x10` | `IRQ_ENABLED` | bit 0 lets the alarm ask for an interrupt |
| `0x14` | `CLEAR_ALARM` | any write stops the alarm |
| `0x18` | `ALARM_STATUS` | 1 while an alarm waits |
| `0x1c` | `CLEAR_INTERRUPT` | any write ends the request |

## Interrupts, in steps

| What happens | When it shows |
| --- | --- |
| the time reaches the alarm | the hart sees `MEIP` or `SEIP` before the very step that would read that time |
| a store to `CLEAR_INTERRUPT` | the controller sees the line low before the next step |
| a claim, a completion, a new priority, threshold or enable bit | `mip` shows it before the next step |
| a completion while the line is still high | the controller **asks again at once** |

So a handler claims, clears the clock's request, and then completes. One that completes first is interrupted once more for nothing.

## What a reset leaves

`mtime` begins with 0 again, the controller and the serial port are as after power-on, and the program is loaded again. **The clock goes on**: its time, also one
that a program has written, and the half that `TIME_HIGH` reads stay. Its alarm, its request and its enable bit are gone. That is what QEMU's code does
(`D-CLOCK-RESET`).

## What it does not have

No disk, no network card, no watchdog, and one hart. An atomic operation or an instruction fetch on a device is an access fault.

## How to run a program on it

```text
$ cargo run --release -p semulith-cli -- board run program.elf --board clockboard-lab-v0
```

The program is linked at `0x8000_0000`. The [board's book](../../docs/models/clockboard-lab-v0/src/running-a-program.md) has an example, and the
[second board's](../../docs/models/virtboard-lab-v0/src/running-a-program.md) describes the options.

## Dossier status

| Document | Status |
| --- | --- |
| `board.sexp` | the definition: ten assumptions of the processor claimed, 42 open points of the devices answered |
| [`COMPOSITION-VERDICT.md`](COMPOSITION-VERDICT.md) | ACCEPTED, decided again at every commit by BOARD-VERDICT |
| the machine | `crates/semulith-board/src/assembled.rs`, which runs any board of known parts from its description |
| the numbers on this page | `crates/semulith-board/src/clockboard/tests.rs` and `crates/semulith-cli/tests/board/assembled.rs` |
| [the book](../../docs/models/clockboard-lab-v0/src/introduction.md) | how the board was composed, and a program that sleeps until an alarm |
| firmware probes, a gate's report, a release decision | to come |
