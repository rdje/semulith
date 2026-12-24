# P5-BOARD ordinary history — part 5

Ordinary, directly readable task history: the acceptance rows of the closed leaf `.5`, slices d to a, retained verbatim from
`docs/tasks/P5-BOARD.md` as `SEMULITH-P5-0033` found them (one contiguous span, in source order). The live tree keeps one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance rows of .5 | 5924 | `4008fcccb7c16cdd7c2c6333d499fafaf03893901d0dd1b2da3c0685cffeffb3` |

<a id="acceptance-rows-of-5"></a>

`P5-BOARD.5` slice d (`2026-12-24`, `SEMULITH-P5-0030`):

- [x] **REPRODUCE / ISSUE** — `git ls-files profiles/netboard-lab-v0` printed the definition, the dossier and the verdict: no program. A wrong answer on the
  board ended in a wrong register, with nothing to say which part was wrong.
- [x] **ROOT CAUSE (WHY + WHERE)** — `Netboard::run` in `crates/semulith-board/src/netboard.rs` reports only how a run stopped: `grep -ci owner` on that file
  printed 0, and nothing held the answers a program must get.
- [x] **FIX** — `profiles/netboard-lab-v0/probes/`, `schema/probe.sexp`, `scripts/gen_probes.py` behind `gen_board.py`, `crates/semulith-board/src/probe.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 75 passed; 0 failed`, among them one fault in each part at every listed access, 356 runs, each
  given to its owner; fourteen defects in the real sources, four of them in the processor, `14 of 14 given to the part that was broken` (`real-faults.log`).
- [x] **NO REGRESSION** — `BOARD-GEN --self-test: 18 pass / 0 fail`, `gen_probes --self-test: 18 pass / 0 fail`, `BOARD-VERDICT --self-test: 9 pass / 0 fail`;
  `crates/semulith-core` is untouched.
- [x] **LOCKSTEP** — a page in the board's book, both devices' dossiers and books, the verdict, the toolbox, the doctrines' table, the P5 chapter, live documents.

`P5-BOARD.5` slice c (`2026-12-23`, `SEMULITH-P5-0029`):

- [x] **REPRODUCE / ISSUE** — `git grep -il lan9118 -- crates` printed only the board's own refusal: an access the chip would answer ended the run. With the five
  obligations marked and the board unchanged, `board_verdict.py` REJECTS it with five `UNANSWERED COMPOSITION OBLIGATION` findings (`reject.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `P5-BOARD.10` delivered `profiles/lan9118-lab-v0/` as a contract with the model left to this leaf; `grep -c '(implementation_status planned)'`
  on its requirements printed 52, and its reset document gave a command DS00002266B §5.3.20 defines as a write.
- [x] **FIX** — `crates/semulith-board/src/lan9118.rs` with `frame.rs`, `phy.rs`, `receive.rs` and `transmit.rs`; three records and the marker on five obligations;
  `D-BOARD-NIC-SILENCES`, `D-BOARD-NIC-WIRE` and one `answers` edge on `D-BOARD-ACCESS-POLICY`; the corrected stimulus.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 68 passed; 0 failed`, the expected values read from the three documents; 148 of 148
  planted defects caught (`mutations.log`); `BOARD-VERDICT: ok (1 board(s)`, fifteen dispositions answered.
- [x] **NO REGRESSION** — `BOARD-VERDICT --self-test: 9 pass / 0 fail`, `BOARD-GEN --self-test: 17 pass / 0 fail`, `PLATFORM-GEN --self-test: 24 pass / 0 fail`;
  `crates/semulith-core` is untouched, so `rv64gc-lab-v0` still reads `passed`.
- [x] **LOCKSTEP** — both dossiers, COMPOSITION-VERDICT.md, the two units' books, the book's P5 chapter and claim scope, the materials census, live documents.

`P5-BOARD.5` slice b (`2026-12-23`, `SEMULITH-P5-0028`):

- [x] **REPRODUCE / ISSUE** — `git grep -l 'impl Environment for' -- crates` printed only the laboratory's fixtures: no board could answer a hart, and
  `D-BOARD-MEMORY-MAP`'s sentence that a laboratory guest runs unchanged was held by no test.
- [x] **ROOT CAUSE (WHY + WHERE)** — COMPOSITION-VERDICT.md's own words, "There is no board provider in Rust yet"; `grep -c 'pub const'` on
  the board's generated files printed 0, so a provider would have had to restate the addresses.
- [x] **FIX** — `crates/semulith-board/src/netboard.rs` and `ram.rs`; `map.rs` from `scripts/gen_board.py`, with its ownership row.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 25 passed; 0 failed`, among them 204 laboratory guests step for step, the
  policy over 4,112 addresses and 19 requests each, and a program that prints; 31 of 31 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — `BOARD-GEN --self-test: 17 pass / 0 fail`, `BOARD-VERDICT: ok (1 board(s)`, `PLATFORM-GEN: ok (1 board(s)`; `crates/semulith-core` is
  untouched, so `rv64gc-lab-v0` still reads `passed`.
- [x] **LOCKSTEP** — COMPOSITION-VERDICT.md, DOSSIER.md, the book's P5 chapter and claim scope, ARCHITECTURE.md §4, the materials census, live documents.

`P5-BOARD.5` slice a (`2026-12-23`, `SEMULITH-P5-0027`):

- [x] **REPRODUCE / ISSUE** — `git grep -il uart -- crates` printed nothing: no model, so no program could reach the board's console. With the six
  obligations marked and the board unchanged, `board_verdict.py` REJECTS it with six `UNANSWERED COMPOSITION OBLIGATION` findings (`reject.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `P5-BOARD.2` delivered `profiles/sifive-uart-lab-v0/` as a contract with the model left to the probes' leaf; `grep -c '(category unspecified)'`
  on its requirements prints 6, and `grep -c '(name composition_disposition)'` on its obligations printed 0 (4 for the LAN9118): no board had to answer.
- [x] **FIX** — `crates/semulith-board`; the marker on six obligations; `D-BOARD-UART-SILENCES`, `D-BOARD-UART-WIRE` and one `answers` edge on `D-BOARD-ACCESS-POLICY`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board`: `test result: ok. 14 passed; 0 failed`, the expected values read from the three documents; 37 of 37
  planted defects caught (`mutations.log`); `BOARD-VERDICT: ok (1 board(s)`, ten dispositions answered.
- [x] **NO REGRESSION** — `BOARD-VERDICT --self-test: 9 pass / 0 fail`, `BOARD-GEN --self-test: 17 pass / 0 fail`, `PLATFORM-GEN --self-test: 24 pass / 0 fail`;
  `GATE-REPORT: ok (5 generated report(s)`, `rv64gc-lab-v0` still `passed`: its dossier and engine are untouched.
- [x] **LOCKSTEP** — both dossiers, COMPOSITION-VERDICT.md, the two units' books, the book's P5 chapter, ARCHITECTURE.md §4, the materials census, live documents.
