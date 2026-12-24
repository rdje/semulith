;; expectations/loopback.expected.sexp — register reads of `tl16c550c-lab-v0`, derived from the data sheet before a model exists
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/tl16c550c-lab-v0/expectations/loopback.expected.sexp schema/expectations.sexp

(expectations
  (program "the loop-back a driver finds the part with")
  (step (n 1) (insn "master reset; write 0x1a to MCR (loop-back, RTS and OUT2); read MSR and keep bits 4 to 7")
    (writes (write (reg "msr[7:4]") (value "0x9")))
    (derivation "Bit 4 follows RTS, bit 5 DTR, bit 6 OUT1 and bit 7 OUT2: 1001.")
    (source "SLLS177I §7.7.10, bits 4 to 7"))
  (step (n 2) (insn "write 0x03 to LCR (8 data bits) and 0xae to THR, and let it be sent; read LSR and RBR")
    (writes (write (reg "lsr") (value "0x61")) (write (reg "rbr") (value "0xae")))
    (derivation "Data that is transmitted is immediately received.")
    (source "SLLS177I §7.7.9")))
