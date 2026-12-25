# P5-BOARD: model one board, and prove it satisfies the accepted CPU contract

## Metadata

- Tree ID: `P5-BOARD`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §6 → **P5 — Model one board in Rust**
- Gate: `BOARD`
- Depends on: the CPU release gate (`P4-SYSTEM` → `CPU-SYSTEM`), or a separately accepted smaller profile
- Unlocks: `P6-LINUX`, `AG-OS`
- Created: `2026-09-13`
- Owner: repo-local workflow

## Goal

A minimal virtual platform — memory, reset, timers, interrupt controllers, serial console —
whose devices carry the same dossier, requirement-link and evidence machinery as the CPU, and
which **demonstrably satisfies every assumption** in the accepted CPU/environment contract.

## Non-Goals

- No Linux. Booting is `P6-LINUX`; firmware probes here are device evidence, not a boot claim.
- No device invented to make something work. A device without a source is a device without
  expected results.

## Acceptance Criteria — gate `BOARD`

Devices and composition pass their applicable gates; small firmware probes pass; **no silently
incompatible CPU/environment assumption remains**.

## Task Tree

- ID: `P5-BOARD.1` — **platform specification**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0005`)
  Goal: documented memory map, reset behaviour, timers, interrupt controller, serial console; the canonical board definition composing **exact** processor and device versions (`OWN-05`).
  Acceptance: the board profile pins versions, not names.
  Result (`2026-10-02`): the board is **`netboard-lab-v0`** — the id finalized in the
  units-registry idiom. The canonical definition is
  [`profiles/netboard-lab-v0/board.sexp`](../../profiles/netboard-lab-v0/board.sexp),
  gated by the new [`schema/board.sexp`](../../schema/board.sexp) (the first non-processor
  source-of-truth schema; DOSSIER-SCHEMA pairs them by basename), narrated by
  [`profiles/netboard-lab-v0/DOSSIER.md`](../../profiles/netboard-lab-v0/DOSSIER.md).
  Every pin is a version, not a name: the processor by unit id + version `0` + the
  GATE-REPORT-gated dossier content digest; each device by its datasheet's material id +
  revision + sha256. The memory map (2 GiB RAM at the harness's existing base, the UART at
  the sourced FU540 instance address, the NIC in a 256-byte window spanning the datasheet's
  direct register map), cold-only reset, the serial console, and the two declared absences
  (timers, interrupt controller — each carrying its reason and the obligation it satisfies)
  are DATA, with `satisfies` fields pre-wiring `.4`'s composition verdict. **One measured
  defect found and fixed in execution:** the design brief's "16550-compatible UART" label
  is false against the pinned source — a `pdftotext` census of `SIFIVE-FU540-C000` v1p5
  finds zero occurrences of "16550"; the manual's §13 UART is the SiFive UART
  (txdata/rxdata/txctrl/rxctrl/ie/ip/div, 32-bit-aligned). The source pin was the intent,
  so the board adopts the SiFive UART and the label is corrected in
  `materials/catalog.sexp` and recorded in `D-BOARD-UART-KIND`. **Scope routing recorded:**
  unit registration (`materials/units.sexp`), the `kind` edit in `schema/units.sexp`, and
  the per-unit book land with the leaf that materializes the composed board unit (`.3`) —
  the registry admits a new kind "the day a real unit needs one", and registration day
  carries UNIT-BOOKS/MATERIALS-BILL/generator consequences that are `.3`'s, not a
  specification's. The `profiles/` family's third unit directory triggered the standing
  re-derivation: 3× bound, `decision_profiles-family-three-units`.

- ID: `P5-BOARD.2` — **device dossiers, first device: the SiFive UART (`sifive-uart-lab-v0`)**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0007`)
  Goal: the UART's dossier — sources, requirements, state, reset, access semantics, side
  effects, and independently sourced expected results (catalog `C19`) — under
  `profiles/sifive-uart-lab-v0/`, reusing the CPU's dossier machinery. (Split
  `2026-10-02`: one device per leaf — `.2` the UART, `.10` the LAN9118; the original
  `.2` covered both. Device order decided at the `.2` design brief: the UART first.)
  Acceptance: devices reuse the CPU's dossier and gate machinery; they are not a lower
  tier (`docs/EVIDENCE_AND_GATES.md` §8).
  Result (`2026-10-02`): the dossier landed — 8 files: `DOSSIER.md`, `sources.sexp`
  (the §13 pin, digest re-verified from the cache), `requirements.sexp` (19 records:
  13 `defined` + 6 `unspecified` — the datasheet's measured silences are requirements of
  non-commitment), `contract-obligations.sexp` (19 obligations, contract
  `sifive-uart-v0` v0, the schema's new third direction `device-guarantee`),
  `state.sexp` (7 registers + 2 FIFOs + the earned hidden-state census: the model
  carries the registers and the FIFOs' contents/occupancies, and nothing else MMIO can
  reach), `profile.sexp` (19 decisions mirroring the requirements verbatim), and
  `expectations/` (3 documents: reset, tx-fifo, rx-watermark — datasheet-derived
  register-read expectations recorded before any model exists, EVD-05's shape at the
  device layer). The machinery was generalized **by declaration, not exemption**
  (`decision_device-applicability-by-declared-vehicle`): `schema/profile.sexp`'s
  processor-only fields went optional (the xlen precedent), the scope gained
  `mmio_registers`, `vehicle` gained `device-model`/`register-expectations`,
  `schema/expectations.sexp`'s `entry`/`instructions` went optional, and
  `scripts/dossier_sexp.py` moved in the same breath; EXTRACTION / EXERCISE-COVERAGE /
  INTERACTION-MATRIX derive device applicability from the declaration with
  contradiction = RED in both directions; PROFILE-CONSISTENCY needed no conditional
  (measured by a new GREEN device-shaped self-test arm); a device-guarantee discharges a
  CPU assumption by construction in `discharge_assumptions.py`, pinned by a new GREEN
  arm. **Measured in execution, fixed at root:** (1) §13.8's watermark bits carry a
  strict-inequality RAISED and a strict-inequality CLEARED condition and the manual never
  says level vs hold — the `==` boundary and pre-first-condition values are undetermined
  (`REQ-D-UART-WM-MODE`); the expectations pin a watermark bit only when its raised
  condition holds under every reading, and the dossier's first-draft "level conditions"
  claim was corrected before it ossified. (2) The dossier's `REQ-U-*` id prefix collided
  with RECORD-SCHEMA's mechanical decision→requirement mapping (`D-X` → `REQ-D-X`) — the
  prefix was private convention, the mapping is the contract; renamed, and the prose now
  names the records by their `unspecified` category instead. (3) Two gate-level defects
  fixed in review: INTERACTION-MATRIX counted the device n/a note as a "cell" (cell
  counts now count indented cell lines), and EXTRACTION's device leg demanded a reset per
  state element — the FIFOs' resets are now recorded AS DATA ("unspecified", sourced to
  the measured silence) rather than weakening the every-element-a-reset contract.
  FACT-OWNERSHIP re-pinned: 6 registry rows for the unit, the self-test fixtures re-pinned
  to three units (`__CHECKED__ 6→7`, `2→3`). The gate machinery edits were drafted by a
  subagent that died mid-task (usage limit); every diff was re-read and every gate re-run
  by the signing engineer before acceptance. Registration (`materials/units.sexp`, the
  `kind` edit, the book, the materials bill) is `.11`'s — the dossier is fully gated
  unregistered; what registration adds waits with its owner named.

