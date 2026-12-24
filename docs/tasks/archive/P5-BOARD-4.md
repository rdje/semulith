# P5-BOARD ordinary history — part 4

Ordinary, directly readable task history: the acceptance rows of the closed leaf `.13`, slices c2b to a, retained verbatim from
`docs/tasks/P5-BOARD.md` as `SEMULITH-P5-0031` found them (one contiguous span, in source order). The live tree keeps one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance rows of .13 | 6960 | `de87f4566bc1c8d50a8d84c14814467b96d138e72db6ce96590bc52fa08eb040` |

<a id="acceptance-rows-of-13"></a>

`P5-BOARD.13` slice c2b (`2026-12-23`, `SEMULITH-P5-0026`):

- [x] **REPRODUCE / ISSUE** — the board of `SEMULITH-P5-0025` with only its processor pin moved: `board_verdict.py` REJECTS it with 18 findings, 8
  `SATISFIES EDGE` to a record the unit does not hold and 10 `UNSATISFIED ASSUMPTION` (`pin-only.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `profiles/netboard-lab-v0/board.sexp` pinned and answered `rv64i-lab-env-v0`; `CORPUS_MIRRORS` in the ownership check
  named that processor too: `FACT-OWNERSHIP: the no-duplicated-fact rule is breached` until it moved.
- [x] **FIX** — the pin, the ten claims, `D-BOARD-PAGE-TABLES` and `D-BOARD-RESET` in `board.sexp`; the two ownership rows and their census pair.
- [x] **ADDRESSED (verified)** — `BOARD-VERDICT: ok (1 board(s)`, 10 claims and 4 dispositions; `PLATFORM-GEN: ok (1 board(s)`, the pinned digest and
  version verified live; `FACT-OWNERSHIP: ok (74 fact kind(s)`.
- [x] **NO REGRESSION** — `BOARD-VERDICT --self-test: 9 pass / 0 fail`, `BOARD-GEN --self-test: 16 pass / 0 fail`, `PLATFORM-GEN --self-test: 24 pass / 0 fail`,
  `FACT-OWNERSHIP --self-test: 10 pass / 0 fail`; their frozen boards keep the first processor on purpose.
- [x] **LOCKSTEP** — COMPOSITION-VERDICT.md, DOSSIER.md, the board's own book, the book's P5 chapter and models page, materials/category-needs.sexp,
  docs/TASK_TREE.md, LIVE_STATUS.md, MEMORY, CHANGELOG.

`P5-BOARD.13` slice c2a (`2026-12-23`, `SEMULITH-P5-0025`):

- [x] **REPRODUCE / ISSUE** — the frozen board moved onto `rv64gc-lab-v0`, judged with the generator of `SEMULITH-P5-0024`:
  `PLATFORM-GEN --self-test: 15 pass / 9 fail`, all nine new controls missing (`selftest.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `ENV_OBLIGATIONS` in `gen_platform.py` named three `OB-ENV-*` records, and `render_platform` wrote time, events
  and completion as constants: `PLATFORM-GEN --self-test: 15 pass / 9 fail`, one of them RED a contract version the generator was not taught is refused, named.
- [x] **FIX** — `CONTRACTS` and `environment_facts` in `scripts/gen_platform.py`; new values in `schema/platform.sexp` and `schema/board.sexp`.
- [x] **ADDRESSED (verified)** — `PLATFORM-GEN --self-test: 24 pass / 0 fail`; with one check removed at a time, six times, only the controls of that
  check miss: `PLATFORM-GEN --self-test: 23 pass / 1 fail` five times and `22 pass / 2 fail` once.
- [x] **NO REGRESSION** — `PLATFORM-GEN --self-test: 24 pass / 0 fail`, the 15 older controls among them; `diff` of the netboard's `platform.sexp`
  before and after, less the generated header: no line.
- [x] **LOCKSTEP** — the book's P5 chapter, docs/toolbox/composition.md, docs/TASK_TREE.md, LIVE_STATUS.md, MEMORY, CHANGELOG.

`P5-BOARD.13` slice c1 (`2026-12-23`, `SEMULITH-P5-0024`):

- [x] **REPRODUCE / ISSUE** — with the tools of `36c4e105` (`before.txt`) `merge_units` refuses `rv64gc-lab-v0` alone with 3 `DANGLING DEP`, all on
  `OB-ADDRESS-SPACE`, and with the two devices with 4 more `CONFLICT source 'SIFIVE-FU540-C000'`; once it composes, `discharge` refuses it 16 times.
- [x] **ROOT CAUSE (WHY + WHERE)** — `load_unit` read every record a unit ever declared, and the verdict's first leg asked each assumption for a
  guarantee; with that leg the new arm misses: `BOARD-VERDICT --self-test: 8 pass / 1 fail` (`verdict-old-verdict.txt`).
- [x] **FIX** — `scripts/contract_in_force.py`, called by `load_unit`; the source rule in `_absorb`; leg 1 of `board_verdict.py`.
- [x] **ADDRESSED (verified)** — `BOARD-VERDICT --self-test: 9 pass / 0 fail`; `merge_records --self-test: 28 pass / 0 fail`, normal and `-O`; with the
  reader broken on purpose `BOARD-GEN --self-test: 15 pass / 1 fail`, naming `merge_records.py's own controls`.
- [x] **NO REGRESSION** — `BOARD-GEN --self-test: 16 pass / 0 fail`; the board's six generated S-expression files `cmp` equal before and after.
- [x] **LOCKSTEP** — COMPOSITION-VERDICT.md, `schema/board.sexp`'s header, the book's P5 chapter, docs/toolbox/composition.md, docs/TASK_TREE.md,
  LIVE_STATUS.md, MEMORY, CHANGELOG; the closed rows of `.14` to `.3` in archive/P5-BOARD-3.md.

`P5-BOARD.13` slice b (`2026-12-23`, `SEMULITH-P5-0023`):

- [x] **REPRODUCE / ISSUE** — `git grep -cE 'rv64i-lab-env-v0|OB-ENV-' -- profiles/lan9118-lab-v0 docs/models/lan9118-lab-v0` before the change: 6 files, one line each, the first `docs/models/lan9118-lab-v0/src/gaps.md:1` (`before.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — the device was written beside the only processor of the time, and its records quoted that
  processor's assumption as the reason from their first commit (`SEMULITH-P5-0009`):
  `git show 3071ae83:profiles/lan9118-lab-v0/requirements.sexp | grep -c 'rv64i-lab-env-v0 v0 excludes'` prints `1`.
- [x] **FIX** — the same statement in the requirement, the obligation and the decision; the reset expectation's derivation, DOSSIER.md and the unit book's gaps page.
- [x] **ADDRESSED (verified)** — the same command prints nothing; `BOARD-VERDICT: ok (1 board(s) — every CPU assumption discharged, every satisfies edge
  resolved, every composition disposition bound)`, so `D-BOARD-NIC-TIME-FROZEN` still answers the obligation.
- [x] **NO REGRESSION** — `RECORD-SCHEMA: ok (43 record file(s) validate and agree with their profile`; `BOARD-GEN`, `PLATFORM-GEN`, `EXTRACTION`,
  `DOSSIER-SCHEMA`, `UNIT-COMPOSITION`, `MATERIALS-BILL` ok. Two fixture pins in `scripts/fixtures/generated-copies.tsv` followed the composed
  catalogues after a review: one record differs in each, the reworded one, with its direction and its disposition unchanged.
- [x] **LOCKSTEP** — the tree, docs/TASK_TREE.md, LIVE_STATUS.md, MEMORY, CHANGELOG.

`P5-BOARD.13` slice a (`2026-12-23`, `SEMULITH-P5-0022`):

- [x] **REPRODUCE / ISSUE** — `discharge_assumptions.discharge` over `rv64i-lab-v0` alone: accepted, 8 assumptions, 11
  `cpu-guarantee` edges and 0 others (`processor-alone.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `board_verdict.py` checked that each `satisfies` edge resolves, never that each assumption has
  one; with that rule the two new arms miss: `BOARD-VERDICT --self-test: 6 pass / 2 fail`, both printing `composition ACCEPTED`
  (`verdict-old.txt`).
- [x] **FIX** — leg 2 of `board_verdict.py`, `satisfies` on a decision in `schema/board.sexp`, five claims in `board.sexp` and in the
  check's frozen board; the address-space refusal in `gen_board.py`.
- [x] **ADDRESSED (verified)** — `BOARD-VERDICT --self-test: 8 pass / 0 fail`; `arms.py` over the eight claims `0 missed`, normal and `-O`.
- [x] **NO REGRESSION** — `BOARD-GEN --self-test: 13 pass / 0 fail` (`12 pass / 1 fail` with the old generator, the new arm);
  the six arms the verdict had before pass unchanged.
- [x] **LOCKSTEP** — COMPOSITION-VERDICT.md, DOSSIER.md, the registry line and its two mirrors, the book's P5 chapter, docs/TASK_TREE.md,
  LIVE_STATUS.md, MEMORY, CHANGELOG.
