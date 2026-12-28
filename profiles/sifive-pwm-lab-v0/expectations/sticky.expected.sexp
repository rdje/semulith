;; expectations/sticky.expected.sexp — reads of `sifive-pwm-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A block with comparators of 16 bits.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-pwm-lab-v0/expectations/sticky.expected.sexp schema/expectations.sexp

(expectations
  (program "an interrupt that waits for its handler")
  (step (n 1) (insn "2, 65535, 65535 and 65535 are written to pwmcmp0 to pwmcmp3, 0x1300 to pwmcfg; 3 cycles")
    (writes (write (reg "pwmcount") (value "0x00000000")) (write (reg "pending") (value "1")))
    (derivation "pwmsticky, pwmzerocmp and pwmenalways. A period of three.")
    (source "§20.13"))
  (step (n 2) (insn "1 cycle")
    (writes (write (reg "pwmcount") (value "0x00000001")) (write (reg "pwmcfg") (value "0x10001300")))
    (derivation "The comparator is low again and the pending bit stays.")
    (source "§20.8"))
  (step (n 3) (insn "0x1300 is written to pwmcfg")
    (writes (write (reg "pwmcfg") (value "0x00001300")))
    (derivation "Cleared.")
    (source "§20.13"))
  (step (n 4) (insn "1 cycle")
    (writes (write (reg "pwmcount") (value "0x00000002")) (write (reg "pending") (value "0")))
    (derivation "Not reached in the step 1.")
    (source "§20.7"))
  (step (n 5) (insn "1 cycle")
    (writes (write (reg "pwmcount") (value "0x00000000")) (write (reg "pending") (value "1")))
    (derivation "The next period has ended.")
    (source "§20.13")))
