;; expectations/held.expected.sexp — reads of `atmega328p-prescaler-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset, with 2 for timer 0 and 3 for timer 1. A store takes a cycle, which is not counted in the steps.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-prescaler-lab-v0/expectations/held.expected.sexp schema/expectations.sexp

(expectations
  (program "both timers held and let go together")
  (step (n 1) (insn "0x01 is written to GTCCR")
    (writes (write (reg "gtccr") (value "0x00")))
    (derivation "The bit clears itself.")
    (source "§17.4.1"))
  (step (n 2) (insn "0x81 is written to GTCCR, and 200 cycles pass")
    (writes (write (reg "gtccr") (value "0x81")) (write (reg "timer0") (value "0x0")) (write (reg "timer1") (value "0x0")))
    (derivation "The prescaler is held.")
    (source "§17.4.1"))
  (step (n 3) (insn "0x00 is written to GTCCR, and 64 cycles pass")
    (writes (write (reg "gtccr") (value "0x00")) (write (reg "timer0") (value "0x8")) (write (reg "timer1") (value "0x1")))
    (derivation "Both run again.")
    (source "§17.4.1")))
