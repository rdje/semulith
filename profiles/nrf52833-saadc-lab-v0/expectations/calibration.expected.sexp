;; expectations/calibration.expected.sexp — reads of `nrf52833-saadc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. No time is given for it, so the step waits for a millisecond.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-saadc-lab-v0/expectations/calibration.expected.sexp schema/expectations.sexp

(expectations
  (program "the offset is measured")
  (step (n 1) (insn "0x10 is written to INTENSET, 1 to ENABLE and 1 to TASKS_CALIBRATEOFFSET; 16,000 cycles")
    (writes (write (reg "calibratedone") (value "0x00000001")) (write (reg "done") (value "0x00000000")) (write (reg "line") (value "1")))
    (derivation "The event says that it is done.")
    (source "§6.21.8")))
