;; board-gate.sexp — virtboard-lab-v0's evidence manifest for the BOARD gate (P5-BOARD.20 slice a).
;; Validate with:
;;   python3 scripts/check_sexp_schema.py profiles/virtboard-lab-v0/board-gate.sexp schema/board-gate.sexp
;; Read by scripts/gate_report.py --gate BOARD, which verifies every declaration here against the tree. The report is
;; written to generated/profiles/virtboard-lab-v0/BOARD-REPORT.md.

(board-gate (id "BOARD") (board "virtboard-lab-v0")
  (statement "The gate of the board itself (ROADMAP.md P5): its devices and its composition pass, small firmware probes pass, and no assumption of its processor is left without an answer. The processor's own gate does not accept the board."))

(evidence (axis B-COMPOSITION) (kind laboratory-programs)
  (test (file "crates/semulith-board/src/virtboard/tests.rs") (fn "every_laboratory_guest_runs_unchanged"))
  (statement "Of the laboratory's 204 programs that inject no fault, 203 run on the board. After each step the two processors agree in every register and CSR, and at the end the memories do. 198 run on the board as its reset leaves it. Five look at the timer's interrupt, which is pending from the start here and absent there; they run with the timer set to a time that never comes. The last program checks that nothing answers where this board has its clock."))
(evidence (axis B-FIRMWARE) (kind probes-pass)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "every_probe_passes_on_the_board"))
  (statement "The five firmware probes (serial, loopback, timer, power-off, refusals) run on the board, and each access gives the answer that the sources of the devices give, at its step (P5-BOARD.15 slice i)."))
(evidence (axis B-FIRMWARE) (kind fault-ownership)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "a_fault_at_any_access_is_given_to_its_owner"))
  (statement "A fault planted at each access of each probe is given to its owner: the processor, the contract, a device or the composition (P5-BOARD.15 slice i)."))
(evidence (axis B-FIRMWARE) (kind fault-ownership)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "a_fault_between_two_steps_is_given_to_its_owner"))
  (statement "So is a fault of the clock, of a level or of a request to end, between two steps (P5-BOARD.15 slice i)."))

(registry (unit "tl16c550c-lab-v0") (path "crates/semulith-board/src/tl16c550c/checks.rs"))
(registry (unit "sifive-clint-lab-v0") (path "crates/semulith-board/src/clint/checks.rs"))
(registry (unit "sifive-test-lab-v0") (path "crates/semulith-board/src/finisher/checks.rs"))

(open (axis B-PROCESSOR) (owner "P4-SYSTEM.26")
  (statement "The board pins version 3 of its processor, which has its evidence and waits for its release decision."))
(open (axis B-RELEASE) (owner "P5-BOARD.20")
  (statement "Two readers who did not write the board have compared it with its sources, and what they found is repaired. It needs a decision of its own, after its processor's version 3."))

(limit (statement "The board has no interrupt controller for its devices. Its serial port cannot interrupt, so a program looks at it from time to time."))
(limit (statement "An atomic operation on the timer block is an access fault. The manual of the FU540 allows it."))
(limit (statement "Each step of the processor is one tick of the board's clock. The time a program sees is not the time a real part would need."))
(limit (statement "Linux boots on it and answers in a shell (P6-LINUX). That is a run of one system and not evidence for the board, whose claims rest on its own tests."))
(limit (statement "The board's code is tested on one arm64 Mac, natively and as x86-64 code under Rosetta. No native x86-64 host has run it."))
