# The composition verdict — `netboard-lab-v0` v0 against `rv64gc-lab-env-v7`

**Verdict: ACCEPTED** (`P5-BOARD.4`, `2026-10-02`; against this contract since `P5-BOARD.13`,
`2026-12-23`). Every environment assumption in the CPU contract is satisfied by a named board or device guarantee — decided
mechanically by the **BOARD-VERDICT** doctrine (`scripts/board_verdict.py`, re-run on
every commit by `scripts/check_board_verdict.sh`), which rejects the composition by name
the day an assumption goes unmatched or an edge dangles. An unmatched assumption is a
rejection, never a note.

> **Corrected `2026-12-23` (`P5-BOARD.13`).** Until then the first paragraph overstated the
> mechanical part. The discharge leg matches the processor's assumptions against the
> processor's own guarantees, so it accepts `rv64i-lab-v0` with no board at all. The board
> named its answer as data for three of the eight assumptions; the other five rested on the
> table below, which no check read. Now every assumption is claimed by exactly one part of
> `board.sexp`, and a board that leaves one unclaimed is rejected.

> **Moved `2026-12-23` (`P5-BOARD.13` c2).** The board composed `rv64i-lab-v0` v0, with 8
> assumptions, and now composes `rv64gc-lab-v0`, version 2 then, with 10. The earlier verdict is
> in this file's history.

> **Status.** The board was accepted on `2026-12-24` (`P5-BOARD.18`, `decision_release-netboard-lab-v0.md`) with version 2
> of `rv64gc-lab-v0`. It is experimental again while version 3 is prepared (`P4-SYSTEM.26`). The composition can never
> outrank its processor (`D-BOARD-STATUS`). This verdict is a contract-design result. What the
> running board does is the firmware probes' result (`P5-BOARD.5`, `crates/semulith-board`).

This document is the authored half of the verdict, and it is the board unit's evidence
chapter — the board's own book includes it. The mechanical half is re-decided on every
commit; the canonical inputs are `board.sexp` (the definition, with the `satisfies` and
`answers` edges) and the composed catalogues (generated, BOARD-GEN-fresh).

## The three mechanical legs

1. **Links.** Every reference in the composed unit resolves (`scripts/merge_records.py`'s
   closure, over the composed catalogues). It says nothing about the board. Until
   `P5-BOARD.13` c1 (`2026-12-23`) this leg also asked each assumption to name a guarantee.
   Every one it found was the processor's own, and the assumptions of a versioned contract
   depend on one another or on nothing, so the board's claims took its place.

2. **Satisfies.** Each of the 10 is claimed by exactly one part of the board, through its
   `satisfies` edge. This is the leg that judges the board: `reset` → `OB-GC-ENV-RESET-V7`,
   `timers` → `OB-GC-ENV-VIRTUAL-TIME-V6`, `interrupt-controller` →
   `OB-GC-ENV-INTERRUPT-SOURCES-V6` and `OB-GC-ENV-EVENT-DELIVERY-V7`,
   `D-BOARD-MEMORY-MAP` → `OB-GC-ENV-ADDRESS-UNITS`, `D-BOARD-ACCESS-POLICY` →
   `OB-GC-ENV-DATA-ACCESS-V4`, `D-BOARD-FETCH` → `OB-GC-ENV-FETCH-SUPPLY`,
   `D-BOARD-PAGE-TABLES` → `OB-GC-ENV-TRANSLATION-INPUTS-V7`, and `D-BOARD-DEVICE-EFFECTS` →
   `OB-GC-ENV-ORDERING-V7` and `OB-GC-ENV-RESERVATION-EVENTS-V7`. A claim is a named decision, not
   a proof: what the check decides is that none is missing or doubled.

