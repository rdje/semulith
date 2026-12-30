;; expectations/fast.expected.sexp — reads of `atmega328p-timer1-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0x0001 is written to OCR1B, then 0x22 to TCCR1A and 0x18 to TCCR1B, and 0x0004 to ICR1: mode 14 with rounds of five clocks, and OC1B with 2. OCR1A is 0.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer1-lab-v0/expectations/fast.expected.sexp schema/expectations.sexp

(expectations
  (program "pulses in mode 14")
  (step (n 1) (insn "one clock")
    (writes (write (reg "tcnt1") (value "0x0001")) (write (reg "tifr1") (value "0x02")) (write (reg "oc1b") (value "0x00")))
    (derivation "The counter left 0, the value of OCR1A.")
    (source "§16.7"))
  (step (n 2) (insn "one clock")
    (writes (write (reg "tcnt1") (value "0x0002")) (write (reg "tifr1") (value "0x06")) (write (reg "oc1b") (value "0x00")))
    (derivation "The match of OCR1B.")
    (source "§16.7; §16.9.3"))
  (step (n 3) (insn "three clocks")
    (writes (write (reg "tcnt1") (value "0x0000")) (write (reg "tifr1") (value "0x27")) (write (reg "oc1b") (value "0x01")))
    (derivation "The counter went from 4 to 0. That sets the output, TOV1 and ICF1.")
    (source "§16.9.3; Figure 16-12"))
  (step (n 4) (insn "two clocks")
    (writes (write (reg "tcnt1") (value "0x0002")) (write (reg "oc1b") (value "0x00")))
    (derivation "High for OCR1B + 1 clocks.")
    (source "§16.9.3"))
  (step (n 5) (insn "0x0003 is written to ICR1, and two clocks come")
    (writes (write (reg "icr1") (value "0x0003")) (write (reg "tcnt1") (value "0x0000")) (write (reg "oc1b") (value "0x01")))
    (derivation "The new TOP counts at once.")
    (source "§16.9.3")))
