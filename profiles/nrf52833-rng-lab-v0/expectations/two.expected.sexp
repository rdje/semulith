;; expectations/two.expected.sexp — reads of `nrf52833-rng-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The seed is 1234567. The first numbers of this sequence are known: 6457827717110365317, 3203168211198807973 and 9817491932198370423. Their highest eight bits are 89, 44 and 136.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rng-lab-v0/expectations/two.expected.sexp schema/expectations.sexp

(expectations
  (program "two numbers and a stop")
  (step (n 1) (insn "a reset")
    (writes (write (reg "config") (value "0x00000000")) (write (reg "value") (value "0x00000000")) (write (reg "valrdy") (value "0x00000000")) (write (reg "shorts") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The values of the tables.")
    (source "§6.19.3.3 to §6.19.3.8"))
  (step (n 2) (insn "INTENSET 1 and the task START; 157 microseconds")
    (writes (write (reg "valrdy") (value "0x00000000")) (write (reg "value") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The first number needs 128 and 30.")
    (source "§6.19.4.1"))
  (step (n 3) (insn "a microsecond")
    (writes (write (reg "valrdy") (value "0x00000001")) (write (reg "value") (value "0x00000059")) (write (reg "line") (value "1")))
    (derivation "The first number.")
    (source "§6.19; §6.19.4.1"))
  (step (n 4) (insn "0 is written to EVENTS_VALRDY; 29 microseconds")
    (writes (write (reg "valrdy") (value "0x00000000")) (write (reg "value") (value "0x00000059")) (write (reg "line") (value "0")))
    (derivation "There is no second delay, but one microsecond is missing.")
    (source "§6.19.4.1"))
  (step (n 5) (insn "a microsecond")
    (writes (write (reg "valrdy") (value "0x00000001")) (write (reg "value") (value "0x0000002c")))
    (derivation "The second number.")
    (source "§6.19"))
  (step (n 6) (insn "0 is written to EVENTS_VALRDY; the task STOP; 1000 microseconds")
    (writes (write (reg "valrdy") (value "0x00000000")) (write (reg "value") (value "0x0000002c")) (write (reg "line") (value "0")))
    (derivation "No number comes any more.")
    (source "§6.19")))
