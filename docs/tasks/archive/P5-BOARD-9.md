# P5-BOARD ordinary history — part 9

Ordinary, directly readable task history: the design briefs of `.3` and `.4` and the ruling of `.12`, all closed, retained verbatim from `docs/tasks/P5-BOARD.md`
as `SEMULITH-P5-0046` found them (one contiguous span, in source order). The live tree keeps one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| briefs of `.3`, `.12` and `.4` | 19133 | `329a646b4fbc8b6f07584f0d8f78947bd6a0ee0f252b3c7237a8bba0dff7cf75` |

<a id="briefs-of-3-12-and-4"></a>

- `2026-10-02` (design brief for `.3`, recorded before its execution; sources: the `.1`
  machinery census naming `.3` the owner of `compose_units.py`'s tracked-board freshness
  gate, the DOSSIER's status row, and the probes measured this day against the live
  gates):
  **The scope, censused.** `.3` carries three obligations: (1) the address maps, wiring
  and hardware-description data GENERATED from `profiles/netboard-lab-v0/board.sexp`
  (the leaf goal, OWN-05); (2) the freshness proof for a TRACKED board —
  `compose_units.py`'s docstring defers it explicitly to the first tracked board
  ("manifest → derived bytes, the gen_fragments precedent"); (3) the acceptance: no
  handwritten duplicate map anywhere — measured: exactly ONE exists, the DOSSIER.md
  memory-map table (3 rows). The addresses elsewhere are dated narrative (DEV_NOTES,
  the knowledge card, the plan chapter's leaf reports) citing `D-BOARD-MEMORY-MAP`,
  never a second map.
  **Measured pre-conditions (this day; probe removed after measurement, tree clean
  before this brief).** A probe manifest composing the three real parts through
  `compose_units.py` succeeds: 99 requirements, 107 obligations, 5 sources, the
  encoding derived from rv64i-lab-v0. With the derived catalogues placed in
  `profiles/netboard-lab-v0/` (the compose docstring's own shape: "the ordinary gates
  cover it wherever it lives because it is ordinary corpus"), every profile-glob gate
  ran GREEN unchanged: RECORD-SCHEMA (14 → 16 record files), DOSSIER-SCHEMA (83),
  UNIT-COMPOSITION, PROFILE-CONSISTENCY, EXTRACTION, EXERCISE-COVERAGE,
  INTERACTION-MATRIX, SEMANTICS, GATE-REPORT, MATERIALS-BILL, SCOPE-COVERAGE,
  UNIT-BOOKS. **The one gate that fires is FACT-OWNERSHIP, exactly as designed:** the
  merged corpus adds two restatement pairs the registry does not name — the same-unit
  pair `netboard contract-obligations ← netboard requirements` and the cross-family
  restater `netboard encoding.sexp ← definitions/`. Registration, not weakening, is
  the fix (below).
  **The design, decided.**
  1. **`scripts/gen_board.py` — the one generator.** Boards are discovered BY
     DECLARATION (`profiles/*/board.sexp` glob — the `unit_shape` idiom, never a
     hardcoded id). Per board, from board.sexp alone: `composition.sexp` (the manifest —
     the part list derived from the processor + device unit pins, never a handwritten
     duplicate of them); the four composed catalogues (`requirements` /
     `contract-obligations` / `sources` / `encoding`) materialized by
     `compose_units.compose` — the ONE code path, imported, never re-implemented —
     into the board's own directory; `hardware.sexp` (the hardware description: every
     region resolved to machine integers with its computed end; the wiring — device ↔
     region ↔ access-widths ↔ interrupt-state ↔ backend; the serial console; the
     reset; the declared absences with their `satisfies` edges); and `map.md` (the
     human-readable map, hex-rendered). Every generated artifact carries the OWN-03
     fingerprint header (canonical-input sha256 + generator sha256); `--check`
     re-derives in memory and refuses drift, naming the artifact. The generator
     REFUSES, by name: a region overlap; an MMIO region naming no device (or a device
     no region); a device region that does not contain its device unit's declared
     register surface (the offsets in the unit's `state.sexp`, measured at execution)
     — a wiring inconsistency is a refusal, never a generated map with a hole.
  2. **`schema/hardware.sexp`** — the generated artifact's contract (DOSSIER-SCHEMA
     then validates it by basename; the consumers — `.4`'s verdict, the model route,
     P6's boot contract — read a shape with a governor). It is NOT P6's device tree:
     P6 pins its own hardware-description format; this is the board's internal
     generated data.
  3. **`scripts/check_board_gen.sh` — the `BOARD-GEN` doctrine.** The freshness proof
     the compose docstring defers: re-derive every artifact and byte-compare, with a
     `--self-test` whose RED arms assert the reason (a hand-edited hardware.sexp; a
     hand-edited composed catalogue; a board.sexp edit leaving stale artifacts; a
     hand-edited manifest), registered in `scripts/check_doctrines.project.sh` and
     mirrored in `DOCTRINE_ENFORCEMENT.md` + `docs/book/src/working/doctrines.md`
     (REGISTRY-MIRROR).
  4. **The one handwritten duplicate map dies.** DOSSIER.md's memory-map table is
     replaced by a link to the generated `map.md` (the acceptance: no handwritten
     duplicate map anywhere); the board book gains the generated map as a chapter
     including the ONE generated file (mdBook `{{#include}}`, UNIT-BOOKS verifies the
     build) — one owner, two readers.
  5. **FACT-OWNERSHIP registrations** (the measured pairs, plus the derivation rows):
     `obligations (netboard-lab-v0)` (owner the merged requirements, mirror the merged
     obligations, RECORD-SCHEMA — the per-unit idiom); `encodings (netboard-lab-v0)`
     (owner `definitions/riscv/`, mirror the merged encoding, BOARD-GEN); the composed
     catalogues and the generated map/hardware rows with owner `board.sexp`, governor
     BOARD-GEN. The self-test fixture re-pins to five units (`__CHECKED__ 8→9`, the
     GREEN fixture registry gains the netboard row, the comment extended) — the re-pin
     lineage (two→three at `.2`, three→four at `.10`) continues to four→five.
  6. **The DOSSIER's stale status rows, logged as a defect.** The dossier-status table
     still reads "device unit dossiers: absent, owned" and "registration: deferred,
     owned" — both landed (`.2`/`.10`/`.11`) and the table was not re-read on
     registration day. Logged here (§15: finding it creates the obligation); fixed
     with this leaf, the composition-manifest row flipping to present at the same time.
  7. **The mechanical re-derivations:** DERIVED-COUNTS (doctrine count and
     self-test-arm total, re-derived by the enumerator, never incremented); the
     KNOWLEDGE-MAP regenerated; `docs/book/src/plan/p5-p7.md` gains the `.3` section;
     `models.md` and `LIVE_STATUS.md` re-read against the new surface.
  **Not `.3`'s scope:** the composition verdict (`.4` — the composed catalogues on disk
  are its input, pre-staged here), the device models in Rust (the model route),
  firmware probes (`.5`), the capability manifest (`.6`), P6's pinned boot
  hardware-description. `gen_model_book.py`'s `BOARD_CONTRACTS` census stays
  `board.sexp + DOSSIER.md`: the census enumerates the dossier's AUTHORED contracts;
  the generated set is governed by BOARD-GEN and reviewed in the book's map chapter,
  not billed as materials.
- `2026-10-02` (the `.12` ruling, director-delegated; recorded before its execution;
  sources: the `.3` measured finding, the routes-registry gate's own code, the
  FACT-OWNERSHIP registry's completeness contract):
  **The instrument must match the failure mode.** The `.3` composed catalogues fired
  the authored per-part byte ceiling and forced a reviewed raise one day after the
  previous one; the director delegated the policy question to the signing engineer
  ("yours to decision and act upon … SOTA, SIGNOFF and PRODUCTION-GRADE"). The ruling,
  recorded in full in `decision_derived-members-of-bounded-families.md`: the per-part
  byte ceiling's founding failure mode is silent accretion in hand-maintained files —
  a property a regeneration-gated derived file CANNOT have (every byte is re-derived
  on every commit; its size is a pure function of already-bounded inputs; its real
  risks are governed by other gates). So the ceiling goes two-tier: it applies to
  every family member NOT registered in `doctrine/fact_ownership.tsv` as a mirror
  with a regeneration-doctrine governor (the closed set: STATE-GEN, DEF-GEN,
  GUEST-GEN, BOARD-GEN, GATE-REPORT, MATERIALS-BILL, BOOK-INDEX); the exemption is a
  CHECKED property (the registry is the one already completeness-checked declaration —
  no second surface, and an authored file cannot smuggle under it because nothing
  regenerates it), never a declaration. The discriminating line measured against the
  live corpus: the NIC's authored 60,112 B catalogue (governor RECORD-SCHEMA) keeps
  the authored ceiling at 0.92×; the board's composed 104,372 B catalogue (governor
  BOARD-GEN) is exempt. Aggregates still apply to derived members (population
  surprises are census-level). Consequences: the `profiles/` authored per-part returns
  to 65,536; `decision_profiles-family-composed-units` is superseded in part (its
  measurement stands; its raise was the right interim); the per-depth raise ceremony
  never recurs; a governor removed from the doctrine registry makes its exempt files
  ceiling-liable the same commit. **Design alternatives weighed and rejected:** (a)
  keep raising per-part per composition level — reviews a number, proves nothing
  about the derivation; (b) a `derived` lifecycle class on the routes registry — the
  registry is per-row and `profiles/` mixes authored + derived members in one
  directory, so the granularity is wrong and a second declaration surface would drift
  against fact_ownership.tsv; (c) fingerprint-header detection — the composed
  catalogues are record-format files that cannot carry headers. The closed regen set
  grows the day a new regeneration doctrine is registered, with that doctrine's leaf.
- `2026-10-02` (design brief for `.4`, recorded before its execution; sources: the composed
  catalogues on disk (`.3`), the four pre-wired composition records in
  `profiles/lan9118-lab-v0/`, `docs/CPU_ENVIRONMENT.md` §5, ENV-02, the discharge machinery
  (`MODEL-COMPOSE.3`), and the pinned LAN9118 artifact re-read for the strap semantics —
  §1.10, §3.6, Table 2-2, Table 2-4, Notes 5-1/5-3/5-4, §5.5.13):
  **The verdict's shape: a mechanical core, re-decided on every commit, plus an authored
  analysis.** Measured pre-conditions: `discharge_assumptions.py` over both the three parts
  and the composed unit discharges 8/8 today — but that is the obligation-graph half. The
  discharge edges of the two platform-dependent assumptions land on `OB-PLATFORM`, the
  LABORATORY platform guarantee ("declares exactly one region … and NO devices"), scoped to
  `rv64i-lab-v0` by `profile_ids`. On the board their content is re-established by the
  board's declared absences (the `satisfies` edges `.1` pre-wired) plus the device
  dispositions below — that re-establishment IS the composition verdict, and it needs a
  re-runner (the MODEL-COMPOSE.4 lesson: a capability without a re-runner regresses
  silently). **There are FOUR composition records, not three** — beyond TIME-SOURCES /
  PHY-LINK / GPIO-PINS, `OB-NIC-STRAP-RESETS` (authority `architecture`): the strap VALUES
  are the board's composition choice, `.4`-owned.
  **The four dispositions, decided** (each lands as a board.sexp `decision` carrying a new
  optional `answers` edge — the sanctioned schema-edit shape — and is mirrored into
  `hardware.sexp` as a `(disposition …)`, symmetric with the absence/`satisfies` mirroring,
  so the model route consumes them as data):
  1. `D-BOARD-NIC-STRAPS` answers `OB-NIC-STRAP-RESETS`: **D32/nD16 tied HIGH** (32-bit
     native mode — §3.6: "the native environment for the LAN9118 … no special requirements";
     the 64-bit host's natural width; EEDIO has no internal pull per Table 2-4, so this is
     an explicit board tie, declared) and **SPEED_SEL left unwired** → its internal pull-up
     (Table 2-3: `I (PU)`) latches 1 (Table 2-2: 100 Mbps + auto-negotiation ENABLED).
     Consequences: `HW_CFG` = `0x00050004`; PHY 0 bits 13/12 = 1/1; PHY 4 = `0x01E1`;
     PHY 31's HCDSPEED default = 100HD pre-negotiation.
  2. `D-BOARD-NIC-TIME-FROZEN` answers `OB-NIC-TIME-SOURCES`: **frozen.** `FREE_RUN` reads
     its reset value 0 forever; `GPT_CNT` never advances (a `TIMER_EN` write still loads
     `GPT_LOAD` — a guest-visible, datasheet-defined, deterministic state change — but the
     count never decrements, so `GPT_INT` never sets); `INT_DEAS` never runs (the interrupt
     line is unconnected, `INT_EN` resets 0 — no deassertion interval ever starts). Constant
     or guest-written-static values carry no time information; the harness's
     retired-instruction count never becomes target-visible. The deviation from wall-clock
     faithfulness is deliberate and recorded as data: a polled driver never needs the
     counters, and a guest busy-waiting on one hanging is exactly why the disposition must
     not be prose.
  3. `D-BOARD-NIC-LINK-SCENE` answers `OB-NIC-PHY-LINK`: the replay's declared link scene
     is **static and complete** — the recorded trace's wire is up at 100BASE-TX full-duplex,
     auto-negotiation complete, from before the guest's first access. The reasoning is the
     reset expectations' own precedent (`D-BOARD-RESET`: the board's cold reset completes
     before any guest access exists — the same discipline that already pins READY and
     EPC_BSY post-transient): the wire-domain transients complete before any guest read, so
     every guest-observable read sees the completed scene — BSR = `0x782D` (the `0x7809`
     reset composition with Link Status + Auto-Negotiate Complete; the latch-low Link bit
     never trips, the scene never fails), PHY 17 ENERGYON = 1 (already its reset), PHY 31
     Autodone = 1 and HCDSPEED = `110b` (§5.5.13: 100BASE-TX FD), PHY 5 = `0x01E1` (the
     declared partner scene). Note 3-11's wait-for-link succeeds at the first read.
  4. `D-BOARD-NIC-PIN-TIEOFFS` answers `OB-NIC-GPIO-PINS`: no GPIO/LED/EEPROM pins are
     wired; every pin-readable value is tied off at **0** — `GPIODn` reads 0, and the
     `EEPR_EN`-muxed MII monitor signals read 0.
  **Measured composition defect found in the brief, fixed with the leaf (§15):**
  board.sexp's eth0 declares `access-widths 16 32` citing §1.10's summary sentence — but
  §3.6 makes the widths MODE-EXCLUSIVE (the strap selects the bus width; 16-bit pairing is
  16-bit-mode operation), so with D32 strapped a 16-bit access has no datasheet-defined
  behaviour (`REQ-D-NIC-WIDTH`). The declaration narrows to **32 only**; the NIC dossier's
  pairing-latch census entry (justified by the old declaration) flips to `present false`
  with the new reason, and `state.sexp`'s census answer/consequence + the NIC DOSSIER are
  corrected in the same pass. The datasheet-facing records (`REQ-D-NIC-HBI`,
  `REQ-D-NIC-WIDTH`, `WORD_SWAP`) stay — they describe the device across both modes; the
  strap narrowing is the board's composition choice, exactly the layering the dossier
  designed for.
  **The per-assumption verdict (the leaf goal's enumeration):** RESET ← the board's cold-only
  reset block (`satisfies`) + both dossiers' POR/nRESET semantics; ADDRESS-UNITS ← 64-bit
  byte space, regions resolved in hardware.sexp, off-map = AccessFault (harness rule,
  unchanged); ACCESS-WIDTHS ← the per-device declared widths (32 UART, 32 NIC), anything
  else a board-reported contract violation (`D-BOARD-ACCESS-POLICY`), misalignment stopped
  by the CPU first (`OB-MISALIGN-DATA`); VIRTUAL-TIME (counter units, time progress) ← no
  timer device (`satisfies`) + the frozen NIC counters (disposition 2) + the UART carries
  no counter (`div` is a programmed divisor latch, not a counting register) + the CPU
  profile's CSR exclusion (the same digest-pinned unit); EVENT-DELIVERY (source priorities)
  ← no interrupt controller (`satisfies`) + both IRQ lines unconnected-and-declared — no
  sources exist, so no priority question arises; device status bits still set per datasheet
  (MMIO-visible, polled); ORDERING ← one hart, sequential, PIO devices with no DMA add no
  concurrency; FETCH-SUPPLY (instruction visibility) ← fetch from RAM only (every MMIO
  region non-executable, generator-refused otherwise), no extraneous fetch, no caches
  anywhere — stores and fetches hit the same RAM, coherent by construction;
  PARTIAL-PROGRESS (reservation invalidations) ← the profile's encoding is rv64i only: no
  A extension, no LR/SC, so no reservations exist to invalidate, and device side effects
  complete at the access. **MODEL-COMPOSE's open question answered for this board shape:**
  no operator beyond union + discharge is needed — the declared `satisfies`/`answers` edges
  close the gap the open question anticipated; recorded in the verdict document.
  **The machinery:** (a) the four obligations gain `(param (name composition_disposition)
  (value (str "required")))` — the machine-readable "the board must answer this"; (b)
  `schema/board.sexp`'s `decision` gains optional `answers` (`^OB-[A-Z0-9-]+$`, repeated,
  unique); `schema/hardware.sexp` gains `(disposition …)` (repeated-optional) and
  `gen_board.py` mirrors it; (c) the **BOARD-VERDICT doctrine**
  (`scripts/board_verdict.py` + `scripts/check_board_verdict.sh`): per tracked board —
  schema-validate board.sexp, discharge the composed unit, every `satisfies` edge resolves
  to a discharged environment-assumption, every marked obligation is answered by exactly
  one decision `answers`, every `answers` names a marked obligation — ACCEPTED prints every
  edge; any leg failing is a REJECTION by name, never a note (the leaf's acceptance).
  Self-test arms RED each leg on copies of the real board; registered + mirrored +
  DERIVED-COUNTS re-derived. (d) `profiles/netboard-lab-v0/COMPOSITION-VERDICT.md` — the
  authored verdict: the per-assumption table, §5's aspects checklist (reset wiring, memory
  attributes, source priorities, counter units, time progress, access side effects,
  reservation invalidations, instruction visibility), the four dispositions, the
  OB-PLATFORM note, the interface-test leg, the non-claims; the board book's evidence
  chapter includes it (one owner, two readers); the DOSSIER's status row flips;
  `gen_model_book.py`'s board census prose updated. (e) The NIC expectations re-pin what
  the verdict determines: `hw_cfg` → `0x00050004`, `free_run` → `0x00000000` (frozen),
  `phy_basic_status` → `0x782D` (the completed scene), the header comment corrected.
  **The interface-test leg (the leaf's second acceptance):** the laboratory's boundary and
  fixture suites re-run (`make check` + smoke) — their board-meaningful half is the RAM
  region the board preserves at the same base/size; the MMIO halves attach with the device
  models (the model route; probes are `.5`'s), named, never silently skipped.
  **FACT-OWNERSHIP:** no new rows — the verdict document is authored narrative (the
  DOSSIER.md precedent, covered by the internal-contracts census), its mechanical core
  re-decided by BOARD-VERDICT on every commit; the disposition mirrors into hardware.sexp
  ride the existing `board-map` rows.
  **Not `.4`'s scope:** the device models (Rust — the model route), probes (`.5`), the
  capability manifest (`.6`), the BOARD gate report (`.7`).

