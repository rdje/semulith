;; board-gate.sexp — netboard-lab-v0's evidence manifest for the BOARD gate (P5-BOARD.7 slice a).
;; Validate with:
;;   python3 scripts/check_sexp_schema.py profiles/netboard-lab-v0/board-gate.sexp schema/board-gate.sexp
;; Read by scripts/gate_report.py --gate BOARD, which verifies every declaration here against the tree. The report is
;; written to generated/profiles/netboard-lab-v0/BOARD-REPORT.md.

(board-gate (id "BOARD") (board "netboard-lab-v0")
  (statement "The gate of the board itself (ROADMAP.md P5): its devices and its composition pass, small firmware probes pass, and no assumption of its processor is left without an answer. The processor's own gate does not accept the board."))

(evidence (axis B-COMPOSITION) (kind laboratory-programs)
  (test (file "crates/semulith-board/src/netboard/tests.rs") (fn "every_laboratory_guest_runs_unchanged"))
  (statement "The laboratory's programs that inject no fault run on the board, and each step is the one the laboratory gives (P5-BOARD.5 slice b)."))
(evidence (axis B-FIRMWARE) (kind probes-pass)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "every_probe_passes_on_the_board"))
  (statement "The four firmware probes (serial, network, loopback, refusals) run on the board, and each access gives the answer the datasheets give (P5-BOARD.5 slice d)."))
(evidence (axis B-FIRMWARE) (kind fault-ownership)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "a_fault_at_any_access_is_given_to_its_owner"))
  (statement "A fault planted at each access of each probe is given to its owner: the processor, the contract, a device or the composition (P5-BOARD.5 slice d)."))

(registry (unit "sifive-uart-lab-v0") (path "crates/semulith-board/src/uart/checks.rs"))
(registry (unit "lan9118-lab-v0") (path "crates/semulith-board/src/lan9118/checks.rs"))

(open (axis B-PROCESSOR) (owner "P4-SYSTEM.26")
  (statement "The board pins version 3 of its processor, which has its evidence and waits for its release decision."))
(open (axis B-RELEASE) (owner "P4-SYSTEM.26")
  (statement "The board was accepted on 2026-12-24 with version 2 of its processor (P5-BOARD.18). Version 3 needs a decision of its own, and then so does the board."))

(limit (statement "The board has no timer and no interrupt controller. No program that needs an interrupt or a clock tick runs on it, and it cannot boot Linux."))
(limit (statement "The network chip is on its 32-bit bus, as the board straps it. The model of the 16-bit bus is tested apart from the board, and no program reaches it."))
(limit (statement "The board's code is tested on one arm64 Mac, natively and as x86-64 code under Rosetta. No native x86-64 host has run it."))
(limit (statement "Serial input and network frames are recorded inputs. No live network or console was measured."))