3. **Dispositions.** Every device obligation the dossier defers to the composing board
   (marked `composition_disposition "required"`) is answered by exactly one board
   decision: `D-BOARD-NIC-STRAPS` → `OB-NIC-STRAP-RESETS`,
   `D-BOARD-NIC-TIME-FROZEN` → `OB-NIC-TIME-SOURCES`,
   `D-BOARD-NIC-LINK-SCENE` → `OB-NIC-PHY-LINK`,
   `D-BOARD-NIC-PIN-TIEOFFS` → `OB-NIC-GPIO-PINS`,
   `D-BOARD-ACCESS-POLICY` → `OB-UART-WIDTH`, and `D-BOARD-UART-SILENCES` →
   `OB-UART-RESERVED`, `OB-UART-RESET-X`, `OB-UART-FIFO-RESET`, `OB-UART-OFFMAP` and
   `OB-UART-WM-MODE`. In the same way, `D-BOARD-ACCESS-POLICY` → `OB-NIC-WIDTH`, and
   `D-BOARD-NIC-SILENCES` → `OB-NIC-RESERVED`, `OB-NIC-LEVELS`, `OB-NIC-BAD-PACKET` and
   `OB-NIC-EMPTY-READS`.

## Per assumption: what satisfies it on this board

The claims above are edges; this table is the content half — the guarantee *on this board*
behind each assumption, and how the verdict knows.

| Assumption | Satisfied by | How the verdict knows |
| --- | --- | --- |
| `OB-GC-ENV-RESET-V7` (reset wiring) | The board's cold-only reset; both device dossiers pin POR/nRESET semantics for a cold reset (`REQ-D-NIC-RESETS`; the UART's stated resets); the cold state itself — registers, CSRs, TLB, reservation, zeroed RAM — is the CPU contract's, cited, not restated | The `reset` block carries `(kinds cold)` only, and the generator refuses a definition whose wiring is inconsistent |
| `OB-GC-ENV-ADDRESS-UNITS` (memory attributes) | One 64-bit physical byte space; regions resolved with computed ends in `hardware.sexp`; an access outside every declared region is an access fault | The regions are data, overlap-refused by the generator |
| `OB-GC-ENV-DATA-ACCESS-V4` (device regions) | RAM is little-endian main memory. `uart0` and `eth0` are the two declared device regions: each answers a naturally aligned load or store of its declared width, 32-bit for both (FU540-C000 §13.3; the NIC with D32 strapped), and refuses everything else that touches it with an access fault and no side effect (`D-BOARD-ACCESS-POLICY`) | The regions and `access-widths` are data, mirrored into `hardware.sexp` |
| `OB-GC-ENV-VIRTUAL-TIME-V6` (counter units, time progress) | The hart's own clock is the only one: no timer device exists, so nothing drives `time`; the NIC's guest-readable counters are **frozen** (`D-BOARD-NIC-TIME-FROZEN`) and carry no host time; the UART carries no counter (`div` is a programmed divisor latch, not a counting register) | The absence is declared data; the freeze is a BOARD-VERDICT-bound disposition |
| `OB-GC-ENV-INTERRUPT-SOURCES-V6` (source priorities) | No CLINT and no PLIC exist, so the board drives none of the four levels; both devices' interrupt lines are **unconnected and declared so**. Device status bits still set per datasheet (MMIO-visible, §5.3.4's discipline) | The absence and the per-device `interrupt unconnected` declarations are data |
| `OB-GC-ENV-EVENT-DELIVERY-V7` | Nothing outside the hart delivers an event, so none can arrive while a request is answered; drivers poll | The same declarations |
| `OB-GC-ENV-ORDERING-V7` | One hart, and the board adds no second agent: both devices are programmed-I/O slaves with no bus-master DMA, so every device effect is guest-initiated and completes at the guest's own access. No cache or write buffer exists, so fetches and data reads see the same RAM | The no-DMA shape is datasheet-measured (`REQ-D-NIC-HBI`; the UART has no DMA) |
| `OB-GC-ENV-RESERVATION-EVENTS-V7` (reservation invalidations) | Nothing but the hart writes memory, so nothing outside it can end a reservation; a device region refuses LR, SC and every AMO | As for ordering: a named decision, `D-BOARD-DEVICE-EFFECTS` |
| `OB-GC-ENV-FETCH-SUPPLY` (instruction visibility) | Fetch is served from RAM only, one 16-bit parcel for each request: every MMIO region is declared non-executable and the generator *refuses* an executable MMIO region | The executability flags are data, generator-enforced (`D-BOARD-FETCH`) |
| `OB-GC-ENV-TRANSLATION-INPUTS-V7` (page tables) | Page tables live in RAM only and nothing on the board writes one; a walk that reaches a device region is refused, and the CPU reports the original access's access fault | A named decision, `D-BOARD-PAGE-TABLES` |

