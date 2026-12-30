;; expectations/normal.expected.sexp — reads of `atmega328p-timer0-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset. Each clock is one of the timer.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer0-lab-v0/expectations/normal.expected.sexp schema/expectations.sexp

(expectations
  (program "the counter goes round in mode 0")
  (step (n 1) (insn "0xfe is written to TCNT0")
    (writes (write (reg "tcnt0") (value "0xfe")) (write (reg "tifr0") (value "0x00")))
    (derivation "The timer has no clock.")
    (source "§15.4"))
  (step (n 2) (insn "one clock")
    (writes (write (reg "tcnt0") (value "0xff")) (write (reg "tifr0") (value "0x00")))
    (derivation "One more.")
    (source "§15.7.1"))
  (step (n 3) (insn "one clock")
    (writes (write (reg "tcnt0") (value "0x00")) (write (reg "tifr0") (value "0x01")))
    (derivation "TOV0 is set in the clock in which the counter becomes 0. Both compare registers are 0, and their flags need one clock more.")
    (source "§15.7.1; §15.5"))
  (step (n 4) (insn "one clock")
    (writes (write (reg "tcnt0") (value "0x01")) (write (reg "tifr0") (value "0x07")))
    (derivation "Both have matched.")
    (source "§15.5; Figure 15-10"))
  (step (n 5) (insn "0x07 is written to TIFR0")
    (writes (write (reg "tifr0") (value "0x00")))
    (derivation "Ones clear the flags.")
    (source "§15.9.7"))
  (step (n 6) (insn "0x10 is written to OCR0A and to TCNT0, and then comes one clock")
    (writes (write (reg "tcnt0") (value "0x11")) (write (reg "tifr0") (value "0x00")))
    (derivation "The write to TCNT0 blocks the match.")
    (source "§15.5.2")))
