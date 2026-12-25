# The composition verdict — `computer-lab-v0` v0 against `rv64gc-lab-env-v7`

**Verdict: ACCEPTED** (`P7-COMPUTER.2`, `2026-12-24`; with the network card, `P7-COMPUTER.4`). Each of the 10 assumptions of the processor's contract is claimed by exactly one part of the
board, and each of the 82 points that the devices leave to a board is answered by exactly one decision. The **BOARD-VERDICT** doctrine
(`scripts/board_verdict.py`) decides both again at every commit, and refuses the board by name when one is missing, doubled or points at nothing.

What it judges are declarations, not a running board. The verdict is about the design; what the board does is the programs' result.

## Per assumption: what satisfies it on this board

| Assumption | Satisfied by |
| --- | --- |
| `OB-GC-ENV-RESET-V7` | `reset`: one cold reset, complete before the first access |
| `OB-GC-ENV-VIRTUAL-TIME-V6` | `timers`: `mtime` in `clint0`, one tick at each step, and `time` reads it |
| `OB-GC-ENV-INTERRUPT-SOURCES-V6` | `timers`: `clint0` drives MSIP and MTIP, `plic0` drives MEIP and the signal into SEIP |
| `OB-GC-ENV-EVENT-DELIVERY-V7` | `interrupt-controller`: every level, and the work of the disk and the card, change between two steps only |
| `OB-GC-ENV-ADDRESS-UNITS` | `D-COMP-MEMORY-MAP`: one space of bytes, seven regions that do not overlap |
| `OB-GC-ENV-DATA-ACCESS-V4` | `D-COMP-ACCESS-POLICY`: each device answers its declared widths, and everything else is refused without a side effect |
| `OB-GC-ENV-FETCH-SUPPLY` | `D-COMP-FETCH`: from RAM only |
| `OB-GC-ENV-TRANSLATION-INPUTS-V7` | `D-COMP-PAGE-TABLES`: in RAM only, and a walk reads what is there, whoever wrote it |
| `OB-GC-ENV-ORDERING-V7` | `D-COMP-DEVICE-MEMORY`: the disk and the card work between two steps, and the next step sees all that they wrote |
| `OB-GC-ENV-RESERVATION-EVENTS-V7` | `D-COMP-DEVICE-MEMORY`: the hart hears of each write, address and length, before its next step |

This is the first board on which something beside the hart writes memory. Until version 7 the contract said that nothing does, so the board could not
have been composed: version 7 states what such a device owes the hart.

## Per device: what the board answers

| Device | Points | Answered by |
| --- | --- | --- |
| `uart0` | 14 | as on the second board: `D-COMP-UART-SILENCES` (10), `D-COMP-UART-WIRE` (2), `D-COMP-ACCESS-POLICY` (1), `D-COMP-RESET` (1) |
| `clint0` | 6 | as there: `D-COMP-TIME` (2), `D-COMP-ACCESS-POLICY` (2), `D-COMP-HARTS` (1), `D-COMP-RESET` (1) |
| `test0` | 3 | as there: `D-COMP-ACCESS-POLICY`, `D-COMP-RESET`, `D-COMP-END` |
| `plic0` | 13 | `D-COMP-PLIC-SHAPE` (6), `D-COMP-PLIC-SILENCES` (4), `D-COMP-ACCESS-POLICY` (2), `D-COMP-RESET` (1) |
| `disk0` | 21 | `D-COMP-DISK-SILENCES` (8), `D-COMP-DISK-OFFER` (6), `D-COMP-ACCESS-POLICY` (3), `D-COMP-DISK-TIME` (2), `D-COMP-DISK-POWER` (1), `D-COMP-RESET` (1) |
| `net0` | 25 | `D-COMP-NET-SILENCES` (11), `D-COMP-NET-OFFER` (6), `D-COMP-NET-WIRE` (3), `D-COMP-ACCESS-POLICY` (3), `D-COMP-NET-TIME` (1), `D-COMP-RESET` (1) |

Four answers deserve a reason.

- **The disk takes its time.** It could answer within the store that calls it. A driver would then never see a request that is still open, and a
  mistake in how it waits would show on hardware only.
- **What was not flushed is lost.** The disk could write everything through. A program that forgets to flush would then work here and lose
  data elsewhere.
- **The wire has a delay.** A packet needs at least 1,000 ticks from one end to the other. Without that, whoever plays the other machine would
  have to be asked after every instruction, or a run would depend on how fast this computer happens to be.
- **The controller has 95 sources, and three are used.** That is the number QEMU's machine tells a driver, so a driver that prepares every source finds
  them.
