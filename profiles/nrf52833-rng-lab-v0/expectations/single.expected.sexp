;; expectations/single.expected.sexp — reads of `nrf52833-rng-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The seed is the same.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rng-lab-v0/expectations/single.expected.sexp schema/expectations.sexp

(expectations
  (program "one corrected number")
  (step (n 1) (insn "CONFIG 1, SHORTS 1 and the task START; 247 microseconds")
    (writes (write (reg "config") (value "0x00000001")) (write (reg "shorts") (value "0x00000001")) (write (reg "valrdy") (value "0x00000000")))
    (derivation "The first number needs 128 and 120.")
    (source "§6.19.4.1"))
  (step (n 2) (insn "a microsecond")
    (writes (write (reg "valrdy") (value "0x00000001")) (write (reg "value") (value "0x00000059")))
    (derivation "The number.")
    (source "§6.19.4.1"))
  (step (n 3) (insn "0 is written to EVENTS_VALRDY; 1000 microseconds")
    (writes (write (reg "valrdy") (value "0x00000000")) (write (reg "value") (value "0x00000059")))
    (derivation "The event has stopped the generator.")
    (source "§6.19.3.4")))
