# DOSSIER — `netboard-lab-v0`

The first board: a minimal virtual platform composing **`rv64gc-lab-v0`
version 3**, whose window is open — with exactly two devices, both digest-pinned in
[`materials/catalog.sexp`](../../materials/catalog.sexp): the **SiFive UART** (serial console)
and the **LAN9118 wired NIC**. Specified by `P5-BOARD.1` from the design brief recorded
`2026-10-02` ([`docs/tasks/P5-BOARD.md`](../../docs/tasks/P5-BOARD.md), Decisions). Until
`P5-BOARD.13` (`2026-12-23`) it composed `rv64i-lab-v0` v0; its devices and its map are the same.

> **Claim scope.** The board is **experimental**: accepted on `2026-12-24` with version 2 of its processor (`P5-BOARD.18`), and experimental again while version 3 is prepared (`P4-SYSTEM.26`)
> ([that decision](../../docs/decisions/decision_release-netboard-lab-v0.md); [`board-gate.sexp`](board-gate.sexp) has the limits, and `make generated` writes the report), and the composition can never outrank its processor. The composition verdict has run — **ACCEPTED**, re-decided on every
> commit by the BOARD-VERDICT doctrine ([`COMPOSITION-VERDICT.md`](COMPOSITION-VERDICT.md))
> — and it runs: `crates/semulith-board` composes the processor, RAM, the serial
> port and the network chip. Its four firmware
> probes pass (`probes/`, `P5-BOARD.5`, `P5-BOARD.17`).

## The canonical definition

[`board.sexp`](board.sexp) is the source of truth, schema-gated by
[`schema/board.sexp`](../../schema/board.sexp) (DOSSIER-SCHEMA pairs them by basename). It
pins **versions, not names** (OWN-05):

| Part | Pin |
| --- | --- |
| Processor | unit `rv64gc-lab-v0`, version `2`, dossier content digest as `dossier-sha256` in `board.sexp` gives it, never copied here (recorded in [`profiles/rv64gc-lab-v0/GS-REPORT.md`](../../profiles/rv64gc-lab-v0/GS-REPORT.md), GATE-REPORT-gated; verified against the live dossier at export derivation by PLATFORM-GEN, `P5-BOARD.6`), contract `rv64gc-lab-env-v5` |
| `uart0` | material `SIFIVE-FU540-C000`, revision `v1p5`, sha256 `5fa68a67…cab79c` |
| `eth0` | material `MICROCHIP-LAN9118`, revision `DS00002266B 2018-11-30`, sha256 `72fe68f2…1bf6ee` |

A digest match against a *newer* processor dossier is a finding, not a silent upgrade —
and since `P5-BOARD.6` the pin is **load-bearing**: the manifest generator re-derives the
digest from the live dossier (`gate_report.dossier_digest`, the one computation) and
refuses a stale pin by name.

The definition also carries the **boot contract** and the **test-control surface** as
data (`boot` / `test-control` blocks, `P5-BOARD.6`) — the platform package owns its boot
contract (`docs/ARCHOGEN_INTEGRATION.md` §2), and the export below derives from them.

## Memory map

The map is **generated, never handwritten**: [`map.md`](../../generated/profiles/netboard-lab-v0/map.md) is derived from
`board.sexp` by `scripts/gen_board.py` and drift-gated by the BOARD-GEN doctrine
(`scripts/check_board_gen.sh`) — the address map, the wiring, and the declared absences,
with region ends computed. The machine-readable half is [`hardware.sexp`](../../generated/profiles/netboard-lab-v0/hardware.sexp)
(schema [`schema/hardware.sexp`](../../schema/hardware.sexp)). This dossier narrates the
choices; it does not restate the table.

Every file this board generates (the map, twice, the hardware description, the manifest, the four
composed catalogues and the platform export below) is untracked, like every generated file
here (`GEN-UNTRACK.6`). `make sources` writes them from `board.sexp` and the units it pins,
so the links in this dossier resolve on a checkout after that step, not on the hosted web
view.

RAM is the laboratory harness's existing load base and size, so a guest built for the
laboratory runs unchanged on the board; a test runs all 204 of them that inject no fault,
and compares every step. `uart0`'s base is the FU540-C000 UART0 instance
address (v1p5 Table 58); `eth0`'s 256-byte window is the LAN9118 direct register map span
(DS00002266B Table 5-1, offsets `0x00`–`0xFC`). Instruction fetch is served from RAM only —
every MMIO region is declared non-executable, so no fetch can reach a device and no fetch
has a side effect (`OB-GC-ENV-FETCH-SUPPLY`). Page tables live in RAM only (`D-BOARD-PAGE-TABLES`).

## Reset

Cold reset only. The entry state is the CPU contract's, cited rather than restated:
M mode, `pc` at the loaded image's entry address, `x1..x31` and `f0..f31` zero, every CSR at
its declared reset value, RAM zero outside the loaded image (`OB-GC-ENV-RESET-V5`). There is no warm reset and no
retained state to order.

## Serial console

