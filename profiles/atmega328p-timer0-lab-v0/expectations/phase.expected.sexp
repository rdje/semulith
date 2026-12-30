;; expectations/phase.expected.sexp — reads of `atmega328p-timer0-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0x03 is written to OCR0A and 0x01 to OCR0B, then 0x21 to TCCR0A and 0x08 to TCCR0B: mode 5 with rounds of six clocks, and OC0B with 2.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer0-lab-v0/expectations/phase.expected.sexp schema/expectations.sexp

(expectations
  (program "pulses in mode 5")
  (step (n 1) (insn "three clocks")
    (writes (write (reg "tcnt0") (value "0x03")) (write (reg "oc0b") (value "0x00")))
    (derivation "Up to TOP. The match on the way up cleared the output.")
    (source "§15.7.4"))
  (step (n 2) (insn "one clock")
    (writes (write (reg "tcnt0") (value "0x02")) (write (reg "oc0b") (value "0x00")))
    (derivation "TOP lasts for one clock.")
    (source "§15.7.4"))
  (step (n 3) (insn "two clocks")
    (writes (write (reg "tcnt0") (value "0x00")) (write (reg "oc0b") (value "0x01")))
    (derivation "The match on the way down set it.")
    (source "§15.7.4"))
  (step (n 4) (insn "two clocks")
    (writes (write (reg "tcnt0") (value "0x02")) (write (reg "tifr0") (value "bit0=1; bit2=1")) (write (reg "oc0b") (value "0x00")))
    (derivation "Up again, and high for two clocks, twice OCR0B. The counter was at 0, so TOV0 is set.")
    (source "§15.7.4"))
  (step (n 5) (insn "four clocks")
    (writes (write (reg "tcnt0") (value "0x00")) (write (reg "oc0b") (value "0x01")))
    (derivation "Over TOP and down.")
    (source "§15.7.4")))
