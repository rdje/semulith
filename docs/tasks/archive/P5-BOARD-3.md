# P5-BOARD ordinary history — part 3

Ordinary, directly readable task history: the acceptance rows of the closed leaves `.14`, `.6`, `.4`, `.12` and `.3`, retained
verbatim from `docs/tasks/P5-BOARD.md` as staged for `SEMULITH-P5-0024` on top of commit `36c4e105d4bc409c18a9ec849163b29d2190ab0e`
(one contiguous span, in source order). The live tree keeps one pointer. Relative links inside the retained text are written from
`docs/tasks/`, their original base. Moving closed records verbatim into an ordinary archive part is the task family's standing
mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance rows .14 to .3 | 22914 | `d2f021df3fe47151cf905eb4747b232c68805d251dd45db16b72b3c9a9f9590c` |

<a id="acceptance-rows-14-to-3"></a>

`P5-BOARD.14` (`2026-11-15`, `SEMULITH-P5-0021`):

- [x] **REPRODUCE / ISSUE** — `python3 -B scripts/gen_platform.py --board-dir profiles/netboard-lab-v0 --out-dir target/p5-board-14/rel` at `9135aeec`: rc=1, `ValueError: 'profiles/rv64i-lab-v0' is not in the subpath of '/Volumes/SSD/Documents/github/semulith'` (`grep -c ValueError target/p5-board-14/before-relative.log` = 2).
- [x] **ROOT CAUSE (WHY + WHERE)** — `main` passed `args.board_dir` through unresolved (`git show 9135aeec:scripts/gen_platform.py | grep -c 'board_dirs = \[args.board_dir\]'` = 1); `check_pin` digests the processor directory derived from it with `gate_report.dossier_digest`, which calls `relative_to(ROOT)` and refuses a relative path.
- [x] **FIX** — `scripts/gen_platform.py` `main`: `board_dirs = [args.board_dir.resolve()]`, `out_dir = args.out_dir.resolve()`.
- [x] **ADDRESSED (verified)** — the relative invocation rc=0 (`after-relative.log`); `cmp target/p5-board-14/rel/platform.sexp target/p5-board-14/abs/platform.sexp` identical, and equal to the regenerated tracked manifest.
- [x] **NO REGRESSION** — `python3 -B scripts/gen_platform.py --check` rc=0 after the regeneration; `bash scripts/check_platform_gen.sh` `PLATFORM-GEN: ok`; BOARD-GEN, MATERIALS-BILL, UNIT-BOOKS ok; `git grep -l e9c95a58a05d0b27` finds no other pin of the old generator digest.
- [x] **LOCKSTEP** — the tree (leaf, frontier, changelog), docs/TASK_TREE.md (11/14), LIVE_STATUS.md, CHANGELOG, MEMORY.

`P5-BOARD.6` (`2026-10-02`, `SEMULITH-P5-0019`):

- [x] **REPRODUCE / ISSUE** — the board's composition was ACCEPTED (`.4`) but nothing a
  compatibility checker could READ existed: `docs/ARCHOGEN_INTEGRATION.md` §3's content
  list is a frozen delivered contract, and the facts lived across the dossiers as mixed
  data and prose with no export, no schema, no generator, no gate. Measured
  pre-conditions:

  ```
  $ ls scripts/gen_platform.py scripts/check_platform_gen.sh schema/platform.sexp
  ls: cannot access …: No such file or directory     # ×3 — nothing to generate, gate, or validate against
  $ grep -c "manifest" doctrine/fact_ownership.tsv
  1            # only the composition-manifest row — no platform export registered
  $ grep -o "construct (name [a-z-]*" schema/board.sexp | sort -u
  …            # board, processor, device, backend, memory-map, region, reset, timers,
               # interrupt-controller, serial-console, decision — no boot, no test-control
  $ grep -rn "dossier-sha256\|dossier_sha256" scripts/ | grep -v pyc
  scripts/gen_model_book.py:156: …renders it…       # display only — the pin re-derived by NOTHING
  $ python3 -c "import sys; sys.path.insert(0,'scripts'); import dossier_sexp as D; \
      p=D.load_profile('profiles/rv64i-lab-v0/profile.sexp'); print(sorted(p['profile']))"
  […, 'xlen']        # every ISA fact is data EXCEPT endianness — D-ENDIAN was prose only
  ```

- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: OWN-06 requires the export derived from
  one-owner facts, but three §3 areas had no machine-readable owner (the boot contract
  and the test-control surface — declared nowhere; endianness — prose-only), and the
  board's processor pin had no verifier, so any export built on that state would have
  restated prose and trusted a display string. WHERE: the new `schema/platform.sexp`,
  `scripts/gen_platform.py`, `scripts/check_platform_gen.sh`; `schema/board.sexp` +
  `profiles/netboard-lab-v0/board.sexp` (the `boot`/`test-control` blocks);
  `schema/profile.sexp` + `scripts/dossier_sexp.py` +
  `profiles/rv64i-lab-v0/profile.sexp` (`endianness`); `scripts/gate_report.py`
  (`dossier_digest` factored out of `build_cpulab`); the registries
  (`scripts/check_doctrines.project.sh`, `scripts/check_readme_routes.sh`
  REGEN_GOVERNORS, `scripts/check_fact_ownership.sh` census,
  `doctrine/fact_ownership.tsv`).
- [x] **FIX** — the export, its schema, its generator, its doctrine (the Result above):
  board.sexp carries the boot contract and test-control surface as data; endianness is
  data at its one owner; `gen_platform.py` derives `platform.sexp` from the three
  fingerprinted inputs through the one board reader / dossier mapping / record mapping,
  verifies the dossier pin live, and refuses by name what it cannot derive;
  PLATFORM-GEN (34th doctrine) re-derives byte-exact on every commit with an 11-arm
  self-test; the registry and mirror rows landed.
- [x] **ADDRESSED (verified)** — the acceptance: derived, never handwritten, §3's six
  bullets all present as data:

  ```
  $ python3 scripts/gen_platform.py --check
  gen_platform --check: ok (1 board(s), byte-exact)
  $ bash scripts/check_platform_gen.sh
  PLATFORM-GEN: ok (1 board(s) — the platform capability manifest is a byte-exact
  function of its canonical inputs, the dossier pin verified live)
  $ bash scripts/check_platform_gen.sh --self-test
  PLATFORM-GEN --self-test: 11 pass / 0 fail
  #   REDs: hand-edited manifest → "platform.sexp: DRIFT"; moved definition → DRIFT;
  #   stale pin → "STALE"; endianness absent → "'endianness' is absent"; load-region
  #   not executable RAM; console capture vs a recording-sink backend; a missing
  #   OB-ENV-VIRTUAL-TIME; a time source other than "none" — each named
  $ python3 scripts/check_sexp_schema.py profiles/netboard-lab-v0/platform.sexp schema/platform.sexp
  check_sexp_schema: ok — profiles/netboard-lab-v0/platform.sexp conforms to platform.sexp
  $ grep -oE "\((processor|memory|device|absence|disposition|boot|time|events|ordering|test-control|limitations|non-claims)\b" \
      profiles/netboard-lab-v0/platform.sexp | sort | uniq -c
  #  every §3 bullet has its section: processor 1, memory 2, device 4 (2 blocks + 2
  #  region fields), absence 2, disposition 4, boot 1, time 2, events 1, ordering 1,
  #  test-control 1, limitations 1, non-claims 1
  ```

  The pin made load-bearing, measured live: the leaf's own endianness edit changed the
  dossier digest (`1879ba18…` → `95ebca2f…`), GATE-REPORT regenerated GC-REPORT.md, the
  board's pin was re-pinned — and the self-test's STALE arm proves a mismatch refuses.
- [x] **NO REGRESSION** — BOARD-GEN byte-exact after the `read_board` extension (the
  renderers untouched; the artifacts' only diff is the embedded fingerprint digest,
  measured by `git diff`); BOARD-VERDICT ok; GATE-REPORT 4 reports in sync after the GC
  regeneration (the factorization measured byte-identical before landing);
  MATERIALS-BILL 5/5 after fragment regeneration; UNIT-BOOKS 5/5 (the manifest chapter
  include verified by the build); FACT-OWNERSHIP 57 kinds (self-test 10/10 unchanged —
  the new pairs ride the real run); README-ROUTING-CLOSURE ok with the REGEN_GOVERNORS
  growth (self-test 17/17; TOOLBOX.md compressed back under its 20,480 ceiling —
  20,274); DELIVERY-PROVENANCE green after the frozen-file edit was reverted;
  `make gate` → `=== all doctrines green ===` (DERIVED-COUNTS re-derived 33→34
  doctrines, 365→376 arms in `LIVE_STATUS.md`); `mdbook build docs/book` rc 0;
  `gen_book_index.py` regenerated; KNOWLEDGE-MAP regenerated (byte-identical). No Rust
  surface touched.
