;; expectations/pins.expected.sexp — reads of `atmega328p-prescaler-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset, with both pins low, 6 for timer 0 and 7 for timer 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-prescaler-lab-v0/expectations/pins.expected.sexp schema/expectations.sexp

(expectations
  (program "the edges of T0 and T1")
  (step (n 1) (insn "both pins go high, and two cycles pass")
    (writes (write (reg "timer0") (value "0x0")) (write (reg "timer1") (value "0x0")))
    (derivation "It takes at least two and a half cycles.")
    (source "§17.3"))
  (step (n 2) (insn "one cycle passes")
    (writes (write (reg "timer0") (value "0x0")) (write (reg "timer1") (value "0x1")))
    (derivation "And at most three and a half. The next edge of the clock after two and a half is the third.")
    (source "§17.3"))
  (step (n 3) (insn "both pins go low, and five cycles pass")
    (writes (write (reg "timer0") (value "0x1")) (write (reg "timer1") (value "0x0")))
    (derivation "A falling edge is for timer 0.")
    (source "§17.3"))
  (step (n 4) (insn "ten times both pins go high for two cycles and low for two, and then five cycles pass")
    (writes (write (reg "timer0") (value "0xa")) (write (reg "timer1") (value "0xa")))
    (derivation "One clock for each edge.")
    (source "§17.3")))
