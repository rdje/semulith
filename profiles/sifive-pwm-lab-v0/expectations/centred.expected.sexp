;; expectations/centred.expected.sexp — reads of `sifive-pwm-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A block with comparators of 8 bits.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-pwm-lab-v0/expectations/centred.expected.sexp schema/expectations.sexp

(expectations
  (program "a centred waveform over a whole cycle of 256 steps")
  (step (n 1) (insn "255, 100, 255 and 255 are written to pwmcmp0 to pwmcmp3, 0x00021000 to pwmcfg; 100 cycles")
    (writes (write (reg "pwms") (value "0x00000064")) (write (reg "pending") (value "0")))
    (derivation "pwmenalways, and the second comparator is centred.")
    (source "§20.10"))
  (step (n 2) (insn "1 cycle")
    (writes (write (reg "pwms") (value "0x00000065")) (write (reg "pending") (value "2")))
    (derivation "It was reached in the step 100.")
    (source "§20.10"))
  (step (n 3) (insn "55 cycles")
    (writes (write (reg "pwms") (value "0x0000009c")) (write (reg "pending") (value "2")))
    (derivation "In the step 155 it saw 255 - 155 = 100.")
    (source "§20.10, Table 99"))
  (step (n 4) (insn "1 cycle")
    (writes (write (reg "pwms") (value "0x0000009d")) (write (reg "pending") (value "0")))
    (derivation "In the step 156 it saw 99.")
    (source "§20.10, Table 99"))
  (step (n 5) (insn "99 cycles")
    (writes (write (reg "pwms") (value "0x00000000")) (write (reg "pwmcount") (value "0x00000000")) (write (reg "pending") (value "13")))
    (derivation "After 255 the count begins again. The other three were reached in the step 255; the centred one saw 0.")
    (source "§20.7; §20.10, Table 99")))
