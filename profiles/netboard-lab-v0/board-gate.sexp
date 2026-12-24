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
  (statement "The serial, network and refusal probes run on the board, and each access gives the answer the datasheets give (P5-BOARD.5 slice d)."))
(evidence (axis B-FIRMWARE) (kind fault-ownership)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "a_fault_at_any_access_is_given_to_its_owner"))
  (statement "A fault planted at each access of each probe is given to its owner: the processor, the contract, a device or the composition (P5-BOARD.5 slice d)."))

(registry (unit "sifive-uart-lab-v0") (path "crates/semulith-board/src/uart/checks.rs"))
(registry (unit "lan9118-lab-v0") (path "crates/semulith-board/src/lan9118/checks.rs"))

(open (axis B-DEVICES) (owner "P5-BOARD.17")
  (statement "Seven requirements of the network chip are partial, and their 14 declared checks are not realized: power management, wake-up, flow control, the PHY's power-down and collision test, and the 16-bit bus are refused by name, not built."))
(open (axis B-RELEASE) (owner "P5-BOARD.18")
  (statement "No release decision is recorded for the board. It comes after the devices' axis closes."))

(limit (statement "The board has no timer and no interrupt controller. No program that needs an interrupt or a clock tick runs on it, and it cannot boot Linux."))
(limit (statement "The network chip refuses, by name, a program that asks for power saving, wake-up, flow control, a collision test or a 16-bit bus."))
(limit (statement "Serial input and network frames are recorded inputs. No live network or console was measured."))
