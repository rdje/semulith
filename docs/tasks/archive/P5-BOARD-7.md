# P5-BOARD ordinary history — part 7

Ordinary, directly readable task history: the changelog's entries of October 2026, retained verbatim from `docs/tasks/P5-BOARD.md`
as `SEMULITH-P5-0036` found them (one contiguous span, in source order). The live tree keeps the later entries and one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| changelog, October 2026 | 19692 | `b6404a59da22747135f78e1f8fd1a4bff9ddbc215cc8250e3ce35d8ae24a55ea` |

<a id="changelog-october-2026"></a>

- `2026-10-01`: Design discussion recorded (boards that touch the world;
  `SEMULITH-P5-0001`). `.8` done (`SEMULITH-P5-0002`): the documentation research — the
  corpus's holdings surveyed from the snapshotted feed, ten acquisition requests filed
  through `materials/requests.sexp` (the preferred channel), pickup measured with
  chipdoc's poller (read-only, exactly the ten new ids), and the channel's filing
  mechanics recorded as a knowledge card so no session re-derives them.
- `2026-10-01`: `.9` done (`SEMULITH-P5-0003`): the channel's answers consumed —
  verified live first (`build_responses.py --report`, 5/5, exit 0), the five fulfilled
  adopted as catalog materials with every digest re-verified at fetch (52/0), all ten
  requests marked (five `resolved`, five `blocked` — each blocked a measured negative
  with its consequence named, never to be re-filed without a new route), the corpus
  re-pinned `c4ad8a2`, and the knowledge cards brought up to the §0.3/§0.5 answer
  path. `.1` inherits five sourced network-device candidates plus five measured
  negatives closing the alternatives.
- `2026-10-02`: the `.1` design brief recorded (`SEMULITH-P5-0004`): the board question
  answered — rv64i-lab-v0 v0 + 16550 UART (`SIFIVE-FU540-C000`) + LAN9118
  (`MICROCHIP-LAN9118`), timers/IRQ controllers absent BY CONTRACT (ENV-02; a CLINT/PLIC
  would be a composition rejection, not a feature), recorded-trace replay RX backend,
  polled drivers, IRQ lines unconnected-and-declared. The machinery census for `.1`
  (units kind edit, profiles/ ceiling, composition freshness gate, board schema to
  design) and the version-pin shape are in Decisions; the CPU-release-gate blocker is
  resolved for `.1`–`.4` as contract design per `ROADMAP.md` §P5.
- `2026-10-02`: `.1` done (`SEMULITH-P5-0005`) — the platform specified. The board is
  `netboard-lab-v0`: `profiles/netboard-lab-v0/board.sexp` under the new
  `schema/board.sexp`, every pin a version (unit id + version + GATE-REPORT-gated
  dossier digest; material id + revision + sha256), the memory map / cold reset /
  serial console / declared timer-and-IRQ absences all data with `satisfies`
  pre-wiring `.4`. One measured defect fixed in execution: the brief's
  "16550-compatible UART" label was false against the pinned source (zero "16550"
  occurrences in FU540-C000 v1p5); the SiFive UART (§13) is the adopted device, the
  catalog's supplies text corrected, the correction recorded as `D-BOARD-UART-KIND`.
  Registration (`materials/units.sexp`, the `kind` edit, the book) routed to `.3`;
  the `profiles/` bound re-derived to 3× (`decision_profiles-family-three-units`).
  Frontier: `.2` — device dossiers.
- `2026-10-02`: the `.2` design brief recorded (`SEMULITH-P5-0006`). Device order
  answered: the UART first (the simplest contract exercises the machinery; the NIC
  inherits it). Tree restructured — the original two-device `.2` splits into `.2` (the
  UART dossier) and `.10` (the LAN9118 dossier), one device per leaf; `.11` is
  registration day: all three units (board + both devices) register together, amending
  `.1`'s `.3` routing so the `kind` edit and the materials-bill generator's
  generalization land once, coherently. The `.2` machinery census (schema edits for
  `profile.sexp` and `contract-obligations.sexp`, the auto-attaching gates, STATE-GEN's
  non-attachment, the expectations route, the 4× `profiles/` re-derivation) is in
  Decisions. Frontier: `.2` — the UART dossier.
