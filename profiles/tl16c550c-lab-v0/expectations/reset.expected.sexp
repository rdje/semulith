;; expectations/reset.expected.sexp — register reads of `tl16c550c-lab-v0`, derived from the data sheet before a model exists
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/tl16c550c-lab-v0/expectations/reset.expected.sexp schema/expectations.sexp

(expectations
  (program "reads after a master reset")
  (step (n 1) (insn "master reset; read IER, LCR and MCR")
    (writes (write (reg "ier") (value "0x00")) (write (reg "lcr") (value "0x00")) (write (reg "mcr") (value "0x00")))
    (derivation "All bits cleared.")
    (source "SLLS177I Table 7-2"))
  (step (n 2) (insn "read IIR")
    (writes (write (reg "iir") (value "0x01")))
    (derivation "Bit 0 is set, all others are cleared: nothing is pending, and the FIFOs are off.")
    (source "SLLS177I Table 7-2"))
  (step (n 3) (insn "read LSR")
    (writes (write (reg "lsr") (value "0x60")))
    (derivation "Bits 5 and 6 are set: the transmitter is empty.")
    (source "SLLS177I Table 7-2"))
  (step (n 4) (insn "read RBR and SCR; set DLAB; read DLL and DLM: nothing pinned")
    (writes)
    (derivation "A master reset has no effect on the four, and no power-on value is given.")
    (source "SLLS177I Table 7-2")))
