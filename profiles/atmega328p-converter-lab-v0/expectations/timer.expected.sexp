;; expectations/timer.expected.sexp — reads of `atmega328p-converter-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The overflow of timer 0 starts each conversion. The clock of the converter is half of that of the processor, and there was a conversion before.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-converter-lab-v0/expectations/timer.expected.sexp schema/expectations.sexp

(expectations
  (program "a timer sets the pace")
  (step (n 1) (insn "0x04 is written to ADCSRB, and 0xb0 to ADCSRA")
    (writes (write (reg "adcsra") (value "0xa0")))
    (derivation "ADATE. Nothing has started.")
    (source "Table 24-6"))
  (step (n 2) (insn "the flag TOV0 becomes 1, and 29 cycles pass")
    (writes (write (reg "adcsra") (value "0xe0")))
    (derivation "Three cycles, and 13.5 periods, which are 27.")
    (source "§24.4; Table 24-1"))
  (step (n 3) (insn "one more")
    (writes (write (reg "adcsra") (value "0xb0")))
    (derivation "Complete.")
    (source "Table 24-1"))
  (step (n 4) (insn "0xb0 is written to ADCSRA, and 100 cycles pass")
    (writes (write (reg "adcsra") (value "0xa0")))
    (derivation "The flag is still 1, so nothing starts.")
    (source "§24.3"))
  (step (n 5) (insn "TOV0 becomes 0 for a cycle and 1 again")
    (writes (write (reg "adcsra") (value "0xe0")))
    (derivation "One more conversion.")
    (source "§24.3")))
