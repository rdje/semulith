;; expectations/overflow.expected.sexp — reads of `nrf52833-rtc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. 
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rtc-lab-v0/expectations/overflow.expected.sexp schema/expectations.sexp

(expectations
  (program "the end of the counter")
  (step (n 1) (insn "EVTEN 0x3, the tasks START and TRIGOVRFLW, and an edge pair")
    (writes (write (reg "counter") (value "0x00fffff0")) (write (reg "tick") (value "0x00000000")) (write (reg "ovrflw") (value "0x00000000")))
    (derivation "The counter is set, and does not go on with the same edge.")
    (source "§6.20.4; §6.20.8"))
  (step (n 2) (insn "fifteen edge pairs")
    (writes (write (reg "counter") (value "0x00ffffff")) (write (reg "tick") (value "0x00000001")) (write (reg "ovrflw") (value "0x00000000")))
    (derivation "The highest value.")
    (source "§6.20.4"))
  (step (n 3) (insn "an edge pair")
    (writes (write (reg "counter") (value "0x00000000")) (write (reg "ovrflw") (value "0x00000001")))
    (derivation "It overflows.")
    (source "§6.20.4")))
