# The composition verdict — `virtboard-lab-v0` v0 against `rv64gc-lab-env-v7`

**Verdict: ACCEPTED** (`P5-BOARD.15`, `2026-12-24`). Each of the 10 assumptions of the processor's contract is claimed by exactly one part of the
board, and each of the 25 points that the devices leave to a board is answered by exactly one decision. The **BOARD-VERDICT** doctrine
(`scripts/board_verdict.py`) decides both again at every commit, and refuses the board by name when one is missing, doubled or points at nothing.

What it judges are declarations, not a running board. The verdict is about the design; what the board does is the programs' result.

## Per assumption: what satisfies it on this board

| Assumption | Satisfied by |
| --- | --- |
| `OB-GC-ENV-RESET-V7` | `reset`: one cold reset, complete before the first access |
| `OB-GC-ENV-VIRTUAL-TIME-V6` | `timers`: `mtime` in `clint0`, one tick at each step, and `time` reads it |
| `OB-GC-ENV-INTERRUPT-SOURCES-V6` | `timers`: `clint0` drives MSIP and MTIP; MEIP and the signal into SEIP stay low |
| `OB-GC-ENV-EVENT-DELIVERY-V7` | `interrupt-controller`: there is none, and the levels of `clint0` change between two steps only |
| `OB-GC-ENV-ADDRESS-UNITS` | `D-VIRT-MEMORY-MAP`: one space of bytes, four regions that do not overlap |
| `OB-GC-ENV-DATA-ACCESS-V4` | `D-VIRT-ACCESS-POLICY`: each device answers its declared widths, and everything else is refused without a side effect |
| `OB-GC-ENV-FETCH-SUPPLY` | `D-VIRT-FETCH`: from RAM only |
| `OB-GC-ENV-TRANSLATION-INPUTS-V7` | `D-VIRT-PAGE-TABLES`: in RAM only, written by the hart alone |
| `OB-GC-ENV-ORDERING-V7` | `D-VIRT-DEVICE-EFFECTS`: no second agent; an access is complete when it returns |
| `OB-GC-ENV-RESERVATION-EVENTS-V7` | `D-VIRT-DEVICE-EFFECTS`: nothing but the hart writes memory |

This is the first board that uses what version 6 of the contract added: a machine that drives the hart.

## Per device: what the board answers

| Device | Points | Answered by |
| --- | --- | --- |
| `uart0` | 16 | `D-VIRT-UART-SILENCES` (12), `D-VIRT-UART-WIRE` (2), `D-VIRT-ACCESS-POLICY` (1), `D-VIRT-RESET` (1) |
| `clint0` | 6 | `D-VIRT-TIME` (2), `D-VIRT-ACCESS-POLICY` (2), `D-VIRT-HARTS` (1), `D-VIRT-RESET` (1) |
| `test0` | 3 | `D-VIRT-ACCESS-POLICY`, `D-VIRT-RESET`, `D-VIRT-END` |

Three answers deserve a reason.

- **The serial line has a rate.** On the first board characters move when the program polls. Here a program may sleep until an interrupt and never
  poll, and the machine has a clock, so the line runs on it.
- **`mtimecmp` starts at 0.** A program that enables the timer interrupt before it sets a time is interrupted at once. The largest value would hide
  that mistake here and let it show on a machine.
- **The run ends with the instruction that asked for it.** A program that asks twice is held to its first request, so a failure cannot be undone by a
  later success.