- `2026-10-02`: `.2` done (`SEMULITH-P5-0007`) — the first device dossier landed, fully
  gated. `profiles/sifive-uart-lab-v0/` carries 8 documents: the §13-pinned source, 19
  requirements (13 defined + 6 measured silences), 19 mirrored obligations under the new
  `device-guarantee` direction (contract `sifive-uart-v0` v0), the state document with
  its earned census, 19 verbatim decision mirrors, and 3 datasheet-derived expectation
  documents recorded before any model exists. The machinery generalized by declaration
  (`vehicle (route device-model) (comparison register-expectations)`;
  `decision_device-applicability-by-declared-vehicle`): EXTRACTION / EXERCISE-COVERAGE /
  INTERACTION-MATRIX derive device applicability with contradiction = RED; PROFILE-
  CONSISTENCY needed no conditional (measured); a device-guarantee discharges by
  construction, pinned. Measured in execution and fixed at root: the §13.8 watermark
  level-vs-hold gap (`REQ-D-UART-WM-MODE` — expectations pin a bit only when its raised
  condition holds under every reading), the `REQ-U-` id prefix colliding with
  RECORD-SCHEMA's mechanical decision→requirement mapping (renamed), the
  interaction-matrix note counted as a cell, and the FIFO resets recorded as
  "unspecified" data rather than weakening the every-element-a-reset contract.
  FACT-OWNERSHIP re-pinned to three units; the `profiles/` bound re-derived 4×
  (`decision_profiles-family-four-units`). Frontier: `.10` — the LAN9118 dossier.
- `2026-10-02`: the `.10` design brief recorded (`SEMULITH-P5-0008`). The pinned LAN9118
  artifact read in full for the register contract: no machinery edit needed (`.2`'s
  generalization by declaration covers the NIC); the census measured — 4 FIFO port
  groups + 24 direct CSRs + 12 indexed MAC CSRs + 13 PHY registers, five reset sources,
  the stated resets cross-checked per-register after the two `pdftotext` modes were
  caught disagreeing on Table 5-1's default column, the no-EEPROM auto-load path, the
  PIO-only shape confirmed. The sharpest finding: the NIC carries guest-readable time
  sources (FREE_RUN, GPT_CNT, INT_DEAS) that `OB-ENV-VIRTUAL-TIME` excludes — recorded
  as a high-risk requirement pre-wiring `.4`'s composition verdict. Scope decision: 28
  direct host-bus registers. Frontier: `.10` execution — the LAN9118 dossier lands.
- `2026-10-02`: `.10` done (`SEMULITH-P5-0009`) — the second device dossier landed, fully
  gated, with NO machinery edit (`.2`'s by-declaration generalization covered the NIC).
  `profiles/lan9118-lab-v0/` carries 9 documents: the DS00002266B-pinned source
  (digest re-verified), 52 requirements (46 defined + the reserved/unspecified/
  implementation-defined silences and deferrals), 52 mirrored obligations (contract
  `lan9118-v0` v0), the state document (49 registers across three indexing levels + 4
  FIFO families + the earned census — the TX command-parser state and the 16-bit
  pairing latch join the registers and FIFOs), 52 mechanically generated decision
  mirrors, and 3 datasheet-derived expectation documents. Measured in execution and
  recorded at root: the `pdftotext` Table 5-1 default-column disagreement (per-register
  sections are the authority), the PDF's own text layer mis-mapping §3.11's µ (hexdump-
  verified; only cleanly stated figures pinned), the blank PHY ID2 nibbles, the
  ADDRH/ADDRL defaults-vs-undefined tension, FIFO occupancy pinned empty by the INF
  resets (the UART contrast). The `profiles/` per-part bound bit for the first time —
  32→64 KiB, reviewed and recorded (`decision_profiles-family-five-units`);
  FACT-OWNERSHIP re-pinned to four units. Frontier: `.11` — registration day.
- `2026-10-02`: the `.11` design brief recorded (`SEMULITH-P5-0010`). Registration day's
  design decided: the three units register together (`netboard-lab-v0` board/board, the
  two devices device/device); the schema edits measured (`schema/units.sexp` kind
  +board/+device, the shared layer taxonomy +device); the generator generalization
  measured in FULL against the live code — beyond the `.2` routing note's two
  conditionals, the emitters load `references.sexp` (absent from all three new dossiers)
  and `emit_contracts` reads `interactions.sexp`/`guests/`/instruction-form prose, and
  MATERIALS-BILL's COMPLETENESS half would report CANNOT JUDGE — so the adaptation is
  route-keyed in ONE generator and ONE gate, with honest per-route fragment content and
  new GREEN self-test arms; the books' arc adapts per kind (no compiled-guest chapter
  for devices; the board's method chapter is composition); category-needs rows follow
  the dsp56300 full-census precedent with the devices' covered set measured (C02/C19/
  C22/C23 covered by the datasheets at layer device, C21 against the board's backend
  declaration); FACT-OWNERSHIP gains the book-side mirrors; stale "every registered
  unit" prose is re-read and corrected. Frontier: `.11` execution — the registrations,
  the books, the gates.