What the check does not see: it judges declarations, not a running board. Since `P5-BOARD.5` b the
board also runs (`crates/semulith-board`), and its tests measure three of the rows: the access policy
on every address of the serial region and past both its edges, each refusal as the processor
delivers it, and a fetch from RAM only. Since `P5-BOARD.5` d
the firmware probes add what a program sees: both ends of RAM, each device found and used through its registers,
and the refusals with the cause the processor reports. The rows on interrupts, reset and ordering stay arguments about the
definition: no device raises an interrupt here, so nothing in a run can contradict them.

One aspect the gate names does not arise and is recorded, not skipped: **source
priorities** (no device or controller raises an interrupt).

## The composition dispositions

The device dossiers defer fifteen points to the composing board: four values of the NIC's, and
since 2026-12-23 the six points on which the UART's manual is silent and five on which the NIC's
datasheet is (each obligation is
marked `composition_disposition "required"`; each answer is a `board.sexp` decision, mirrored
into `hardware.sexp` so the model route consumes it as data):

- **`D-BOARD-UART-SILENCES`** — the UART's FIFOs start empty; a watermark bit is the plain
  level of its FIFO; reserved bits, and an offset that holds no register, read zero and ignore
  writes. The model counts the accesses that relied on the last two, because a guest cannot
  see that it did. Another width is refused (`D-BOARD-ACCESS-POLICY`). Beside it,
  `D-BOARD-UART-WIRE` says when characters move: one each way after each polling read.
- **`D-BOARD-NIC-SILENCES`** — a level interrupt returns while its condition holds; a packet whose
  commands contradict it is dropped without a status word; a read with no data behind it returns
  zero, except that an EEPROM read returns ones; reserved locations and bits read zero and ignore
  writes. Another width is refused (`D-BOARD-ACCESS-POLICY`). Beside it, `D-BOARD-NIC-WIRE` says
  when frames move: a direction moves by one frame when the guest asks about it. A frame that
  finds no room is dropped and counted, as on the hardware. `D-BOARD-NIC-SLEEP` says what a
  sleeping chip looks at, and which CRC-16 its wake-up filters compute.

- **`D-BOARD-NIC-STRAPS`** — the configuration straps: **D32/nD16 tied HIGH** (32-bit
  host bus mode — the datasheet's native mode, "no special requirements", §3.6 — and the
  64-bit host's natural width; EEDIO has no internal pull, Table 2-4, so the tie is an
  explicit board choice) and **SPEED_SEL unwired**, latching its internal pull-up
  (Table 2-3: `I (PU)`) as 1 (Table 2-2: 100 Mbps with auto-negotiation enabled).
  Consequences: `HW_CFG` = `0x00050004` at reset; PHY 0 bits 13/12 = 1/1; PHY 4 =
  `0x01E1`; PHY 31's HCDSPEED default is 100BASE-TX half-duplex (`010b`) pre-negotiation.
  **The verdict narrowed the board:** `.1` had declared 16- and 32-bit accesses for eth0
  from §1.10's summary sentence, but §3.6 makes the bus widths mode-exclusive — with D32
  strapped, a 16-bit access has no datasheet-defined behaviour (`REQ-D-NIC-WIDTH`), so
  the declaration narrows to 32 only and the dossier's 16-bit pairing-latch census entry
  flips to absent. A defect the composition verdict exists to catch.
