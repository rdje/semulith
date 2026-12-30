;; expectations/remembered.expected.sexp — reads of `atmega328p-exint-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset, with all pins low. 0x03 is written to EICRA, and 0x7f to PCMSK1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-exint-lab-v0/expectations/remembered.expected.sexp schema/expectations.sexp

(expectations
  (program "an event while the interrupt is off")
  (step (n 1) (insn "INT0 and PCINT14 go high, and four cycles pass")
    (writes (write (reg "eifr") (value "0x01")) (write (reg "pcifr") (value "0x02")) (write (reg "requests") (value "0x00")))
    (derivation "The flags are set, and nothing is enabled.")
    (source "§7.7; §13.2.7"))
  (step (n 2) (insn "0x01 is written to EIMSK")
    (writes (write (reg "requests") (value "0x01")))
    (derivation "The interrupt was remembered.")
    (source "§7.7"))
  (step (n 3) (insn "0x07 is written to PCICR")
    (writes (write (reg "requests") (value "0x09")))
    (derivation "So was the one of the second group.")
    (source "§7.7; §13.2.4"))
  (step (n 4) (insn "0 is written to EIFR and to PCIFR")
    (writes (write (reg "eifr") (value "0x01")) (write (reg "pcifr") (value "0x02")))
    (derivation "Only a one clears a flag.")
    (source "§13.2.3; §13.2.5"))
  (step (n 5) (insn "PCI1 is taken")
    (writes (write (reg "eifr") (value "0x01")) (write (reg "pcifr") (value "0x00")) (write (reg "requests") (value "0x01")))
    (derivation "Its flag goes, and the other one stays.")
    (source "§13.2.5"))
  (step (n 6) (insn "a reset")
    (writes (write (reg "pcifr") (value "0x00")) (write (reg "eifr") (value "0x00")) (write (reg "eimsk") (value "0x00")) (write (reg "pcicr") (value "0x00")) (write (reg "eicra") (value "0x00")) (write (reg "pcmsk0") (value "0x00")) (write (reg "pcmsk1") (value "0x00")) (write (reg "pcmsk2") (value "0x00")) (write (reg "requests") (value "0x00")))
    (derivation "All registers are 0.")
    (source "§13.2.1 to §13.2.8")))
