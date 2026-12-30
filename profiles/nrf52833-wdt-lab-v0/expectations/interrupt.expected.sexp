;; expectations/interrupt.expected.sexp — reads of `nrf52833-wdt-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `line` is the interrupt of the watchdog, 0 or 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-wdt-lab-v0/expectations/interrupt.expected.sexp schema/expectations.sexp

(expectations
  (program "a last interrupt before the reset")
  (step (n 1) (insn "INTENSET 1, CRV 16 and the task START; 17 steps")
    (writes (write (reg "timeout") (value "0x00000001")) (write (reg "line") (value "1")) (write (reg "reset") (value "0")))
    (derivation "The event interrupts, and the reset waits.")
    (source "§6.34.3"))
  (step (n 2) (insn "0x6e524635 is written to RR0; a step")
    (writes (write (reg "reset") (value "0")))
    (derivation "One of two steps.")
    (source "§6.34.3"))
  (step (n 3) (insn "a step")
    (writes (write (reg "reset") (value "1")))
    (derivation "The request came too late.")
    (source "§6.34.3")))
