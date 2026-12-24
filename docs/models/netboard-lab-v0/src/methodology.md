# The method: composition as the contract

A board's method is not extraction from one document but **composition of pinned units
against a contract** — and the discipline that keeps a composition honest is that every
choice is data, versioned, with its reason.

**1. Pin versions, not names.** The processor pin is unit id + version `2` + the
GATE-REPORT-gated dossier content digest; each device pin is its datasheet's material id
+ revision + sha256. A name drifts; a digest cannot. The digest half is why the processor
pin survives a documentation edit: the dossier's content is what is pinned, and the gate
report is what vouches for it.

**2. The definition is one S-expression source of truth.** `board.sexp` under
`schema/board.sexp` — the house shape: authored once, schema-gated, narrated by
`DOSSIER.md`, with generated mirrors (this book's tables) gated against drift. Every
element of the roadmap's P5 line — memory, reset, serial console, timers, interrupt
controller — is dispositioned as data, including the two absences, each with its reason
and the obligation it satisfies.

**3. Measure the labels against the sources.** The design brief's "16550-compatible
UART" label survived review and was measured false against the pinned artifact (zero
occurrences of "16550" in FU540-C000 v1p5) before it could ossify into a device dossier;
the board adopted the SiFive UART the manual actually documents, and the correction is
recorded as `D-BOARD-UART-KIND` — a defect corrected with evidence, not edited out of
history.

**4. The composition constraint flows downhill.** The CPU contract's ten environment
assumptions are the board's design inputs, not its afterthoughts: the no-timer/no-IRQ
absences, the cold-only reset, the RAM-only fetch and page tables, the access policy, and the
recorded-trace network backend each exist *because* an assumption demands it — and the
`satisfies` fields record the wiring so `P5-BOARD.4`'s verdict is a match, not a
re-derivation. The same constraint was found *inside* a device during the NIC's
dossiering (the LAN9118's MMIO-readable counters are guest-readable time sources), and
is recorded as contract data (`REQ-D-NIC-TIME-SOURCES`) rather than discovered at the
verdict.

**5. The verdict is separate from the definition.** The composition verdict (`.4`) is
the board's evidence chapter ([The composition verdict](the-verdict.md)) — ACCEPTED,
re-decided on every commit by the BOARD-VERDICT doctrine — and since 2026-12-24 the
[firmware probes](the-probes.md) (`.5`) run on the board itself. The board can never outrank its
processor, and an accepted processor does not accept the board, which has its own gate (`BOARD`).

**6. The gate is measured, not declared.** `make generated` writes the gate's report,
`generated/profiles/netboard-lab-v0/BOARD-REPORT.md`. On 2026-12-24 all five of its questions read green: the processor was
the accepted one, the composition held, the firmware probes reached both devices, both devices kept
what they promise, and a release decision accepted the board. The first and the last are open again while the
processor's version 3 is prepared (`P4-SYSTEM.26`). All 148 declared checks are linked to tests, 38 for the serial port and 110 for the network
chip. Each negative one examines a device that breaks one promise, and has to refuse it.
Before the decision, two reviewers who had not written the board read it against its manuals, and what they found
was repaired (`P5-BOARD.19`). The board's definition states its status, and the report refuses a definition that
reads `accepted` while the gate does not. The report also says what it cannot show: a compatible manifest proves neither
that an operating system is correct nor that the manifest matches the implementation.
