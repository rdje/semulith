# The composition verdict — `clockboard-lab-v0` v0 against `rv64gc-lab-env-v7`

**Verdict: ACCEPTED** (`BOARD-COMPOSE.7`, `2026-12-25`). Each of the 10 assumptions of the processor's contract is claimed by exactly one part of the
board, and each of the 42 points that the devices leave to a board is answered by exactly one decision. The **BOARD-VERDICT** doctrine
(`scripts/board_verdict.py`) decides both again at every commit, and refuses the board by name when one is missing, doubled or points at nothing.

What it judges are declarations, not a running board. The verdict is about the design; what the board does is the tests' result.

## Per assumption: what satisfies it on this board

| Assumption | Satisfied by |
| --- | --- |
| `OB-GC-ENV-RESET-V7` | `reset`: one cold reset, complete before the first access |
| `OB-GC-ENV-VIRTUAL-TIME-V6` | `timers`: `mtime` in `clint0`, one tick for each step, and `time` reads it |
| `OB-GC-ENV-INTERRUPT-SOURCES-V6` | `timers`: `clint0` drives MSIP and MTIP, and `plic0` drives MEIP and the signal into SEIP |
| `OB-GC-ENV-EVENT-DELIVERY-V7` | `interrupt-controller`: every level changes between two steps only |
| `OB-GC-ENV-ADDRESS-UNITS` | `D-CLOCK-MEMORY-MAP`: one space of bytes, six regions that do not overlap |
| `OB-GC-ENV-DATA-ACCESS-V4` | `D-CLOCK-ACCESS-POLICY`: each device answers its declared widths, and everything else is refused without a side effect |
| `OB-GC-ENV-FETCH-SUPPLY` | `D-CLOCK-FETCH`: from RAM only |
| `OB-GC-ENV-TRANSLATION-INPUTS-V7` | `D-CLOCK-PAGE-TABLES`: in RAM only |
| `OB-GC-ENV-ORDERING-V7` | `D-CLOCK-DEVICE-EFFECTS`: nothing but the hart writes memory |
| `OB-GC-ENV-RESERVATION-EVENTS-V7` | `D-CLOCK-DEVICE-EFFECTS`: so nothing but the hart ends a reservation |

## Per device: what the board answers

| Device | Points | Answered by |
| --- | --- | --- |
| `uart0` | 14 | `D-CLOCK-UART-SILENCES` (10), `D-CLOCK-UART-WIRE` (2), `D-CLOCK-ACCESS-POLICY` (1), `D-CLOCK-RESET` (1) |
| `clint0` | 6 | `D-CLOCK-TIME` (2), `D-CLOCK-ACCESS-POLICY` (2), `D-CLOCK-HARTS` (1), `D-CLOCK-RESET` (1) |
| `test0` | 3 | `D-CLOCK-ACCESS-POLICY`, `D-CLOCK-RESET`, `D-CLOCK-END` |
| `plic0` | 13 | `D-CLOCK-PLIC-SHAPE` (6), `D-CLOCK-PLIC-SILENCES` (4), `D-CLOCK-ACCESS-POLICY` (2), `D-CLOCK-RESET` (1) |
| `rtc0` | 6 | `D-CLOCK-DATE` (4), `D-CLOCK-ACCESS-POLICY` (1), `D-CLOCK-RESET` (1) |

Two answers deserve a reason.

- **The board states the date.** QEMU takes the date of the computer it runs on, so no two runs of a program there see the same time. Here the
  date is part of the definition, and a run can be repeated to the last step.
- **The clock goes on through a reset.** The other devices start again. QEMU's code leaves the time as it is, and a battery does the same for the clock of a real
  machine.
