# DOSSIER — `oddboard-lab-v0` (EXPERIMENTAL)

A board that is **unlike QEMU's RISC-V `virt` machine on purpose**. One `rv64gc-lab-v0` hart, 127 MiB of RAM in two parts, a serial port, a timer
block, an interrupt controller and a test device: the same parts as on [the other boards](../virtboard-lab-v0/DOSSIER.md), at other addresses, with other
wires, another clock and another start. Nobody builds it. An operating system that has only ever run on `virt` can take many things for granted
without noticing. Here they do not hold.

It is also the first board that nobody wrote a model for. The machine is put together from [`board.sexp`](board.sexp)
(`BOARD-COMPOSE.3`, `2026-12-25`, [`docs/tasks/BOARD-COMPOSE.md`](../../docs/tasks/BOARD-COMPOSE.md)).

> **Claim scope.** EXPERIMENTAL. Its definition is judged against the processor's contract and against the rules for boards, and a test holds the
> machine to each number below. It has no firmware probes of its own yet, no gate has judged it, and no decision releases it.

## What is where

| Address | What | Unlike `virt` |
| --- | --- | --- |
| `0x0001_0000`, 4 KiB | the boot memory, which the hart starts in and no program writes | it leaves the processor in another state, see below |
| `0x0900_0000`, 4 KiB | `test0`: `0x5555` passed, `0x3333` failed, `0x7777` reset | `0x10_0000` there |
| `0x0a00_0000`, 64 KiB | `clint0`: `msip`, `mtimecmp` at `+0x4000`, `mtime` at `+0xbff8` | `0x200_0000` there |
| `0x0b00_0000`, 32 bytes | `uart0`, a 16550 whose registers are **4 bytes apart** | `0x1000_0000` there, and 1 byte apart |
| `0x1c00_0000`, 4 MiB | `plic0`, the interrupt controller | `0xc00_0000` there |
| `0x4000_0000`, 16 MiB | RAM; programs are loaded here | `0x8000_0000` there |
| `0x4100_0000`, 1 MiB | **a gap: nothing answers** | none there |
| `0x4110_0000`, 111 MiB | RAM again, up to `0x4800_0000` | |

`make sources` generates the full map ([`map.md`](../../generated/profiles/oddboard-lab-v0/map.md)) and the hardware description
([`hardware.sexp`](../../generated/profiles/oddboard-lab-v0/hardware.sexp)). There is no device tree.

## What a program finds when it starts

The boot program ([`rom/boot.s`](rom/boot.s), 43 steps) leaves the processor as firmware on a real board might, not as a reset does (`D-ODD-BOOT`).

| What | Holds |
| --- | --- |
| mode | machine |
| `mideleg`, `medeleg` | **`0x222`**, **`0xb109`**: delegated already, as firmware for a supervisor leaves them |
| `a0`, `a1` | 0, the hart's number; 0, there is no device tree |
| `t0` | the program's own first address |
| every other integer register, `mscratch`, `sscratch` | **all ones** |
| `mtvec` | a jump to itself in the boot memory: a trap before the program has set it stays there |
| interrupts | disabled, and the timer's is pending |
| RAM outside the program | **the complement of its own address** in each aligned word of 4 bytes, never 0 |

What a program's file counts as zero, its `.bss`, is zero: the loader writes it, as ELF demands. A stack, a heap or a page table taken from other
memory has to be cleared by the program.

## Time

`mtime` ticks **32,768 times a second**, once for every 1,024 steps of the hart (`D-ODD-TIME`). A millisecond is no whole number of ticks, and two
reads close to each other mostly give the same value, so a program that waits for the time to move must not count on the next read.

A change of the timer's level reaches the hart **20 steps late**, both ways. A handler that writes `mtimecmp` and returns at once is
interrupted again by the old level. The specification allows that, and a handler must live with it.

## Interrupts

| | Here | `virt` |
| --- | --- | --- |
| context 0 of `plic0` | **supervisor** mode | machine mode |
| context 1 | **machine** mode | supervisor mode |
| the serial port's source | **5** of 20 | 10 of 95 |
| priorities | **0 to 3**; a 4 is stored as 0 | 0 to 7 |
| after a completion | the source may ask again **40 steps later** (`D-ODD-PLIC-SILENCES`) | at once |

## The serial port

The clock at its input is **24 MHz**. A divisor of 13 gives 115,385 baud, and none gives 115,200 exactly. The terminal at the other end follows the
speed and the format that the program sets. A load or store may be 1, 2 or 4 bytes wide, and must begin at a register.

## What it does not have

No watchdog, so a program that hangs hangs until the budget of the run is spent. No disk, no network card, no clock of the day, and one hart. An atomic
operation or an instruction fetch on a device is an access fault.

## How to run a program on it

```text
$ cargo run --release -p semulith-cli -- board run program.elf --board oddboard-lab-v0
```

The program is linked at `0x4000_0000`. The [board's book](../../docs/models/oddboard-lab-v0/src/running-a-program.md) has an example and what goes wrong first, and the
[second board's](../../docs/models/virtboard-lab-v0/src/running-a-program.md) describes the options.
`--snapshot`, `--resume`, `--restarts`, `--serial-script` and `--save` work here too. `--save` writes the two parts of RAM into `ram.bin` and `ram-2.bin`.

## Dossier status

| Document | Status |
| --- | --- |
| `board.sexp` | the definition: ten assumptions of the processor claimed, 36 open points of the devices answered |
| [`COMPOSITION-VERDICT.md`](COMPOSITION-VERDICT.md) | ACCEPTED, decided again at every commit by BOARD-VERDICT |
| the machine | `crates/semulith-board/src/assembled.rs`, which runs any board of known parts from its description |
| the numbers on this page | `crates/semulith-board/src/oddboard/tests.rs` and `crates/semulith-cli/tests/board/assembled.rs` |
| [the book](../../docs/models/oddboard-lab-v0/src/introduction.md) | how the board was composed, a program that runs on it, and what goes wrong first |
| firmware probes, a gate's report, a release decision | to come |