- `2026-10-02`: `.11` done (`SEMULITH-P5-0011`) — registration day, one coherent commit.
  The three units register (`netboard-lab-v0` board/board; the devices device/device —
  `schema/units.sexp` kind +board/+device, the shared layer taxonomy +device). The
  materials-bill machinery is route-keyed by DECLARATION (`unit_shape`: board.sexp
  present → board; the vehicle route otherwise): `gen_model_book.py`'s emitters carry
  route-honest content (the board's pin table from board.sexp; the devices' honest
  no-encoding/no-reference fragments; the per-shape internal-contracts census) and
  `check_materials_bill.sh`'s COMPLETENESS keys on the same function — with 4 new
  self-test arms (11/11). The two processor books' fragments regenerated
  byte-identical modulo the embedded generator hash (measured). Three books landed
  under `docs/models/`; the category-needs census carries 72 rows (the devices'
  covered sets name their datasheets; the board's absences are `out-of-scope` WITH
  their contract reasons, its composition categories `partial`); FACT-OWNERSHIP
  carries the book-side mirrors (46 kinds). Measured and corrected at execution: the
  BREADTH report's stale "2 registered units" prose was the GENERATOR's hardcoded
  string — fixed at the generator, regenerated (5 units, verdict `passed`);
  `models.md` updated to five units; DERIVED-COUNTS' arm total re-derived 341→345.
  Frontier: `.3` — generated maps and the hardware description.
- `2026-10-02`: the `.3` design brief recorded (`SEMULITH-P5-0012`). The scope censused:
  generated maps/wiring/hardware-description from `board.sexp` (OWN-05), the
  tracked-board freshness proof `compose_units.py` defers to the first tracked board,
  and exactly one handwritten duplicate map measured (the DOSSIER.md table). Probed
  before designing: the three parts compose (99 requirements / 107 obligations / 5
  sources, encoding from rv64i), and the composed catalogues in the board directory
  pass every profile-glob gate unchanged except FACT-OWNERSHIP, which fires on exactly
  the two new restatement pairs — registration, not weakening, is the recorded fix.
  The design: one generator (`gen_board.py`, boards discovered by declaration),
  `schema/hardware.sexp`, the `BOARD-GEN` doctrine with self-test, the duplicate map
  replaced by the generated `map.md` (one owner, two readers: DOSSIER link + book
  chapter), the FACT-OWNERSHIP rows + fixture re-pin to five units, the DOSSIER's
  stale status rows logged as a defect and fixed with the leaf. Frontier: `.3`
  execution — the generator, the gate, the generated corpus.
