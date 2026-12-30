;; expectations/turns.expected.sexp — reads of `rp2040-busctrl-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `granted` is the bit of the master that is let through: 1 and 2 for the processors, 4 and 8 for the DMA controller. Each step is one access to the same memory.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-busctrl-lab-v0/expectations/turns.expected.sexp schema/expectations.sexp

(expectations
  (program "who has a port, by priority and in turn")
  (step (n 1) (insn "both processors want it")
    (writes (write (reg "granted") (value "1")))
    (derivation "That processor 0 has the first turn is the choice of the laboratory (REQ-D-BUSCTRL-TURN-FIRST).")
    (source "§2.1.1.1"))
  (step (n 2) (insn "both want it again")
    (writes (write (reg "granted") (value "2")))
    (derivation "It is the turn of the other one.")
    (source "§2.1.1.1"))
  (step (n 3) (insn "both again")
    (writes (write (reg "granted") (value "1")))
    (derivation "And back.")
    (source "§2.1.1.1"))
  (step (n 4) (insn "0x1000 is written to BUS_PRIORITY, and all four want it")
    (writes (write (reg "granted") (value "8")) (write (reg "bus_priority") (value "0x00001000")))
    (derivation "The writes of the DMA controller come first.")
    (source "§2.1.1.1; Table 5"))
  (step (n 5) (insn "all four again")
    (writes (write (reg "granted") (value "8")))
    (derivation "For as long as they want.")
    (source "§2.1.1.1"))
  (step (n 6) (insn "the other three")
    (writes (write (reg "granted") (value "1")))
    (derivation "It was the last one of the order, so the first one follows.")
    (source "§2.1.1.1")))