- [x] **LOCKSTEP** — tree (leaf + frontier + checklist + logs), `MEMORY.md` (next
  action), `CHANGELOG.md`, `DEV_NOTES.md` (the frozen-contract edit attempt and the
  TOOLBOX omission; promotion: declined — DELIVERY-PROVENANCE fired as designed and the
  fix is at root; no durable technique beyond what the gates already record),
  `LIVE_STATUS.md` (P5 row + re-derived counts), `docs/TASK_TREE.md`, the doctrine
  mirrors (`DOCTRINE_ENFORCEMENT.md` + `docs/book/src/working/doctrines.md`),
  `TOOLBOX.md` (the platform rows + the `.3`/`.4` backfill), the board DOSSIER (pin
  prefix, boot/test-control note, the manifest section + status row), the board book
  (the-export chapter + SUMMARY), mdBook `plan/p5-p7.md` (the `.6` section), the
  generated artifacts (gen_board/gen_platform/gen_model_book regeneration cascade) and
  the book index.

`P5-BOARD.4` (`2026-10-02`, `SEMULITH-P5-0017`):

- [x] **REPRODUCE / ISSUE** — the composition's mechanical core was green but the verdict
  did not exist: nothing re-decided it, four device records deferred values to the board
  with no binding, and a board declaration contradicted the datasheet. Measured
  pre-conditions:

  ```
  $ python3 scripts/discharge_assumptions.py profiles/netboard-lab-v0
  … all 8 environment-assumption(s) discharged by named guarantee(s) — the composition holds
  # … but the platform-dependent edges land on OB-PLATFORM, the LABORATORY guarantee
  #   ("declares … NO devices") — formally true, materially misleading on a board
  $ grep -c 'composition_disposition' profiles/lan9118-lab-v0/contract-obligations.sexp
  0            # the four deferred records were prose-only — nothing could check the binding
  $ git ls-files scripts | grep -c 'board_verdict'
  0            # no re-runner: the verdict would regress silently (MODEL-COMPOSE.4's lesson)
  $ grep -A2 'access-widths' profiles/netboard-lab-v0/board.sexp | head -2
  (access-widths 16)   # ← measured false for the strapped mode: §3.6 makes the bus widths
  (access-widths 32)   #    mode-exclusive; with D32 a 16-bit access is datasheet-undefined
  ```

- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: a composition verdict that lives in prose is a
  claim without legs; the device dossier's four deferrals (STRAP-RESETS joined the three
  `.10` records — the strap VALUES are the board's choice) had no machine-readable marker,
  so no gate could refuse a board that ignored them; and `.1`'s 16-bit declaration read
  §1.10's summary sentence without §3.6's mode exclusivity. WHERE: the new
  `scripts/board_verdict.py` + `scripts/check_board_verdict.sh`; `schema/board.sexp`
  (decision `answers`), `schema/hardware.sexp` (`disposition`) + `scripts/gen_board.py`
  (the mirror); `profiles/lan9118-lab-v0/contract-obligations.sexp` (the marker param);
  `profiles/netboard-lab-v0/board.sexp` (the dispositions + the width narrowing);
  the registry + mirrors (`scripts/check_doctrines.project.sh`,
  `DOCTRINE_ENFORCEMENT.md`, `docs/book/src/working/doctrines.md`).
- [x] **FIX** — the BOARD-VERDICT doctrine (33rd): discharge + satisfies-resolution +
  disposition-binding per tracked board, every refusal named; the four dispositions as
  board.sexp decisions with `answers`, mirrored into hardware.sexp; the marker param on
  the four obligations; eth0 narrowed to 32-bit and the NIC dossier's pairing-latch
  census flipped with the new reason; `COMPOSITION-VERDICT.md` (the per-assumption
  table, the §5 aspects, the OB-PLATFORM note, the interface-test leg, the non-claims)
  included as the board book's verdict chapter; the expectations re-pinned
  (`hw_cfg 0x00050004`, `free_run 0` frozen, `phy_basic_status 0x782D`).
