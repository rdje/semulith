;; expectations/times.expected.sexp — reads of `atmega328p-converter-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The clock of the converter is half of that of the processor: ADPS is 0. The time is counted from the store that sets ADEN and ADSC.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-converter-lab-v0/expectations/times.expected.sexp schema/expectations.sexp

(expectations
  (program "how long it takes")
  (step (n 1) (insn "0xc0 is written to ADCSRA, and 50 cycles pass")
    (writes (write (reg "adcsra") (value "0xc0")))
    (derivation "The first edge comes after one cycle, and 25 periods are 50 more.")
    (source "Table 24-1"))
  (step (n 2) (insn "one more")
    (writes (write (reg "adcsra") (value "0x90")))
    (derivation "Complete.")
    (source "Table 24-1"))
  (step (n 3) (insn "0xd0 is written to ADCSRA, and 26 cycles pass")
    (writes (write (reg "adcsra") (value "0xc0")))
    (derivation "The next rising edge is one cycle after the store, and 13 periods are 26 more.")
    (source "Table 24-1"))
  (step (n 4) (insn "one more")
    (writes (write (reg "adcsra") (value "0x90")))
    (derivation "Complete.")
    (source "Table 24-1")))