- `2026-10-02`: `.3` done (`SEMULITH-P5-0013`) — the maps are generated and drift-gated.
  `scripts/gen_board.py` (boards discovered by declaration) emits the seven artifacts
  from `board.sexp` alone: the composition manifest, the four composed catalogues (99
  requirements / 107 obligations / 5 sources / the rv64i encoding, materialized by the
  factorized `compose_units.compose_resolved` — one code path, the refactor measured
  byte-identical), `hardware.sexp` under its new schema, and `map.md`. The freshness
  proof `compose_units.py` deferred to the first tracked board landed as the BOARD-GEN
  doctrine (self-test 9/9, every RED arm asserting the reason; the generator refuses an
  inconsistent definition by name). The census found exactly one handwritten duplicate
  map (the DOSSIER's table) — replaced by the generated map (one owner, two readers:
  the DOSSIER links it, the book includes it). FACT-OWNERSHIP +8 rows (54 kinds), the
  fixture re-pinned to five units; DERIVED-COUNTS re-derived (32 doctrines, 354 arms).
  Measured and recorded at root: the brief's register-surface containment check is not
  implementable (device dossiers carry offsets in prose, never as data — the generator's
  refusals are scoped to what board.sexp proves; machine-readable offsets arrive with
  the device models); the DOSSIER's post-`.11` stale status rows (the brief's logged
  defect) fixed. Frontier: `.4` — the composition verdict, its input now on disk.
- `2026-10-02`: the `.12` ruling recorded (`SEMULITH-P5-0014`) — director-delegated
  ("yours to decision and act upon … SOTA, SIGNOFF and PRODUCTION-GRADE"): the
  per-part byte ceiling's founding failure mode (silent accretion in hand-maintained
  files) cannot occur in regeneration-gated derived files, so the instrument goes
  two-tier — authored members keep the ceiling, derived members are governed by their
  regeneration doctrine, exempt as a CHECKED property via the FACT-OWNERSHIP registry
  (closed regen set), never as a declaration. `decision_derived-members-of-bounded-
  families.md` carries the full ruling; `decision_profiles-family-composed-units.md`
  is superseded in part (its measurement stands; the day-old 128 KiB raise was the
  right interim). Three alternatives weighed and rejected (per-level raises, a
  lifecycle class, fingerprint-header detection). Frontier: `.12` execution — the
  two-tier gate, the registry row, the self-tests.
- `2026-10-02`: `.12` done (`SEMULITH-P5-0015`) — the two-tier per-part ceiling landed.
  `check_readme_routes.sh` carries the closed regeneration-doctrine set with a
  set/driver agreement assertion (drift refuses — the exemption can never silently
  widen), and `derived_exempt` resolves the exemption from the FACT-OWNERSHIP registry
  (mirror + regeneration governor — the one completeness-checked declaration; no second
  surface). The per-part loop now judges EVERY over-ceiling member (it previously
  inspected only the biggest): exempt members are reported as proof, the rest fail by
  name. Self-test 12 → 17 arms (17/0). On the real corpus the rule discriminates as
  ruled: both composed catalogues exempt with proof printed, the NIC's authored
  catalogue under the restored 65,536 authored ceiling; the day-old 128 KiB interim
  raise reverted (`decision_profiles-family-composed-units` superseded in part). The
  lesson PROMOTED: `docs/knowledge/a-byte-ceiling-applies-to-authored-content.md` —
  the instrument must match the failure mode. Frontier: `.4` — the composition
  verdict.
- `2026-10-02`: the `.4` design brief recorded (`SEMULITH-P5-0016`). The verdict's shape:
  the mechanical discharge (green today, 8/8 — but its platform-dependent edges land on
  `OB-PLATFORM`, the laboratory guarantee) re-established on the board by the declared
  `satisfies` edges plus FOUR composition dispositions, decided: D32 strapped (32-bit
  native mode — and a measured defect fixed with the leaf: eth0's declared 16-bit width is
  mode-exclusive per §3.6 and drops), SPEED_SEL unwired to its pull-up, the NIC time
  sources frozen, the replay link scene static-complete at 100BASE-TX FD, the pin reads
  tied off at 0. The machinery: a `composition_disposition` marker param, an `answers`
  edge on board decisions, the dispositions mirrored into hardware.sexp, and the
  BOARD-VERDICT doctrine re-deciding the verdict on every commit — an unmatched assumption
  is a rejection by name, never a note. MODEL-COMPOSE's open question (an operator beyond
  union + discharge?) answered for this board shape: none needed. Frontier: `.4`
  execution.
