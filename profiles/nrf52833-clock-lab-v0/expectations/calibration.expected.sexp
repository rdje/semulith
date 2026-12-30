;; expectations/calibration.expected.sexp — reads of `nrf52833-clock-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The crystal of the fast clock runs, and so does the RC oscillator.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-clock-lab-v0/expectations/calibration.expected.sexp schema/expectations.sexp

(expectations
  (program "a calibration and the time until the next one")
  (step (n 1) (insn "INTENSET 0x418 and the task CAL; 20 milliseconds")
    (writes (write (reg "done") (value "0x00000001")) (write (reg "line") (value "1")))
    (derivation "It takes longer than 7.5 ms, and it is over by then.")
    (source "§5.4.2.2; §5.4.4.4"))
  (step (n 2) (insn "0 is written to EVENTS_DONE; 1 is written to CTIV; the task CTSTART; 62 microseconds")
    (writes (write (reg "ctstarted") (value "0x00000001")) (write (reg "ctto") (value "0x00000000")) (write (reg "line") (value "1")))
    (derivation "Two periods of 30.5 microseconds are enough for the answer.")
    (source "§5.4.2.3"))
  (step (n 3) (insn "0 is written to EVENTS_CTSTARTED; 249,900 microseconds")
    (writes (write (reg "ctto") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The interval is 0.25 s, and it began less than 62 microseconds before this step.")
    (source "§5.4.2.3; §5.4.3.24"))
  (step (n 4) (insn "101 microseconds")
    (writes (write (reg "ctto") (value "0x00000001")) (write (reg "line") (value "1")))
    (derivation "0.25 s are over.")
    (source "§5.4.2.3; §5.4.3.24"))
  (step (n 5) (insn "the task CTSTOP")
    (writes (write (reg "ctstopped") (value "0x00000001")) (write (reg "ctstarted") (value "0x00000000")))
    (derivation "The timer has stopped by itself, so the answer comes at once.")
    (source "§5.4.2.3")))
