;; expectations/period.expected.sexp — reads of `nrf52833-timer-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `line` is the interrupt of the timer, 0 or 1. `cc1` is read after a capture of its own.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-timer-lab-v0/expectations/period.expected.sexp schema/expectations.sexp

(expectations
  (program "a period of three steps, with an interrupt")
  (step (n 1) (insn "a reset")
    (writes (write (reg "prescaler") (value "0x00000004")) (write (reg "mode") (value "0x00000000")) (write (reg "cc0") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The values of the tables.")
    (source "§6.28.5.11 to §6.28.5.14"))
  (step (n 2) (insn "PRESCALER 1, CC0 3, SHORTS 0x1, INTENSET 0x10000 and the task START")
    (writes (write (reg "compare0") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "Nothing has been counted yet.")
    (source "§6.28"))
  (step (n 3) (insn "five cycles and the task CAPTURE 1")
    (writes (write (reg "cc1") (value "0x00000002")) (write (reg "compare0") (value "0x00000000")))
    (derivation "A step takes two cycles, so there were two.")
    (source "§6.28; §6.28.1"))
  (step (n 4) (insn "a cycle and the task CAPTURE 1")
    (writes (write (reg "compare0") (value "0x00000001")) (write (reg "line") (value "1")) (write (reg "cc1") (value "0x00000000")))
    (derivation "The counter has become 3. The shortcut has cleared it at once.")
    (source "§6.28.2; §6.28.5.8"))
  (step (n 5) (insn "0x0 is written to EVENTS_COMPARE 0, then eight cycles")
    (writes (write (reg "compare0") (value "0x00000001")) (write (reg "line") (value "1")))
    (derivation "The next period has three steps as well, and one step of the period after it has passed.")
    (source "§6.28.2"))
  (step (n 6) (insn "the task STOP, 0x0 is written to EVENTS_COMPARE 0, a hundred cycles and the task CAPTURE 1")
    (writes (write (reg "compare0") (value "0x00000000")) (write (reg "cc1") (value "0x00000001")) (write (reg "line") (value "0")))
    (derivation "A timer that stands counts nothing, and keeps its counter.")
    (source "§6.28")))
