;; expectations/timer2.expected.sexp — reads of `atmega328p-prescaler-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset. `reset2` is whether the prescaler of timer 2 is set back in the step.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-prescaler-lab-v0/expectations/timer2.expected.sexp schema/expectations.sexp

(expectations
  (program "the bit for timer 2")
  (step (n 1) (insn "0x02 is written to GTCCR")
    (writes (write (reg "gtccr") (value "0x00")) (write (reg "reset2") (value "0x1")))
    (derivation "Timer 2 has the common clock, so this happens at once.")
    (source "§18.11.9"))
  (step (n 2) (insn "five cycles pass")
    (writes (write (reg "reset2") (value "0x0")))
    (derivation "Once only.")
    (source "§18.11.9"))
  (step (n 3) (insn "timer 2 gets a clock of its own, 0x02 is written to GTCCR, and five cycles pass")
    (writes (write (reg "gtccr") (value "0x02")) (write (reg "reset2") (value "0x1")))
    (derivation "The bit waits for the slow clock.")
    (source "§18.11.9"))
  (step (n 4) (insn "the prescaler of timer 2 has been set back")
    (writes (write (reg "gtccr") (value "0x00")))
    (derivation "And goes away.")
    (source "§18.11.9")))
