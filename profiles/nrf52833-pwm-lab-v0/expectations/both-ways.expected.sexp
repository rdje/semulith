;; expectations/both-ways.expected.sexp — reads of `nrf52833-pwm-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. COUNTERTOP is 50 with steps of two cycles, so a period has 200 cycles. Channel 0 has 10 with bit 15, and channel 1 has 10 without.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-pwm-lab-v0/expectations/both-ways.expected.sexp schema/expectations.sexp

(expectations
  (program "the counter goes up and down")
  (step (n 1) (insn "2 and 3 are written to PSEL.OUT[0] and PSEL.OUT[1], 1 to MODE, 50 to COUNTERTOP, 1 to PRESCALER, 2 to DECODER, 0x20000010 to PTR and 4 to CNT of sequence 1, 1 to ENABLE and 1 to TASKS_SEQSTART[1]; 19 cycles")
    (writes (write (reg "seqstarted1") (value "0x00000001")) (write (reg "seqend1") (value "0x00000001")) (write (reg "out0") (value "1")) (write (reg "out1") (value "0")))
    (derivation "The counter is at 9.")
    (source "§6.16.1, Figure 77"))
  (step (n 2) (insn "a cycle")
    (writes (write (reg "out0") (value "0")) (write (reg "out1") (value "1")))
    (derivation "It is at 10, on its way up.")
    (source "§6.16.1, Figure 77"))
  (step (n 3) (insn "159 cycles")
    (writes (write (reg "out0") (value "0")) (write (reg "out1") (value "1")))
    (derivation "It is at 11, on its way down.")
    (source "§6.16.1, Figure 77"))
  (step (n 4) (insn "a cycle")
    (writes (write (reg "out0") (value "1")) (write (reg "out1") (value "0")))
    (derivation "It is at 10 for the second time.")
    (source "§6.16.1, Figure 77"))
  (step (n 5) (insn "19 cycles")
    (writes (write (reg "pwmperiodend") (value "0x00000000")))
    (derivation "The period has 200 cycles.")
    (source "§6.16.1"))
  (step (n 6) (insn "a cycle")
    (writes (write (reg "pwmperiodend") (value "0x00000001")) (write (reg "out0") (value "1")))
    (derivation "The next one begins as the first one did.")
    (source "§6.16.1")))