- [x] **ADDRESSED (verified)** — the acceptance: every assumption matched, an unmatched
  one a rejection BY NAME:

  ```
  $ bash scripts/check_board_verdict.sh
  BOARD-VERDICT: ok (1 board(s) — every CPU assumption discharged, every satisfies edge
  resolved, every composition disposition bound)
  $ bash scripts/check_board_verdict.sh --self-test
  BOARD-VERDICT --self-test: 6 pass / 0 fail
  #   REDs: UNANSWERED COMPOSITION OBLIGATION 'OB-NIC-STRAP-RESETS'; ANSWERS NOTHING;
  #   ANSWERED TWICE; SATISFIES EDGE 'OB-ENV-GHOST'; DANGLING DEP (the acceptance's
  #   unmatched assumption, armed by removing a guarantee from the composed catalogue)
  $ python3 scripts/board_verdict.py profiles/netboard-lab-v0 | tail -6
    D-BOARD-NIC-STRAPS answers OB-NIC-STRAP-RESETS
    D-BOARD-NIC-TIME-FROZEN answers OB-NIC-TIME-SOURCES
    D-BOARD-NIC-LINK-SCENE answers OB-NIC-PHY-LINK
    D-BOARD-NIC-PIN-TIEOFFS answers OB-NIC-GPIO-PINS
    all 8 environment-assumption(s) discharged, 3 satisfies edge(s) resolve, 4 composition
    disposition(s) bind — the composition holds
  $ grep -c '(disposition ' profiles/netboard-lab-v0/hardware.sexp
  4            # the model route consumes the dispositions as data
  $ grep -c '0x782D' docs/models/netboard-lab-v0/book/the-verdict.html
  1            # the verdict chapter includes the ONE authored verdict — verified in HTML
  ```

  The interface-test leg: `make check` (fmt + clippy -D warnings + all tests) green;
  `python3 scripts/run_smoke.py` → `run_smoke: ok` — the laboratory's boundary and
  fixture suites re-run, covering the RAM half the board preserves at the same
  base/size; the MMIO halves attach with the device models (the model route; probes are
  `.5`'s), named in the verdict document.
- [x] **NO REGRESSION** — RECORD-SCHEMA `16 record file(s)` after the marker-param edit;
  BOARD-GEN `byte-exact` (self-test 9/9) after the hardware.sexp disposition mirror;
  MATERIALS-BILL 5/5 after the board-census prose update (the two processor books'
  fragments byte-identical modulo the embedded generator hash — measured by the same
  filtered diff as `.11`; the NIC fragment's input fingerprint updated for the dossier
  edit, the machinery working as designed); UNIT-BOOKS 5/5; `make gate` →
  `=== all doctrines green ===` (DERIVED-COUNTS re-derived 32→33 doctrines, 359→365
  arms in `LIVE_STATUS.md`); `mdbook build docs/book` rc 0; `gen_book_index.py --check`
  rc 0. No Rust surface touched. The per-part ceiling firing on the tree file itself was
  handled by the house's own instrument: the older completed leaves' design briefs and
  checklists archived verbatim to `docs/tasks/archive/P5-BOARD.md` with pointers — the
  split, not a raise (the `archive/P2-SCALAR*` precedent).
- [x] **LOCKSTEP** — tree (leaf + frontier + checklist + logs; the archive split),
  `MEMORY.md` (next action `.6`), `CHANGELOG.md`, `DEV_NOTES.md` (the 16-bit lesson;
  promotion declined), `LIVE_STATUS.md` (P5 row + re-derived counts),
  `docs/TASK_TREE.md`, the doctrine mirrors, the board DOSSIER (status + claim scope),
  the board book (the verdict chapter, methodology, gaps, materials), the NIC dossier
  (DOSSIER, state.sexp census, expectations), mdBook `plan/p5-p7.md` (the `.4` section)
  + `models/the-information-a-unit-demands.md`, KNOWLEDGE_MAP regenerated,
  `gen_book_index.py` regenerated.

`P5-BOARD.12` (`2026-10-02`, `SEMULITH-P5-0015`):

- [x] **REPRODUCE / ISSUE** — the `.3` composed catalogues forced a per-part raise one
  day after the previous one, and the `.3` finding (surfaced, director-delegated)
  named the cause: the ceiling taxed a property derived files cannot have. Measured
  pre-condition, the interim state this leaf replaced:

  ```
  $ grep -n "131072" doctrine/readme_routes.tsv | tail -1
  …the per-part 128 KiB decision_profiles-family-composed-units (2026-10-02)	590	2450000	600	2867200	131072
  $ bash scripts/check_readme_routes.sh --self-test
  README-ROUTING-CLOSURE --self-test: 12 pass / 0 fail   # no two-tier arms existed
  ```

- [x] **ROOT CAUSE (WHY + WHERE)** — the per-part ceiling's founding failure mode is
  silent accretion in hand-maintained files (the gate's own comment: "an aggregate
  bound alone permits one member to become the monolith"); a regeneration-gated file
  cannot accrete silently, so the instrument did not match the failure mode. WHERE:
  the per-part block in `verify_routes` (`scripts/check_readme_routes.sh` — which
  also inspected only the single biggest member, so a second over-ceiling file was
  never even reported), the closed regen set and the set/driver assertion (same
  file), the routes-registry row (`doctrine/readme_routes.tsv`), the doctrine prose
  mirrors (`DOCTRINE_ENFORCEMENT.md`, `docs/book/src/working/doctrines.md`).
- [x] **FIX** — the two-tier rule: `derived_exempt` resolves the exemption from
  `doctrine/fact_ownership.tsv` (mirror + regeneration governor); the closed
  `REGEN_GOVERNORS` set with `regen_set_registered` refusing set/driver drift; the
  per-part loop judging EVERY over-ceiling member (exempt → reported as proof, else
  failed by name); the registry row back to 65,536 with the ruling comment; the
  composed-units record superseded in part; the lesson promoted to
  `docs/knowledge/a-byte-ceiling-applies-to-authored-content.md` (+ INDEX).
- [x] **ADDRESSED (verified)** — the acceptance, run:

  ```
  $ bash scripts/check_readme_routes.sh --self-test
  README-ROUTING-CLOSURE --self-test: 17 pass / 0 fail
  $ bash scripts/check_readme_routes.sh
  README-ROUTING-CLOSURE: ok (33 governed destination(s))
    derived: profiles/netboard-lab-v0/contract-obligations.sexp (104372 bytes > 65536 authored per-part) is regeneration-gated — exempt (decision_derived-members-of-bounded-families)
    derived: profiles/netboard-lab-v0/requirements.sexp (94027 bytes > 65536 authored per-part) is regeneration-gated — exempt (decision_derived-members-of-bounded-families)
  $ wc -c profiles/lan9118-lab-v0/contract-obligations.sexp
  60112   # the authored catalogue: under the restored 65,536 authored ceiling (0.92x), not exempt
  $ grep -c "131072" doctrine/readme_routes.tsv
  0       # the day-old interim raise is gone
  ```

- [x] **NO REGRESSION** — the pre-edit self-test arms all still pass (12 carried + 5
  new = 17/17, every RED asserting the reason); the authored-fail path is armed RED
  on fixtures (validation governor, adjacency) since the real corpus's authored
  members are all under the ceiling; `make gate` → `=== all doctrines green ===`
  (DERIVED-COUNTS after the enumerator re-derived 354 → 359 arms in
  `LIVE_STATUS.md`); `mdbook build docs/book` rc 0; `gen_book_index.py --check` rc 0.
  No Rust surface touched.
- [x] **LOCKSTEP** — tree (leaf + frontier + checklist + logs), `MEMORY.md` (active
  trees line), `CHANGELOG.md`, `DEV_NOTES.md` (lesson PROMOTED to the knowledge card
  + INDEX), `LIVE_STATUS.md` (P5 row + arm total), `docs/TASK_TREE.md`,
  `docs/decisions/INDEX.md` (the ruling row; the composed-units row marked
  superseded in part), the doctrine prose mirrors, KNOWLEDGE_MAP regenerated.

`P5-BOARD.3` (`2026-10-02`, `SEMULITH-P5-0013`):

- [x] **REPRODUCE / ISSUE** — the board definition existed, but every map downstream of
  it was prose, and the freshness proof was unowned: `profiles/netboard-lab-v0/`
  held only `board.sexp` + `DOSSIER.md`, the DOSSIER carried a handwritten map table
  (the leaf acceptance's one duplicate), and `compose_units.py`'s docstring deferred
  the tracked-board freshness gate to this leaf. Measured pre-conditions:

  ```
  $ ls profiles/netboard-lab-v0/
  DOSSIER.md	board.sexp
  $ python3 scripts/compose_units.py target/board-probe/manifest.sexp target/board-probe/out
  composed unit 'netboard-lab-v0': 99 requirement(s), 107 obligation(s), 5 source(s); encoding derived from …/profiles/rv64i-lab-v0
  $ bash scripts/check_fact_ownership.sh   # with the probe catalogues in place
  FACT-OWNERSHIP: REFUSED — the check does not discriminate (self-test failed).
  # → the two new corpus restatement pairs, exactly as the gate is designed to catch
  ```

- [x] **ROOT CAUSE (WHY + WHERE)** — OWN-05 requires the maps generated from the one
  definition; no generator consumed board.sexp, so the map existed only as prose
  (which drifts) and the composition manifest/catalogues existed only in scratch.
  WHY the fixture re-pin and not a gate edit: the merged corpus's two new
  restatement pairs are genuine restatements — registration, never weakening. WHERE:
  `scripts/gen_board.py` + `schema/hardware.sexp` + `scripts/check_board_gen.sh`
  (new); `scripts/compose_units.py` (`compose_resolved` factorization);
  `doctrine/fact_ownership.tsv` (+8 rows); `scripts/check_fact_ownership.sh`
  (fixture re-pin); `profiles/netboard-lab-v0/DOSSIER.md` (the duplicate table);
  `docs/models/netboard-lab-v0/` (the map chapter); the doctrine mirrors.
- [x] **FIX** — the generator (boards discovered by declaration; seven artifacts;
  consistency refusals named), the schema, the BOARD-GEN doctrine (self-test 9/9,
  every RED arm asserting the reason), the factorized one-code-path compose (probe
  byte-identical to the pre-refactor output), the generated corpus in place, the
  DOSSIER's table replaced by the generated map, the FACT-OWNERSHIP rows, the
  mirrors. The stale DOSSIER status rows (the brief's logged defect) fixed in the
  same pass.
- [x] **ADDRESSED (verified)** — the acceptance: no handwritten duplicate map, and
  every generated artifact fingerprinted with drift gated:

  ```
  $ python3 scripts/gen_board.py
  …/profiles/netboard-lab-v0: 7 artifact(s) generated from …/board.sexp
  $ bash scripts/check_board_gen.sh
  BOARD-GEN: ok (1 board(s) — manifest, composed catalogues, hardware description and map all byte-exact functions of the canonical definition)
  $ bash scripts/check_board_gen.sh --self-test
  BOARD-GEN --self-test: 9 pass / 0 fail
  $ python3 scripts/check_sexp_schema.py profiles/netboard-lab-v0/hardware.sexp schema/hardware.sexp
  check_sexp_schema: ok — profiles/netboard-lab-v0/hardware.sexp conforms to hardware.sexp
  $ grep -c "0x1001_0000" docs/models/netboard-lab-v0/book/the-map.html
  1          # the book chapter includes the ONE generated map — verified in the built HTML
  $ grep -c "^| \`ram0\`" profiles/netboard-lab-v0/DOSSIER.md
  0          # the handwritten duplicate table is gone
  $ bash scripts/check_fact_ownership.sh
  FACT-OWNERSHIP: ok (54 fact kind(s): one owner each, every mirror governed)
  $ bash scripts/check_requirements.sh
  RECORD-SCHEMA: ok (16 record file(s) validate and agree with their profile; …)
  ```

- [x] **NO REGRESSION** — the composed corpus is ordinary corpus under the unchanged
  gates (DOSSIER-SCHEMA 83 files, UNIT-COMPOSITION, PROFILE-CONSISTENCY, EXTRACTION,
  EXERCISE-COVERAGE, INTERACTION-MATRIX, SEMANTICS, GATE-REPORT, MATERIALS-BILL,
  SCOPE-COVERAGE all green with it in place — measured before landing);
  `compose_units --self-test` 9/9 after the factorization; `make gate` →
  `=== all doctrines green ===` (DERIVED-COUNTS after the enumerator re-derived
  31→32 doctrines and 345→354 arms in `LIVE_STATUS.md`); `mdbook build docs/book`
  rc 0; all 5 unit books build (UNIT-BOOKS); `gen_book_index.py --check` rc 0.
  No Rust surface touched.
- [x] **LOCKSTEP** — tree (leaf + frontier + checklist + logs), `MEMORY.md` (next
  action `.4`), `CHANGELOG.md`, `DEV_NOTES.md` (the offset-format finding; promotion
  declined — the by-declaration measurement discipline has its decision records),
  `LIVE_STATUS.md` (P5 row + re-derived counts), `docs/TASK_TREE.md`,
  `doctrine/fact_ownership.tsv`, the doctrine mirrors (`DOCTRINE_ENFORCEMENT.md` +
  `docs/book/src/working/doctrines.md`), `profiles/netboard-lab-v0/DOSSIER.md`,
  the board book (the map chapter, gaps), mdBook `plan/p5-p7.md` (the `.3` section),
  KNOWLEDGE_MAP regenerated.
