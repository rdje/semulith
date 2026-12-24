# P5-BOARD ordinary history — part 6

Ordinary, directly readable task history: the acceptance rows of the closed leaves `.7` and `.16`, retained verbatim from
`docs/tasks/P5-BOARD.md` as `SEMULITH-P5-0035` found them (one contiguous span, in source order). The live tree keeps one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance rows of .7 and .16 | 2328 | `35aa55697f2ac7bbce8703fe4edd83524ef9f24a84e0b967c741cbb63dca98f9` |

<a id="acceptance-rows-of-7-and-16"></a>

`P5-BOARD.7` (`2026-12-24`, `SEMULITH-P5-0032`):

- [x] **REPRODUCE / ISSUE** — `scripts/gate_report.py netboard-lab-v0 --gate BOARD` answered `unknown gate 'BOARD' (G0, G1, GC, GS or BREADTH)`, exit 2.
- [x] **FIX** — `scripts/board_gate.py`, `profiles/netboard-lab-v0/board-gate.sexp` and its schema; the generation step and GATE-REPORT take the new report.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/board_gate.py --self-test` → `BOARD-GATE --self-test: 20 pass / 0 fail`: on a whole board each of 18 damages
  opens its own axis alone, and no verdict passes over an open one. `grep -c 'does not prove that an operating system' generated/profiles/netboard-lab-v0/BOARD-REPORT.md` = 1.
- [x] **NO REGRESSION** — `cargo xtask check-gate-report` → `GATE-REPORT: ok (6 generated report(s) in sync with their inputs)`; the five earlier reports are unchanged.
- [x] **LOCKSTEP** — both board pages that said the gate had not run, the device books, the claim scope, the P5 chapter, the toolbox, the doctrine's row, live documents.

`P5-BOARD.16` (`2026-12-24`, `SEMULITH-P5-0031`):

- [x] **REPRODUCE / ISSUE** — `semulith board` printed the usage and exited 2; `grep -c semulith-board` on `crates/semulith-cli/Cargo.toml` printed 0.
- [x] **ROOT CAUSE (WHY + WHERE)** — `Netboard` had no caller outside its own crate's tests: `git grep -l 'Netboard::new' -- crates | grep -v semulith-board`
  printed nothing, and `Netboard::run` reports neither a trap nor an end.
- [x] **FIX** — `crates/semulith-cli/src/board.rs`, `scripts/run_on_board.py`, `Netboard::run_observed` and `lan9118::on_the_wire`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board`: `test result: ok. 11 passed; 0 failed`: an ELF, an assembly file, recorded text and a
  recorded frame, the budget, two crashes, five ways to stand still, what the devices noted and ten refusals; 23 of 23 planted defects caught (`mutations.log`).
- [x] **NO REGRESSION** — `cargo test -p semulith-board`: `test result: ok. 75 passed; 0 failed`; `run` goes through `run_observed`, so the 204 laboratory
  guests hold both. `crates/semulith-core` is untouched.
- [x] **LOCKSTEP** — a page in the board's book, the command's usage, the toolbox, the P5 chapter, the live documents; the rows of `.13` in archive/P5-BOARD-4.md.
