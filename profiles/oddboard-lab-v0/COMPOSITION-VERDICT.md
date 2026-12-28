# The composition verdict — `oddboard-lab-v0` v0 against `rv64gc-lab-env-v7`

**Verdict: ACCEPTED** (`BOARD-COMPOSE.3`, `2026-12-25`). Each of the 10 assumptions of the processor's contract is claimed by exactly one part of the
board, and each of the 36 points that the devices leave to a board is answered by exactly one decision. The **BOARD-VERDICT** doctrine
(`scripts/board_verdict.py`) decides both again at every commit, and refuses the board by name when one is missing, doubled or points at nothing.

What it judges are declarations, not a running board. The verdict is about the design; what the board does is the tests' result.

## Per assumption: what satisfies it on this board

| Assumption | Satisfied by |
| --- | --- |
| `OB-GC-ENV-RESET-V7` | `reset`: one cold reset, complete before the first access, which is the boot program's |
| `OB-GC-ENV-VIRTUAL-TIME-V6` | `timers`: `mtime` in `clint0`, one tick for 1,024 steps, and `time` reads it |
| `OB-GC-ENV-INTERRUPT-SOURCES-V6` | `timers`: `clint0` drives MSIP and MTIP, 20 steps late, and `plic0` drives MEIP and the signal into SEIP |
| `OB-GC-ENV-EVENT-DELIVERY-V7` | `interrupt-controller`: every level changes between two steps only |
| `OB-GC-ENV-ADDRESS-UNITS` | `D-ODD-MEMORY-MAP`: one space of bytes, seven regions that do not overlap |
| `OB-GC-ENV-DATA-ACCESS-V4` | `D-ODD-ACCESS-POLICY`: each device answers its declared widths, and everything else is refused without a side effect |
| `OB-GC-ENV-FETCH-SUPPLY` | `D-ODD-FETCH`: from RAM and from the boot memory |
| `OB-GC-ENV-TRANSLATION-INPUTS-V7` | `D-ODD-PAGE-TABLES`: in RAM only |
| `OB-GC-ENV-ORDERING-V7` | `D-ODD-DEVICE-EFFECTS`: nothing but the hart writes memory |
| `OB-GC-ENV-RESERVATION-EVENTS-V7` | `D-ODD-DEVICE-EFFECTS`: so nothing but the hart ends a reservation |

## Per device: what the board answers

| Device | Points | Answered by |
| --- | --- | --- |
| `uart0` | 14 | `D-ODD-UART-SILENCES` (10), `D-ODD-UART-WIRE` (2), `D-ODD-ACCESS-POLICY` (1), `D-ODD-RESET` (1) |
| `clint0` | 6 | `D-ODD-TIME` (2), `D-ODD-ACCESS-POLICY` (2), `D-ODD-HARTS` (1), `D-ODD-RESET` (1) |
| `test0` | 3 | `D-ODD-ACCESS-POLICY`, `D-ODD-RESET`, `D-ODD-END` |
| `plic0` | 13 | `D-ODD-PLIC-SHAPE` (6), `D-ODD-PLIC-SILENCES` (4), `D-ODD-ACCESS-POLICY` (2), `D-ODD-RESET` (1) |

Three answers deserve a reason.

- **The timer's level comes late.** RISC-V says that a change of `mtimecmp` shows in `mip` eventually, not at once. On the other boards it shows at the
  next step, so a handler that relies on that is never caught there.
- **A source rests after its completion.** The specification leaves the time open. A driver that looks for the next request right after a
  completion finds none here, and must not take that for the last one.
- **Memory holds no zeros.** The architecture gives memory no value at a reset. With zeros a forgotten initialisation looks right. With the complement of
  its address each word is wrong in its own way, and the value says where it was read.
