;; board-gate.sexp — computer-lab-v0's evidence manifest for the BOARD gate (P7-COMPUTER.7 slice a).
;; Validate with:
;;   python3 scripts/check_sexp_schema.py profiles/computer-lab-v0/board-gate.sexp schema/board-gate.sexp
;; Read by scripts/gate_report.py --gate BOARD, which verifies every declaration here against the tree. The report is
;; written to generated/profiles/computer-lab-v0/BOARD-REPORT.md.

(board-gate (id "BOARD") (board "computer-lab-v0")
  (statement "The gate of the board itself (ROADMAP.md P5): its devices and its composition pass, small firmware probes pass, and no assumption of its processor is left without an answer. What Linux does on it is the matter of another gate."))

(evidence (axis B-COMPOSITION) (kind laboratory-programs)
  (test (file "crates/semulith-board/src/computer/tests.rs") (fn "every_laboratory_guest_runs_unchanged"))
  (statement "Of the laboratory's 204 programs that inject no fault, 203 run on the board. After each step the two processors agree in every register and CSR, and at the end the memories do. 198 run on the board as its reset leaves it. Five look at the timer's interrupt, which is pending from the start here and absent there; they run with the timer set to a time that never comes. One checks that nothing answers where this board has its timer, and does not run. No program changes the interrupt controller, the disk or the network card."))
(evidence (axis B-FIRMWARE) (kind probes-pass)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "every_probe_passes_on_the_board"))
  (statement "The four firmware probes of the board (bounds, interrupts, disk, network) and the second board's five run on it, and each access gives the answer that the sources of the devices give, at its step (P7-COMPUTER.2 slice e, P7-COMPUTER.4 slice e)."))
(evidence (axis B-FIRMWARE) (kind fault-ownership)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "a_fault_at_any_access_is_given_to_its_owner"))
  (statement "A fault planted at each access of each probe is given to its owner: the processor, the contract, a device or the composition."))
(evidence (axis B-FIRMWARE) (kind fault-ownership)
  (test (file "crates/semulith-board/src/probe/tests.rs") (fn "a_fault_between_two_steps_is_given_to_its_owner"))
  (statement "So is a fault between two steps: of the clock, of a level, of what a device writes into memory, or of a request to end."))

;; The second board's five probes run here too: what they use is the same part at the same address (D-COMP-LIKE-VIRTBOARD).
(probes-of (board "virtboard-lab-v0"))

(registry (unit "tl16c550c-lab-v0") (path "crates/semulith-board/src/tl16c550c/checks.rs"))
(registry (unit "sifive-clint-lab-v0") (path "crates/semulith-board/src/clint/checks.rs"))
(registry (unit "sifive-test-lab-v0") (path "crates/semulith-board/src/finisher/checks.rs"))
(registry (unit "riscv-plic-lab-v0") (path "crates/semulith-board/src/plic/checks.rs"))
(registry (unit "virtio-blk-lab-v0") (path "crates/semulith-board/src/virtio_blk/checks.rs"))
(registry (unit "virtio-net-lab-v0") (path "crates/semulith-board/src/virtio_net/checks.rs"))

(open (axis B-PROCESSOR) (owner "P4-SYSTEM.26")
  (statement "The board pins version 3 of its processor, which has its evidence and waits for its release decision."))
(open (axis B-RELEASE) (owner "P7-COMPUTER.7")
  (statement "The board needs a decision of its own, after its processor's version 3. Two readers who did not write it have compared it with its sources, and what they found is repaired."))

(limit (statement "The board has one place for a disk and one for a network card, where QEMU's machine has eight for either. A program that looks at the other six gets an access fault."))
(limit (statement "An atomic operation on a device is an access fault. The manual of the FU540 allows it for the timer block."))
(limit (statement "Each step of the processor is one tick of the board's clock, and the disk and the card each do one piece of work in 1,000 ticks. No time that a program sees is the time of a real part."))
(limit (statement "Nothing on the board makes the disk fail at a chosen sector, so its error answers are tested on the device alone."))
(limit (statement "The board's code is tested on one arm64 Mac, natively. No x86-64 host has run it."))
