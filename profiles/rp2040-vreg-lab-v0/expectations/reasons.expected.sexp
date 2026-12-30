;; expectations/reasons.expected.sexp — reads of `rp2040-vreg-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The file begins with a chip that has just started from its supply.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-vreg-lab-v0/expectations/reasons.expected.sexp schema/expectations.sexp

(expectations
  (program "three causes of a reset")
  (step (n 1) (insn "RUN is low")
    (writes (write (reg "held") (value "1")))
    (derivation "The pin holds it.")
    (source "§2.12.5"))
  (step (n 2) (insn "RUN is high")
    (writes (write (reg "held") (value "0")) (write (reg "chip_reset") (value "0x00010000")))
    (derivation "It starts at once.")
    (source "§2.12.5; §2.12.7"))
  (step (n 3) (insn "the debugger holds the chip and lets it go")
    (writes (write (reg "held") (value "0")) (write (reg "chip_reset") (value "0x01100000")))
    (derivation "The debugger was the reason, and its flag is set.")
    (source "§2.12.6; §2.12.7"))
  (step (n 4) (insn "0 is written to CHIP_RESET")
    (writes (write (reg "chip_reset") (value "0x01100000")))
    (derivation "A bit of the type WC is cleared by a 1.")
    (source "Table 191; Appendix A"))
  (step (n 5) (insn "0x1000000 is written")
    (writes (write (reg "chip_reset") (value "0x00100000")))
    (derivation "The flag is clear, and the reason stays.")
    (source "Table 191; Appendix A")))