`uart0` is the **SiFive UART** of FU540-C000 v1p5 §13 — `txdata`/`rxdata`/`txctrl`/`rxctrl`/
`ie`/`ip`/`div`, 8-entry transmit and receive FIFOs, a register map designed for naturally
aligned 32-bit accesses. ⚠️ It is **not** a 16550: the design brief's "16550-compatible"
label was measured false against the pinned source (zero occurrences of "16550" in the
document) and is corrected wherever it was recorded — the source pin, not the label, was
the intent (`D-BOARD-UART-KIND`). Backend: transmit to the host console, receive from
recorded input; a live host socket is laboratory play at the `Environment` boundary.

## The network device, and why it shapes the platform

`eth0` is the LAN9118 10/100 MAC+PHY (DS00002266B). Its host bus is **programmed I/O —
no bus-master DMA** — so every device effect reaches the guest through the guest's own MMIO
accesses, the declared device region the CPU contract admits since its version 4. The
director's `2026-10-01` brief — every board touches the world — is satisfied from board v0.
Backend: **recorded-trace replay on receive** (deterministic, evidence-grade) and a
**recording sink on transmit**; a live host-socket backend stays laboratory play and may
never enter an evidence claim (`D-BOARD-NET-BACKEND`).

## Timer devices and interrupt controllers: absent by contract

This is the design's sharpest edge, and it is declared as data in `board.sexp`, not prose
only. The guest has one clock, its own hart's: `time` advances by one at every step, and the
hart's timer interrupt (Sstc) works with no device. What the contract excludes is a source
outside the hart: `OB-GC-ENV-INTERRUPT-SOURCES-V2` pins MSIP, MTIP and MEIP to zero, so a CLINT
or a PLIC would break the contract this board composes. Both devices' interrupt lines are
**unconnected and declared so**; drivers poll, and NIC receive delivery is pinned to the guest's
own polling: the device holds the next recorded packet and offers it when polled. A board with a
CLINT needs a contract version that admits one (`P5-BOARD.15`).

## Access policy

A device answers a load or store of exactly the width its datasheet defines — 32-bit for
`uart0` (§13.3), 32-bit for `eth0` (D32 strapped; §3.6 makes the bus widths
mode-exclusive, so `.1`'s 16/32 declaration narrowed to 32 at the `.4` verdict —
`D-BOARD-NIC-STRAPS`). Any other width, an atomic, an instruction fetch or a page-table walk
that reaches a device is an **access fault with no side effect** (`OB-GC-ENV-DATA-ACCESS-V4`). A
misaligned load or store never reaches a device: the CPU raises its address-misaligned
exception first (`OB-GC-FAULT-PRIORITY-V2`).

## How a run ends

When nothing more can happen on the board, when no handler runs, or at its step budget. ECALL and
EBREAK trap to the guest's own handler, as on hardware, so a guest on this board cannot tell the
harness that it finished; `semulith board run` sees that it jumps to itself, or waits, and that no
interrupt can come. The harness reads the console and the frames sent: a run on the board gives
neither a trace nor a snapshot. On `rv64i-lab-v0` a requested trap stopped the run.

## The platform capability manifest

[`platform.sexp`](../../generated/profiles/netboard-lab-v0/platform.sexp) is the board's **read-only derived export** for a
compatibility checker (`docs/ARCHOGEN_INTEGRATION.md` §3; OWN-06): the processor
identity and ISA facts, the resolved memory map, the device pins, the declared absences,
the composition dispositions, the boot contract, the time/event/ordering facts, and the
test-control surface — every facility with an explicit `presence` marker, plus the
limitations and the non-claims as data. Generated by `scripts/gen_platform.py` from the
canonical inputs (the board definition, the pinned processor's profile, the composed
obligations — all fingerprinted in the header), schema-gated by
[`schema/platform.sexp`](../../schema/platform.sexp), drift-gated by the PLATFORM-GEN
doctrine (`P5-BOARD.6`). It is never handwritten, so a consumer imports facts rather
than becoming a second hardware implementation. The consumer-absence boundary is stated
in the document itself: archogen's language and plan format are readable
(`AG-OS.1`), but no adapter reads this export yet, so its correctness legs are derivation freshness, schema
conformance and §3 coverage — never archogen acceptance.

## Dossier status

| Document | Status |
| --- | --- |
| `board.sexp` | **present** — the canonical definition, schema-validated (`P5-BOARD.1`); boot contract and test-control surface added as data (`P5-BOARD.6`) |
| device unit dossiers (`sifive-uart-lab-v0`, `lan9118-lab-v0`) | **present** — both landed fully gated (`P5-BOARD.2`, `P5-BOARD.10`) |
| unit registration (`materials/units.sexp`), the `kind` edit, the per-unit book | **present** — registration day landed all three units together (`P5-BOARD.11`) |
| composition manifest, generated maps | **present** — `composition.sexp`, the composed catalogues, `hardware.sexp`, `map.md` and `map.rs`, all generated from `board.sexp` and drift-gated by BOARD-GEN (`P5-BOARD.3`) |
| composition verdict against the CPU contract | **present** — [`COMPOSITION-VERDICT.md`](COMPOSITION-VERDICT.md): ACCEPTED, every assumption matched to a named board/device guarantee; re-decided on every commit by the BOARD-VERDICT doctrine (`P5-BOARD.4`) |
| platform capability manifest | **present** — [`platform.sexp`](../../generated/profiles/netboard-lab-v0/platform.sexp), generated from the canonical inputs and drift-gated by PLATFORM-GEN; the dossier pin verified live at derivation (`P5-BOARD.6`) |
