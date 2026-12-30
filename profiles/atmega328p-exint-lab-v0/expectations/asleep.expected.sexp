;; expectations/asleep.expected.sexp — reads of `atmega328p-exint-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset, with the lines high and all other pins low. 0x01 is written to EIMSK, 0x04 to PCICR, and 0x80 to PCMSK2; four cycles pass, and then the clock stands still.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-exint-lab-v0/expectations/asleep.expected.sexp schema/expectations.sexp

(expectations
  (program "a chip whose clock stands still")
  (step (n 1) (insn "nothing happens")
    (writes (write (reg "wakes") (value "0x00")) (write (reg "requests") (value "0x00")))
    (derivation "The chip sleeps on.")
    (source "§13"))
  (step (n 2) (insn "PCINT23 goes high")
    (writes (write (reg "wakes") (value "0x10")) (write (reg "pcifr") (value "0x00")))
    (derivation "The change is noticed without a clock. The flag waits for it.")
    (source "§13; §13.1"))
  (step (n 3) (insn "the clock runs, and three cycles pass")
    (writes (write (reg "pcifr") (value "0x04")) (write (reg "requests") (value "0x10")))
    (derivation "Then the interrupt comes.")
    (source "§13.1, Figure 13-1"))
  (step (n 4) (insn "0x04 is written to PCIFR; the clock stands still, and INT0 goes low")
    (writes (write (reg "wakes") (value "0x01")) (write (reg "requests") (value "0x01")))
    (derivation "A low level needs no clock at all.")
    (source "§13"))
  (step (n 5) (insn "INT0 goes high, and the clock runs for three cycles")
    (writes (write (reg "eifr") (value "0x00")) (write (reg "requests") (value "0x00")))
    (derivation "The level was over before the chip was awake.")
    (source "§13; §10.5")))
