;; expectations/wave.expected.sexp — reads of `nrf52833-pwm-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Two groups of four values: high for 2 cycles of 4, and for 3 cycles of 8.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-pwm-lab-v0/expectations/wave.expected.sexp schema/expectations.sexp

(expectations
  (program "a top for each period, and a stop by a shortcut")
  (step (n 1) (insn "2 is written to PSEL.OUT[0], 3 to DECODER, 0x20000030 to PTR, 8 to CNT and 0 to REFRESH of sequence 0, 1 to SHORTS, 0x2 to INTENSET, 1 to ENABLE and 1 to TASKS_SEQSTART[0]; 2 cycles")
    (writes (write (reg "out0") (value "0")))
    (derivation "High for 2 cycles.")
    (source "§6.16.2, Figure 78"))
  (step (n 2) (insn "a cycle")
    (writes (write (reg "pwmperiodend") (value "0x00000000")) (write (reg "seqend0") (value "0x00000000")) (write (reg "out0") (value "0")))
    (derivation "The period has 4.")
    (source "§6.16.2, Figure 78"))
  (step (n 3) (insn "a cycle")
    (writes (write (reg "pwmperiodend") (value "0x00000001")) (write (reg "seqend0") (value "0x00000001")) (write (reg "out0") (value "1")))
    (derivation "The second group is the last one.")
    (source "§6.16.2, Figure 78"))
  (step (n 4) (insn "3 cycles")
    (writes (write (reg "out0") (value "0")))
    (derivation "High for 3 cycles.")
    (source "§6.16.2, Figure 78"))
  (step (n 5) (insn "4 cycles")
    (writes (write (reg "stopped") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The period has 8.")
    (source "§6.16.2"))
  (step (n 6) (insn "a cycle")
    (writes (write (reg "stopped") (value "0x00000001")) (write (reg "out0") (value "2")) (write (reg "line") (value "1")))
    (derivation "The shortcut from SEQEND[0] stops the unit at its end.")
    (source "§6.16.2; §6.16.5.9")))
