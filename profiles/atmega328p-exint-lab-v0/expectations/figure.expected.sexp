;; expectations/figure.expected.sexp — reads of `atmega328p-exint-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset, with all pins low. Each step but the first is one cycle. In `requests` the lines INT0 and INT1 have bits 0 and 1, and the groups bits 2 to 4.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-exint-lab-v0/expectations/figure.expected.sexp schema/expectations.sexp

(expectations
  (program "the data sheet's Figure 13-1")
  (step (n 1) (insn "0x01 is written to PCMSK0 and to PCICR, and four cycles pass")
    (writes (write (reg "pcmsk0") (value "0x01")) (write (reg "pcicr") (value "0x01")) (write (reg "pcifr") (value "0x00")) (write (reg "requests") (value "0x00")))
    (derivation "Nothing has changed.")
    (source "§13.2.4; §13.2.8"))
  (step (n 2) (insn "PCINT0 goes high, and the second edge of the figure comes")
    (writes (write (reg "pcifr") (value "0x00")))
    (derivation "The clock has sampled the pin, and pcint_syn is high.")
    (source "§13.1, Figure 13-1"))
  (step (n 3) (insn "the third edge")
    (writes (write (reg "pcifr") (value "0x00")))
    (derivation "pcint_setflag is high.")
    (source "§13.1, Figure 13-1"))
  (step (n 4) (insn "the fourth edge")
    (writes (write (reg "pcifr") (value "0x01")) (write (reg "requests") (value "0x04")))
    (derivation "PCIF is set, and the interrupt PCI0 is asked for.")
    (source "§13.1, Figure 13-1; §13.2.4"))
  (step (n 5) (insn "0x01 is written to PCIFR, and a cycle passes")
    (writes (write (reg "pcifr") (value "0x00")) (write (reg "requests") (value "0x00")))
    (derivation "A one clears the flag.")
    (source "§13.2.5")))
