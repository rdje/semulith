;; expectations/reset.expected.sexp — reads of `spi-nor-lab-v0`, derived from the data sheet by hand (MCU-FE310.3,
;; 2026-12-29). A step's insn is the stimulus and its writes are the reads that follow. `status` is the answer to 05h.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/spi-nor-lab-v0/expectations/reset.expected.sexp schema/expectations.sexp

(expectations
  (program "the two commands of a reset")
  (step (n 1) (insn "06; 66; 99")
    (writes (write (reg "status") (value "0xff")))
    (derivation "No command is accepted during a reset, and the lines are high.")
    (source "§8.2.37"))
  (step (n 2) (insn "30 us")
    (writes (write (reg "status") (value "0x00")))
    (derivation "The reset is over, and writing is disabled.")
    (source "§6.4; §8.2.37"))
  (step (n 3) (insn "06; 66; 04; 06; 99")
    (writes (write (reg "status") (value "0x02")))
    (derivation "Other commands came between, so there is no reset.")
    (source "§8.2.37")))
