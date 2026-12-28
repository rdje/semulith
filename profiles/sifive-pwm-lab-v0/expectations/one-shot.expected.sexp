;; expectations/one-shot.expected.sexp — reads of `sifive-pwm-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A block with comparators of 16 bits.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-pwm-lab-v0/expectations/one-shot.expected.sexp schema/expectations.sexp

(expectations
  (program "one pulse between two compare values")
  (step (n 1) (insn "3, 1, 2 and 65535 are written to pwmcmp0 to pwmcmp3, 0x02002201 to pwmcfg")
    (writes (write (reg "pwmcfg") (value "0x02002201")))
    (derivation "pwmenoneshot, pwmzerocmp, a scale of 1, and the second comparator ganged with the third.")
    (source "§20.11; §20.12"))
  (step (n 2) (insn "3 cycles")
    (writes (write (reg "pwmcount") (value "0x00000003")) (write (reg "pwms") (value "0x00000001")) (write (reg "pending") (value "2")) (write (reg "outputs") (value "2")))
    (derivation "Two counts make a step. The second comparator was reached at the count 2.")
    (source "§20.5; §20.7"))
  (step (n 3) (insn "1 cycle")
    (writes (write (reg "pwmcount") (value "0x00000004")) (write (reg "outputs") (value "2")))
    (derivation "The third is reached now.")
    (source "§20.7"))
  (step (n 4) (insn "1 cycle")
    (writes (write (reg "pwmcount") (value "0x00000005")) (write (reg "pending") (value "6")) (write (reg "outputs") (value "4")))
    (derivation "Its pending bit takes the second output down.")
    (source "§20.11"))
  (step (n 5) (insn "2 cycles")
    (writes (write (reg "pwmcount") (value "0x00000000")) (write (reg "pwmcfg") (value "0x72000201")))
    (derivation "pwmcmp0 was reached at the count 6. The count is 0, and pwmenoneshot is cleared.")
    (source "§20.12"))
  (step (n 6) (insn "5 cycles")
    (writes (write (reg "pwmcount") (value "0x00000000")) (write (reg "pwmcfg") (value "0x02000201")))
    (derivation "It stands still, and at 0 no comparator is reached.")
    (source "§20.12")))
