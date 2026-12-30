;; expectations/edge.expected.sexp — reads of `nrf52833-gpiote-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `line` is the interrupt of the device, 0 or 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-gpiote-lab-v0/expectations/edge.expected.sexp schema/expectations.sexp

(expectations
  (program "a button that interrupts")
  (step (n 1) (insn "CONFIG 0 is 0x00020e01, INTENSET 0x1, and the pin 14 of P0 is high")
    (writes (write (reg "in0") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The event mode, pin 14, a falling edge.")
    (source "§6.9.4.8"))
  (step (n 2) (insn "the pin 14 is low")
    (writes (write (reg "in0") (value "0x00000001")) (write (reg "line") (value "1")))
    (derivation "A falling edge.")
    (source "§6.9.4.8"))
  (step (n 3) (insn "0x0 is written to EVENTS_IN 0; the pin 14 is high")
    (writes (write (reg "in0") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "A rising edge does not count.")
    (source "§6.9.4.8"))
  (step (n 4) (insn "the signal DETECT of a port rises")
    (writes (write (reg "port") (value "0x00000001")) (write (reg "line") (value "0")) (write (reg "intenset") (value "0x00000001")))
    (derivation "Its interrupt is not enabled.")
    (source "§6.9.2"))
  (step (n 5) (insn "0x80000000 is written to INTENSET")
    (writes (write (reg "line") (value "1")))
    (derivation "The event is still kept.")
    (source "§6.9.4.6")))
