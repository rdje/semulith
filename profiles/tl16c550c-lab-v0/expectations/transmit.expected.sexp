;; expectations/transmit.expected.sexp — register reads of `tl16c550c-lab-v0`, derived from the data sheet before a model exists
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/tl16c550c-lab-v0/expectations/transmit.expected.sexp schema/expectations.sexp

(expectations
  (program "the transmitter interrupt and the two ways to clear it")
  (step (n 1) (insn "master reset; write 0x02 to IER; read IIR twice")
    (writes (write (reg "iir") (value "0x02 0x01")))
    (derivation "The interrupt is generated when it is enabled while THRE is set, and the read of IIR that reports it clears it.")
    (source "SLLS177I §7.7.8, bit 5; Table 7-5"))
  (step (n 2) (insn "read LSR")
    (writes (write (reg "lsr") (value "0x60")))
    (derivation "THRE stays set: only the interrupt was cleared.")
    (source "SLLS177I §7.7.8, bit 5"))
  (step (n 3) (insn "write 0x55 to THR, which moves to the shift register; read LSR before it is sent")
    (writes (write (reg "lsr") (value "0x20")))
    (derivation "THR is empty again, and the shift register is not.")
    (source "SLLS177I §7.7.8, bits 5 and 6; §7.7.14")))