- ID: `P5-BOARD.3` — **generated maps and hardware description**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0013`)
  Goal: address maps, wiring and hardware-description data generated from the canonical board definition (`OWN-05`).
  Acceptance: no handwritten duplicate map anywhere; generated artifacts carry their fingerprints and CI detects drift.
  Note (`2026-10-02`): the board-unit registration `.1` routed here moved to `.11` —
  one registration day for all three units, not two partial ones (Decisions, `.2`
  design brief).
  Result (`2026-10-02`): the maps are generated and drift-gated. `scripts/gen_board.py`
  discovers boards by declaration (`profiles/*/board.sexp`) and emits seven artifacts
  per board from board.sexp alone: `composition.sexp` (the manifest — the part list
  derived from the pins), the four composed catalogues (99 requirements, 107
  obligations, 5 sources, the rv64i encoding — materialized by
  `compose_units.compose_resolved`, a factorization of `compose` so the manifest-file
  path and the generator path share the ONE materialization code path; the refactor
  measured byte-identical on the real parts and self-test 9/9), `hardware.sexp` (the
  hardware description under the new `schema/hardware.sexp`: regions resolved with
  computed ends, the device↔region↔widths↔interrupt↔backend wiring, the console, the
  reset, the absences with their `satisfies` edges), and `map.md` (the human-readable
  map — the DOSSIER links it, the board book includes it: one owner, two readers,
  the include verified in the built HTML). Every artifact carries the OWN-03
  fingerprint header (canonical-input + generator sha256, repo-relative paths). The
  freshness proof `compose_units.py` deferred to the first tracked board landed as
  the **BOARD-GEN doctrine** (`scripts/check_board_gen.sh`, registered, mirrored):
  `--check` re-derives all seven and refuses DRIFT by name; the generator refuses an
  inconsistent definition by name (overlap, mmio window without device or device
  without window, executable mmio, ghost console) — self-test 9/9 with every RED arm
  asserting the reason. **The one handwritten duplicate map died**: the census found
  exactly one (the DOSSIER.md table, 3 rows); it is replaced by the generated map,
  the prose kept as decision narrative citing `D-BOARD-MEMORY-MAP`. FACT-OWNERSHIP
  gained 8 rows (the two measured corpus pairs — `obligations (netboard-lab-v0)` with
  RECORD-SCHEMA, `encodings (netboard-lab-v0)` with BOARD-GEN — plus the derivation
  rows with owner board.sexp, governor BOARD-GEN; 54 kinds total) and the fixture
  re-pinned to five units (`__CHECKED__ 8→9`, self-test 10/10). **Two measured
  findings, recorded at root:** (1) the brief's register-surface containment check is
  NOT implementable — the device dossiers carry register offsets in prose with
  datasheet citations, never as machine-readable data (measured in both `state.sexp`
  documents and the expectations); the generator's refusals are scoped to what
  board.sexp itself proves, and machine-readable offsets arrive with the device
  models, where the check belongs. (2) The DOSSIER's status table was stale post-
  `.11` (device dossiers and registration still marked absent/deferred) — the
  defect the brief logged; fixed with this leaf. (3) The `profiles/` per-part bound
  bit a second time — the first DERIVED member class: the composed
  `contract-obligations.sexp` (104,372 B) exceeds 64 KiB; handled by the standing
  reviewed-raise rule (`decision_profiles-family-composed-units`: 65,536 → 131,072
  at 0.80×, aggregates unmoved at 167 files / 1,051,283 B = 0.28×/0.37× of 5×).
  DERIVED-COUNTS fired as designed (31→32 doctrines, 345→354 arms, re-derived in
  `LIVE_STATUS.md`). The composed catalogues on disk are `.4`'s pre-staged input:
  the board directory is now an ordinary composed unit, checked by the unchanged
  tools.

- ID: `P5-BOARD.4` — **composition against the CPU contract** — the gate's core obligation
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0017`)
  Goal: for **every** CPU assumption, name the board or device guarantee that satisfies it, or reject the composition. Reset wiring, memory attributes, source priorities, counter units, time progress, access side effects, reservation invalidations, instruction visibility (`docs/CPU_ENVIRONMENT.md` §5, `ENV-02`).
  Acceptance: an unmatched assumption is a **rejection**, not a note. The laboratory's interface tests are re-run against the board provider where meaningful.
  Result (`2026-10-02`): the composition is **ACCEPTED**, and the verdict is decided, not
  narrated — the **BOARD-VERDICT** doctrine (33rd project doctrine,
  `scripts/board_verdict.py` + `scripts/check_board_verdict.sh`, self-test 6/6 with every
  RED arm asserting its reason on copies of the real board) re-decides three legs on
  every commit: the discharge over the composed catalogues (8/8), every `satisfies` edge
  resolved to a discharged assumption (3/3), and every board-deferred device obligation
  bound to exactly one decision `answers` edge (4/4). The machinery: the four deferred
  obligations (`OB-NIC-STRAP-RESETS` joined the three `.10` pre-wired records — the strap
  VALUES are `.4`-owned) carry the marker param `composition_disposition "required"`;
  `schema/board.sexp`'s `decision` gained the optional `answers` edge; the dispositions
  mirror into `hardware.sexp` (schema + generator, symmetric with the absence mirroring)
  so the model route consumes them as data. **The four dispositions, decided:**
  `D-BOARD-NIC-STRAPS` (D32 tied high — 32-bit native mode, EEDIO has no pull so the tie
  is explicit; SPEED_SEL unwired → its internal pull-up latches 1: 100 Mbps + AN
  enabled), `D-BOARD-NIC-TIME-FROZEN` (FREE_RUN reads its reset value forever, GPT_CNT
  never advances, INT_DEAS never runs — constant values carry no time information),
  `D-BOARD-NIC-LINK-SCENE` (static-complete at 100BASE-TX FD from before the guest's
  first access — the `D-BOARD-RESET` precedent the reset expectations already use for
  READY/EPC_BSY; BSR reads `0x782D`), `D-BOARD-NIC-PIN-TIEOFFS` (all pin reads 0).
  **Measured in execution, fixed at root (§15):** the board's eth0 declared 16-bit
  accesses from §1.10's summary sentence, but §3.6 makes the bus widths MODE-EXCLUSIVE —
  with D32 strapped, a 16-bit access has no datasheet-defined behaviour
  (`REQ-D-NIC-WIDTH`): the declaration narrowed to 32 (board.sexp, the generated maps
  regenerated), the NIC dossier's pairing-latch census entry flipped to `present false`
  with the new reason, the NIC DOSSIER corrected. The authored verdict landed as
  `profiles/netboard-lab-v0/COMPOSITION-VERDICT.md` (the per-assumption table with every
  aspect of the goal enumerated — source priorities/counter units/reservation
  invalidations recorded as not-arising with their reasons, never skipped; the
  `OB-PLATFORM` note stating why the discharge edges alone would be materially
  misleading), included as the board book's verdict chapter (one owner, two readers).
  The NIC expectations re-pinned what the verdict determines: `hw_cfg` → `0x00050004`,
  `free_run` → `0x00000000` (frozen), `phy_basic_status` → `0x782D` (the completed
  scene). **MODEL-COMPOSE's open question answered for this board shape:** no operator
  beyond union + discharge is needed — the declared edges close the gap. The
  interface-test leg: the laboratory's boundary and fixture suites re-run (`make check`,
  `run_smoke` — green), covering the RAM half the board preserves at the same base/size;
  the MMIO halves attach with the device models (the model route; probes are `.5`'s),
  named in the verdict document. DERIVED-COUNTS fired as designed (32→33 doctrines,
  359→365 arms, re-derived in `LIVE_STATUS.md`); FACT-OWNERSHIP gained no rows (the
  verdict document is authored narrative — the DOSSIER.md precedent; the disposition
  mirrors ride the existing `board-map` rows). The DEV_NOTES lesson: promotion declined
  (the finding's durability is the verdict + the doctrine; the measure-against-the-
  source discipline already has its knowledge cards).

- ID: `P5-BOARD.5` — **firmware probes**
  Status: `done` (`2026-12-24`; slices a to d, `SEMULITH-P5-0027` to `0030`)
  Goal: small firmware that finds and interacts with the devices it expects (catalog `C19`).
  Acceptance: a probe failure is classified as a CPU, contract, device or composition issue with an explicit owner — never as an unattributed emulator bug.
  Slices (`2026-12-23`): **a** the crate `semulith-board` and the UART's model; **b** the machine: memory, the two device regions from the
  generated hardware description, and the refusals of contract version 5, judged by the auditors that judge the laboratory's own fixtures;
  **c** the LAN9118's model; **d** the probe programs, with one planted fault each in the processor, the contract, a device and the composition.
  The new crate is outside `semulith-core`, `definitions/` and the guests, so version 2's recorded evidence still describes the engine.
  Slice a (`2026-12-23`, `SEMULITH-P5-0027`; evidence target/p5-board-5/a): the model carries the seven registers, the two FIFOs and nothing
  else, as the state census says. Its tests take the pinned bits from the three expectation documents of `2026-10-02`. Six points on which the
  manual is silent are now marked for the board to answer, by the mechanism the LAN9118 already used: `D-BOARD-UART-SILENCES` answers five and
  `D-BOARD-ACCESS-POLICY` the width. The dossier had said an off-map access is a reported contract violation; contract version 5 has a
  region answer every access of its declared width, so it reads zero and is counted for the harness instead. `D-BOARD-UART-WIRE` is new:
  characters move when the guest polls, one each way after the answer, because nothing relates the serial clock to the hart's steps. Rejected:
  sending at once, which would hide a driver that ignores `full`.
  Slice b (`2026-12-23`, `SEMULITH-P5-0028`; evidence target/p5-board-5/b): `Netboard` is the board as an `Environment`, with a run loop that stops
  at the step budget, at a register no model answers, or at a model failure. `gen_board.py` writes the map a third time, as Rust constants, so the
  crate holds no address of its own. RAM keeps a page only once it is written: with 2 GiB allocated outright the tests peaked at 5.9 GB, and at
  42 MB since. The six refusals are the processor's own contract cases, put to this board. The auditors themselves stay private to the
  laboratory's crate, so the access policy is tested here request by request instead of through them.
  Found for slice c (`2026-12-23`): step 11 of `profiles/lan9118-lab-v0/expectations/reset.expected.sexp` tells its reader to read a MAC register with
  the command `0x80000001 | index`. DS00002266B §5.3.20 makes bit 30 (R/nW) the read bit, so that is a write to `index | 1`; a read is
  `0xC0000000 | index`. The pinned values come from Table 5-6 and stand. Slice c corrects the step before a model follows it.
  Slice c (`2026-12-23`, `SEMULITH-P5-0029`; evidence target/p5-board-5/c): the LAN9118 with its four FIFOs, 24 direct registers, 12 MAC registers and
  13 PHY registers. Writing it found three silences the dossier had not recorded (`REQ-D-NIC-LEVELS`, `-BAD-PACKET`, `-EMPTY-READS`); with
  `-RESERVED` and `-WIDTH` they are now deferred to the board, which answers all five. `D-BOARD-NIC-WIRE` is the serial port's rule for frames, with two
  differences. A recorded frame does not wait for room, because the datasheet has the chip drop and count it. And each direction moves only when the
  guest asks about that direction: with the serial port's rule, a careful driver in the tests lost 6 of 27 frames to its own transmit polls. An EEPROM command never times out here,
  since the strap that selects the 32-bit bus also holds the EEPROM's data line high (§5.3.23, the note to bit 9). Eight records are `partial`: a store
  that asks for a missing function stops the run by name. Rejected: storing such a bit and going on, which would look like the chip.
  Slice d (`2026-12-24`, `SEMULITH-P5-0030`; evidence target/p5-board-5/d): three probes, `serial`, `network` and `refusals`, and the judge
  `crates/semulith-board/src/probe.rs`. A probe lists every access outside RAM with its required answer, so the first difference has a place, and the
  place has an owner. Repeating a region's accesses on the device alone separates a device from its composition. Two corrections came from running it.
  `refusals` had listed a misaligned load that the processor must stop itself. And the judge had used the board's own decoder, so a defect there
  was blamed on the processor; it now computes RAM's bounds itself. Rejected: `gen_guests.py`'s format, which has registers for each step and no
  accesses, so it could not tell a device from the board.

- ID: `P5-BOARD.6` — **platform capability manifest**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0019`)
  Goal: the read-only derived export of the accepted processor/device/board profile and its boot contract, for archogen's compatibility checker (`docs/ARCHOGEN_INTEGRATION.md` §3).
  Acceptance: derived, never handwritten; eADL imports facts rather than becoming a second hardware implementation (`OWN-06`).
  Result (`2026-10-02`): the export is **`profiles/netboard-lab-v0/platform.sexp`**
  (export version `0`), generated by the new `scripts/gen_platform.py` (boards
  discovered by declaration) from three fingerprinted canonical inputs — board.sexp
  (read through gen_board's reader, extended for the pin and the new blocks, one code
  path), the pinned processor's profile.sexp (through dossier_sexp, the mapping owner),
  and the composed contract-obligations.sexp (through records_sexp) — schema-gated by
  the new `schema/platform.sexp` (DOSSIER-SCHEMA pairs it by basename) and drift-gated
  by the new **PLATFORM-GEN doctrine** (34th project doctrine,
  `scripts/check_platform_gen.sh`, self-test 11/11 with every RED arm asserting its
  reason on copies of the real board). The document mirrors §3's six bullets: processor
  identity and ISA facts (isa `rv64i`, xlen/ilen/ialign, harts, privilege modes,
  extensions, **endianness — prose-only until this leaf gave it a data owner**:
  `(endianness little)` in the CPU's profile.sexp under a sanctioned schema edit); the
  resolved memory map; the device pins; the declared absences; the four composition
  dispositions; the **boot contract** and the **test-control surface** — both newly
  declared as data in board.sexp (`boot` / `test-control` blocks, the platform package
  owning its boot contract per §2); the time/event/ordering facts derived from the
  composed obligations' PARAMETERS (never scraped from prose — a missing obligation or
  an unemittable value refuses by name); explicit `presence` markers per facility
  (offered / absent-by-contract / limited); limitations and non-claims as data.
  **Measured in execution, fixed at root:** (1) the board's `dossier-sha256` pin was
  DISPLAY-ONLY (census: rendered by gen_model_book, re-derived by nothing) — the
  generator now re-derives the digest from the live dossier
  (`gate_report.dossier_digest`, factored out of build_cpulab, byte-identical measured)
  and REFUSES a stale pin; the leaf's own endianness edit exercised the cascade for
  real (GC-REPORT regenerated, the pin re-pinned `1879ba18…` → `95ebca2f…`). (2) The
  brief planned an ARCHOGEN_INTEGRATION.md §3 update — the file is a `frozen-in-place`
  delivered input (DELIVERY-PROVENANCE fired RED on the edit, reverted); the
  announcement lives in the live surfaces (this tree, the books, the DOSSIER). (3)
  TOOLBOX.md had no rows for the `.3`/`.4` board tooling — the omission backfilled in
  the same edit as the new rows, compressed to paired rows when the byte ceiling fired
  (20,626 → 20,274 of 20,480). (4) FACT-OWNERSHIP gained 3 rows (57 kinds): the export
  READS the composed catalogue (BOARD-GEN-fresh) but the registry names the TRUE owners
  (the CPU's profile.sexp and contract-obligations.sexp); the corpus census gained the
  three platform pairs. **The archogen boundary, recorded:** the director re-confirmed
  `2026-10-02` that archogen is actively developed and far from functional; the
  export's correctness legs are derivation freshness + schema conformance + §3
  coverage, never archogen acceptance, and the non-claims say so as data. The generator
  refuses by name: a stale pin, a missing profile fact its owner must declare, a
  boot/test-control claim the wiring contradicts, an obligation value it cannot emit
  (a time source other than `none` — the fidelity of a time-bearing platform is a
  declaration, never an invention). REGEN_GOVERNORS gained PLATFORM-GEN per the `.12`
  ruling (the set/driver agreement arm green; the exemption never fires today — the
  export is ~12 KB). DERIVED-COUNTS fired as designed (33→34 doctrines, 365→376 arms,
  re-derived in `LIVE_STATUS.md`). The board book gained the manifest chapter (the
  generated file included — one owner, two readers; UNIT-BOOKS 5/5).

- ID: `P5-BOARD.7` — **the `BOARD` gate report**
  Status: `done` (`2026-12-24`, `SEMULITH-P5-0032`; evidence target/p5-board-7/a)
  Goal: generate from pinned inputs.
  Acceptance: a compatible manifest is recorded as **not** proving the OS correct, nor that the manifest matches the implementation.
  Result: `scripts/gate_report.py netboard-lab-v0 --gate BOARD` writes `generated/profiles/netboard-lab-v0/BOARD-REPORT.md`; `make generated` writes it
  with the others and GATE-REPORT judges it. `scripts/board_gate.py` measures five axes from the board's records; `board-gate.sexp` declares only what they
  cannot say (tests, registries, limits, owners), and each declaration is verified. **The first verdict is `incomplete`.** Green: the processor is the accepted
  one, the composition answers its ten assumptions and runs the laboratory's programs, and the three firmware probes reach both devices. Open: the devices
  (`.17`) and the release decision (`.18`).

- ID: `P5-BOARD.17` — **the devices' declared checks are linked to tests**
  Status: `done` (`2026-12-24`: a `SEMULITH-P5-0033`, b `SEMULITH-P5-0034`, c1 `SEMULITH-P5-0035`, c2 `SEMULITH-P5-0036`, c3 `SEMULITH-P5-0037`, c4 `SEMULITH-P5-0038`, c5 `SEMULITH-P5-0039`)
  Result: both devices keep all they promise; 74 requirements implemented and 148 of 148 declared checks realized. Goal, slices and evidence: [retained verbatim](archive/P5-BOARD-8.md#leaf-17).

- ID: `P5-BOARD.18` — **the release decision for the board**
  Status: `done` (`2026-12-24`, `SEMULITH-P5-0042`; opened that day by `.7`)
  Goal: a recorded decision over this board's version and dossier digest, with its limits, as `P4-SYSTEM.25` did for its processor.
  Acceptance: the report reads `passed` with the decision and `incomplete` without it.
  Result (evidence target/p5-board-18): **`netboard-lab-v0` version 0 is accepted** (`decision_release-netboard-lab-v0.md`), after the repairs of `.19`. `board.sexp` could only say
  `experimental`, and `platform.sexp` hands that word to other programs, so the acceptance needed a rule: both schemas admit `accepted`, axis `B-RELEASE` is green only
  when the definition says so together with the decision, and no report is written for a board that calls itself accepted while its gate does not. 9 defects planted in
  that rule, all caught. The self-test's controls no longer depend on the live board being unfinished. The exported description had a sentence from `P5-BOARD.6`, that every
  claim waits for the processor's acceptance; it now states the board's own status. The board's 97 tests also pass as x86-64 code under Rosetta (`rosetta.log`); a native
  x86-64 host is a declared limit until the next hosted run.
  Rejected: accepting over the decision alone, with the definition still `experimental`, since a consumer reads the definition.

- ID: `P5-BOARD.19` — **an independent reading's findings, repaired before the decision**
  Status: `done` (`2026-12-24`: a `SEMULITH-P5-0040`, b `SEMULITH-P5-0041`)
  Goal: the decision of `.18` rests on a reading of the board that its author did not make. Two reviewers who had not written the code read it on `2026-12-24`: one the
  network chip against DS00002266B, one the serial port, the board, the `semulith board` command and the documents. Every finding is repaired, or declared with its reason.
  Slices: a, the network chip; b, the command and the documents.
  Acceptance: each repaired finding has a test that fails on the old code; each open reading of the datasheet has a decision in `board.sexp`.
  Slice a (evidence target/p5-board-19/a): seven differences, all in settings no probe or laboratory program uses. `FCPASS` chose which frames the host gets (§5.4.8 says it
  does not); a forced speed, a restricted advertisement and `MODE` in register 18 changed nothing (§4.7.2, §5.5.13, Table 5-9); the PHY answered at address 1 whatever
  `PHYAD` said; the receive filter modes decided who is woken (§3.5.1, Table 3-4); a runt had no Length Error; a VLAN register at zero matched a frame; and a read at an
  absent PHY kept the old data, against the board's own `D-BOARD-NIC-SILENCES`. Three readings were changed as well: a PAUSE frame needs `TX_ON` too, `SW_INT` is raised
  when its enable is set and not while it stays set, and a runt is stripped. What the manual leaves open is declared in `D-BOARD-NIC-READINGS`.
  Root cause: the tests came from the same reading as the model, so they agreed with it where it was wrong. One test, `a_pause_frame_holds_back_one_question_s_packet`, expected
  the error. 38 planted defects, all caught; three passed at first, and each showed a condition that could never matter, which is gone.
  Rejected: declaring the PHY's fixed speed as part of the scene, since a driver that forces a speed reads back whether it was obeyed.
  Slice b (evidence target/p5-board-19/b): the command and the documents. `semulith board run` said "still running" of a finished program that had enabled an interrupt no
  source can raise; "ended" of a jump through the register it writes; and "crashed" of a handler whose first instruction works at the second attempt. It now asks the
  processor's own rules, as if its timer had expired, tries a jump once more, and calls it a crash only when a second trap in a row stays in its mode. A crash report could name
  a trap handled long before. An ELF whose parts overlap, or that starts where it loads nothing, is refused; an empty part is not. A sign no longer passes for a hexadecimal
  digit, and neither an argument that is no text nor a reader that leaves makes the program panic, in any of its commands. The exported description offered traces and
  snapshots, which a run on the board does not have: both read `absent`, and `completion` says how a run ends. The serial port's dossier lacked two statements of §13.9:
  bits 31 to 20 of `div`, and the divide ratio of 16 a receiver needs, which the port now notes. 33 planted defects, all caught; eight passed at first: four were conditions that
  could not matter, which are gone, and four got a test.
  Left alone, with the reason: `profiles/rv64gc-lab-v0/ENVIRONMENT.md` stops at contract version 4, and an edit there would lapse the version-2 decision, so it is
  `P4-SYSTEM.24`'s; a misaligned request to a device is told apart from an access fault in the model, which no program can see, since the processor traps first.

- ID: `P5-BOARD.8` — **the network-connected board's documentation, researched**
  Status: `done` (`2026-10-01`, `SEMULITH-P5-0002` — the requests are filed and the
  channel's pickup measured)
  Goal: turn the `2026-10-01` design discussion (boards that touch the world) into a
  measured documentation position BEFORE `.1` picks a board: what the corpus already
  holds, and acquisition requests for the rest through the chipdoc channel.
  Acceptance: `materials/requests.sexp` parses with the one reader; chipdoc's poller
  (read-only) sees exactly the new request ids; nothing the corpus already holds is
  re-requested; every request names its consumer (`.1`'s board choice).
  Not blocked by the CPU release gate: documentation research is an input to `.1`, not
  the milestone's execution.
  Result (`2026-10-01`): the corpus survey (the snapshotted feed, corpus `92a73b6`)
  measured the holdings — a complete register-level Ethernet MAC+PHY contract
  (TI-DP83816), ESP32/C3/S3 register maps (SVD-ESPRESSIF), the SiFive FU540/FU740 manuals
  and HiFive board docs, the TI AM335x TRM (on-SoC CPSW Ethernet) — and chipdoc's own
  note that no standalone Cadence GEM / Synopsys DesignWare GMAC spec is public. Ten
  requests filed (`materials/requests.sexp`): three wired NIC/MAC datasheets with QEMU
  model precedents (LAN9118, Intel 82540EM/e1000, RTL8139), three LTE modem AT manuals
  (Quectel EC25, SIMCom SIM7600, u-blox SARA-R4), the WiFi-module command surface
  (Espressif ESP-AT), two register-documented embedded radios for the true-RFIC leg
  (Nordic nRF52840, Microchip AT86RF233), and one honest probe — Atheros AR9271
  (ath9k_htc) register-level docs, expected absent, the negative to be recorded.
  Pickup measured: `poll_semulith_gaps.py` (chipdoc, run read-only) reports exactly the
  ten new ids, exit 1. Fulfilment is chipdoc-side and asynchronous; each request's
  status flips when the feed mirrors it. The channel's filing mechanics are now recorded
  semulith-side: `docs/knowledge/the-chipdoc-request-channel.md` — they had lived only in
  the corpus-side manual, and a session re-derived them the hard way once.

- ID: `P5-BOARD.9` — **reconcile the chipdoc answers: adopt, mark, record**
  Status: `done` (`2026-10-01`, `SEMULITH-P5-0003`)
  Goal: consume the answers the channel delivered for `.8`'s ten requests — adopt the
  five fulfilled materials into `materials/catalog.sexp` (digests verified into the
  cache), mark every request `resolved`/`blocked` with its evidence, and bring the
  semulith-side channel record up to the updated protocol (CHANNEL.md §0.3/§0.5 —
  answers arrive per-request in `catalog/responses.sexp`; our statuses stay `open`
  until WE flip them, which is expected, not silence).
  Acceptance: every fulfilled artifact's sha256 verifies from the cache
  (`scripts/materials.py --verify`); every request carries its answer and its
  evidence; the knowledge card carries the answer path end-to-end; the measured
  negatives are recorded as RESULTS (a blocked answer is an answer — `.1` plans
  around them), never re-filed without a new route.
  Not milestone execution: this is channel hygiene on `.8`'s inputs, ahead of `.1`.
  Result (`2026-10-01`): the channel verified live first —
  `build_responses.py --report` → 5 fulfilled / 5 blocked, exit 0 (every open request
  answered). The five fulfilled adopted as catalog materials (`MICROCHIP-LAN9118`,
  `UBLOX-SARA-R4-AT`, `ESPRESSIF-ESP-AT`, `NORDIC-NRF52840-PS`,
  `MICROCHIP-AT86RF233`), fetched into `.materials/network/` with every sha256
  re-verified (`materials --verify: 52 verified / 0 unresolved`); the corpus pin
  re-derived to `c4ad8a2` (5696 files / 293 PDFs, the same census). All ten requests
  carry their answer: five `resolved`, five `blocked` — each blocked answer a MEASURED
  NEGATIVE with its consequence named (the LAN9118 dossier is the wired-NIC primary;
  SARA-R4 the cellular AT primary; the AR9271 probe's negative IS its answer — no
  public register-level WiFi baseband documentation exists). The knowledge cards
  carry the full ask→answer loop (`the-chipdoc-request-channel.md` refreshed with the
  §0.3/§0.5 answer path; `the-chipdoc-channel.md` updated and cross-linked, its
  measured history kept). Consequence for `.1`: the board's network device now has
  FIVE sourced candidates (wired NIC, LTE modem, WiFi module, two true RFICs) plus
  five measured negatives that close the alternatives.

- ID: `P5-BOARD.10` — **device dossiers, second device: the LAN9118 (`lan9118-lab-v0`)**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0009`)
  Goal: the NIC's dossier — sources, requirements, state, reset, access semantics, side
  effects, and independently sourced expected results (catalog `C19`) — under
  `profiles/lan9118-lab-v0/`, inheriting the device-dossier shape `.2` hardens.
  Acceptance: identical to `.2` — the full dossier and gate machinery, no lower tier
  (`docs/EVIDENCE_AND_GATES.md` §8).
  Result (`2026-10-02`): the dossier landed — 9 files: `DOSSIER.md`, `sources.sexp`
  (the DS00002266B pin, digest re-verified from the cache), `requirements.sexp` (52
  records: 46 `defined` + 1 `reserved` + 1 `unspecified` + 4 `implementation-defined` —
  the datasheet's measured silences and strap/board deferrals are requirements of
  non-commitment), `contract-obligations.sexp` (52 obligations, contract `lan9118-v0`
  v0, direction `device-guarantee`; `laboratory` authority for exactly the three
  composition dispositions), `state.sexp` (24 direct CSRs + 12 indexed MAC CSRs + 13
  doubly-indexed PHY registers + 4 FIFO families + the earned hidden-state census: the
  model carries the registers, the FIFOs' contents/occupancies, the TX command-parser
  state and the 16-bit pairing latch — and nothing else MMIO can reach; the MIL FIFOs
  are not host-visible by the datasheet's own words), `profile.sexp` (52 verbatim
  decision mirrors — generated from requirements.sexp mechanically, so drift is
  impossible by construction AND refused by gate), and `expectations/` (3 documents:
  cold-reset reads, the exact TDFREE free-space accounting with TX_ON = 0, the
  recorded-trace RX path with pop/PEEK and the underrun → RXE discipline). **No
  machinery edit was needed** — `.2`'s by-declaration generalization covered the NIC;
  the mechanical re-pins were FACT-OWNERSHIP (+6 registry rows; self-test fixtures
  `__CHECKED__ 7→8` and `3→4`, comments updated) and the `profiles/` 4× → 5×
  re-derivation (`decision_profiles-family-five-units`) — where **the per-part bound
  bit for the first time**: the NIC's mirrored catalogues exceed 32 KiB
  (contract-obligations 60,112 B), so the per-part doubled to 64 KiB, reviewed and
  recorded. **Measured in execution, recorded at root:** (1) the two `pdftotext` modes
  DISAGREE on Table 5-1's Default column (two-column layout scrambles row pairing) —
  every reset value taken from each register's own section and cross-checked
  arithmetically (TDFREE `1200h` = Table 5-3's 4608 B at the TX_FIF_SZ = 5 default);
  (2) §3.11's SRST/PHY-reset completion times render as "2 s"/"100 s" in the PDF's OWN
  text layer (hexdump-verified: a symbol-font µ mis-mapped to ASCII s by the producer,
  not an extraction drop), contradicted by §5.3.13's clean "100us" and §3.11.4's own
  100 ms bound — the dossier pins only the cleanly stated figures (first drafted as
  "µs, confirmed by extraction", measured false, corrected before landing);
  (3) PHY ID2's model/revision nibbles are blank in the datasheet — only bits [15:10]
  pin (`REQ-D-NIC-PHY-ID`); (4) ADDRH/ADDRL carry Table 5-6 defaults AND §5.4.2/§5.4.3's
  "undefined until loaded" — both recorded, nothing pinned at reset
  (`REQ-D-NIC-MAC-ADDR`); (5) unlike the UART, FIFO occupancy at reset IS pinned empty
  here — by the INF registers' stated resets (`REQ-D-NIC-FIFO-INF`). The design brief's
  sharpest finding stands as the dossier's composition records: the guest-readable time
  sources (`REQ-D-NIC-TIME-SOURCES`), the wire-domain PHY link scene under replay
  (`REQ-D-NIC-PHY-LINK`), the pin tie-offs (`REQ-D-NIC-GPIO-PINS`) — all pre-wired to
  `.4`. Registration stays `.11`'s (all three units together).

- ID: `P5-BOARD.11` — **registration day: the three units register**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0011`)
  Goal: register `netboard-lab-v0`, `sifive-uart-lab-v0` and `lan9118-lab-v0` in
  `materials/units.sexp` — one registration day: the `schema/units.sexp` `kind` edit
  (the schema sanctions a `(values …)` edit "the day a real unit needs one"), the
  materials-bill generator's generalization beyond processor-shaped units (its
  INTERNAL_CONTRACTS census is processor-shaped, measured `2026-10-02`), the three
  per-unit books under `docs/models/<unit-id>/` (UNIT-BOOKS), the category-needs rows
  (SCOPE-COVERAGE), and the rest of the registration-day consequences `.1` censused
  (BREADTH-report prose among them).
  Routing note (`2026-10-02`, from the `.2` machinery design): the materials-bill
  generator's two `sibling-crate` conditionals in `scripts/gen_model_book.py` (~:136 and
  ~:212-213) must extend to the `device-model` route — declared by the device units'
  `vehicle` blocks — or the device book refuses; and its INTERNAL_CONTRACTS census is
  processor-shaped (`encoding.sexp`, `guests/`, `interactions.sexp`), needing the same
  kind-conditional generalization. Both are `.11`'s, one generator adaptation.
  Acceptance: every registered unit passes UNIT-BOOKS, MATERIALS-BILL, SCOPE-COVERAGE
  and RECORD-SCHEMA rules 10–11 — registration is one coherent day, not three partial
  ones.
  Result (`2026-10-02`): registration day landed as one coherent commit. The three
  units register in `materials/units.sexp` (`netboard-lab-v0` kind `board`/layer
  `board`; the two devices kind `device`/layer `device`), the schema edits landed as
  the sanctioned "(values …) edit the day a real unit needs one" (`schema/units.sexp`
  kind +board/+device; the shared layer taxonomy +device in both `units` and
  `category-needs` schemas). **The generator/gate generalization is route-keyed, one
  generator + one gate** (`gen_model_book.py` `unit_shape`/`shape_contracts` derive the
  shape from the DECLARATION — `board.sexp` present for the board, the vehicle route
  otherwise — never from a guess; `check_materials_bill.sh`'s COMPLETENESS half keys on
  the same function): the board's pinned-specifications fragment enumerates the
  composition pins from board.sexp, the device fragments carry the route-honest "no
  encoding space / no reference candidates" content, the internal-contracts census is
  per-shape (device: `expectations/` is the corpus; board: `board.sexp`+`DOSSIER.md`),
  and the two processor books' fragments regenerated byte-identical but for the
  embedded generator hash (measured: `diff` minus the Generator line — empty). New
  self-test arms pin both new shapes (MATERIALS-BILL 11/11: GREEN device, GREEN board,
  RED missing-section each). **The three books landed** under `docs/models/<unit-id>/`
  (devices: introduction/materials/gaps/methodology/evidence — no compiled-guest
  chapter, probes are `.5`'s; the board: the composition narrative as the method
  chapter, no evidence chapter until `.4` — deliberate). **The category-needs census**
  carries 72 rows (24 per unit): the devices' covered set (C01/C02/C10/C11/C14/C17/
  C19/C22/C23 + the NIC's C09 sequencing disciplines) names the pinned datasheets;
  the board's declared absences are `out-of-scope` WITH their contract reasons (never
  owed, not missing) and its composition categories `partial` (the device halves rest
  on the pinned datasheets; the composition is authored, gated definition data — no
  catalog material could evidence it, and `covered` demands one). **Measured and
  corrected at execution:** the BREADTH report is DERIVED (GATE-REPORT) — its "2
  registered units" prose was the generator's hardcoded string, fixed at the generator
  (the count now derives; the abstraction sentence keys on processor units) and the
  report regenerated (`5 registered units`, verdict still `passed`); the project book's
  `models.md` "Today two units exist" updated to five with the arc-adaptation note.
  FACT-OWNERSHIP gained the book-side mirrors (46 fact kinds). DERIVED-COUNTS fired on
  the self-test-arm total (341 → 345, re-derived by the enumerator, never incremented).
  The gates: UNIT-BOOKS 5/5 books build, MATERIALS-BILL 5/5 (every fragment matches,
  every section carries its does-not-supply), SCOPE-COVERAGE `5 unit(s) may code`,
  RECORD-SCHEMA 14 record files. The DEV_NOTES lesson: promotion: declined (derive-from-declaration already has its decision records — decision_device-applicability-by-declared-vehicle, decision_gate-applicability-by-declared-vehicle — and regenerate-vs-edit is a standing house rule).

- ID: `P5-BOARD.12` — **derived members of bounded families: the right instrument**
  Status: `done` (`2026-10-02`, `SEMULITH-P5-0015`)
  Goal: the routes-registry per-part byte ceiling applies to AUTHORED content;
  regeneration-gated derived members are exempt as a CHECKED property — registered in
  `doctrine/fact_ownership.tsv` as a mirror whose governor is a regeneration doctrine
  (the closed set) — never as a declaration. The ruling:
  [`decision_derived-members-of-bounded-families`](../../docs/decisions/decision_derived-members-of-bounded-families.md),
  director-delegated `2026-10-02` (the `.3` finding was surfaced; the director assigned
  the decision to the signing engineer, SOTA/signoff-grade).
  Acceptance: an authored over-ceiling part still fails by name; a derived over-ceiling
  part registered with a regeneration governor passes; a non-regeneration governor
  (e.g. RECORD-SCHEMA) never exempts; the `profiles/` authored per-part returns to
  65,536 with the composed catalogues exempt; `decision_profiles-family-composed-units`
  marked superseded in part. Aggregates untouched.
  Routing note (`2026-10-02`): created from the `.3` surfaced finding — composed
  catalogues multiply record bytes with composition depth, and the interim reviewed
  raise (64 → 128 KiB, one day old) taxed a property derived files cannot have. The
  board's composition work owns the fix; P7's soc/computer compositions inherit it.
  Result (`2026-10-02`): the two-tier per-part rule landed in
  `scripts/check_readme_routes.sh`. The closed regeneration-doctrine set (STATE-GEN,
  DEF-GEN, GUEST-GEN, BOARD-GEN, GATE-REPORT, MATERIALS-BILL, BOOK-INDEX) lives in the
  check, each member asserted registered in the project driver (a set/driver
  disagreement REFUSES — the exemption can never silently widen); `derived_exempt`
  resolves the exemption from `doctrine/fact_ownership.tsv` (mirror + regen governor),
  the one already completeness-checked registry — no second declaration surface. The
  per-part loop now judges EVERY over-ceiling member (it previously inspected only the
  single biggest): exempt members are reported as proof (`derived: <path> …`), the
  rest fail by name. Self-test 12 → **17 arms** (GREEN the real-corpus-shaped
  exemption with the proof line; RED a validation governor keeps the authored ceiling;
  RED no exemption by adjacency; GREEN/RED the set/driver agreement), 17/17. On the
  real corpus the rule discriminates exactly as ruled: the two composed catalogues
  (104,372 B / 94,027 B) exempt with proof printed, the NIC's authored 60,112 B
  catalogue silently under the restored **65,536** authored per-part (0.92×) — the
  day-old 128 KiB interim raise reverted, `decision_profiles-family-composed-units`
  superseded in part. **Measured in execution, fixed at root:** the two regen-set arms
  were first written under a new `armregen` helper — an idiom DERIVED-COUNTS'
  enumerator does not count (it knows `arm "` and `score`), so 2 of the 17 arms were
  invisible to the arm total; caught by the enumerator's own drift verdict (357 ≠ 359)
  and fixed by folding the probe command into `arm`'s optional `[cmd...]` form — one
  counted idiom, the enumerator untouched. The lesson PROMOTED to
  `docs/knowledge/a-byte-ceiling-applies-to-authored-content.md` (+ INDEX): the
  instrument must match the failure mode.

- ID: `P5-BOARD.13` — **a board composes the accepted processor**
  Status: `done` (`2026-12-23`, slices a to c2b, `SEMULITH-P5-0022` to `0026`; closed by version 2's acceptance, `SEMULITH-P4-0450`; unblocked `2026-11-15` by `P4-SYSTEM.20` slice h, `SEMULITH-P4-0421`: `rv64gc-lab-v0` version 1, whose contract admits device regions, is accepted, `decision_release-rv64gc-lab-v0-version-1.md`, though a same-day finding qualified that acceptance and version 2 decides it again (`decision_the-applicable-arch-test-suites.md`), so the re-base can proceed on contract version 4 and this leaf's acceptance needs version 2's decision; found `2026-11-10` by `P4-SYSTEM.18` c2b, `SEMULITH-P4-0399`; design brief `2026-11-10`, `SEMULITH-P5-0020`)
  Progress (`2026-11-14`, `P4-SYSTEM.20` slice e, `SEMULITH-P4-0412`): contract version 4 is frozen. `OB-GC-ENV-DATA-ACCESS-V4` admits declared device regions, which answer declared-width loads and stores and refuse `AtomicLoad`, `StorePermission`, fetches and walks without side effect, and `OB-GC-READ-ONCE` guarantees one data read per explicit read. The re-base declares the UART and NIC windows as such regions; it still waits on version 1's release decision (slice h).
  Goal: `netboard-lab-v0` composes `rv64i-lab-v0` (`board.sexp`), whose release is experimental, while `rv64gc-lab-v0` version 0 is accepted (`decision_release-rv64gc-lab-v0.md`). `ROADMAP.md` P5 asks the board to fulfil "every assumption in the accepted CPU contract". Measure what moving the netboard onto `rv64gc-lab-v0`'s effective contract costs against a second board that composes it, decide, and carry the composition verdict over.
  Acceptance: a board composes an accepted processor, and its composition verdict judges that processor's effective contract. `.5` and `.7` follow on it.
  Design brief (`2026-11-10`, `SEMULITH-P5-0020`; `decision_a-board-needs-a-contract-that-admits-devices.md`): `rv64gc-lab-v0`'s effective contract has 57 obligations and 10 environment assumptions, against the scalar unit's 36 and 8. `OB-GC-ENV-DATA-ACCESS` admits only main memory, "with no MMIO or side-effecting reads", so no board with a device composes version 0, and `OB-GC-ENV-INTERRUPT-SOURCES-V2` rules out timers and interrupt controllers. **The call:** the netboard re-bases onto the version whose contract admits device regions; no second board. Its devices, map and generated artifacts carry over, and its 36 scalar obligations and three `satisfies` edges re-target.
  ROUTING EVIDENCE: the contract change is routed to `P4-SYSTEM.20`, because the assumption that forbids devices is the processor's own, in `profiles/rv64gc-lab-v0/contract-obligations.sexp`, and editing it moves that dossier, which only a new processor version may do. Measured: the effective contract's ten assumptions, read by `effective_contract.contract_measure`; two contradict a device board, by their statements quoted in the decision record. Outside the processor family the finding does not reproduce: the netboard's devices and the scalar contract compose today (BOARD-VERDICT green). The routing would be wrong if a board could declare its MMIO regions without the processor's contract naming them, which `BOARD-VERDICT`'s discharge rule forbids: every environment assumption needs a named guarantee.

  Brief, revised (`2026-12-23`, `SEMULITH-P5-0022`; it replaces "three `satisfies` edges re-target" above). Measured: BOARD-VERDICT's
  discharge leg matches the processor's assumptions against the processor's own guarantees, so it accepts `rv64i-lab-v0` with no
  board at all (`processor-alone.txt`). The board named its answer as data for three of the eight assumptions. On `rv64gc-lab-v0`
  the same leg refuses before it judges: three records depend on `OB-ADDRESS-SPACE`, which only `rv64i-lab-v0` states, and it reads
  all 75 records, where 58 are in force. So a re-base that keeps the rule proves little. **The calls:**
  - a, the verdict judges the board: every environment assumption is claimed by exactly one part of the board.
  - b, the device dossiers stop naming one processor's contract (`lan9118-lab-v0`'s time-source records name `rv64i`'s).
  - c, the re-base onto `rv64gc-lab-v0` at contract version 5: the verdict reads the contract in force and the base unit's
    `OB-ADDRESS-SPACE`; the ten assumptions are claimed; an access a device region refuses is an access fault
    (`OB-GC-ENV-DATA-ACCESS-V4`), no longer "a board-reported contract violation". The frozen NIC counters stay, as a declared
    limit: a guest on `rv64gc` does read time, so the old reason, no guest-reachable time source, no longer holds.
  - The netboard gets no timer or interrupt controller: `OB-GC-ENV-INTERRUPT-SOURCES-V2` rules them out. A board that has them
    needs the processor's next contract version.
  - Acceptance still waits for version 2's release decision (`P4-SYSTEM.25` b).
  Slice a (`2026-12-23`, `SEMULITH-P5-0022`; evidence target/p5-board-13/a): `satisfies` is allowed on a board decision, and
  `board_verdict.py` rejects an assumption that no part of the board claims, or that two claim. `board.sexp` gains the five missing
  claims: `D-BOARD-MEMORY-MAP`, `D-BOARD-ACCESS-POLICY`, `D-BOARD-FETCH`, and the new `D-BOARD-DEVICE-EFFECTS` for two. A claim is a named
  decision, not a proof; the check decides that none is missing or doubled. Today's board without them is rejected, naming those
  five; each of the eight removed or misdirected is rejected by name (`arms.txt`). COMPOSITION-VERDICT.md carries a dated
  correction. **Half known since October:** the book said that this leg "would pass with a CLINT bolted on" and that the declared
  edges close the gap; they closed it for three of eight.
  Found on the way: `gen_board.py` generated its files for a region that runs past 2^64; it now refuses it by name. And DOSSIER.md
  copied the processor's digest by hand and was stale (`95ebca2f…` against `bd565d6f…`); it now points to `board.sexp`.
  Slice b (`2026-12-23`, `SEMULITH-P5-0023`; evidence target/p5-board-13/b): the LAN9118's records say what its clocks are and what must
  never happen (no wall-clock time, no retired-instruction count), and that the composing board declares which guest-deterministic value they
  read. They no longer cite `rv64i-lab-env-v0`. The rule did not change, and the netboard still freezes the counters.
  For c, measured on contract version 5: 58 of the 75 records are in force, 10 of them environment assumptions. There a dependency means
  "related to", not "discharged by": three assumptions have none and seven lead to another assumption, so the discharge leg cannot judge this
  processor and the board's claims (a) are the answer; the verdict will require only that each link resolves, through a successor where the
  record is superseded. **Defect found:** `OB-GC-ENV-ADDRESS-UNITS` and `OB-GC-ENV-DATA-ACCESS-V4` depend on `OB-ADDRESS-SPACE`, which
  `rv64gc-lab-v0`'s own catalogue does not hold, while 13 other base records are mirrored there. The model is unaffected. c names the base
  unit it reads the record from; the repair, a 14th mirror, needs a contract version and belongs to `P4-SYSTEM.24`'s window.
  Slice c1 (`2026-12-23`, `SEMULITH-P5-0024`; evidence target/p5-board-13/c1): the composition tools read a versioned contract; the board
  does not move yet, and its generated files stay byte-identical. The new `contract_in_force.py` reduces a unit to its records in force
  (`effective_contract.py` computes them, unedited), carries a link to a superseded record to its successor, and reads a record that only the
  base holds from the unit the mirrors name, with all it rests on: `OB-ADDRESS-SPACE` brings three more, all guarantees. An environment
  assumption of the base is refused. `rv64gc-lab-v0` then composes at 50 requirements and 60 obligations, 10 of them assumptions; with both
  devices, 121 and 131. Two rules changed: **one document, two readers**: the processor and the UART pin the same manual and describe it each
  its own way, which the merge refused; the pin must agree, and both descriptions are kept. **The discharge leg goes from the verdict**: it
  refuses this contract 16 times and said nothing about a board; every link must resolve, and the claims judge.
  **Found:** no gate ran the self-tests of `merge_records.py`, `discharge_assumptions.py` and `compose_units.py`. Census: `git grep -nE` for the
  three names with `--self-test` over `xtask scripts Makefile .github .githooks` at `36c4e105`, less the tools themselves: 0 lines. All 35 arms
  passed when run; BOARD-GEN's controls now run them, with ten new ones.
  Slice c2a (`2026-12-23`, `SEMULITH-P5-0025`; evidence target/p5-board-13/c2a): the platform export can state the accepted processor's
  facts; the board does not move yet, and its export keeps every record. `gen_platform.py` named three records of `rv64i-lab-v0` and wrote that
  processor's answers as fixed text. It now knows two contracts, picks the one the composed unit holds records of, and reads each fact from
  the record that states it. On `rv64gc-lab-v0` five of the old sentences would be false:
  - **Time.** The guest has a clock, its hart's own: one tick per step, never host time (`hart-virtual`; the fidelity stays functional-only).
  - **Events.** The hart's own timer and software interrupts arrive (`hart-internal`); no device interrupts, and there is no controller.
  - **Completion.** ECALL and EBREAK go to the guest's own handler, and a run ends at its step budget (`step-budget-only`): a guest on this
    board cannot report that it finished. archogen's machine has a test device for that (`P5-BOARD.15`).
  - **Refused accesses.** A width a device does not declare, an atomic, a fetch or a page-table walk is an access fault with no side effect.
  - **Reset.** More than x1 to x31 has a reset value (`cold-reset-state`, `OB-GC-ENV-RESET-V5`).
  A contract version that supersedes one of the five records it reads is refused by name until the generator is reviewed against it.
  **Found:** the generator wrote a repeated field as one form with many values, which the schema refuses. No board had shown it, because
  `rv64i-lab-v0` has one privilege mode and no extension.
  Slice c2b (`2026-12-23`, `SEMULITH-P5-0026`; evidence target/p5-board-13/c2b): **the netboard composes `rv64gc-lab-v0` version 2**, contract
  version 5: 121 requirements and 131 obligations with both devices, 10 of them assumptions, each claimed once. The devices, the map and the
  four dispositions carry over. What changed beside the names:
  - `D-BOARD-PAGE-TABLES` is new: page tables live in RAM only (`OB-GC-ENV-TRANSLATION-INPUTS`).
  - `D-BOARD-DEVICE-EFFECTS` claims `OB-GC-ENV-RESERVATION-EVENTS`: the devices write no memory, so nothing but the hart ends a reservation.
  - `D-BOARD-ACCESS-POLICY` says access fault, with no side effect, where it said "a board-reported contract violation".
  - `D-BOARD-NIC-TIME-FROZEN` keeps the NIC's counters frozen for another reason. A guest can read time now, from its hart; the part counts at
    25 MHz, and nothing says how many of those cycles one step is. It is a declared limit of the board.
  - The board keeps version 0: nothing has released it, and nothing pins it.
  **Found:** `D-BOARD-RESET` was cited by the board, both device units and the materials census, and declared nowhere. Census: `git grep -c
  '(id "D-BOARD-RESET")'` at `SEMULITH-P5-0025`: 0 files, against 12 that cite it. It is declared now, and it was the only
  one: under `profiles/`, `materials/` and `docs/models/` 146 decisions are cited and 146 declared (`census.py`, a single count, not a gate).
  BOARD-VERDICT's frozen board keeps the first processor. Its three generated files were pinned copies of the live board's; `make sources`
  now composes them from the frozen definition, under `generated/frozen-boards/`, byte-identical to the reviewed pins.
  **Closed** (`2026-12-23`, `SEMULITH-P4-0450`): version 2 is accepted, so the board composes an accepted processor. That step moved the unit's
  dossier digest and re-pinned `board.sexp` in the same commit. The board itself stays experimental until `.7` runs gate `BOARD`.
  **Found:** 19 links in six unit documents led nowhere, most written one directory short; no check follows them. Ten are repaired here, in the
  dossiers of the board, its two devices and `dsp56300-lab-v0`. The nine of `rv64gc-lab-v0` are under its digest and go with `P4-SYSTEM.25` b.
  The check comes with `GEN-UNTRACK.14` b, which moves the files that some of these links name.

- ID: `P5-BOARD.14` — **the platform generator crashes on a relative board directory**
  Status: `done` (`2026-11-15`, `SEMULITH-P5-0021`; found `2026-11-15` by `P4-SYSTEM.20` slice g2, `SEMULITH-P4-0419`)
  Defect: `python3 -B scripts/gen_platform.py --board-dir profiles/netboard-lab-v0` ends in a traceback, `ValueError: 'profiles/rv64i-lab-v0' is not in the subpath of '<repository root>'`, raised in `gate_report.dossier_digest` from `relative_to(ROOT)` on the processor directory the generator derives from a relative `--board-dir`; with an absolute path it generates. `gen_board.py` takes the same argument relative. **Reproduce:** the command above with `--out-dir` under `target/` (target/p4-system-20/g2/gen-platform-relative.log). **Impact:** a re-pin done by hand with the natural command fails loudly but by traceback; PLATFORM-GEN passes absolute paths and is unaffected.
  Plan: resolve `--board-dir` (and `--out-dir`) against the working directory before use, so the generator takes what `gen_board.py` takes; a control that runs it with a relative directory into a scratch output.
  Acceptance: the relative and absolute invocations write byte-identical manifests; PLATFORM-GEN unchanged.
  Result (`SEMULITH-P5-0021`, evidence target/p5-board-14): `main` resolves `--board-dir` and `--out-dir` against the working directory before `run`. The relative invocation that ended in the traceback now writes the manifest, byte-identical to the absolute one's and to the tracked one (`cmp`). The manifest names its generator's digest, so `platform.sexp` was regenerated for the generator's new bytes (line 7 only); PLATFORM-GEN, BOARD-GEN, MATERIALS-BILL and UNIT-BOOKS ok. Maintenance between feature units.

- ID: `P5-BOARD.16` — **run any program on the board from the command line**
  Status: `done` (`2026-12-24`, `SEMULITH-P5-0031`; opened that day by `.5` d, when the user asked whether assembly already runs on the boards)
  Goal: `semulith board run <program>` places a program in the board's RAM, runs it, and shows its console text, the frames it sent and what the
  devices noted; `semulith board probe` runs the firmware probes and prints each finding. Until then only Rust code starts a program there.
  Acceptance: an ELF file and an assembly source both run; the recorded inputs come from options; a program that never ends stops at the step budget
  and says so; a store that asks for a function no model has is named.
  Result (evidence target/p5-board-16): `crates/semulith-cli/src/board.rs`, and `scripts/run_on_board.py` for an assembly file. A run has ended when
  nothing more can happen: the processor stays where it is, by a jump or by WFI, and no interrupt can come. **Found while building it:** a program that
  crashed with no handler stays at address 0, and the first version called that an end, with exit code 0. The board now passes on the
  hart's own events (`Netboard::run_observed`), so a crash is named by its first trap and its place. Rejected: a live terminal or network as input,
  which no run could repeat; and a device that switches the board off, which this board does not have (`P5-BOARD.15` brings one).

- ID: `P5-BOARD.20` — **the second board's gate report and release decision**
  Status: `active` (opened `2026-12-24` by `.15` slice j; slice a done the same day)
  Goal: `virtboard-lab-v0` answers the five questions of the gate `BOARD` as the first board does: an accepted processor, a composition that holds, probes that pass,
  the devices' declared checks linked to tests, and a release decision. Two reviewers who did not write the board read it against its sources before the decision, as in `.19`.
  Needs first: the decision on version 3 of the processor, which the board pins. `scripts/board_gate.py` takes a board from its `board-gate.sexp`, so the manifest is the first step.
  Acceptance: `generated/profiles/virtboard-lab-v0/BOARD-REPORT.md` reads each question from the tree, and refuses a board that calls itself accepted while one is open.
  Slice a (`2026-12-24`, `SEMULITH-P5-0052`; evidence target/p5-board-20/a): the manifest, `profiles/virtboard-lab-v0/board-gate.sexp`, and with it the report. It reads `incomplete`:
  `B-COMPOSITION` and `B-FIRMWARE` are green, 154 of 154 declared checks of the three devices are realized, and `B-PROCESSOR` (`P4-SYSTEM.26`), `B-DEVICES` (`.21`) and `B-RELEASE` are open.
  Found by its first run: two records of the serial port are `partial`. The first board's report said `unowned` for its processor since version 3 opened; its manifest names the owner now.
  Next: b, the two reviewers' reading, which can begin before the processor's decision; c, the decision.

- ID: `P5-BOARD.21` — **the serial port's whole character and its own rate**
  Status: `done` (`2026-12-24`; opened by `.20` slice a)
  Goal: `REQ-D-16550-LCR-FORMAT` and `REQ-D-16550-DIVISOR` at `implemented`. The part sends and receives a character as the bits on the line, with the parity and the stop bits that LCR asks for,
  and checks parity and the first stop bit itself; its baud generator counts the input clock, and a load of either latch loads the counter.
  Acceptance: the four checks of the two rules examine the line's bits and the counter; a sender with another format gives the errors that §7.7.8 says; the five probes pass.
  Slice a (`2026-12-24`, `SEMULITH-P5-0053`; evidence target/p5-board-21/a): **the bits of a character**, `crates/semulith-board/src/tl16c550c/frame.rs`. The line carries frames; the part makes
  them from LCR and finds parity errors, a missing stop bit and a break itself, where the board used to say so. Fifteen formats are held to lines written by hand from Tables 7-6 and 7-7.
  Two things the old form hid: a break has no stop bit, so FE is set with BI; and a long break is one character, since the receiver waits for the line to mark (§7.7.8, bit 4).
  19 of 19 planted faults are caught. No probe's record and no step of a program moved.
  Slice b (`2026-12-24`, `SEMULITH-P5-0054`; evidence target/p5-board-21/b): **the baud counter**. The part counts its input clock, and a load of either latch begins the count anew (§7.7.11);
  a new rate used to wait for the next character. The board's line still looks ahead and does no work per cycle: a test counts every cycle of 3,000,000 ticks beside it and gets the same.
  The judge of the probes counts cycle by cycle on its own. 12 of 12 planted faults are caught; a first round missed two, of which one showed a question the code need not ask.
  All 46 records of the serial port read `implemented`. That is less than it seems: the first of `.20` b's two readers, whose report came the same hour, found rules that the model breaks
  under checks that passed, and one check that refuses the right behaviour. So `B-DEVICES` stays open, now for `.22`.

- ID: `P5-BOARD.22` — **the serial port keeps its own time**
  Status: `pending` (opened `2026-12-24` by the reading of `.20` b; evidence target/p5-board-20/b/review-1.md)
  Goal: the reader's findings repaired at their root. The board tells the part when "a character time" has passed, on a grid that no character asked for, so the part cannot be late or early by less.
  A guest sees two of the results: the transmitter interrupt comes at once where §7.7.3 delays it, and the time-out can come after three character times and not after four.
  Three more need another board or a reset to show: auto-RTS at level 14 stops the sender a character too late (§7.2), a long break heard in a shorter format is several characters (§7.7.8),
  and a master reset loses a character that nobody has read (Table 7-2). Eleven faults planted by the reader passed all tests.
  Acceptance: the part counts its own clock for sending, receiving, the time-out and the delay; each finding has a check that failed before; the eleven planted faults are refused.

- ID: `P5-BOARD.15` — **a board for archogen's first machine**
  Status: `active` (opened `2026-12-23` by `AG-OS.1`, `SEMULITH-AG-0001`; slices a to j done `2026-12-24`)
  Goal: a board that runs archogen's bare-metal spike, then its first generated OS: `rv64gc-lab-v0`, 128 MiB of RAM at `0x8000_0000`, a CLINT
  at `0x0200_0000`, a 16550-style UART at `0x1000_0000` and the test device at `0x0010_0000` (the facts and their source: `AG-OS.1`).
  Needs first: a processor contract version that admits a machine-timer source, since version 5 holds MTIP at zero. It belongs in the window
  `P4-SYSTEM.24` waits for, so that the processor changes version once. Then a dossier and a model for each of the three devices.
  Acceptance: the spike prints its lines and ends with status 0; its corrupted build is caught and ends with status 2; the board's composition
  verdict judges the new contract. No device of this board enters the netboard.
  Brief (`2026-12-24`):
  Documents: all are held by the document corpus, so no request is needed. The timer block: the FU540-C000 manual v1p5, chapter 9 (`RVI`/SiFive entry already in
  `materials/catalog.sexp`). The serial port: TI's TL16C550C, SLLS177I, 51 pages, a 16550 with FIFOs (`peripherals/uart-tl16c550c`; in the catalogue since slice a).
  The machine: QEMU's `virt` 11.1.50 manual page, its `virt.c` and the Linux v7.2 bindings (`qemu/riscv-virt`): the same addresses as archogen's `riscv-virt-up`.
  Not held: a document of the test device `sifive,test1` at 0x0010_0000. Its only statement here is virt.c. To ask for, or to declare as laboratory choice.
  That machine is also the usual first machine for Linux, so this board can grow into P6-LINUX's (PLIC at 0x0c00_0000, virtio at 0x1000_1000).

  Processor contract, version 6, once for every interrupt a board may need:
  - The four levels MSIP, MTIP, MEIP and the external half of SEIP become inputs. A board sets them only between steps, the one place the event rule already allows
    (`OB-GC-ENV-EVENT-DELIVERY-V4`, `EventDeliveryPoint::BetweenInstructions`). The laboratory keeps them at zero, so its evidence says what it said.
  - mip.SEIP reads the software bit OR the line; a CSR read-modify-write must not write the line back (RVP-MACHINE 2.1.1.9).
  - `time` is a view of mtime (RVP-MACHINE 2.1.10): one counter. The hart advances it once per step; the timer block shows it, and a write to mtime moves it at the
    next boundary. MTIP = mtime >= mtimecmp, computed by the board at each boundary.
  - Rejected: asking the environment for its lines at every step head, a new request kind that every recorded trace would then hold.
  Cost: `state.sexp`, the engine and the contract move, so the version-2 decision and the 42 credits lapse and are captured again: one window, with P4-SYSTEM.24.

  Order: the parts that need no new contract come first, so that the window opens on finished devices. a: the serial port's dossier. b: its model. c: the timer block's
  dossier and model, over a counter that the test sets. d: the test device. e: the contract window. f: the board. g: archogen's spike on it.
  Slice a (`2026-12-24`, `SEMULITH-P5-0043`; evidence target/p5-board-15/a): `tl16c550c-lab-v0`, the third device unit, from TI's data sheet SLLS177I: 46 rules, 16 of
  them for a board to decide, the state census and 14 expected register reads, all written before a model exists. The statements were written once and put into the
  profile, the requirements and the obligations by one script, since the three must agree word for word. The tables were read from the page images: the text layer
  shifts the rows of the interrupt table by one and prints LSR bit 1 as bit 12. TI's terms prohibit reproduction, so the dossier quotes a few short phrases only.
  Limit: the machine archogen describes says `ns16550a`, and its document is QEMU's `virt.c`, not this sheet; slice f compares the two.
  Slice b (`2026-12-24`, `SEMULITH-P5-0044`; evidence target/p5-board-15/b): `crates/semulith-board/src/tl16c550c.rs`, with all 92 declared checks. The model has no clock.
  The board says when a character time has passed, so a timer interrupt and the serial port can later share one measure of time. The first serial port moves characters
  when the program polls it; that rule would not do here, since a program that sleeps until an interrupt never polls. The sixteen open points are listed in the module's
  head, one line each, and slice f puts them into `board.sexp`. Writing the model found one wrong stimulus: the FIFO expectations had not selected 8 data bits.
  Planting defects found that the checks' own port answered reads of IIR in the model's place; now the model answers for itself.
  Registration in `materials/units.sexp`, with a book for each new device, comes with the board (slice f), as it did for the first board.
  Slice c (`2026-12-24`, `SEMULITH-P5-0045`; evidence target/p5-board-15/c): `sifive-clint-lab-v0`, the timer block, with its dossier and its model
  (`crates/semulith-board/src/clint.rs`) in one step, since it is small: 18 rules, 6 of them for a board to decide, and 36 checks. The manual's chapter 9 gives the registers; the
  RISC-V machine-level ISA gives the unsigned comparison, the wrap-around and the 32-bit writes, which the manual leaves out. Table 37 has a misprint: its first reserved
  row repeats the addresses of the second. The model shows each hart two levels and holds nothing else, so the contract window needs only a way to hand them to the processor.
  Choice worth naming: `mtimecmp` starts at 0, so a program that enables the timer interrupt before it sets a time is interrupted at once. Rejected: the largest value,
  which would hide that mistake here and let it show on a machine.
  The test device's values, for slice d: archogen's spike stores `0x5555` to end with status 0 and `(code << 16) | 0x3333` to end with a failure's code, 32 bits at offset 0,
  and never reads the device (its session, `2026-12-24`; `targets/riscv-virt-up/spike/src/main.rs` at `70662d06`). QEMU's own file, which defines both, is asked of the
  document corpus (`REQ-QEMU-VIRT-DEVICES`, filed with `SEMULITH-P5-0029`).
  Slice e was done before d, as `P4-SYSTEM.26` b (`SEMULITH-P4-0452`): contract version 6 lets a board hand the processor its interrupt levels and its time.
  Slice d (`2026-12-24`, `SEMULITH-P5-0046`; evidence target/p5-board-15/d): `sifive-test-lab-v0`, the device by which a program ends its run, with its dossier and its model
  (`crates/semulith-board/src/finisher.rs`): 13 rules, 3 of them for a board to decide, and 26 checks. The corpus delivered QEMU's files the same day, at the commit asked for.
  They are the only description held, so the unit's authority is an execution environment and not an architecture, and its rules are `source-specific`. They are under the GPL: the dossier states the
  facts in its own words, and the model is written from the dossier. A program that asks twice is held to its first request: a failure is not undone by a later success.
  Slice f (`2026-12-24`, `SEMULITH-P5-0047`; evidence target/p5-board-15/f): the board, `virtboard-lab-v0`: its definition with 13 decisions, its composition verdict (10 assumptions
  claimed, 25 open points answered), and `crates/semulith-board/src/virtboard.rs`. One step of the hart is one tick of `mtime`, and the serial line runs on that clock as well.
  Both boards now share one run loop and one memory (`bus.rs`), and one comparison with the laboratory (`laboratory.rs`): 203 of its 210 programs run unchanged. Six
  inject faults that no board has, and the seventh checks that nothing answers at the address where this board has `mtime`.
  Found by its test: the timer block's model takes any width at a reserved offset, which its manual leaves open, and this board promises 4 or 8 bytes only. The board now refuses the rest.
  The clock, the levels and the serial line cost 63 host instructions a step beside about 1,935 (`/usr/bin/time -l`, 20 million steps of a five-instruction loop).
  The generators learned a board with a timer: the clock in `hardware.sexp`, and in the export its device, its rate and the test device as a way to end.
  Order from here: g, `semulith board run` for this board, then archogen's spike on it; i, its firmware probes; j, its book and the registration of the four units.
  Slice g (`2026-12-24`, `SEMULITH-P5-0048`; evidence target/p5-board-15/g): `semulith board run --board virtboard-lab-v0`. The command knows a board by six functions, and both boards
  give them. A program's request to the test device ends the run: passed is exit code 0; a failure, another status and a request for a reset are exit code 1, each named with its code. The
  codes themselves are not the command's exit code, since 2 already means a file or a command that cannot be used. "Nothing more can happen" now counts the board's timer.
  Found while reading archogen's spike (`targets/riscv-virt-up/spike/src/main.rs` at `70662d06`): it never writes LCR, and a 16550 after reset sends 5 data bits, so its lines would lose the
  top bits of every character here and on a real part. QEMU does not show it. Its session was told the same day, with the four stores that set the format.
  Slice h (`2026-12-24`, `SEMULITH-P5-0049`; evidence target/p5-board-15/h): **the console is shown as it comes.** Linux was tried on the board (`P6-LINUX`, the trial): a boot takes
  minutes, and the command printed nothing until the end, so a boot that hangs looked like one that works. The command now looks at the serial line every 65,536 steps, some
  milliseconds, and writes what is new. When nobody reads its output any more it stops, as at the end of a run, with exit code 2.
  Slice i (`2026-12-24`, `SEMULITH-P5-0050`; evidence target/p5-board-15/i): **the board's firmware probes**, five of them in `profiles/virtboard-lab-v0/probes/`: `serial`, `loopback`, `timer`,
  `refusals` and `power-off`, 75 accesses with the answer each must get. The judge knew one board; it now takes any, and `semulith board probe --board` names it. New for a board with
  a clock: every device runs alone beside the board, on the same clock; the levels and the time handed to the processor are judged between two steps, and so is a request to
  end the run; and each access states its step. The steps were counted by hand, then from the program's text by a script that runs no model (`s/count.py`), which found two of the 75 wrong.
  Found by `loopback`, in the board: `Line` raised the terminal's lines after the reset, so the first read of MSR showed three changes that never happened. A test had masked those bits.
  Found by planting defects, in the probes: a processor that never wakes was called the timer's fault, which is why an access states its step; and the board's own refusal of a halfword at a
  reserved offset was not tried, since the timer block refuses one at `msip` by itself. Limit: no probe fetches an instruction or walks a page table through a device's region.
  Slice j (`2026-12-24`, `SEMULITH-P5-0051`; evidence target/p5-board-15/j): **the board and its three devices are registered units**, each with a book, 24 answers in
  `materials/category-needs.sexp` and its generated tables under MATERIALS-BILL. Until now those checks did not look at them: they read the registry, and the four were not in it.
  Found while writing: the three device dossiers still said that no board composes them, a slice after one did; and the chapter on what a unit demands still called boards prospective.
  Left in this leaf: archogen's program, once its session names the commit that sets the serial format.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `P5-BOARD.15` | `active` | archogen's machine: archogen's spike on the second board, once it sets the serial format |
| 2 | `P5-BOARD.22` | `pending` | the serial port's own time: what the first reader found |
| 3 | `P5-BOARD.20` | `active` | slice b: two reviewers read the second board against its sources |

## Decisions

- `2026-09-13` … `2026-10-02` (the `.1`, `.2`, `.10`, `.11` design briefs and the `.1` execution amendments): archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved there on `2026-10-02` at leaf `.4`; recorded before code, kept verbatim).

- `2026-10-02` (the design briefs of `.3` and `.4`, and the `.12` ruling): [retained verbatim](archive/P5-BOARD-9.md#briefs-of-3-12-and-4).
- `2026-10-02` (design brief for `.6`, recorded before its execution; sources:
  `docs/ARCHOGEN_INTEGRATION.md` §2/§3, `RULES.md` OWN-06, the `gen_board.py` idiom, the
  dossier mapping owner (`scripts/dossier_sexp.py`), the obligation-parameter census, the
  GC-REPORT digest rule (`scripts/gate_report.py`), and the director's same-day reminder:
  archogen is actively being developed and is far from functional):
  **The consumer-absence boundary, stated first.** archogen has no functional eADL
  interface today (§1: "no eADL grammar, typed API, or archogen implementation was
  supplied"; the director re-confirmed `2026-10-02`). So `.6` builds the Semulith-owned
  side of the export boundary ONLY: a versioned, schema-gated, regeneration-gated
  manifest whose correctness legs on our side are derivation freshness, schema
  conformance, and §3 content coverage. The compatibility checker is archogen's and does
  not exist; nothing here may claim "archogen accepts this", and the manifest's
  non-claims say so. The real-interface inspection stays with `AG-OS.1` (proposed). No
  eADL parser, matcher or scheduler in Semulith (§2) and no archogen dependency — the
  manifest is consumable by ANY checker that reads the schema.
  **The §3 content census (measured this day).** §3's six bullets against tracked data:
  (1) CPU identity/profile — DATA in `profiles/rv64i-lab-v0/profile.sexp` via the mapping
  owner: id, version, architecture, base RV64I, chapter_version 2.1, spec_revision
  v20260120, harts 1, xlen 64, ilen 32, ialign 32, privilege_modes `["M"]`, extensions
  `[]` (measured: `dossier_sexp.load_profile` returns all); **endianness is prose-only**
  (REQ-D-ENDIAN / OB-ENDIAN carry the decision, never the value). (2) Memory map /
  devices / widths / interrupts / timers — DATA in board.sexp (regions, device pins with
  material/revision/sha256, access-widths, interrupt unconnected, absences with
  `satisfies`). (3) Boot contract — PARTIAL: the reset block is data; the image format
  (ELF PT_LOAD), argument convention (none), firmware services (none), ABI constraint and
  hardware-description format are NOT DECLARED as data anywhere (measured: the
  schema/board.sexp construct census — board, processor, device, backend, memory-map,
  region, reset, timers, interrupt-controller, serial-console, decision — has no boot
  construct; the ELF loading lives in `crates/semulith-cli` source). (4) Counter/time,
  events, ordering — DATA: the obligation parameters (`OB-ENV-VIRTUAL-TIME` pins
  `time_source "none"`, `csr_readable_time false`, `mmio_readable_time false`;
  `OB-ENV-EVENT-DELIVERY` pins synchronous yes / asynchronous no / controller none;
  `OB-ENV-ORDERING` pins harts 1, sequential in-order, `memory_model_claim "none"`);
  timing fidelity (functional-only, no WCET) is NOT declared. (5) Test-control —
  PARTIAL: the backends and cold reset are board data; the execution budget, trace
  selection and snapshot/resume are CLI capabilities (`semulith run --steps`,
  `--trace-stores`, `snapshot`/`resume`), not tracked data. (6) Versions / dependencies /
  fingerprints / limitations — DATA (the board's pins and `(status experimental)`).
  **The gap census (GAP-CLAIM-CENSUS):** no platform export exists — `ls
  scripts/gen_platform.py scripts/check_platform_gen.sh schema/platform.sexp` all absent;
  `grep manifest doctrine/fact_ownership.tsv` finds only the composition-manifest rows.
  **Measured integrity finding, logged and owned (§15), fixed with this leaf:** the
  board's `dossier-sha256` pin is DISPLAY-ONLY today — `gen_model_book.py` renders it and
  nothing re-derives it (census: two consumers, both display); the digest covers every
  tracked dossier file except `*-REPORT.md` (measured in `gate_report.py`), so a
  profile.sexp edit would silently stale the pin. `.6`'s generator makes the pin
  load-bearing: it re-derives the digest by gate_report's rule (imported — one code path)
  and REFUSES a stale pin.
  **The design, decided.**
  1. **board.sexp gains `(boot …)` and `(test-control …)` blocks** (schema/board.sexp —
     the sanctioned schema-edit shape; §2's table makes the platform package the boot
     contract's owner). `boot`: image format (ELF, PT_LOAD segments), load region (names
     a declared executable RAM region — the generator refuses a dangler), entry (the
     image's entry address, citing `OB-ENV-RESET`), register state (x1..x31 zeroed,
     citing `D-ENTRY-STATE`), argument convention (none), firmware services (none —
     ECALL/EBREAK are typed harness traps, `REQ-D-ECALL-EBREAK`), ABI (freestanding — no
     environment ABI), hardware-description (hardware.sexp, the board's internal
     generated data — NOT a device tree; P6 pins its own format). `test-control`:
     console capture (the console device's host-console backend), completion/failure
     signalling (the typed outcome vocabulary — RequestedTrap / Exception / ModelError /
     UndefinedCase), reset (cold only), input injection (the recorded backends),
     execution budget (the runner's step budget), trace selection (step trace + store
     trace), snapshots (snapshot/resume records). The runner capabilities are the
     platform package's DECLARATION, evidenced by the CLI's own suites — the manifest
     says so; it does not evidence them itself.
  2. **`schema/platform.sexp`** — the export's contract; DOSSIER-SCHEMA pairs
     `profiles/*/platform.sexp` by basename, automatically. Every facility carries an
     explicit presence marker (`offered` / `absent-by-contract` / `limited`) with its
     evidence edge — §3's "required versus optional facilities are explicit", answered
     from the offering side.
  3. **`scripts/gen_platform.py`** — the one generator; boards discovered BY DECLARATION
     (the gen_board idiom). Inputs: board.sexp (read through gen_board's
     `read_board`/`check_consistency` — imported, never re-implemented), the pinned
     processor unit's profile.sexp (through `dossier_sexp`, the mapping owner), and the
     composed contract-obligations.sexp (BOARD-GEN-gated; the platform-level obligation
     parameters). The OWN-03 fingerprint header names ALL canonical inputs (the
     gate_report multi-input idiom). Refusals BY NAME: a stale dossier pin (the finding
     above), a missing unit directory or profile.sexp, a schema failure, a boot/test-
     control claim contradicting the wiring (console capture without a host-console
     backend; injection without a recorded backend; a load region that is not declared,
     executable RAM). `--check` re-derives byte-exact and refuses drift.
  4. **`scripts/check_platform_gen.sh` — the PLATFORM-GEN doctrine** (the 34th project
     doctrine): freshness with self-test RED arms asserting the reason (a hand-edited
     platform.sexp → DRIFT; a board.sexp edit leaving a stale export; a stale dossier
     pin; a contradicting claim), registered in `scripts/check_doctrines.project.sh`,
     mirrored in `DOCTRINE_ENFORCEMENT.md` + `docs/book/src/working/doctrines.md`;
     `REGEN_GOVERNORS` in `check_readme_routes.sh` gains PLATFORM-GEN per the `.12`
     ruling ("the closed regen set grows the day a new regeneration doctrine is
     registered, with that doctrine's leaf"); DERIVED-COUNTS re-derived, never
     incremented.
  5. **Endianness gets its machine-readable owner**: profile.sexp gains
     `(endianness little)` (schema/profile.sexp edit — the `.11` sanctioned-edit
     precedent). The cascade is measured and lands in the same commit: the GC-REPORT
     digest changes (GATE-REPORT regenerates GC-REPORT.md), board.sexp's pin updates,
     and the new pin verification is what turns any future drift into a refusal.
  6. **The export's shape** mirrors §3's six bullets: processor identity + ISA facts;
     memory map; devices with pins; absences; dispositions; boot contract; time/events/
     ordering; test-control; versions/fingerprints (the header + pins); limitations
     (EXPERIMENTAL, conditional on the CPU's acceptance trajectory; no timers, no
     interrupts, 32-bit MMIO only, PIO no DMA, polled drivers); non-claims (a compatible
     manifest proves neither OS correctness nor manifest-implementation match — §3's own
     sentence; no archogen consumer exists today).
  7. **FACT-OWNERSHIP rows** (exact set settled at execution against the gate's verdict):
     `platform-export (netboard-lab-v0)` owner board.sexp → mirror platform.sexp,
     governor PLATFORM-GEN; the profile-facts and obligation-parameter restatements
     registered with their true owners (profile.sexp; the CPU's contract-obligations via
     the composed catalogue), never left ungoverned.
  8. **Docs:** the board book gains the platform-export chapter (one owner, two readers —
     the generated file included); `docs/book/src/plan/p5-p7.md` gains the `.6` section;
     ARCHOGEN_INTEGRATION §3 updated (the "future versioned manifest" now exists for
     netboard-lab-v0, with the consumer-absence stated); TOOLBOX.md gains the tool row;
     the doctrine mirrors; KNOWLEDGE-MAP and the book index regenerated; the live docs in
     the same commit.
  **Not `.6`'s scope:** the probes (`.5`), the `BOARD` gate report (`.7` — its "a
  compatible manifest is recorded as not proving…" acceptance is the report's, the
  manifest carries the non-claims as data), the device models in Rust, any eADL-side
  artifact, P6's pinned boot hardware-description format.

## Open Questions

- ~~Which board?~~ **Answered `2026-10-02`** (Decisions, design brief; id finalized at `.1`
  execution): **`netboard-lab-v0`** — rv64i-lab-v0 v0 + the SiFive UART + LAN9118, no
  timer/IRQ controller by contract.
- ~~Which device gets a dossier first in `.2` — the UART (simpler contract) or the NIC (the
  director's headline)?~~ **Answered `2026-10-02`** (Decisions, `.2` design brief): the
  **UART first** — the simplest contract on the board (7 registers, two 8-entry FIFOs, no
  DMA, one access width) exercises the device-dossier machinery end-to-end on the smallest
  device; the NIC (`.10`) inherits the hardened shape. The original `.2` split: `.2` the
  UART, `.10` the LAN9118, `.11` registration day.

## Design Discussions

- `2026-10-01` (director, ideas exchange — recorded to resume later; no pivot, no leaf scope
  changed): **boards that touch the world.** The director's brief: every board SEMULITH
  models shall have a network connection — maybe an RFIC chip model, i.e. any component
  letting the model's CPUs interact with reality outside the model and use the host's
  network (wifi); ideally the model's memory is accessible from the host. The director
  explicitly invited pushback and grading ("some might be feasible, others out of reach or
  totally nuts").
  **The engineer's assessment, recorded:**
  - *NIC + host networking: feasible, precedented, right-sized.* The device model is an
    ordinary bus device (registers + DMA + interrupt) — `.2`'s device-dossier machinery
    covers it unchanged. The design-critical split is the BACKEND: a recorded-trace replay
    backend (deterministic, evidence-grade, re-runnable in a fresh clone) versus a live
    host-socket backend (laboratory play). QEMU's SLiRP-style user-mode NAT shows the live
    shape is unprivileged and portable; TAP/L2 is real frames but needs host privileges and
    is macOS-hostile (vmnet), so it is the later, named extension. The live backend must
    sit at the `Environment` boundary (`crates/semulith-core/src/env.rs` — the sanctioned
    plug point) and may never enter a deterministic evidence claim; the recorded backend is
    the evidence leg. Guest→host networking is a CAPABILITY the harness declares — typed
    and auditable, the contract/obligations machinery's native shape.
  - *RFIC model: feasible as a device; the blocker is documentation, not modeling.* WiFi
    baseband register maps are mostly NDA; radios with public register documentation exist
    (e.g. the nRF52 BLE radio's public Product Spec; IEEE 802.15.4 parts like the
    AT86RF233). A synthetic RFIC with a declared contract is always possible and never a
    compatibility claim — the same discipline as `synth24`. Renode (802.15.4/BLE medium
    models with Wireshark bridges) is the existence proof that simulators do radios.
  - *Host access to the model's memory: feasible, cheap, and already half-built.* The
    canonical-dump/snapshot machinery plus the bench `Observer` are the spine; a live
    inspector (GDB-stub-style or a memory socket) is LAB-BENCH-shaped. Note:
    `LAB-BENCH.2` is feedback-gated — this message is relevant feedback for it.
  - *Consequence for `.1`'s open question:* "which board" gains a candidate criterion —
    prefer a board whose network device has PUBLIC register documentation, so the device
    dossier has sources (the tree's own non-goal: no device without a source).
  **Resume here when P5 opens; nothing in P3-BREADTH's frontier changes.**
- `2026-12-24` (director, ideas exchange — recorded to resume later; no pivot, no leaf scope changed): **boards of our own, and a board
  linter.** Until now a board is specified first and modelled after. The director asks whether SEMULITH could compose boards from its own components, propose
  new board types with their feature sets, and boot on them; and for a linter that assembles a board if and only if its description respects
  the rules of booting.
  **The engineer's assessment, recorded:**
  - *Composing: feasible, and done once by hand.* `netboard-lab-v0` is no product: it joins our processor, a SiFive UART and an LAN9118. Three
    things are missing. More components come first: a timer and an interrupt controller, which Linux needs anyway, then storage. Then a machine built from the
    description: `map.rs` is generated, but `Netboard` itself is written by hand for its two devices. Then proposals for a stated purpose.
  - *The cost is in the components.* Each needs a public document, a dossier, a model and its tests. Joining them is the cheap part.
  - *The linter: right, and part of it exists.* `gen_board.py` refuses overlapping regions, a device without a region and a console that names no device;
    `board_verdict.py` rejects a processor assumption nobody claims. Those rules ask whether a board is consistent, not whether it can boot.
  - *Boot rules depend on what boots*, so they are data: one `.sexp` rule set per target, read by one tool that names each broken rule and why.
    A bare program needs memory at its load address and a console. Linux also needs a timer, enough memory, a console it has a driver for, and
    every interrupt line wired to a controller.
  - *A linter shows that a board cannot boot, never that it does.* A board is called bootable after the linter passes and a small program has really booted.
  The same day the director extended the idea to **processors: a linter per category** (CPU, DSP, MCU, GPU, NPU) whose rules are that category's
  invariants, new ones composed from requirements, and descriptions generated at random that match the rules strictly. The assessment:
  - *Layers, not five linters.* Common rules (encodings do not overlap, every register is defined, reset is defined), then each category's own. An MCU
    is a processor and a small board, so it reuses both sets. A beginning exists: the RISC-V extensions name what they require (`OB-EXT-CLOSURE`).
  - *Random generation tests the tools first.* A generated description that follows every rule and does not build or run shows a missing rule or a
    defect. Valid is not useful: requirements choose among the valid ones.
  - *An invented processor has no reference and no compiler.* RISC-V comes first, because its extensions can be mixed and the reference simulators
    can be set to many of the same mixes. GPUs and NPUs come last: no unit models either, and rules are drawn from what has been modelled.
  **Resume here after `.15`:** two boards show what a machine built from its description must share.

## Blockers

- ~~The CPU release gate.~~ Resolved for `.1`–`.4` (`2026-10-02`): `ROADMAP.md` §P5 — *"contract
  design starts now; board execution still follows CPU validation."* The platform specification
  (`.1`), device dossiers (`.2`), generated maps (`.3`) and the composition verdict (`.4`) are
  contract design over an already-gated CPU contract (`rv64i-lab-v0` passed G1 `2026-09-30`);
  the board inherits the CPU's EXPERIMENTAL status and every board claim must read as
  conditional on it. Firmware probes (`.5`) and the `BOARD` gate verdict (`.7`) stay gated on
  the CPU's own acceptance trajectory — the composition can never outrank its processor.
- `2026-11-10`: `CPU-SYSTEM` reads `passed` for `rv64gc-lab-v0` version 0 (`P4-SYSTEM.18` c2b). The netboard composes
  `rv64i-lab-v0`, so `.5` and `.7` now wait on `.13`, a board on the accepted processor, not on the CPU gate.
- `2026-12-23`: resolved. The netboard composes `rv64gc-lab-v0` version 2, which is accepted, so nothing outside this tree holds `.5` and `.7`.

## Acceptance Checklist (filled per leaf at execution time)

`P5-BOARD.15` slice j (`2026-12-24`, `SEMULITH-P5-0051`):

- [x] **ROOT CAUSE (the issue)** — `grep -c '^(unit ' materials/units.sexp` was 6 and `ls -d profiles/*/ | wc -l` 10: UNIT-BOOKS, MATERIALS-BILL and SCOPE-COVERAGE read the registry, so they judged neither the second board nor its devices.
- [x] **FIX** — four books under `docs/models/`; four rows in `materials/units.sexp` and 96 in `materials/category-needs.sexp`; their generated tables in `doctrine/fact_ownership.tsv`.
- [x] **ADDRESSED (verified)** — `scripts/check_unit_books.sh`: `10 book(s)`; `scripts/check_materials_bill.sh` and `scripts/check_scope_coverage.sh` judge ten units, `rc=0` each (`target/p5-board-15/j/pre.log`).
- [x] **NO REGRESSION** — the 46 prechecks: `grep -v rc=0 target/p5-board-15/j/pre.log` names `citation_quotes` alone, which has no document corpus in a scratch folder and passes in the main tree. The first commit was refused by the gate's own `scripts/probe_matched_gpr_collector.py`: on a busy host a child that had been killed still finished a write. The test gives it two seconds to go now, and still fails when nothing is killed.
- [x] **LOCKSTEP** — `README.md`, the catalogue of books, the chapter on what a unit demands, the P5 chapter, the four dossiers, live documents.

`P5-BOARD.15` slice i (`2026-12-24`, `SEMULITH-P5-0050`):

- [x] **ROOT CAUSE (the issue)** — `ls profiles/virtboard-lab-v0/probes` found no such directory, and `grep -c 'netboard::' crates/semulith-board/src/probe.rs` was 1: the judge could run the first board alone.
- [x] **FIX** — `crates/semulith-board/src/probe.rs` judges any board, with one file for each beside it; `schema/probe.sexp` and `scripts/gen_probes.py` learn steps, levels and a request to end; five
  probes; `crates/semulith-board/src/virtboard/line.rs` raises the lines before the reset ends; `semulith board probe --board`.
- [x] **ADDRESSED (verified)** — `semulith board probe --board virtboard-lab-v0`: five times `passed`. `cargo test -p semulith-board`: `test result: ok. 140 passed; 0 failed`, among them 288 planted
  faults at the 75 accesses, 17 between two steps, and a processor that loses one step anywhere. `gen_probes --self-test: 29 pass / 0 fail`. 17 of 17 defects written into the real
  sources are given to the part that has them (`faults.txt`).
- [x] **NO REGRESSION** — the first board's four probes pass with their 632 planted faults unchanged; `cargo test -p semulith-cli --test board`: `test result: ok. 28 passed; 0 failed`.
- [x] **LOCKSTEP** — the first board's book, the toolbox, the P5 chapter, the ownership register, live documents.

`P5-BOARD.15` slice h (`2026-12-24`, `SEMULITH-P5-0049`):

- [x] **ROOT CAUSE (the issue)** — `grep -c 'sent()' crates/semulith-cli/src/board.rs` was 0: the command read the serial line once, after the run, so a Linux boot of 330,000,000 steps showed its first character after 128 s, and a suspended one showed none.
- [x] **FIX** — `crates/semulith-cli/src/board.rs`: `Console` writes what the serial line has gained, during the run and at its end; a failed write ends the run.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 28 passed; 0 failed`. Three are new: a program that sends one character and then runs for ever is read while
  it runs, a reader that leaves ends the run, and a run of some 400,000 steps shows its text once. 6 of 6 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — the 25 earlier tests of the command pass unchanged, `cargo test -p semulith-cli`: `0 failed` in all eight test programs.
- [x] **LOCKSTEP** — the toolbox, the P5 chapter, `P6-LINUX.md`, live documents.

`P5-BOARD.15` slice g (`2026-12-24`, `SEMULITH-P5-0048`):

- [x] **ROOT CAUSE (the issue)** — `grep -c Virtboard crates/semulith-cli/src/board.rs` was 0: the second board ran from Rust tests only, and no file could be run on it.
- [x] **FIX** — `crates/semulith-cli/src/board.rs`: `--board`, one trait for what the command needs, and the test device's request as the run's end; `run_on_board.py`'s help; the dossier's example.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 25 passed; 0 failed`, five of them for the second board: every request to the test device, the console, seven ways to
  wait for the timer or not, the clock, and the limits of the board. The dossier's example passes with exit code 0. 20 of 20 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — the first board's 20 tests of the command pass unchanged, `cargo test -p semulith-cli --test board`: `0 failed`.
- [x] **LOCKSTEP** — DOSSIER.md, the first board's book, the toolbox, the P5 chapter, live documents.

`P5-BOARD.15` slice f (`2026-12-24`, `SEMULITH-P5-0047`):

- [x] **ROOT CAUSE (the issue)** — `grep -c 'values true' schema/board.sexp` found no board that may have a timer, and `gen_platform.py` refused one by name: no program could be interrupted by a device.
- [x] **FIX** — `profiles/virtboard-lab-v0/` (definition, dossier, verdict); `virtboard.rs`, `virtboard/line.rs`, `bus.rs`, `laboratory.rs`; two methods of `tl16c550c.rs`; `gen_board.py`, `gen_platform.py` and three schemas.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 136 passed; 0 failed`. A program is interrupted ten times, 1,000 ticks apart to the tick; one prints and one
  echoes at the rate of the line; one ends its run as failed. Every request at every address of the three regions is compared with the device alone. 45 of 45 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — the first board's tests pass on the shared run loop, `204` laboratory programs included; `BOARD-GEN --self-test: 23 pass / 0 fail`, `PLATFORM-GEN --self-test: 28 pass / 0 fail` (nine new arms).
- [x] **LOCKSTEP** — DOSSIER.md, COMPOSITION-VERDICT.md, the P5 chapter, the claim scope, the subsystem map, fact owners, live documents.

`P5-BOARD.15` slice d (`2026-12-24`, `SEMULITH-P5-0046`):

- [x] **ROOT CAUSE (the issue)** — `grep -rc 0x5555 crates/semulith-board/src` counted no device that ends a run: a program on a board could stop only by doing nothing for ever.
- [x] **FIX** — `profiles/sifive-test-lab-v0/` (seven documents, one expectation file); `crates/semulith-board/src/finisher.rs` with `finisher/tests.rs`, `checks.rs` and `checks/wrong.rs`; two files in the catalogue.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board finisher`: `test result: ok. 5 passed; 0 failed`: the nine expected accesses, the 26 checks, all 65,536 statuses, and every offset
  of the region at every width. 23 of 23 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 118 passed; 0 failed`; `FACT-OWNERSHIP --self-test` counts thirteen catalogue pairs and eight state pairs.
- [x] **LOCKSTEP** — the unit's DOSSIER.md, the P5 chapter, the subsystem map, live documents; the briefs of `.3`, `.4` and `.12` in archive/P5-BOARD-9.md.

`P5-BOARD.15` slice c (`2026-12-24`, `SEMULITH-P5-0045`):

- [x] **ROOT CAUSE (the issue)** — `grep -rc mtimecmp crates/semulith-board/src` counted 0 in every file: no device could raise a timer interrupt.
- [x] **FIX** — `profiles/sifive-clint-lab-v0/` (seven documents, three expectation files); `crates/semulith-board/src/clint.rs` with `clint/tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board clint`: `test result: ok. 8 passed; 0 failed`: the 14 expected steps, the 36 checks, a handler called once for each
  of ten periods, and every offset of the block at every width for machines of 1, 5 and 4,095 harts. 35 of 35 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 113 passed; 0 failed`; `FACT-OWNERSHIP --self-test` counts twelve catalogue pairs and seven state pairs.
- [x] **LOCKSTEP** — the unit's DOSSIER.md, the P5 chapter, the subsystem map, live documents.

`P5-BOARD.15` slice b (`2026-12-24`, `SEMULITH-P5-0044`):

- [x] **ROOT CAUSE (the issue)** — `grep -c '(implementation_status planned)' profiles/tl16c550c-lab-v0/requirements.sexp` = 46: the unit was a contract with no model.
- [x] **FIX** — `crates/semulith-board/src/tl16c550c.rs` with `tl16c550c/tests.rs`, `checks.rs` and `checks/wrong.rs`; 44 requirements read `implemented`, two `partial`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board tl16c550c`: `test result: ok. 8 passed; 0 failed`: the 14 expected steps, the 92 checks, a driver that sleeps
  between interrupts and echoes 500 characters at full speed, and 200,000 random steps that hold the registers and pins to each other. 104 of 104 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 105 passed; 0 failed`; no file of another unit moved, and `crates/semulith-core` is untouched.
- [x] **LOCKSTEP** — the unit's DOSSIER.md, the P5 chapter, the subsystem map, live documents.

`P5-BOARD.15` slice a (`2026-12-24`, `SEMULITH-P5-0043`):

- [x] **ROOT CAUSE (the issue)** — `grep -c 16550 materials/catalog.sexp` found the word only in a note that the board's present serial port is not one: no unit described a 16550.
- [x] **FIX** — `profiles/tl16c550c-lab-v0/` (seven documents, four expectation files), its source in `materials/catalog.sexp`, its facts in `doctrine/fact_ownership.tsv`.
- [x] **ADDRESSED (verified)** — `python3 scripts/check_sexp_schema.py` on each of the ten forms: `grep -c ok target/p5-board-15/a/schemas.log` = 10; `RECORD-SCHEMA: ok`, which holds the three statements of each rule to one wording.
- [x] **NO REGRESSION** — `FACT-OWNERSHIP --self-test` counts eleven catalogue pairs and six state pairs with the new unit, `grep -c '__CHECKED__ 11' xtask/src/check_fact_ownership.rs` = 1; no other unit's file moved.
- [x] **LOCKSTEP** — the unit's DOSSIER.md, the P5 chapter, live documents.

`P5-BOARD.18` (`2026-12-24`, `SEMULITH-P5-0042`):

- [x] **ROOT CAUSE (the issue)** — the report read `incomplete`, with `B-RELEASE` open; `grep -c '(name status) (type symbol) (values experimental))' schema/board.sexp schema/platform.sexp` printed 1 for each, so no board could say anything else.
- [x] **FIX** — `docs/decisions/decision_release-netboard-lab-v0.md` over the dossier's digest; `(status accepted)`; `accepted` in both schemas; the rule in `board_gate.py`; the status sentence in `gen_platform.py`; one limit more.
- [x] **ADDRESSED (verified)** — `python3 scripts/gate_report.py netboard-lab-v0 --gate BOARD --stdout` reads `passed`, five axes **green**; `BOARD-GATE --self-test: 28 pass / 0 fail`; `grep -c '^caught' target/p5-board-18/mutations.log` = 9.
- [x] **NO REGRESSION** — with the decision's digest altered the report is refused, naming `B-RELEASE`; `cargo test -p semulith-board --target x86_64-apple-darwin`: `test result: ok. 97 passed; 0 failed`.
- [x] **LOCKSTEP** — the dossier, the composition verdict, the board's book, the claim scope, the P5 chapter, the decisions index and live documents.

`P5-BOARD.19` slice b, and the leaf (`2026-12-24`, `SEMULITH-P5-0041`):

- [x] **ROOT CAUSE (the issue)** — the reviewer ran each case: `mie` = 800h, then `wfi`, gave "still running after 1000000 steps" and exit code 1; `semulith board probe | true` ended with exit code 101; `grep -c 'trace-selection step-and-store' profiles/netboard-lab-v0/board.sexp` printed 1.
- [x] **FIX** — `may_be_interrupted`, `stays_for_ever`, `until_it_ends` and `load` in `crates/semulith-cli/src/board.rs`; `say` in `main.rs`; the notes and `left_over` in `uart.rs`; `absent` and `idle-or-step-budget` in both schemas and `gen_platform.py`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 20 passed; 0 failed`, nine of them new; `grep -h -c '^caught' target/p5-board-19/b/mutations-*.log` adds up to 33.
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 97 passed; 0 failed`, the four probes and the laboratory's programs among them. The board-verdict fixture's pins followed the two statements of the serial port's dossier, which `board_verdict.py` does not read.
- [x] **LOCKSTEP** — both dossiers, the composition verdict, both device books, the board's book, the P5 chapter and live documents.

`P5-BOARD.21` slice b (`2026-12-24`, `SEMULITH-P5-0054`):

- [x] **ROOT CAUSE (the issue)** — `REQ-D-16550-DIVISOR` was `partial`: `grep -c 'counted' crates/semulith-board/src/tl16c550c.rs` printed 0. A program that changed the rate kept the old one for a character.
- [x] **FIX** — `clock`, `cycles_to` and `load_divisor` in `tl16c550c.rs`; `catch_up` and `look_ahead` in `virtboard/line.rs`; the probes' judge counts on its own.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 142 passed; 0 failed`; `grep -c '^caught' target/p5-board-21/b/mutations.log` printed 12, of 12.
- [x] **NO REGRESSION** — the same `142 passed; 0 failed` has the nine probes and the laboratory's programs among it, their records unchanged; `BOARD-VERDICT: ok`.
- [x] **LOCKSTEP** — the part's dossier, census and book, the board's definition, manifest and book, live documents.

`P5-BOARD.21` slice a (`2026-12-24`, `SEMULITH-P5-0053`):

- [x] **ROOT CAUSE (the issue)** — `REQ-D-16550-LCR-FORMAT` was `partial`: `grep -c 'parity(' crates/semulith-board/src/tl16c550c.rs` printed 0, and a board had to say that a character was damaged.
- [x] **FIX** — `crates/semulith-board/src/tl16c550c/frame.rs`; `character_time` and `arrive` in `tl16c550c.rs`; both boards' serial lines; the state census names the mark after a break.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 141 passed; 0 failed`; `grep -c '^caught' target/p5-board-21/a/mutations.log` printed 19, of 19.
- [x] **NO REGRESSION** — the same `141 passed; 0 failed` has the nine probes and the laboratory's programs among it, their records unchanged; `BOARD-VERDICT: ok`.
- [x] **LOCKSTEP** — the part's dossier, census and book, the board's definition, manifest and book, live documents.

`P5-BOARD.20` slice a (`2026-12-24`, `SEMULITH-P5-0052`):

- [x] **ROOT CAUSE (the issue)** — `ls profiles/virtboard-lab-v0 | grep -c board-gate` printed 0, so no report read the second board, and its open points were told in prose.
- [x] **FIX** — `profiles/virtboard-lab-v0/board-gate.sexp`; an owner for `B-PROCESSOR` in `profiles/netboard-lab-v0/board-gate.sexp`.
- [x] **ADDRESSED (verified)** — `GATE-REPORT: ok (7 generated report(s) in sync with their inputs)`; `check_sexp_schema: ok` on both manifests.
- [x] **NO REGRESSION** — `BOARD-VERDICT: ok` and `BOARD-GEN: ok`; no file of `crates` changes in this slice.
- [x] **LOCKSTEP** — the board's dossier and book, the P5 chapter, live documents.

`P5-BOARD.19` slice a (`2026-12-24`, `SEMULITH-P5-0040`):

- [x] **ROOT CAUSE (the issue)** — the reviewer printed each value from the old model: `FLOW`=6 delivered a PAUSE frame that `FLOW`=2 did not; register 0 := 0000h left register 31 at 1058h; a Magic Packet for another station woke the chip under `PRMS`. The new tests on the old model: `grep -c panicked target/p5-board-19/a/red.log` = 13.
- [x] **FIX** — `lan9118/phy.rs` (`link`, `strapped`, `address`), `lan9118/receive.rs`, `examine`, `transmit` and the PAUSE conditions in `lan9118.rs`; `D-BOARD-NIC-READINGS`, and four decisions made more exact.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 96 passed; 0 failed`, three of them new; `grep -h -c '^caught' target/p5-board-19/a/mutations-*.log` adds up to 38.
- [x] **NO REGRESSION** — `test result: ok. 96 passed; 0 failed` has the four probes and the laboratory's programs among it, their records unchanged; the 148 declared checks still hold, two of them made stricter (`CHK-NIC-FLOW`, `CHK-NIC-PHY-BASIC`).
- [x] **LOCKSTEP** — `board.sexp`, the composition verdict, the network chip's book, the P5 chapter and live documents.

`P5-BOARD.17` slice c5, and the leaf (`2026-12-24`, `SEMULITH-P5-0039`):

- [x] **ROOT CAUSE (the issue)** — the report read `108 of 110 declared checks realized` and `open REQ-D-NIC-HBI`; `grep -c 'partial)' profiles/lan9118-lab-v0/requirements.sexp` printed 1.
- [x] **FIX** — `lan9118/narrow.rs`; `shown`, `read` and `take_data` in `lan9118.rs`, `peek_word` and `take_word` in `lan9118/receive.rs`; `REQ-D-NIC-HBI` at `implemented` with its two checks; no open item for `B-DEVICES` in `board-gate.sexp`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 93 passed; 0 failed`, three of them new; the report reads `110 of 110 declared checks realized` and `B-DEVICES` **green**; `grep -c '^caught' target/p5-board-17/c5/mutations.log` = 27.
- [x] **NO REGRESSION** — `test result: ok. 93 passed; 0 failed` has the four probes and the laboratory's programs among it, their records unchanged, after the read was parted in two. The board-verdict fixture's pin followed one status word, a field `board_verdict.py` does not read.
- [x] **LOCKSTEP** — both dossiers, both device books, the P5 chapter, the claim scope and live documents.

`P5-BOARD.17` slice c4 (`2026-12-24`, `SEMULITH-P5-0038`):

- [x] **ROOT CAUSE (the issue)** — `a_function_no_model_has_is_named` held a program that sets `PMT_CTRL`'s D1 to exit code 1 and `stopped at step 4`; `grep -c 'NoModel' crates/semulith-board/src/lan9118.rs` printed 5.
- [x] **FIX** — `configure_power`, `examine` and `watches` in `lan9118.rs`, the filters and the Magic Packet in `lan9118/wake.rs`, `D-BOARD-NIC-SLEEP`, and `REQ-D-NIC-PMT-CTRL`, `REQ-D-NIC-BYTE-TEST` and `REQ-D-NIC-WAKE` at `implemented` with their six checks.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 90 passed; 0 failed`; the report reads `108 of 110 declared checks realized`; `grep -c '^caught' target/p5-board-17/c4/mutations.log` = 49; `grep -rc 'NoModel' crates/semulith-board/src/lan9118.rs` = 0.
- [x] **NO REGRESSION** — `test result: ok. 90 passed; 0 failed` has the four probes among it, their records unchanged. In the network region's census no store is left that the chip refuses for want of a function. The board-verdict fixture's pin followed three status words, a field `board_verdict.py` does not read.
- [x] **LOCKSTEP** — both dossiers, both device books, the command's page, the composition verdict, the P5 chapter, the claim scope and live documents.

`P5-BOARD.17` slice c3 (`2026-12-24`, `SEMULITH-P5-0037`):

- [x] **ROOT CAUSE (the issue)** — `a_function_the_model_lacks_is_refused_and_changes_nothing` held `AFC_CFG` bits 3 to 0 and `FLOW` bit 1 to `NoModel`; `grep -c 'fn control_flow' crates/semulith-board/src/lan9118.rs` printed 0.
- [x] **FIX** — `control_flow`, `leave`, `receive`, `arrive` and `jams` in `lan9118.rs`, the PAUSE frame in `lan9118/frame.rs`, `D-BOARD-NIC-WIRE`, `REQ-D-NIC-AFC-CFG` and `REQ-D-NIC-FLOW` at `implemented` with their four checks.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 87 passed; 0 failed`, three of them new; the report reads `102 of 110 declared checks realized`; `grep -c '^caught' target/p5-board-17/c3/mutations.log` = 24.
- [x] **NO REGRESSION** — `test result: ok. 87 passed; 0 failed` has the four probes among it, their records unchanged. The network region's census of refused stores went from 2 to 1, `PMT_CTRL` alone. The board-verdict fixture's pin followed two status words, a field `board_verdict.py` does not read.
- [x] **LOCKSTEP** — both dossiers, both device books, the composition verdict, the P5 chapter, the claim scope and live documents.

`P5-BOARD.17` slice c2 (`2026-12-24`, `SEMULITH-P5-0036`):

- [x] **ROOT CAUSE (the issue)** — `a_function_the_model_lacks_is_refused_and_changes_nothing` held PHY control words 0x3800 and 0x3080 to `NoModel`; `grep -c 'fn is_on' crates/semulith-board/src/lan9118/phy.rs` printed 0.
- [x] **FIX** — `lan9118/phy.rs` (power, collision, interrupt sources), `transmit`, `receive`, `configure_hardware` and `raise_levels` in `lan9118.rs`, `D-BOARD-NIC-LINK-SCENE` and `-WIRE`, `REQ-D-NIC-PHY-BASIC` at `implemented` with its two checks.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 84 passed; 0 failed`, three of them new; the report reads `98 of 110 declared checks realized`; `grep -c '^caught' target/p5-board-17/c2/mutations.log` = 14.
- [x] **NO REGRESSION** — `test result: ok. 84 passed; 0 failed` has the four probes among it, their records unchanged. The board-verdict fixture's pin followed one status word (`diff` of the two copies: 1 line), a field `board_verdict.py` does not read.
- [x] **LOCKSTEP** — both dossiers, both device books, the composition verdict, the P5 chapter, the claim scope, live documents; the changelog of October in archive/P5-BOARD-7.md.

`P5-BOARD.17` slice c1 (`2026-12-24`, `SEMULITH-P5-0035`):

- [x] **ROOT CAUSE (the issue)** — `a_function_the_model_lacks_is_refused_and_changes_nothing` held both loopback bits to `NoModel`; `grep -c 'fn is_looped' crates/semulith-board/src/lan9118.rs` printed 0.
- [x] **FIX** — `is_looped`, `transmit` and `arrive` in `lan9118.rs`, `is_looped` in `lan9118/phy.rs`, `D-BOARD-NIC-WIRE`, `REQ-D-NIC-MAC-CR` at `implemented` with its two checks, and `probes/loopback.s` with its record.
- [x] **ADDRESSED (verified)** — `every_probe_passes_on_the_board` runs four probes; the report reads `96 of 110 declared checks realized`; `grep -c 'caught' target/p5-board-17/c/mutations.log` = 8.
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 81 passed; 0 failed`; the other three probes' records are unchanged. The board-verdict fixture's pin followed one status word (`diff` of the two copies: 1 line), a field `board_verdict.py` does not read.
- [x] **LOCKSTEP** — both dossiers, both device books, the board's pages on probes and gaps, the P5 chapter, the claim scope, live documents; the rows of `.7` and `.16` in archive/P5-BOARD-6.md.

`P5-BOARD.17` slice b (`2026-12-24`, `SEMULITH-P5-0034`):

- [x] **ROOT CAUSE (the issue)** — the `BOARD` report read `0 of 110 declared checks realized, no registry named` for `eth0`; `grep -c 'CHK-NIC' crates/semulith-board/src/lan9118/tests.rs` = 0.
- [x] **FIX** — `lan9118/checks.rs` with `checks/chip.rs`, `checks/host.rs` and `checks/network.rs`; its `registry` row in `profiles/netboard-lab-v0/board-gate.sexp`.
- [x] **ADDRESSED (verified)** — the report reads `94 of 110 declared checks realized`; `grep -c 'NEG' target/p5-board-17/b/reasons.txt` = 47, one reason for each wrong chip.
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 79 passed; 0 failed`; the model gained one test-only query, `grep -c 'expects_a_buffer' crates/semulith-board/src/lan9118/transmit.rs` = 1.
- [x] **LOCKSTEP** — the network chip's dossier and book, the board's book, the P5 chapter, the claim scope, live documents.

`P5-BOARD.17` slice a (`2026-12-24`, `SEMULITH-P5-0033`):

- [x] **ROOT CAUSE (the issue)** — `grep -c 'CHK-UART' crates/semulith-board/src/uart/tests.rs` printed 0, and the `BOARD` report read `0 of 38 declared checks realized, no registry named`.
- [x] **FIX** — `crates/semulith-board/src/uart/checks.rs`, what both devices' checks share in `crates/semulith-board/src/contract.rs`, and the `registry` row in `profiles/netboard-lab-v0/board-gate.sexp`.
- [x] **ADDRESSED (verified)** — the report reads `38 of 38 declared checks realized`; `grep -c 'NEG' target/p5-board-17/a/reasons.txt` = 19, one reason for each wrong port.
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 77 passed; 0 failed`; `uart.rs` itself gained one test module line. `grep -c 'fn load' crates/semulith-board/src/uart.rs` = 1.
- [x] **LOCKSTEP** — the serial port's dossier, both books' methodology pages, the P5 chapter, the claim scope, live documents; the rows of `.5` in archive/P5-BOARD-5.md.

Rows of .7 and .16: [retained verbatim](archive/P5-BOARD-6.md#acceptance-rows-of-7-and-16).

Rows of .5: [retained verbatim](archive/P5-BOARD-5.md#acceptance-rows-of-5).

Rows of .13: [retained verbatim](archive/P5-BOARD-4.md#acceptance-rows-of-13).

Rows .14, .6, .4, .12 and .3: [retained verbatim](archive/P5-BOARD-3.md#acceptance-rows-14-to-3).

`P5-BOARD.11` (`2026-10-02`, `SEMULITH-P5-0011`):
  Archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved
  there on `2026-10-02` at leaf `.4`; the filled checklist is kept verbatim).

`P5-BOARD.10` (`2026-10-02`, `SEMULITH-P5-0009`):
  Archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved
  there on `2026-10-02` at leaf `.4`; the filled checklist is kept verbatim).

`P5-BOARD.2` (`2026-10-02`, `SEMULITH-P5-0007`):
  Archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved
  there on `2026-10-02` at leaf `.4`; the filled checklist is kept verbatim).

`P5-BOARD.1` (`2026-10-02`, `SEMULITH-P5-0005`):
  Archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved
  there on `2026-10-02` at leaf `.4`; the filled checklist is kept verbatim).

`P5-BOARD.9` (`2026-10-01`, `SEMULITH-P5-0003`):
  Archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved
  there on `2026-10-02` at leaf `.4`; the filled checklist is kept verbatim).

`P5-BOARD.8` (`2026-10-01`, `SEMULITH-P5-0002`):
  Archived to [`archive/P5-BOARD.md`](archive/P5-BOARD.md) (per-part ceiling — moved
  there on `2026-10-02` at leaf `.4`; the filled checklist is kept verbatim).

## Verification Log

Closed rows: [retained verbatim](archive/P5-BOARD-2.md#verification-log).

## Commit Log

Closed rows: [retained verbatim](archive/P5-BOARD-2.md#commit-log).

## Changelog

- `2026-12-24`: `.21` done with slice b (`SEMULITH-P5-0054`) — the 16550 counts its own input clock; `.22` opened for what a reader found in it.
- `2026-12-24`: `.21` slice a done (`SEMULITH-P5-0053`) — the 16550 sends and checks a character bit by bit, with its parity, stop bits and breaks.
- `2026-12-24`: `.20` slice a done (`SEMULITH-P5-0052`) — the gate's report reads the second board: `incomplete`, three of five questions open, each with an owner; `.21` opened.
- `2026-12-24`: `.15` slice j done (`SEMULITH-P5-0051`) — the second board and its three devices are registered units, each with a book; `.20` opened for its gate report.
- `2026-12-24`: `.15` slice i done (`SEMULITH-P5-0050`) — the second board's five firmware probes; a judge for any board; one fault found in the board and repaired.
- `2026-12-24`: `.15` slice h done (`SEMULITH-P5-0049`) — `semulith board run` shows the console as it comes; the probes become slice i, the book slice j.
- `2026-12-24`: `.15` slice g done (`SEMULITH-P5-0048`) — `semulith board run` runs a program on the second board, and the program's own verdict is the exit code.
- `2026-12-24`: `.15` slice f done (`SEMULITH-P5-0047`) — the second board, `virtboard-lab-v0`, runs programs from Rust: it has a clock, and a program can end its run.
- `2026-12-24`: `.15` slice d done (`SEMULITH-P5-0046`) — the device by which a program ends its run has a dossier and a model.
- `2026-12-24`: `.15` slice c done (`SEMULITH-P5-0045`) — the timer block has a dossier and a model.
- `2026-12-24`: `.15` slice b done (`SEMULITH-P5-0044`) — the 16550 has a model, and all 92 checks of its contract hold.
- `2026-12-24`: `.15` slice a done (`SEMULITH-P5-0043`) — the 16550 serial port has a dossier: 46 rules from TI's data sheet, 16 of them for a board to decide.
- `2026-12-24`: `.18` done (`SEMULITH-P5-0042`) — `netboard-lab-v0` version 0 is accepted; gate `BOARD` reads `passed`. The body of `.17` moved to `archive/P5-BOARD-8.md`.
- `2026-12-24`: `.19` done with slice b (`SEMULITH-P5-0041`) — the command that runs a program, the exported description and the serial port's dossier corrected.
- `2026-12-24`: `.19` opened, and its slice a done (`SEMULITH-P5-0040`) — an independent reading found seven differences between the network chip and its datasheet; all are repaired.
- `2026-12-24`: `.17` done with slice c5 (`SEMULITH-P5-0039`) — the network chip on a 16-bit bus; every requirement of both devices is implemented, 148 of 148 checks run, and `B-DEVICES` is green.
- `2026-12-24`: `.17` slice c4 done (`SEMULITH-P5-0038`) — the network chip sleeps and wakes; the model lacks no function, and 1 partial requirement is left.
- `2026-12-24`: `.17` slice c3 done (`SEMULITH-P5-0037`) — flow control in both duplex modes; 4 partial requirements are left.
- `2026-12-24`: `.17` slice c2 done (`SEMULITH-P5-0036`) — the PHY's power-down and collision test, its interrupt, and the soft reset that times out; 6 partial requirements are left.
- `2026-12-24`: `.17` slice c1 done (`SEMULITH-P5-0035`) — loopback in the network chip's MAC and PHY, and a fourth probe, a driver's self-test; 7 partial requirements are left.
- `2026-12-24`: `.17` slice b done (`SEMULITH-P5-0034`) — 94 of the network chip's 110 declared checks run; the other 16 belong to its 8 partial requirements.
- `2026-12-24`: `.17` slice a done (`SEMULITH-P5-0033`) — the serial port's 38 declared checks run, each negative one on a port that breaks its obligation.
- `2026-12-24`: `.7` done (`SEMULITH-P5-0032`) — the `BOARD` report, `incomplete` with three of five axes green; `.17` and `.18` opened.
- `2026-12-24`: `.16` done (`SEMULITH-P5-0031`) — any program runs on the board from the command line; ideas of the director recorded: boards and processors of our own, and linters that hold their rules.
- `2026-12-24`: `.5` done with slice d (`SEMULITH-P5-0030`) — three firmware probes, and a judge that names the owner of a failure; `.16` opened.
- `2026-12-23`: `.5` slice c done (`SEMULITH-P5-0029`) — the network chip's model; a program on the board sends back every frame it receives.
- `2026-12-23`: `.5` slice b done (`SEMULITH-P5-0028`) — the board runs programs: its memory, its generated map and its serial port behind the processor.
- `2026-12-23`: `.5` slice a done (`SEMULITH-P5-0027`) — the serial port's model, in the new crate `semulith-board`; the board answers the UART manual's six silences by name.
- `2026-12-23`: `.13` closed (`SEMULITH-P4-0450`) — `rv64gc-lab-v0` version 2 is accepted; `.5`, the firmware probes, is next.
- `2026-12-23`: `.13` slice c2b done (`SEMULITH-P5-0026`) — the netboard composes `rv64gc-lab-v0` version 2 under contract version 5; the leaf closes when that version is accepted.
- `2026-12-23`: `.13` slice c2a done (`SEMULITH-P5-0025`) — the platform export reads two contracts and can state the accepted processor's time, events, completion and access facts.
- `2026-12-23`: `.13` slice c1 done (`SEMULITH-P5-0024`) — the composition tools read a versioned contract, one manual may be described by two units, and the tools' own controls run in the gate.
- `2026-12-23`: `.13` slice b done (`SEMULITH-P5-0023`) — the LAN9118's records name no processor; what c must do on contract version 5 is measured, and a dangling dependency found in it.
- `2026-12-23`: `.13` slice a done (`SEMULITH-P5-0022`) — the composition verdict judges the board: every assumption of the processor is claimed by exactly one part of it. Brief revised: a the verdict, b the device dossiers, c the re-base.
- `2026-11-15`: `.14` done (`SEMULITH-P5-0021`) — the platform generator takes a relative board directory, as the board generator does.
- `2026-09-13`: Created from `ROADMAP.md` §P5 by `SEMULITH-TREES.3`.

Entries of October 2026: [retained verbatim](archive/P5-BOARD-7.md#changelog-october-2026).
