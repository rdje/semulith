# P5-BOARD ordinary history — part 10

Ordinary, directly readable task history: the filled acceptance rows of `.17`, retained verbatim from `docs/tasks/P5-BOARD.md`
as `SEMULITH-P5-0055` found them (one contiguous span, in source order). The live tree keeps the later rows and one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance rows of .17 | 8042 | `5ff09fe70621b916f3fb4fe9fb1f90c11c7364607be14daf7169114c6df01982` |

<a id="acceptance-rows-of-17"></a>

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