- **`D-BOARD-NIC-TIME-FROZEN`** — the guest-readable time sources are **frozen**:
  `FREE_RUN` reads its reset value 0 forever; `GPT_CNT` never advances (a `TIMER_EN`
  write still loads `GPT_LOAD` — datasheet-defined, deterministic — but the count never
  decrements, so `GPT_INT` never sets); `INT_DEAS` never runs (the interrupt line is
  unconnected, `INT_EN` resets 0). Constant or guest-written-static values carry no time
  information, so `OB-GC-ENV-VIRTUAL-TIME-V6` holds with the NIC present. The guest can read
  time from its own hart; these counters do not follow it, because nothing here says how many
  of the part's 25 MHz cycles one step of the hart is. That is a declared limit of the board,
  recorded as data: a polled driver never needs these counters; a guest busy-waiting on one
  would hang, and should wait on the hart's clock.
- **`D-BOARD-NIC-LINK-SCENE`** — the recorded-trace replay's declared link scene is
  **static and complete** as long as the guest leaves the PHY alone: the wire is up at 100BASE-TX full-duplex with auto-negotiation
  complete, from before the guest's first access — the board's cold reset completes
  before any guest access exists (`D-BOARD-RESET`), the same discipline the reset
  expectations already use for READY and EPC_BSY. Every guest-observable read sees the
  completed scene: PHY 1 (Basic Status) = `0x782D` (the `0x7809` reset composition with
  Link Status and Auto-Negotiate Complete; the latch-low Link bit never trips on its own,
  because the scene never fails), PHY 17 ENERGYON = 1, PHY 31 Autodone = 1 with HCDSPEED = `110b`,
  PHY 5 = `0x01E1` (the declared partner scene). Note 3-11's wait-for-link succeeds at
  the first read — never a live host link. A guest can force
  another speed, or negotiate on what it advertises, and the PHY's registers say what came of it. It
  loses the link by offering nothing, or by powering the PHY down, and then the MAC's clocks stand
  still too: packets wait on both sides, and a soft reset times out. Powered up, the PHY is reset
  and the link is back at once (`P5-BOARD.17` c2, `P5-BOARD.19` a).
- **`D-BOARD-NIC-PIN-TIEOFFS`** — no GPIO/LED/EEPROM pins are wired: `GPIODn` reads 0
  regardless of direction, and the `EEPR_EN`-muxed MII monitor signals read 0 — declared
  tie-offs, never live host signals.

## What the processor's own laboratory does not have

The processor was validated in a laboratory that declares main memory and **no** device
region. Its contract admits declared regions since version 4 (`OB-GC-ENV-DATA-ACCESS-V4`),
and this board declares two. The processor's refusals of a device region were tested with a
fixture, not with these devices. The verdict also answers `MODEL-COMPOSE`'s open question for
this board shape: **a board needs its own claims beside the union**, one for each assumption.

## The interface-test leg

The leaf's second acceptance: the laboratory's interface tests re-run against the board
provider where meaningful. On 2026-10-02 there was no board provider in Rust,
so the meaningful half was the one the board preserves: the RAM
region — the same base and size (`0x8000_0000`, 2 GiB) as the laboratory harness, so a
guest built for the laboratory runs unchanged on the board (`D-BOARD-MEMORY-MAP`). The
laboratory's boundary and fixture suites — the `Environment` contract tests
(`semulith-core`), the `FlatMemory`/`ScriptedEnv` fixture suites (`semulith-verify`),
and the guest smoke — were re-run with this verdict and are green; they exercise exactly
that RAM half. Since 2026-12-23 there is one, `Netboard` in `crates/semulith-board`: all 204
laboratory guests that inject no fault run on it, step for step as in the laboratory, and its
RAM answers every request as the laboratory's memory does at both edges. The serial half is
tested against the access policy, and since the same day so is the NIC's.

## What this verdict does not claim

- Not a boot claim, and no Linux anything (`P6-LINUX`).
- Not that a program can put the NIC in every mode: the straps select its 32-bit bus, so the
  16-bit one is tested on the model alone.
- Not that the board was accepted with its processor: it has a gate of its own, `BOARD`, and a
  decision of its own.
- Not that a guest can say it finished: every trap goes to the guest's own handler. A run
  ends when nothing more can happen, when no handler runs, or at its step budget. A test device for that is `P5-BOARD.15`'s.
- Not that the laboratory's evidence transfers blindly: the laboratory validated the CPU
  on main memory alone; this verdict is the *board's* demonstration
  that the same assumptions hold here, by named board and device guarantees.