- `2026-10-02`: `.4` done (`SEMULITH-P5-0017`) — the composition verdict: **ACCEPTED**,
  and decided on every commit by the 33rd doctrine, BOARD-VERDICT (`board_verdict.py` +
  `check_board_verdict.sh`, self-test 6/6 with every RED asserting its reason): 8/8
  assumptions discharged, 3/3 `satisfies` edges resolved, 4/4 board-deferred obligations
  bound to exactly one decision `answers` edge — an unmatched assumption or a dangling
  edge is a rejection by name. The machinery: the `composition_disposition "required"`
  marker (`OB-NIC-STRAP-RESETS` joined the three `.10` records), the `answers` edge on
  board decisions, the dispositions mirrored into `hardware.sexp`. The dispositions
  decided: D32 tied high + SPEED_SEL at its pull-up; the NIC time sources frozen; the
  replay link scene static-complete at 100BASE-TX FD (BSR `0x782D`); pin reads tied off
  at 0. Measured in execution, fixed at root: eth0's declared 16-bit width is
  mode-exclusive per §3.6 — narrowed to 32, the pairing-latch census flipped; the
  expectations re-pinned where the verdict determines values. The authored verdict
  (`COMPOSITION-VERDICT.md` + the board book's verdict chapter) carries the
  per-assumption table, the `OB-PLATFORM` note, and the interface-test leg
  (`make check` + smoke green — the RAM half; the MMIO halves attach with the device
  models, named). DERIVED-COUNTS re-derived (33 doctrines, 365 arms). The tree file
  itself crossed the per-part ceiling at this leaf — handled by the house's own
  instrument: the older completed leaves' design briefs and checklists archived verbatim
  to `docs/tasks/archive/P5-BOARD.md` (the split, not a raise). Frontier: `.6` — the
  platform capability manifest.
- `2026-10-02`: the `.6` design brief recorded (`SEMULITH-P5-0018`) — the manifest's
  shape decided against ARCHOGEN_INTEGRATION §3's six bullets, with the
  consumer-absence boundary stated first (the director, same day: archogen is actively
  developed, far from functional — the export is the Semulith-owned side only, and
  AG-OS.1 owns the real-interface inspection when eADL lands). The census measured:
  profile facts and obligation parameters are data; the boot contract and test-control
  surface are declared nowhere; endianness is prose-only; and the board's
  `dossier-sha256` pin is display-only — the leaf makes it load-bearing.
- `2026-10-02`: `.6` done (`SEMULITH-P5-0019`) — the platform capability manifest
  landed: `profiles/netboard-lab-v0/platform.sexp` (export version 0), generated by
  `scripts/gen_platform.py` from the three fingerprinted canonical inputs through the
  one board reader / dossier mapping / record mapping, schema-gated by
  `schema/platform.sexp`, drift-gated by the 34th doctrine PLATFORM-GEN
  (`scripts/check_platform_gen.sh`, self-test 11/11, every RED asserting its reason).
  board.sexp gained the `boot` and `test-control` blocks (the platform package owns its
  boot contract, §2); the CPU's profile.sexp gained `(endianness little)` — the value's
  one owner, with the digest cascade exercised live (GC-REPORT regenerated, the pin
  re-pinned `95ebca2f…`); `gate_report.dossier_digest` factored out and now verifies
  the pin at every derivation. Every facility carries an explicit `presence` marker;
  the limitations and non-claims (including the archogen consumer-absence) are data.
  Measured in execution, fixed at root: the frozen-in-place ARCHOGEN_INTEGRATION.md
  edit reverted (DELIVERY-PROVENANCE fired as designed; the announcement lives in the
  books and the DOSSIER); the TOOLBOX `.3`/`.4` row omission backfilled; FACT-OWNERSHIP
  +3 rows (57 kinds) with the corpus census's three platform pairs; REGEN_GOVERNORS
  grew per the `.12` ruling; DERIVED-COUNTS re-derived (34 doctrines, 376 arms).
  Frontier: `.5` — firmware probes, gated on the CPU's acceptance trajectory
  (`P4-SYSTEM`).
