;; expectations/tick.expected.sexp — reads of `rp2040-watchdog-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `ticks` is how many ticks have come in this step.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-watchdog-lab-v0/expectations/tick.expected.sexp schema/expectations.sexp

(expectations
  (program "a microsecond from a crystal of 12 MHz")
  (step (n 1) (insn "a power-up, and 1,000 cycles")
    (writes (write (reg "tick") (value "0x00000200")) (write (reg "ticks") (value "0")))
    (derivation "ENABLE is set and CYCLES is 0. That no tick comes is the choice of the laboratory (REQ-D-WATCHDOG-TICK-ZERO).")
    (source "Table 550"))
  (step (n 2) (insn "0x20c is written to TICK")
    (writes (write (reg "tick") (value "0x0000660c")))
    (derivation "Twelve cycles remain, and the generator runs.")
    (source "Table 550"))
  (step (n 3) (insn "5 cycles")
    (writes (write (reg "tick") (value "0x00003e0c")) (write (reg "ticks") (value "0")))
    (derivation "Seven remain.")
    (source "Table 550"))
  (step (n 4) (insn "7 cycles")
    (writes (write (reg "tick") (value "0x0000660c")) (write (reg "ticks") (value "1")))
    (derivation "The tick comes with the last one, and twelve remain until the next.")
    (source "Table 550; §4.7.2"))
  (step (n 5) (insn "12,000 cycles")
    (writes (write (reg "ticks") (value "1000")))
    (derivation "A millisecond has a thousand microseconds.")
    (source "§4.7.2")))
