;; expectations/measure.expected.sexp — reads of `nrf52833-temp-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The chip has 23.5 °C, and later -7.25 °C.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-temp-lab-v0/expectations/measure.expected.sexp schema/expectations.sexp

(expectations
  (program "a warm chip, and then a frosty one")
  (step (n 1) (insn "a reset")
    (writes (write (reg "datardy") (value "0x00000000")) (write (reg "temp") (value "0x00000000")) (write (reg "a0") (value "0x00000326")) (write (reg "b5") (value "0x0000027c")) (write (reg "t4") (value "0x00000050")) (write (reg "line") (value "0")))
    (derivation "The values of the tables.")
    (source "§6.26.1.3 to §6.26.1.23"))
  (step (n 2) (insn "INTENSET 1 and the task START at 23.5 °C; 35 microseconds")
    (writes (write (reg "datardy") (value "0x00000000")) (write (reg "temp") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "A measurement needs 36.")
    (source "§6.26.2.1"))
  (step (n 3) (insn "a microsecond")
    (writes (write (reg "datardy") (value "0x00000001")) (write (reg "temp") (value "0x0000005e")) (write (reg "line") (value "1")))
    (derivation "23.5 / 0.25 = 94.")
    (source "§6.26; §6.26.1.6"))
  (step (n 4) (insn "0 is written to EVENTS_DATARDY; the chip cools to -7.25 °C; 1000 microseconds")
    (writes (write (reg "datardy") (value "0x00000000")) (write (reg "temp") (value "0x0000005e")) (write (reg "line") (value "0")))
    (derivation "Nobody has started a second measurement.")
    (source "§6.26"))
  (step (n 5) (insn "the task START; 36 microseconds")
    (writes (write (reg "datardy") (value "0x00000001")) (write (reg "temp") (value "0xffffffe3")))
    (derivation "-7.25 / 0.25 = -29, and 2^32 - 29 = 0xffffffe3.")
    (source "§6.26.1.6")))
