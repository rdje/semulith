;; expectations/phase.expected.sexp — reads of `atmega328p-timer1-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0x0001 is written to OCR1B, then 0x20 to TCCR1A and 0x10 to TCCR1B, and 0x0003 to ICR1: mode 8 with rounds of six clocks, and OC1B with 2. OCR1A is 0.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer1-lab-v0/expectations/phase.expected.sexp schema/expectations.sexp

(expectations
  (program "pulses in mode 8")
  (step (n 1) (insn "three clocks")
    (writes (write (reg "tcnt1") (value "0x0003")) (write (reg "tifr1") (value "0x07")) (write (reg "oc1b") (value "0x00")))
    (derivation "The counter was at 0, so TOV1 is set.")
    (source "§16.9.5; §16.10"))
  (step (n 2) (insn "0x0002 is written to OCR1B, and one clock comes")
    (writes (write (reg "ocr1b") (value "0x0002")) (write (reg "tcnt1") (value "0x0002")) (write (reg "tifr1") (value "0x27")) (write (reg "oc1b") (value "0x00")))
    (derivation "It left TOP, which sets ICF1. The compare value waits.")
    (source "§16.9.5; §16.11.9"))
  (step (n 3) (insn "one clock")
    (writes (write (reg "tcnt1") (value "0x0001")) (write (reg "oc1b") (value "0x00")))
    (derivation "The old value is still in effect, or the output would be set.")
    (source "§16.9.5; Table 16-4"))
  (step (n 4) (insn "one clock")
    (writes (write (reg "tcnt1") (value "0x0000")) (write (reg "oc1b") (value "0x01")))
    (derivation "The match of the old value on the way down.")
    (source "§16.9.5"))
  (step (n 5) (insn "two clocks")
    (writes (write (reg "tcnt1") (value "0x0002")) (write (reg "oc1b") (value "0x01")))
    (derivation "The new value counts from 0 on, or the output would be cleared.")
    (source "§16.9.5"))
  (step (n 6) (insn "one clock")
    (writes (write (reg "tcnt1") (value "0x0003")) (write (reg "oc1b") (value "0x00")))
    (derivation "The match of the new value on the way up.")
    (source "§16.9.5")))
